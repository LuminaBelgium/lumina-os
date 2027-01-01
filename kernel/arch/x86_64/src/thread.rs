//! Kernel threads: stacks and context switching around `lumina_kernel_core::scheduler`.
//!
//! A thread that is not running is a `TrapFrame` at the top of its own stack. Switching
//! means returning another thread's frame from the interrupt handler.
//!
//! shortcut: single processor, static stacks, one address space (ring 0 only).

use core::arch::asm;
use core::ptr::{addr_of, addr_of_mut};

use lumina_kernel_core::scheduler::Scheduler;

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
}

static mut TABLE: Table = Table {
    scheduler: Scheduler::new(),
    frames: [core::ptr::null_mut(); MAX_THREADS],
    entries: [None; MAX_THREADS],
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

/// Creates a thread running `entry(argument)`. `None` if the table is full or the
/// priority is 0.
pub fn spawn(priority: u8, entry: fn(u64), argument: u64) -> Option<usize> {
    with_table(|table| {
        let id = table.scheduler.spawn(priority)?;
        // SAFETY: slot `id` was free, so nothing is running on or saved in its stack.
        let frame = unsafe {
            let top = addr_of_mut!(STACKS[id - 1].stack)
                .cast::<u8>()
                .add(STACK_SIZE);
            let frame = top.cast::<TrapFrame>().sub(1);
            frame.write(TrapFrame {
                r15: 0,
                r14: 0,
                r13: 0,
                r12: 0,
                r11: 0,
                r10: 0,
                r9: 0,
                r8: 0,
                rbp: 0,
                rdi: id as u64,
                rsi: 0,
                rdx: 0,
                rcx: 0,
                rbx: 0,
                rax: 0,
                vector: 0,
                error: 0,
                rip: start as *const () as u64,
                cs: cpu::KERNEL_CODE,
                rflags: 0x202, // interrupts enabled
                // As after a `call`: rsp + 8 is 16-byte aligned.
                rsp: top as u64 - 8,
                ss: cpu::KERNEL_DATA,
            });
            frame
        };
        table.frames[id] = frame;
        table.entries[id] = Some((entry, argument));
        Some(id)
    })
}

/// First code of every thread.
extern "sysv64" fn start(id: usize) -> ! {
    let (entry, argument) = with_table(|table| table.entries[id]).expect("thread without entry");
    entry(argument);
    exit();
}

/// Called by the interrupt handler: saves the interrupted frame and returns the next one.
pub fn reschedule(frame: *mut TrapFrame) -> *mut TrapFrame {
    with_table(|table| {
        table.frames[table.scheduler.current()] = frame;
        let next = table.scheduler.schedule(timer::ticks());
        table.frames[next]
    })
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
