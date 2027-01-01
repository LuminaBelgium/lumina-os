//! Boot-time check of preemption, register preservation, priorities and sleep.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::io::log;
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
