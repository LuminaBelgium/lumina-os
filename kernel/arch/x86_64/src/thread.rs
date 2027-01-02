//! Kernel threads: stacks and context switching around `lumina_kernel_core::scheduler`.
//!
//! A thread that is not running is a `TrapFrame` at the top of its own stack. Switching
//! means returning another thread's frame from the interrupt handler.
//!
//! A user thread also has its own address space; its frame lives on its kernel stack.
//!
//! shortcut: single processor, static kernel stacks.

use core::arch::asm;
use core::ptr::{addr_of, addr_of_mut};
use lumina_kernel_core::syscall::USER_STACK_TOP;

use lumina_kernel_core::ipc::{Capability, Endpoint, Handles, Message, RECEIVE, SEND};
use lumina_kernel_core::scheduler::{Scheduler, IDLE};
use lumina_kernel_core::shm::{Grant, MemoryHandles};
use lumina_kernel_core::syscall::{EFAULT, EINVAL, ENOMEM, EPERM, EPIPE};

use crate::address_space::AddressSpace;
use crate::cpu::{self, without_interrupts, TrapFrame};
use crate::{paging, timer};

/// Slots in the thread table, the boot context included.
const MAX_THREADS: usize = 8;
pub const MAX_ENDPOINTS: usize = 4;
const STACK_SIZE: usize = 16 * 1024;

/// The guard page is unmapped: an overflow faults instead of hitting a neighbour.
#[repr(C, align(4096))]
struct ThreadStack {
    guard: [u8; 4096],
    stack: [u8; STACK_SIZE],
}

static mut STACKS: [ThreadStack; MAX_THREADS - 1] = [const {
    ThreadStack {
        guard: [0; 4096],
        stack: [0; STACK_SIZE],
    }
}; MAX_THREADS - 1];

/// A thread body and its argument.
type Entry = (fn(u64), u64);

struct Table {
    scheduler: Scheduler<MAX_THREADS>,
    /// Saved frame of each thread that is not running.
    frames: [*mut TrapFrame; MAX_THREADS],
    /// What each thread was spawned to run.
    entries: [Option<Entry>; MAX_THREADS],
    /// CR3 of each user thread; 0 for the kernel's address space.
    roots: [u64; MAX_THREADS],
    /// How each user thread ended.
    outcomes: [Option<Outcome>; MAX_THREADS],
    user_preemptions: u64,
    /// IPC capabilities of each thread.
    handles: [Handles; MAX_THREADS],
    endpoints: [Endpoint; MAX_ENDPOINTS],
    /// The endpoint each blocked thread waits on.
    waiting: [Option<usize>; MAX_THREADS],
    /// Process number of each user thread, never reused. 0 for kernel threads.
    pids: [u64; MAX_THREADS],
    last_pid: u64,
    /// The child each blocked thread waits for.
    awaiting: [Option<u64>; MAX_THREADS],
    /// Which threads may start processes.
    spawners: [bool; MAX_THREADS],
    /// The display server, until it has mapped the framebuffer.
    display: [bool; MAX_THREADS],
    /// Shared memory each thread may map.
    memory: [MemoryHandles; MAX_THREADS],
}

impl Table {
    /// Whether a thread other than `id` holds `right` on `endpoint`.
    fn has_peer(&self, id: usize, endpoint: usize, right: u8) -> bool {
        (0..MAX_THREADS).any(|other| other != id && self.handles[other].holds(endpoint, right))
    }

    /// Lets every thread blocked on `endpoint` try again.
    fn wake_all(&mut self, endpoint: usize) {
        for id in 0..MAX_THREADS {
            if self.waiting[id] == Some(endpoint) {
                self.waiting[id] = None;
                self.scheduler.wake(id);
            }
        }
    }

    /// Drops the capabilities of an ending thread, so that its peers learn of it.
    fn release(&mut self, id: usize) {
        let held = core::mem::replace(&mut self.handles[id], Handles::EMPTY);
        let memory = core::mem::replace(&mut self.memory[id], MemoryHandles::EMPTY);
        for grant in memory.grants() {
            crate::process::release_region(grant.region);
        }
        for endpoint in 0..MAX_ENDPOINTS {
            if held.holds(endpoint, SEND | RECEIVE) {
                // Queued messages must not reach a later, unrelated user of the slot.
                if !self.has_peer(id, endpoint, SEND | RECEIVE) {
                    while let Some(message) = self.endpoints[endpoint].peek() {
                        if let Some(grant) = message.grant {
                            crate::process::release_region(grant.region);
                        }
                        self.endpoints[endpoint].pop();
                    }
                }
                self.wake_all(endpoint);
            }
        }
    }

