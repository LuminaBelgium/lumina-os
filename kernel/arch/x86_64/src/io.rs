//! Port I/O, COM1 logging and machine stop.

use core::arch::asm;
use core::fmt;

const COM1: u16 = 0x3f8;

/// # Safety
/// The caller must know the effect of writing `value` to `port`.
pub unsafe fn outb(port: u16, value: u8) {
    // SAFETY: forwarded to the caller.
    unsafe { asm!("out dx, al", in("dx") port, in("al") value, options(nomem, nostack)) };
}

/// # Safety
/// The caller must know the effect of reading `port`.
unsafe fn inb(port: u16) -> u8 {
    let value: u8;
    // SAFETY: forwarded to the caller.
    unsafe { asm!("in al, dx", out("al") value, in("dx") port, options(nomem, nostack)) };
    value
}

/// 115200 8N1, no interrupts.
pub fn serial_init() {
    // SAFETY: standard 16550 initialisation of COM1, owned by the kernel after boot.
    unsafe {
        for (offset, value) in [(1, 0), (3, 0x80), (0, 1), (1, 0), (3, 3), (2, 0xc7), (4, 3)] {
            outb(COM1 + offset, value);
        }
    }
}

pub struct Serial;

impl fmt::Write for Serial {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            // SAFETY: reading the line status and writing the data register of COM1.
            unsafe {
                // Bounded wait: a missing UART must not hang the kernel.
                for _ in 0..100_000 {
                    if inb(COM1 + 5) & 0x20 != 0 {
                        break;
                    }
                }
                outb(COM1, byte);
            }
        }
        Ok(())
    }
}

macro_rules! log {
    ($($arg:tt)*) => {{
        use core::fmt::Write as _;
        // Masked so that two threads cannot interleave their lines.
        $crate::cpu::without_interrupts(|| {
            let _ = writeln!($crate::io::Serial, $($arg)*);
        });
    }};
}
pub(crate) use log;

/// Stops the machine. With `qemu-exit`, QEMU terminates (status 33 = success, 35 = failure).
pub fn stop(success: bool) -> ! {
    #[cfg(feature = "qemu-exit")]
    // SAFETY: port 0xf4 is the isa-debug-exit device configured by the test script.
    unsafe {
        outb(0xf4, if success { 0x10 } else { 0x11 });
    }
    if !success {
        crate::screen::failure();
    }
    loop {
        // SAFETY: interrupts off and halt has no memory effects.
        unsafe { asm!("cli", "hlt", options(nomem, nostack)) };
    }
}

/// Reads the real-time clock; `None` if it never settles or holds nonsense.
pub fn clock() -> Option<lumina_kernel_core::rtc::DateTime> {
    let register = |index: u8| {
        // SAFETY: the standard CMOS index and data ports; reading changes no state.
        unsafe {
            outb(0x70, index);
            inb(0x71)
        }
    };
    let read = || [2, 4, 7, 8, 9].map(register);
    // Bounded: two equal reads outside an update, or give up.
    for _ in 0..100_000 {
        if register(0x0a) & 0x80 != 0 {
            continue;
        }
        let first = read();
        if first == read() {
            return lumina_kernel_core::rtc::decode(first, register(0x0b));
        }
    }
    None
}
