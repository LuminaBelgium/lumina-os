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

use lumina_kernel_core::scheduler::{Scheduler, IDLE};

use crate::address_space::{self, AddressSpace};
use crate::cpu::{self, without_interrupts, TrapFrame};
use crate::{paging, timer};

/// Slots in the thread table, the boot context included.
const MAX_THREADS: usize = 8;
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
        Some(id)
    })
}

/// Creates a ring 3 thread at the start of the code page of `space`, which must not be
/// destroyed before the thread has ended.
pub fn spawn_user(priority: u8, space: &AddressSpace, rdi: u64, rsi: u64) -> Option<usize> {
    with_table(|table| {
        let id = table.scheduler.spawn(priority)?;
        let frame = initial_frame(
            address_space::CODE,
            address_space::STACK_TOP,
            cpu::USER_CODE,
            cpu::USER_DATA,
            rdi,
            rsi,
        );
        place(table, id, frame);
        table.roots[id] = space.root();
        table.outcomes[id] = None;
        Some(id)
    })
}

pub fn current() -> usize {
    with_table(|table| table.scheduler.current())
}

/// How the user thread last in slot `id` ended.
pub fn outcome(id: usize) -> Option<Outcome> {
    with_table(|table| table.outcomes[id])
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
        table.outcomes[table.scheduler.current()] = Some(outcome);
        table.scheduler.exit();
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