    fn block_current(&mut self, endpoint: usize) -> Ipc {
        self.waiting[self.scheduler.current()] = Some(endpoint);
        self.scheduler.block();
        Ipc::Blocked
    }
}

/// Result of a message operation.
pub enum Ipc {
    /// Value for `rax`, and the sender of a received message.
    Done(i64, Option<usize>),
    /// The thread is now blocked; it must repeat the call once woken.
    Blocked,
}

/// Queues `bytes` on behalf of the running thread.
pub fn send(handle: u64, bytes: Result<&[u8], ()>) -> Ipc {
    with_table(|table| {
        let id = table.scheduler.current();
        let Some(endpoint) = table.handles[id].endpoint(handle, SEND) else {
            return Ipc::Done(EPERM, None);
        };
        let Ok(bytes) = bytes else {
            return Ipc::Done(EFAULT, None);
        };
        let Some(message) = Message::new(table.pids[id] as usize, bytes) else {
            return Ipc::Done(EINVAL, None);
        };
        if !table.has_peer(id, endpoint, RECEIVE) {
            return Ipc::Done(EPIPE, None);
        }
        if !table.endpoints[endpoint].push(message) {
            return table.block_current(endpoint);
        }
        table.wake_all(endpoint);
        Ipc::Done(0, None)
    })
}

/// Queues access to shared memory on behalf of the running thread.
pub fn share(handle: u64, memory: u64, rights: u64) -> Ipc {
    with_table(|table| {
        let id = table.scheduler.current();
        let Some(endpoint) = table.handles[id].endpoint(handle, SEND) else {
            return Ipc::Done(EPERM, None);
        };
        let Some(grant) = table.memory[id].derive(memory, rights) else {
            return Ipc::Done(EPERM, None);
        };
        if !table.has_peer(id, endpoint, RECEIVE) {
            return Ipc::Done(EPIPE, None);
        }
        let mut message = Message::new(table.pids[id] as usize, &[]).expect("empty message");
        message.grant = Some(grant);
        if !table.endpoints[endpoint].push(message) {
            return table.block_current(endpoint);
        }
        crate::process::retain_region(grant.region);
        table.wake_all(endpoint);
        Ipc::Done(0, None)
    })
}

/// Gives the running thread a handle for a new region.
pub fn add_memory(grant: Grant) -> Option<usize> {
    with_table(|table| table.memory[table.scheduler.current()].insert(grant))
}

pub fn memory(handle: u64) -> Option<Grant> {
    with_table(|table| table.memory[table.scheduler.current()].get(handle))
}

pub fn memory_is_full() -> bool {
    with_table(|table| table.memory[table.scheduler.current()].is_full())
}

