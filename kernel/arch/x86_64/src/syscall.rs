//! Dispatch of `int 0x80`. The ABI is defined in `lumina_kernel_core::syscall`.
//!
//! Runs with interrupts masked and must not allocate. Every argument is hostile.

use lumina_kernel_core::ipc::MAX_MESSAGE;
use lumina_kernel_core::process::Wait;
use lumina_kernel_core::syscall::*;

use crate::address_space::{copy_from_user, copy_to_user};
use crate::cpu::TrapFrame;
use crate::io::log;
use crate::process;
use crate::thread::{self, Ipc, Outcome};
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
        SYS_SEND | SYS_RECEIVE | SYS_SHARE | SYS_RECEIVE_CAP => return message(frame, number),
        SYS_DISPLAY_MAP => process::map_display(first),
        SYS_INPUT_READ => crate::input::read(thread::current()),
        SYS_STATUS => process::status(first),
        SYS_SHM_CREATE => process::create_region(first),
        SYS_SHM_MAP => process::map_region(first),
        // SAFETY: as above.
        SYS_SPAWN => process::spawn(first, second, unsafe { (*frame).rdx }),
        SYS_WAIT => return wait(frame, first),
        _ => ENOSYS,
    };
    // SAFETY: as above.
    unsafe { (*frame).rax = result as u64 };
    frame
}

fn wait(frame: *mut TrapFrame, pid: u64) -> *mut TrapFrame {
    let (result, detail) = match process::wait(pid) {
        Wait::NotChild => (ECHILD, 0),
        Wait::Done(Outcome::Exited(code), ()) => (0, code),
        Wait::Done(Outcome::Faulted(vector, _), ()) => (1, vector),
        Wait::Running => {
            thread::block_on_child(pid);
            // SAFETY: as in `handle`; the call is repeated once the child has ended.
            unsafe { (*frame).rip -= SYSCALL_LENGTH };
            return thread::reschedule(frame);
        }
    };
    // SAFETY: as in `handle`.
    unsafe {
        (*frame).rax = result as u64;
        (*frame).rdx = detail;
    }
    frame
}

/// Length of `int 0x80`.
const SYSCALL_LENGTH: u64 = 2;

fn message(frame: *mut TrapFrame, number: u64) -> *mut TrapFrame {
    // SAFETY: as in `handle`.
    let (handle, pointer, length) = unsafe { ((*frame).rdi, (*frame).rsi, (*frame).rdx) };
    let mut accepted = None;
    let outcome = if number == SYS_SHARE {
        thread::share(handle, pointer, length)
    } else if number == SYS_SEND {
        let mut buffer = [0; MAX_MESSAGE];
        match buffer.get_mut(..length as usize) {
            Some(buffer) => {
                let copied = copy_from_user(pointer, buffer);
                thread::send(handle, copied.map(|()| &*buffer))
            }
            // Too long: still check the handle first, then refuse the length.
            None => thread::send(handle, Ok(&[0; MAX_MESSAGE + 1])),
        }
    } else {
        let accept = (number == SYS_RECEIVE_CAP).then_some(&mut accepted);
        thread::receive(handle, accept, |bytes| {
            if bytes.len() as u64 > length {
                return Err(EINVAL);
            }
            copy_to_user(pointer, bytes).map_err(|()| EFAULT)
        })
    };
    match outcome {
        Ipc::Done(result, sender) => {
            // SAFETY: as in `handle`.
            unsafe {
                (*frame).rax = result as u64;
                if let Some(sender) = sender {
                    (*frame).rdx = sender as u64;
                    if number == SYS_RECEIVE_CAP {
                        (*frame).r10 = accepted.map_or(u64::MAX, |handle| handle as u64);
                    }
                }
            }
            frame
        }
        Ipc::Blocked => {
            // Registers are untouched: once woken, the thread runs `int 0x80` again.
            // Nothing is ever copied into a process that is not the active one.
            // SAFETY: as in `handle`.
            unsafe { (*frame).rip -= SYSCALL_LENGTH };
            thread::reschedule(frame)
        }
    }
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
