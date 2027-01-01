//! Dispatch of `int 0x80`. The ABI is defined in `lumina_kernel_core::syscall`.
//!
//! Runs with interrupts masked and must not allocate. Every argument is hostile.

use lumina_kernel_core::syscall::*;

use crate::address_space::copy_from_user;
use crate::cpu::TrapFrame;
use crate::io::log;
use crate::thread::{self, Outcome};
use crate::timer;

pub fn handle(frame: *mut TrapFrame) -> *mut TrapFrame {
    // SAFETY: the stub passes the frame it just built on the current stack.
    let (number, first, second) = unsafe { ((*frame).rax, (*frame).rdi, (*frame).rsi) };
    let result = match number {
        SYS_ABI_VERSION => ABI_VERSION as i64,
        SYS_EXIT => return thread::finish(frame, Outcome::Exited(first)),
        SYS_WRITE => write(first, second),
        SYS_YIELD | SYS_SLEEP if number == SYS_SLEEP && first > MAX_SLEEP => EINVAL,
        SYS_YIELD | SYS_SLEEP => {
            // SAFETY: as above; the result must be in place before switching away.
            unsafe { (*frame).rax = 0 };
            let ticks = (number == SYS_SLEEP).then_some(first);
            return thread::give_up(frame, ticks);
        }
        SYS_CLOCK => timer::ticks() as i64,
        _ => ENOSYS,
    };
    // SAFETY: as above.
    unsafe { (*frame).rax = result as u64 };
    frame
}

fn write(pointer: u64, length: u64) -> i64 {
    let mut buffer = [0; MAX_WRITE as usize];
    let Some(buffer) = buffer.get_mut(..length as usize) else {
        return EINVAL;
    };
    if copy_from_user(pointer, buffer).is_err() {
        return EFAULT;
    }
    let Ok(text) = core::str::from_utf8(buffer) else {
        return EINVAL;
    };
    // Control characters are replaced: a process must not forge kernel log lines.
    log!("user[{}]: {}", thread::current(), Printable(text));
    length as i64
}

struct Printable<'a>(&'a str);

impl core::fmt::Display for Printable<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        use core::fmt::Write as _;
        self.0
            .chars()
            .try_for_each(|c| f.write_char(if c.is_control() { '?' } else { c }))
    }
}