/// Takes the oldest message for the running thread. `deliver` copies it out; if it
/// fails, the message stays queued.
/// With `accept`, access carried by the message becomes a memory handle, returned
/// through it; without, that access is dropped.
pub fn receive(
    handle: u64,
    accept: Option<&mut Option<usize>>,
    deliver: impl FnOnce(&[u8]) -> Result<(), i64>,
) -> Ipc {
    with_table(|table| {
        let id = table.scheduler.current();
        let Some(endpoint) = table.handles[id].endpoint(handle, RECEIVE) else {
            return Ipc::Done(EPERM, None);
        };
        let Some(&message) = table.endpoints[endpoint].peek() else {
            if !table.has_peer(id, endpoint, SEND) {
                return Ipc::Done(EPIPE, None);
            }
            return table.block_current(endpoint);
        };
        // Checked before anything is consumed.
        if accept.is_some() && message.grant.is_some() && table.memory[id].is_full() {
            return Ipc::Done(ENOMEM, None);
        }
        if let Err(error) = deliver(message.bytes()) {
            return Ipc::Done(error, None);
        }
        table.endpoints[endpoint].pop();
        if let Some(grant) = message.grant {
            match accept {
                // Room was checked above; the reference moves to the handle.
                Some(new) => *new = table.memory[id].insert(grant),
                None => crate::process::release_region(grant.region),
            }
        }
        table.wake_all(endpoint);
        Ipc::Done(message.bytes().len() as i64, Some(message.sender))
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Exited(u64),
    /// Exception vector and error code.
    Faulted(u64, u64),
}

static mut TABLE: Table = Table {
    scheduler: Scheduler::new(),
    frames: [core::ptr::null_mut(); MAX_THREADS],
    entries: [None; MAX_THREADS],
    roots: [0; MAX_THREADS],
    outcomes: [None; MAX_THREADS],
    user_preemptions: 0,
    handles: [Handles::EMPTY; MAX_THREADS],
    endpoints: [Endpoint::EMPTY; MAX_ENDPOINTS],
    waiting: [None; MAX_THREADS],
    pids: [0; MAX_THREADS],
    last_pid: 0,
    awaiting: [None; MAX_THREADS],
    spawners: [false; MAX_THREADS],
    display: [false; MAX_THREADS],
    memory: [MemoryHandles::EMPTY; MAX_THREADS],
};

/// The only way to the thread table.
fn with_table<T>(f: impl FnOnce(&mut Table) -> T) -> T {
    // SAFETY: interrupts are masked on the only processor and no caller nests this,
    // so the reference is exclusive for the duration of `f`.
    without_interrupts(|| f(unsafe { &mut *addr_of_mut!(TABLE) }))
}

/// Unmaps the guard pages.
///
/// # Safety
/// Call once, after paging, before the first [`spawn`].
pub unsafe fn init() {
    // SAFETY: only the address is taken, and only once per guard page.
    let stacks = unsafe { &*addr_of!(STACKS) };
    for stack in stacks {
        // SAFETY: guard pages are never accessed.
        unsafe { paging::unmap_kernel_page(addr_of!(stack.guard) as u64) };
    }
}

/// The slot of the thread whose guard page contains `address`.
pub fn guard_owner(address: u64) -> Option<usize> {
    // SAFETY: only addresses are taken.
    let stacks = unsafe { &*addr_of!(STACKS) };
    stacks
        .iter()
        .position(|stack| {
            let guard = addr_of!(stack.guard) as u64;
            (guard..guard + 4096).contains(&address)
        })
        .map(|index| index + 1)
}

/// A frame that starts at `rip` with every other register zero, so that nothing of the
/// kernel leaks into a new thread.
fn initial_frame(rip: u64, rsp: u64, cs: u64, ss: u64, rdi: u64, rsi: u64) -> TrapFrame {
    TrapFrame {
        r15: 0,
        r14: 0,
        r13: 0,
        r12: 0,
        r11: 0,
        r10: 0,
        r9: 0,
        r8: 0,
        rbp: 0,
        rdi,
        rsi,
        rdx: 0,
        rcx: 0,
        rbx: 0,
        rax: 0,
        vector: 0,
        error: 0,
        rip,
        cs,
        rflags: 0x202, // interrupts enabled, I/O privilege level 0
        rsp,
        ss,
    }
}

fn kernel_stack_top(id: usize) -> u64 {
    // SAFETY: only the address is taken.
    unsafe { addr_of!(STACKS[id - 1].stack) as u64 + STACK_SIZE as u64 }
}

/// Puts `frame` on the kernel stack of the free slot `id`.
fn place(table: &mut Table, id: usize, frame: TrapFrame) {
    let slot = (kernel_stack_top(id) as *mut TrapFrame).wrapping_sub(1);
    // SAFETY: slot `id` was free, so nothing is running on or saved in its stack.
    unsafe { slot.write(frame) };
    table.frames[id] = slot;
}

/// Creates a thread running `entry(argument)`. `None` if the table is full or the
/// priority is 0.
pub fn spawn(priority: u8, entry: fn(u64), argument: u64) -> Option<usize> {
    with_table(|table| {
        let id = table.scheduler.spawn(priority)?;
        let frame = initial_frame(
            start as *const () as u64,
            // As after a `call`: rsp + 8 is 16-byte aligned.
            kernel_stack_top(id) - 8,
            cpu::KERNEL_CODE,
            cpu::KERNEL_DATA,
            id as u64,
            0,
        );
        place(table, id, frame);
        table.entries[id] = Some((entry, argument));
        table.roots[id] = 0;
        table.pids[id] = 0;
        table.spawners[id] = false;
        table.display[id] = false;
        Some(id)
    })
}

/// Creates a ring 3 thread at the start of the code page of `space`, which must not be
/// destroyed before the thread has ended. `capabilities` become its handles 0, 1, ...
/// Returns the process number.
pub fn spawn_user(
    priority: u8,
    space: &AddressSpace,
    rdi: u64,
    rsi: u64,
    capabilities: &[Capability],
) -> Option<usize> {
    if capabilities.iter().any(|c| c.endpoint >= MAX_ENDPOINTS) {
        return None;
    }
    let handles = Handles::new(capabilities)?;
    with_table(|table| {
        let id = table.scheduler.spawn(priority)?;
        let frame = initial_frame(
            space.entry(),
            USER_STACK_TOP,
            cpu::USER_CODE,
            cpu::USER_DATA,
            rdi,
            rsi,
        );
        place(table, id, frame);
        table.roots[id] = space.root();
        table.outcomes[id] = None;
        table.handles[id] = handles;
        table.last_pid += 1;
        table.pids[id] = table.last_pid;
        table.spawners[id] = false;
        table.display[id] = false;
        Some(table.last_pid as usize)
    })
}

/// Lets process `pid` use the spawn system call.
pub fn allow_spawn(pid: usize) {
    with_table(|table| {
        if let Some(id) = table.pids.iter().position(|&p| p == pid as u64) {
            table.spawners[id] = true;
        }
    });
}

/// Lets process `pid` map the framebuffer.
pub fn allow_display(pid: usize) {
    with_table(|table| {
        if let Some(id) = table.pids.iter().position(|&p| p == pid as u64) {
            table.display[id] = true;
        }
    });
}

/// Consumes the running thread's right to the framebuffer.
pub fn take_display() -> bool {
    with_table(|table| core::mem::take(&mut table.display[table.scheduler.current()]))
}

/// Number of the running process and whether it may spawn.
pub fn caller() -> (u64, bool) {
    with_table(|table| {
        let id = table.scheduler.current();
        (table.pids[id], table.spawners[id])
    })
}

/// A capability derived from one the running thread holds.
pub fn delegate(handle: u64, rights: u64) -> Option<Capability> {
    with_table(|table| table.handles[table.scheduler.current()].delegate(handle, rights))
}

/// Blocks the running thread until process `pid` ends.
pub fn block_on_child(pid: u64) {
    with_table(|table| {
        table.awaiting[table.scheduler.current()] = Some(pid);
        table.scheduler.block();
    });
}

pub fn current() -> usize {
    with_table(|table| table.scheduler.current())
}

/// How process `pid` ended, while its slot has not been reused.
pub fn outcome(pid: usize) -> Option<Outcome> {
    with_table(|table| {
        let id = table.pids.iter().position(|&p| p == pid as u64)?;
        table.outcomes[id]
    })
}

/// Timer interrupts that arrived while ring 3 was running.
pub fn user_preemptions() -> u64 {
    with_table(|table| table.user_preemptions)
}

pub fn count_user_preemption() {
    with_table(|table| table.user_preemptions += 1);
}

/// First code of every thread.
extern "sysv64" fn start(id: usize) -> ! {
    let (entry, argument) = with_table(|table| table.entries[id]).expect("thread without entry");
    entry(argument);
    exit();
}

/// Called by the interrupt handler: saves the interrupted frame and returns the next
/// one, after switching to its kernel stack and address space.
pub fn reschedule(frame: *mut TrapFrame) -> *mut TrapFrame {
    with_table(|table| {
        table.frames[table.scheduler.current()] = frame;
        let next = table.scheduler.schedule(timer::ticks());
        if next != IDLE {
            // SAFETY: interrupts are masked and this is the stack of the next thread.
            unsafe { cpu::set_kernel_stack(kernel_stack_top(next)) };
        }
        let root = match table.roots[next] {
            0 => paging::kernel_root(),
            root => root,
        };
        // SAFETY: every root maps the kernel identically.
        unsafe { paging::switch(root) };
        table.frames[next]
    })
}

/// Ends the interrupted user thread and switches away.
pub fn finish(frame: *mut TrapFrame, outcome: Outcome) -> *mut TrapFrame {
    with_table(|table| {
        let id = table.scheduler.current();
        table.outcomes[id] = Some(outcome);
        table.release(id);
        table.scheduler.exit();
        let pid = table.pids[id];
        crate::process::finished(pid, outcome);
        for other in 0..MAX_THREADS {
            if table.awaiting[other] == Some(pid) {
                table.awaiting[other] = None;
                table.scheduler.wake(other);
            }
        }
    });
    reschedule(frame)
}

/// Yields, or sleeps for `ticks`, on behalf of the interrupted thread.
pub fn give_up(frame: *mut TrapFrame, ticks: Option<u64>) -> *mut TrapFrame {
    if let Some(ticks) = ticks {
        with_table(|table| table.scheduler.sleep(timer::ticks() + ticks));
    }
    reschedule(frame)
}

fn yield_now() {
    // SAFETY: the IDT routes this vector to `reschedule`, which resumes us later.
    unsafe { asm!("int {vector}", vector = const cpu::YIELD_VECTOR) };
}

/// Blocks the calling thread for at least `ticks` timer interrupts.
pub fn sleep(ticks: u64) {
    without_interrupts(|| {
        with_table(|table| table.scheduler.sleep(timer::ticks() + ticks));
        yield_now();
    });
}

/// Ends the calling thread and frees its slot.
pub fn exit() -> ! {
    without_interrupts(|| {
        with_table(|table| table.scheduler.exit());
        // Interrupts stay masked, so the slot cannot be reused before we leave its stack.
        yield_now();
    });
    unreachable!("an exited thread was resumed");
}

/// Runs the other threads until all of them have exited. Boot context only.
pub fn run_until_all_exit() {
    while with_table(|table| table.scheduler.live()) > 0 {
        timer::idle();
    }
}
