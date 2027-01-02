//! System call ABI, version 1, and the checks that need no hardware.
//!
//! `int 0x80`: number in `rax`, arguments in `rdi` and `rsi`, result in `rax`.
//! A negative result is an error. All other registers are preserved.

pub const ABI_VERSION: u64 = 1;

/// `() -> ABI_VERSION`
pub const SYS_ABI_VERSION: u64 = 0;
/// `(code) -> !`
pub const SYS_EXIT: u64 = 1;
/// `(pointer, length) -> length`: writes one line of UTF-8 to the serial log.
pub const SYS_WRITE: u64 = 2;
/// `() -> 0`
pub const SYS_YIELD: u64 = 3;
/// `(ticks) -> 0`
pub const SYS_SLEEP: u64 = 4;
/// `() -> timer ticks since boot`
pub const SYS_CLOCK: u64 = 5;
/// `(handle, pointer, length) -> 0`: queues a message, waiting while the queue is full.
pub const SYS_SEND: u64 = 6;
/// `(handle, pointer, capacity) -> length`, sender in `rdx`: waits for a message.
pub const SYS_RECEIVE: u64 = 7;

/// `(program, handle, rights) -> pid`: starts boot program `program` with one capability,
/// taken from the caller's `handle`. Needs the spawn right.
pub const SYS_SPAWN: u64 = 8;
/// `(pid) -> 0 exited | 1 faulted`, exit code or exception vector in `rdx`.
pub const SYS_WAIT: u64 = 9;

/// `(pages) -> memory handle`: new zeroed shared memory, readable and writable.
pub const SYS_SHM_CREATE: u64 = 10;
/// `(memory handle) -> address`: maps the region, never executable.
pub const SYS_SHM_MAP: u64 = 11;
/// `(endpoint handle, memory handle, rights) -> 0`: sends a message carrying access.
pub const SYS_SHARE: u64 = 12;
/// Like [`SYS_RECEIVE`], and `r10` gets the new memory handle, or `u64::MAX` if the
/// message carried none. A plain receive drops the access carried.
pub const SYS_RECEIVE_CAP: u64 = 13;

/// `(pointer to DisplayInfo) -> 0`: maps the framebuffer and a back buffer. Only the
/// display server may call it, once.
pub const SYS_DISPLAY_MAP: u64 = 14;

/// `() -> 0` if nothing is waiting, else one raw PS/2 byte, plus [`INPUT_KEYBOARD`] or
/// [`INPUT_MOUSE`]. Display owner only.
pub const SYS_INPUT_READ: u64 = 15;
/// `(pointer to SystemStatus) -> 0`
pub const SYS_STATUS: u64 = 16;

pub const INPUT_KEYBOARD: i64 = 0x100;
pub const INPUT_MOUSE: i64 = 0x200;

/// What [`SYS_STATUS`] writes.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct SystemStatus {
    /// Real-time clock now (UTC under QEMU). `year` 0: unreadable.
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub free_mib: u32,
    /// 1 in automated boot tests: draw once and return.
    pub autoquit: u32,
}

/// Boot program 1: the display server.
pub const PROGRAM_DISPLAY: u64 = 1;
/// Where the framebuffer and its back buffer are mapped, and the most each may cover.
pub const DISPLAY_FRONT: u64 = USER_BASE + 0x40_0000;
pub const DISPLAY_BACK: u64 = USER_BASE + 0x200_0000;
pub const DISPLAY_MAX_BYTES: u64 = 0x100_0000;
/// A third buffer of the same size, for the display server to keep the wallpaper.
pub const DISPLAY_CACHE: u64 = USER_BASE + 0x300_0000;

/// What [`SYS_DISPLAY_MAP`] writes.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct DisplayInfo {
    pub front: u64,
    pub back: u64,
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub format: u32,
    /// Real-time clock when the display was mapped (UTC under QEMU). `year` 0: unreadable.
    pub year: u32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    /// Free physical memory at that moment.
    pub free_mib: u32,
}

/// Boot program 0: the test service.
pub const PROGRAM_SERVICE: u64 = 0;

/// Unknown system call number.
pub const ENOSYS: i64 = -1;
/// The buffer is not readable user memory.
pub const EFAULT: i64 = -2;
/// Argument out of range or not valid UTF-8.
pub const EINVAL: i64 = -3;
/// The handle is not held, or not with the needed right.
pub const EPERM: i64 = -4;
/// Nobody else can ever complete the exchange.
pub const EPIPE: i64 = -5;

/// No free process slot or memory.
pub const ENOMEM: i64 = -6;
/// Not a child of the caller, or already waited for.
pub const ECHILD: i64 = -7;

pub const MAX_WRITE: u64 = 256;
pub const MAX_SLEEP: u64 = 60 * 100;

/// Start of the per-process half of an address space (second PML4 entry).
pub const USER_BASE: u64 = 0x80_0000_0000;
/// One past the last user address: a single 2 MiB window for now.
pub const USER_END: u64 = USER_BASE + 0x20_0000;

pub const PAGE_SIZE: u64 = 4096;
/// The single user stack page; the pages around it stay unmapped.
pub const USER_STACK: u64 = USER_BASE + 0x1_0000;
pub const USER_STACK_TOP: u64 = USER_STACK + PAGE_SIZE;

/// Whether `pointer..pointer + length` lies entirely in the user window. Says nothing
/// about the pages being mapped.
pub fn in_user_window(pointer: u64, length: u64) -> bool {
    pointer >= USER_BASE
        && pointer
            .checked_add(length)
            .is_some_and(|end| end <= USER_END)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_user_window_is_accepted() {
        assert!(in_user_window(USER_BASE, 0));
        assert!(in_user_window(USER_BASE, USER_END - USER_BASE));
        assert!(!in_user_window(0, 1));
        assert!(!in_user_window(0x20_0000, 16)); // kernel image
        assert!(!in_user_window(USER_BASE - 1, 2));
        assert!(!in_user_window(USER_END - 1, 2));
        assert!(!in_user_window(USER_BASE, u64::MAX)); // overflow
        assert!(!in_user_window(u64::MAX, 1));
    }
}
