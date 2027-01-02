//! The i8042 controller: moves raw keyboard and mouse bytes into a ring for the display
//! server, which decodes them. Nothing is enabled before a server owns the display.
//!
//! shortcut: PS/2 only (what QEMU emulates); USB input needs a USB stack.

use core::arch::asm;
use core::sync::atomic::{AtomicU16, AtomicUsize, Ordering};

use lumina_kernel_core::syscall::{EPERM, INPUT_KEYBOARD, INPUT_MOUSE};

use crate::io::outb;

pub const KEYBOARD_VECTOR: u64 = 33;
pub const MOUSE_VECTOR: u64 = 44;

const SIZE: usize = 512;
static RING: [AtomicU16; SIZE] = [const { AtomicU16::new(0) }; SIZE];
static HEAD: AtomicUsize = AtomicUsize::new(0);
static TAIL: AtomicUsize = AtomicUsize::new(0);
static OWNER: AtomicUsize = AtomicUsize::new(usize::MAX);

fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: only used on the i8042 ports, where reads have no memory effect.
    unsafe { asm!("in al, dx", out("al") value, in("dx") port, options(nomem, nostack)) };
    value
}

/// Waits, boundedly, until the controller status matches: a missing device must not hang.
fn wait(mask: u8, value: u8) {
    for _ in 0..100_000 {
        if inb(0x64) & mask == value {
            return;
        }
    }
}

fn send(port: u16, value: u8) {
    wait(2, 0);
    // SAFETY: documented i8042 command and data ports.
    unsafe { outb(port, value) };
}

fn answer() -> u8 {
    wait(1, 1);
    inb(0x60)
}

/// Enables both devices and their interrupt lines. Call with interrupts masked.
pub fn start(owner: usize) {
    OWNER.store(owner, Ordering::Relaxed);
    for _ in 0..32 {
        if inb(0x64) & 1 == 0 {
            break;
        }
        inb(0x60);
    }
    send(0x64, 0xa8); // enable the auxiliary (mouse) port
    send(0x64, 0x20);
    // Both interrupts and both clocks on, scancodes translated to set 1.
    let configuration = (answer() | 0x43) & !0x30;
    send(0x64, 0x60);
    send(0x60, configuration);
    send(0x64, 0xd4);
    send(0x60, 0xf4); // mouse: start reporting
    answer(); // acknowledge
              // SAFETY: PIC masks: timer, keyboard and cascade on the master, IRQ 12 on the slave.
    unsafe {
        outb(0x21, 0xf8);
        outb(0xa1, 0xef);
    }
}

pub fn interrupt(vector: u64) {
    loop {
        let status = inb(0x64);
        if status & 1 == 0 {
            break;
        }
        let source = if status & 0x20 != 0 {
            INPUT_MOUSE
        } else {
            INPUT_KEYBOARD
        };
        let value = source as u16 | u16::from(inb(0x60));
        let head = HEAD.load(Ordering::Relaxed);
        let next = (head + 1) % SIZE;
        // A full ring drops the byte; the mouse decoder resynchronises.
        if next != TAIL.load(Ordering::Relaxed) {
            RING[head].store(value, Ordering::Relaxed);
            HEAD.store(next, Ordering::Relaxed);
        }
    }
    // SAFETY: end-of-interrupt to the slave (for IRQ 12) and the master.
    unsafe {
        if vector == MOUSE_VECTOR {
            outb(0xa0, 0x20);
        }
        outb(0x20, 0x20);
    }
}

/// The input system call.
pub fn read(caller: usize) -> i64 {
    if caller != OWNER.load(Ordering::Relaxed) {
        return EPERM;
    }
    let tail = TAIL.load(Ordering::Relaxed);
    if tail == HEAD.load(Ordering::Relaxed) {
        return 0;
    }
    let value = RING[tail].load(Ordering::Relaxed);
    TAIL.store((tail + 1) % SIZE, Ordering::Relaxed);
    i64::from(value)
}
