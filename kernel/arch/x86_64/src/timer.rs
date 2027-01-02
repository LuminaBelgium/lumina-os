//! Periodic timer interrupt: legacy 8259 PIC and 8254 PIT.
//!
//! shortcut: single processor only; move to the APIC before starting other cores.

use core::arch::asm;
use core::sync::atomic::{AtomicU64, Ordering};

use crate::io::outb;

pub const HZ: u32 = 100;
/// Vector of IRQ 0 after remapping the PIC away from the CPU exceptions.
pub const VECTOR: u64 = 32;

static TICKS: AtomicU64 = AtomicU64::new(0);

/// # Safety
/// Call once, interrupts disabled, after the IDT covers vectors 32-47.
pub unsafe fn init() {
    // SAFETY: disabling the local APIC routes the PIC straight to the CPU and drops
    // any timer the firmware left running; the port writes are the documented
    // PIC/PIT programming sequences.
    unsafe {
        asm!(
            "mov ecx, 0x1b", // IA32_APIC_BASE
            "rdmsr",
            "btr eax, 11",
            "wrmsr",
            out("eax") _, out("ecx") _, out("edx") _,
            options(nostack),
        );
        // Initialise both PICs, map IRQ 0-15 to vectors 32-47, unmask IRQ 0 only.
        for (port, value) in [
            (0x20, 0x11),
            (0xa0, 0x11),
            (0x21, 32),
            (0xa1, 40),
            (0x21, 4),
            (0xa1, 2),
            (0x21, 1),
            (0xa1, 1),
            (0x21, 0xfe),
            (0xa1, 0xff),
        ] {
            outb(port, value);
        }
        let divisor = (1_193_182 / HZ) as u16;
        outb(0x43, 0x36); // channel 0, rate generator
        outb(0x40, divisor as u8);
        outb(0x40, (divisor >> 8) as u8);
    }
}

/// Handles vectors 32-47.
pub fn interrupt(vector: u64) {
    if vector == crate::input::KEYBOARD_VECTOR || vector == crate::input::MOUSE_VECTOR {
        crate::input::interrupt(vector);
    } else if vector == VECTOR {
        TICKS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: end-of-interrupt to the master PIC.
        unsafe { outb(0x20, 0x20) };
    } else if vector == 47 {
        // Spurious IRQ 15: only the master saw a real (cascade) interrupt.
        // SAFETY: as above.
        unsafe { outb(0x20, 0x20) };
    }
    // Spurious IRQ 7 takes no end-of-interrupt; all other lines are masked.
}

/// Timer interrupts received since [`init`].
pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

/// Halts until the next interrupt. Returns with interrupts off.
pub fn idle() {
    // SAFETY: `sti` takes effect after `hlt` starts, so no wake-up is lost;
    // the IDT handles every vector that can fire.
    unsafe { asm!("sti", "hlt", "cli") };
}

/// Sleeps until `ticks` timer interrupts have arrived. Returns with interrupts off.
pub fn wait(ticks: u64) {
    while TICKS.load(Ordering::Relaxed) < ticks {
        idle();
    }
}
