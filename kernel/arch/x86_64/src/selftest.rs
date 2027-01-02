//! Boot-time check of preemption, register preservation, priorities and sleep.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use lumina_kernel_core::frames::FrameAllocator;
use lumina_kernel_core::ipc::{Capability, RECEIVE, SEND};

use crate::address_space::AddressSpace;
use crate::io::log;
use crate::thread::Outcome;
use crate::user_program;
use crate::{thread, timer};

static ARRIVED: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static FINISHED: AtomicU64 = AtomicU64::new(0);
/// Advances whenever a spinner is running.
static PROGRESS: AtomicU64 = AtomicU64::new(0);

/// Holds a distinct value in every callee-saved register across several time slices.
fn registers_survive_preemption(seed: u64) {
    let until = timer::ticks() + 10;
    while timer::ticks() < until {
        let mut values = [seed, seed + 1, seed + 2, seed + 3];
        // SAFETY: only touches the listed registers and the flags.
        unsafe {
            asm!(
                "mov {count}, 100000",
                "2:",
                "dec {count}",
                "jnz 2b",
                count = out(reg) _,
                inout("r12") values[0],
                inout("r13") values[1],
                inout("r14") values[2],
                inout("r15") values[3],
                options(nomem, nostack),
            );
        }
        assert_eq!(
            values,
            [seed, seed + 1, seed + 2, seed + 3],
            "registers corrupted"
        );
        PROGRESS.fetch_add(1, Ordering::SeqCst);
    }
}

/// Never yields: it can only see its peer arrive if the timer preempts it.
fn spinner(index: u64) {
    ARRIVED[index as usize].store(1, Ordering::SeqCst);
    while ARRIVED[1 - index as usize].load(Ordering::SeqCst) == 0 {
        core::hint::spin_loop();
    }
    registers_survive_preemption(0x1111_0000 * (index + 1));
    FINISHED.fetch_add(1, Ordering::SeqCst);
}

/// Outranks the spinners: it must wake on time although they never give up the processor.
fn sleeper(_: u64) {
    let before = timer::ticks();
    thread::sleep(3);
    let slept = timer::ticks() - before;
    assert!((3..=4).contains(&slept), "slept {slept} ticks");
    // Busy across several ticks: no lower-priority thread may run in the meantime.
    let progress = PROGRESS.load(Ordering::SeqCst);
    let until = timer::ticks() + 3;
    while timer::ticks() < until {
        core::hint::spin_loop();
    }
    assert_eq!(
        PROGRESS.load(Ordering::SeqCst),
        progress,
        "priority ignored"
    );
    assert!(FINISHED.load(Ordering::SeqCst) < 2, "woke too late");
    log!("Threads: sleep and priority passed");
}

pub fn run() {
    for index in 0..2 {
        thread::spawn(1, spinner, index).expect("no thread slot");
    }
    thread::spawn(2, sleeper, 0).expect("no thread slot");
    thread::run_until_all_exit();
    assert_eq!(
        FINISHED.load(Ordering::SeqCst),
        2,
        "a thread did not finish"
    );
    log!("Threads: preemption and register preservation passed");
}

/// Runs ring 3 processes: the ABI, isolation between two of them, and every access
/// the processor must refuse.
pub fn run_user(frames: &mut FrameAllocator) {
    const PROCESSES: [(u64, u64, Outcome); 7] = [
        // scenario, argument, expected end
        (0, 0, Outcome::Exited(0)),
        (1, 11, Outcome::Exited(11)),
        (1, 22, Outcome::Exited(22)),
        (2, 0, Outcome::Faulted(14, 0x5)),  // read kernel memory
        (3, 0, Outcome::Faulted(14, 0x7)),  // write its code
        (4, 0, Outcome::Faulted(14, 0x15)), // execute its stack
        (5, 0, Outcome::Faulted(13, 0)),    // cli
    ];
    // A second batch: the thread table holds seven.
    const REFUSED: [(u64, u64, Outcome); 3] = [
        (6, 0, Outcome::Faulted(7, 0)),      // SSE
        (7, 0, Outcome::Faulted(6, 0)),      // syscall
        (8, 0, Outcome::Faulted(13, 0x182)), // int 48
    ];
    let before = frames.free_frames();
    run_batch(frames, &PROCESSES);
    run_batch(frames, &REFUSED);
    assert_eq!(frames.free_frames(), before, "process memory leaked");
    assert!(thread::user_preemptions() >= 2, "ring 3 was not preempted");
    log!("User mode: system calls, isolation and protections passed");
}

