//! The display server. It owns the framebuffer and the input bytes, and runs the
//! desktop until the user shuts down. Commands arrive on handle 0: `desktop`, `quit`.
//!
//! shortcut: the shell and applications are modules of this process, not clients of it;
//! they become processes once there is a client surface protocol over shared memory.
#![no_std]
#![no_main]

mod desktop;
mod rt;

use desktop::gfx::Surface;
use desktop::shell::{cursor, trace, Shell, WIDTH};
use lumina_kernel_core::framebuffer::FORMAT_RGB;
use lumina_kernel_core::syscall as abi;
use lumina_wm::Rect;

/// The state is too big for the single stack page.
static mut SHELL: Shell = Shell::new();

const CURSOR: Rect = Rect::new(0, 0, 12, 19);

struct Screen {
    info: abi::DisplayInfo,
    drawn: (i32, i32),
}

impl Screen {
    fn pixels(&self) -> usize {
        self.info.stride as usize * self.info.height as usize
    }

    fn surface(&self, address: u64) -> Surface<'_> {
        // SAFETY: the kernel mapped the back and cache buffers at least this long, they
        // do not overlap, and only one surface over each is used at a time.
        let pixels = unsafe { core::slice::from_raw_parts_mut(address as *mut u32, self.pixels()) };
        let (width, height) = (self.info.width as i32, self.info.height as i32);
        Surface {
            pixels,
            width,
            height,
            stride: self.info.stride as usize,
            clip: Rect::new(0, 0, width, height),
        }
    }

    /// Copies an area of the back buffer to the screen.
    fn present(&self, r: Rect) {
        let stride = self.info.stride as usize;
        let right = (r.x + r.w).min(self.info.width as i32).max(0) as usize;
        let left = (r.x.max(0) as usize).min(right);
        let swap = self.info.format == FORMAT_RGB;
        for y in r.y.max(0)..(r.y + r.h).min(self.info.height as i32) {
            let at = y as usize * stride + left;
            let from = (self.info.back as *const u32).wrapping_add(at);
            let to = (self.info.front as *mut u32).wrapping_add(at);
            if swap {
                for i in 0..right - left {
                    // SAFETY: inside both mappings, as `r` was clipped to the screen.
                    unsafe {
                        let p = from.add(i).read();
                        let p = (p & 0xff00) | (p >> 16 & 0xff) | ((p & 0xff) << 16);
                        to.add(i).write_volatile(p);
                    }
                }
            } else {
                // SAFETY: as above; the two mappings do not overlap.
                unsafe { core::ptr::copy_nonoverlapping(from, to, right - left) };
            }
        }
    }

    /// Draws the pointer straight on the screen, over the presented frame.
    fn pointer(&mut self, shell: &Shell) {
        let (x, y) = self.drawn;
        self.present(Rect::new(x, y, CURSOR.w, CURSOR.h));
        let mut front = self.surface(self.info.front);
        // Black and white read the same in both channel orders.
        cursor(&mut front, shell.x, shell.y);
        self.drawn = (shell.x, shell.y);
    }

    fn frame(&mut self, shell: &mut Shell) {
        let cache = self.surface(abi::DISPLAY_CACHE);
        if core::mem::take(&mut shell.wallpaper_dirty) {
            let mut cache = cache;
            let all = cache.clip;
            shell.paint_wallpaper(&mut cache, all, shell.wallpaper);
        }
        // SAFETY: both buffers are mapped, distinct and that long.
        unsafe {
            core::ptr::copy_nonoverlapping(
                abi::DISPLAY_CACHE as *const u32,
                self.info.back as *mut u32,
                self.pixels(),
            );
        }
        let mut back = self.surface(self.info.back);
        shell.compose(&mut back);
        self.present(Rect::new(0, 0, WIDTH.max(back.width), back.height));
        self.pointer(shell);
    }
}

fn call(number: u64, a: u64) -> i64 {
    // SAFETY: callers pass no pointer, or a valid one.
    unsafe { rt::syscall(number, a, 0, 0) }.0
}

fn status() -> abi::SystemStatus {
    let mut status = abi::SystemStatus::default();
    call(abi::SYS_STATUS, &raw mut status as u64);
    status
}

fn run(screen: &mut Screen) {
    // SAFETY: the only thread of this process, and `run` is entered once.
    #[allow(clippy::deref_addrof)]
    let shell = unsafe { &mut *(&raw mut SHELL) };
    shell.set_screen(screen.info.height as i32);
    shell.status = status();
    shell.history[39] = shell.status.free_mib;
    shell.notify(format_args!("Bienvenue sur Lumina OS"));
    screen.frame(shell);
    trace(format_args!("desktop: ready"));
    if shell.status.autoquit != 0 {
        return;
    }
    shell.dirty = false;
    let mut second = call(abi::SYS_CLOCK, 0) / 100;
    while !shell.shutdown {
        let mut moved = false;
        // Drain what arrived, bounded so a flood cannot starve drawing.
        for _ in 0..256 {
            let value = call(abi::SYS_INPUT_READ, 0);
            if value <= 0 {
                break;
            }
            if value & abi::INPUT_MOUSE != 0 {
                shell.mouse_byte(value as u8);
                moved = true;
            } else {
                shell.keyboard_byte(value as u8);
            }
        }
        let now = call(abi::SYS_CLOCK, 0) / 100;
        if now != second {
            second = now;
            shell.tick(status());
        }
        shell.dirty |= shell.animate_dock();
        if shell.frames > 0 {
            shell.frames -= 1;
            shell.dirty = true;
        }
        if core::mem::take(&mut shell.dirty) {
            screen.frame(shell);
        } else if moved {
            screen.pointer(shell);
        }
        call(abi::SYS_SLEEP, 1);
    }
    // Last frame: it stays on screen once the system stops.
    let mut back = screen.surface(screen.info.back);
    let (w, h) = (back.width, back.height);
    back.fill(Rect::new(0, 0, w, h), desktop::gfx::BLACK);
    back.symbol(w / 2 - 48, h / 2 - 90, 96);
    back.centred(
        w / 2,
        h / 2 + 30,
        "Lumina OS est arrêté",
        &desktop::assets::BOLD,
        desktop::gfx::WHITE,
    );
    screen.present(Rect::new(0, 0, w, h));
    trace(format_args!("desktop: shutdown"));
}

extern "C" fn main() -> ! {
    let mut screen = Screen {
        info: abi::DisplayInfo::default(),
        drawn: (0, 0),
    };
    let mapped = call(abi::SYS_DISPLAY_MAP, &raw mut screen.info as u64) == 0;
    loop {
        let mut command = [0u8; 16];
        // SAFETY: a writable buffer of that length.
        let length = unsafe { rt::syscall(abi::SYS_RECEIVE, 0, command.as_mut_ptr() as u64, 16) }.0;
        let Some(command) = usize::try_from(length).ok().and_then(|l| command.get(..l)) else {
            rt::exit(1);
        };
        match command {
            b"desktop" if mapped => run(&mut screen),
            b"desktop" => {}
            b"quit" => rt::exit(if mapped { 0 } else { 2 }),
            _ => rt::exit(3),
        }
    }
}