/// Runs pairs of processes that talk over one endpoint.
pub fn run_ipc(frames: &mut FrameAllocator) {
    let before = frames.free_frames();
    // More messages than the queue holds, with each side outranking the other in
    // turn, so that both "queue empty" and "queue full" block and wake.
    for (consumer_priority, producer_priority) in [(2, 1), (1, 2)] {
        // SAFETY (both): paging is on and allocator frames are identity-mapped.
        let consumer_space = unsafe { AddressSpace::new(frames, user_program::bytes()) }
            .expect("no memory for a process");
        let producer_space = unsafe { AddressSpace::new(frames, user_program::bytes()) }
            .expect("no memory for a process");
        // Spawn with the boot context running: neither starts before both exist.
        let (consumer, producer) = crate::cpu::without_interrupts(|| {
            // The producer takes the next free slot, which the consumer must know.
            let receive = [Capability {
                endpoint: 0,
                rights: RECEIVE,
            }];
            let send = [Capability {
                endpoint: 0,
                rights: SEND,
            }];
            let producer = thread::spawn_user(producer_priority, &producer_space, 10, 10, &send)
                .expect("no thread slot");
            let consumer = thread::spawn_user(
                consumer_priority,
                &consumer_space,
                9,
                producer as u64,
                &receive,
            )
            .expect("no thread slot");
            (consumer, producer)
        });
        thread::run_until_all_exit();
        assert_eq!(
            thread::outcome(producer),
            Some(Outcome::Exited(0)),
            "producer"
        );
        assert_eq!(
            thread::outcome(consumer),
            Some(Outcome::Exited(10)),
            "consumer"
        );
        // SAFETY: their only threads have ended and the kernel's space is active.
        unsafe {
            consumer_space.destroy(frames);
            producer_space.destroy(frames);
        }
    }

    // A receiver that dies must release a sender blocked on a full queue.
    // SAFETY (both): as above.
    let victim_space = unsafe { AddressSpace::new(frames, user_program::bytes()) }
        .expect("no memory for a process");
    let producer_space = unsafe { AddressSpace::new(frames, user_program::bytes()) }
        .expect("no memory for a process");
    let (victim, producer) = crate::cpu::without_interrupts(|| {
        let victim = thread::spawn_user(
            1,
            &victim_space,
            2, // reads kernel memory
            0,
            &[Capability {
                endpoint: 0,
                rights: RECEIVE,
            }],
        )
        .expect("no thread slot");
        let producer = thread::spawn_user(
            2,
            &producer_space,
            10,
            10,
            &[Capability {
                endpoint: 0,
                rights: SEND,
            }],
        )
        .expect("no thread slot");
        (victim, producer)
    });
    thread::run_until_all_exit();
    assert_eq!(
        thread::outcome(victim),
        Some(Outcome::Faulted(14, 0x5)),
        "victim"
    );
    assert_eq!(
        thread::outcome(producer),
        Some(Outcome::Exited(54)),
        "sender not released"
    );
    // SAFETY: as above.
    unsafe {
        victim_space.destroy(frames);
        producer_space.destroy(frames);
    }
    assert_eq!(frames.free_frames(), before, "process memory leaked");
    log!("IPC: blocking, ordering, rights and peer death passed");
}

fn run_batch<const N: usize>(frames: &mut FrameAllocator, batch: &[(u64, u64, Outcome); N]) {
    let processes = batch.map(|(scenario, argument, expected)| {
        // SAFETY: paging is on and allocator frames are identity-mapped.
        let space = unsafe { AddressSpace::new(frames, user_program::bytes()) }
            .expect("no memory for a process");
        let id = thread::spawn_user(1, &space, scenario, argument, &[]).expect("no thread slot");
        (space, id, scenario, expected)
    });
    thread::run_until_all_exit();
    for (space, id, scenario, expected) in processes {
        assert_eq!(thread::outcome(id), Some(expected), "scenario {scenario}");
        // SAFETY: its only thread has ended and the kernel's space is active.
        unsafe { space.destroy(frames) };
    }
}
