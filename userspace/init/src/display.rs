//! The display server. It owns the framebuffer, draws into the back buffer and copies
//! it whole. Commands arrive on handle 0: `desktop`, `quit`.
//!
//! shortcut: no client surfaces yet; the desktop is a static scene.
#![no_std]
#![no_main]

mod rt;

use core::fmt::Write;
use lumina_kernel_core::framebuffer::{gradient, Canvas, FramebufferInfo, TextSize};
use lumina_kernel_core::syscall as abi;

const NIGHT: u32 = 0x151a2e;
const WHITE: u32 = 0xf5f7ff;
const MUTED: u32 = 0x8a90ad;
const BRAND: [u32; 3] = [0x8b20f5, 0x365bff, 0x00c8f0];

/// One 32x32 alpha mask per icon, in the order of `tools/build/icons.py`.
static ICONS: &[u8] = include_bytes!("icons.bin");
const MONITOR: usize = 0;
const FOLDER: usize = 1;
const TRASH: usize = 2;
const GLOBE: usize = 3;
const STORE: usize = 4;
const SETTINGS: usize = 5;
const TERMINAL: usize = 6;
const MUSIC: usize = 7;
const PHOTOS: usize = 8;
const VIDEO: usize = 9;
const NOTES: usize = 10;

fn icon(canvas: &mut Canvas, index: usize, x: i32, y: i32, colour: u32) {
    let Some(mask) = ICONS.get(index * 1024..(index + 1) * 1024) else {
        return;
    };
    for (i, &a) in mask.iter().enumerate() {
        let alpha = u32::from(a) + u32::from(a >> 7);
        canvas.blend(x + i as i32 % 32, y + i as i32 / 32, colour, alpha);
    }
}

/// A smooth wave across the screen: a crest line and a fading veil under it.
fn ribbon(canvas: &mut Canvas, width: i32, base: i32, height: i32, phase: i32, alpha: u32) {
    let half = (width * 3 / 5).max(1);
    for x in 0..width {
        let at = (x + phase).rem_euclid(2 * half);
        let t = i64::from(if at < half { at } else { 2 * half - at });
        let h = i64::from(half);
        // Smoothstep: flat at both crests, no corner.
        let y = base + (i64::from(height) * t * t * (3 * h - 2 * t) / (h * h * h)) as i32;
        let colour = gradient(&BRAND, x as u32, width as u32);
        for d in 0..90 {
            let fade = (90 - d as u32) * (90 - d as u32);
            canvas.blend(x, y + d, colour, alpha * fade / 8100);
        }
        canvas.blend(x, y - 1, colour, alpha);
        canvas.blend(x, y, colour, (alpha * 2).min(256));
    }
}

/// A translucent panel with a thin light edge.
fn glass(canvas: &mut Canvas, x: i32, y: i32, w: i32, h: i32, r: i32) {
    canvas.rounded(x, y, w, h, r, WHITE, 28);
    canvas.rounded(x + 1, y + 1, w - 2, h - 2, r - 1, NIGHT, 220);
}

fn centred(canvas: &mut Canvas, centre: i32, y: i32, text: &str, size: TextSize, colour: u32) {
    canvas.text(centre - size.width(text) / 2, y, text, size, colour);
}

/// A short text built without allocation.
struct Line {
    bytes: [u8; 40],
    length: usize,
}

impl Write for Line {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        let end = self.length + text.len();
        let space = self
            .bytes
            .get_mut(self.length..end)
            .ok_or(core::fmt::Error)?;
        space.copy_from_slice(text.as_bytes());
        self.length = end;
        Ok(())
    }
}

impl Line {
    fn new(args: core::fmt::Arguments) -> Self {
        let mut line = Self {
            bytes: [0; 40],
            length: 0,
        };
        // A line that does not fit is shown cut, never a fault.
        let _ = line.write_fmt(args);
        line
    }

    fn get(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.length]).unwrap_or("")
    }
}

/// A static scene: nothing reacts until there is keyboard and mouse input.
fn desktop(canvas: &mut Canvas, info: &abi::DisplayInfo) {
    let (width, height) = (info.width as i32, info.height as i32);
    canvas.fill(0, 0, width, height, 0x080a12);
    canvas.glow(0, height * 2 / 3, width / 2, BRAND[0], 110);
    canvas.glow(width * 4 / 5, height / 2, width / 3, BRAND[1], 90);
    ribbon(canvas, width, height * 2 / 5, height / 4, width / 5, 70);
    ribbon(canvas, width, height / 2, height / 5, width * 2 / 5, 100);
    ribbon(canvas, width, height * 3 / 5, height / 8, 0, 60);

    // Top bar. The test harness samples its centre: keep it opaque NIGHT.
    canvas.fill(0, 0, width, 44, NIGHT);
    canvas.logo(12, 8, 28);
    canvas.text(48, 14, "Lumina OS", TextSize::Small, WHITE);
    let clock = Line::new(format_args!("{:02}:{:02} UTC", info.hour, info.minute));
    let date = Line::new(format_args!(
        "{:02}/{:02}/{}",
        info.day, info.month, info.year
    ));
    let (time, date) = if info.year == 0 {
        ("--:--", "date inconnue")
    } else {
        (clock.get(), date.get())
    };
    let right = width - 16 - TextSize::Small.width(time);
    canvas.text(right, 14, time, TextSize::Small, WHITE);
    let left = right - 20 - TextSize::Small.width(date);
    canvas.text(left, 14, date, TextSize::Small, MUTED);

    for (i, (kind, name)) in [
        (MONITOR, "Ce PC"),
        (FOLDER, "Documents"),
        (TRASH, "Corbeille"),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 70 + i as i32 * 84;
        icon(canvas, kind, 40, y, if i == 1 { BRAND[2] } else { WHITE });
        centred(canvas, 56, y + 40, name, TextSize::Small, WHITE);
    }

    let centre = width / 2 + 100;
    canvas.logo(centre - 64, height / 4, 128);
    centred(
        canvas,
        centre,
        height / 4 + 140,
        "LUMINA OS",
        TextSize::Large,
        WHITE,
    );

    // Widgets: values read when the display was mapped, not live.
    let x = width - 284;
    glass(canvas, x, 64, 264, 108, 16);
    centred(canvas, x + 132, 88, time, TextSize::Large, WHITE);
    centred(canvas, x + 132, 132, date, TextSize::Small, MUTED);
    glass(canvas, x, 184, 264, 100, 16);
    canvas.text(x + 20, 200, "Système", TextSize::Small, BRAND[2]);
    let memory = Line::new(format_args!("RAM libre : {} Mio", info.free_mib));
    canvas.text(x + 20, 228, memory.get(), TextSize::Small, WHITE);
    canvas.text(
        x + 20,
        254,
        "au démarrage du bureau",
        TextSize::Small,
        MUTED,
    );

    // Menu.
    let top = height - 500;
    glass(canvas, 16, top, 440, 384, 20);
    canvas.logo(36, top + 20, 32);
    canvas.text(80, top + 28, "Lumina OS", TextSize::Small, WHITE);
    canvas.rounded(36, top + 66, 400, 36, 10, WHITE, 20);
    canvas.text(
        52,
        top + 76,
        "Rechercher une application...",
        TextSize::Small,
        MUTED,
    );
    let apps = [
        (GLOBE, "Web"),
        (FOLDER, "Fichiers"),
        (STORE, "Store"),
        (SETTINGS, "Réglages"),
        (TERMINAL, "Terminal"),
        (MUSIC, "Musique"),
        (PHOTOS, "Photos"),
        (VIDEO, "Vidéos"),
        (NOTES, "Notes"),
    ];
    for (i, (kind, name)) in apps.into_iter().enumerate() {
        let (cx, y) = (96 + (i as i32 % 3) * 140, top + 120 + (i as i32 / 3) * 76);
        canvas.rounded(
            cx - 24,
            y,
            48,
            48,
            12,
            gradient(&BRAND, i as u32 % 3, 2),
            220,
        );
        icon(canvas, kind, cx - 16, y + 8, WHITE);
        centred(canvas, cx, y + 54, name, TextSize::Small, WHITE);
    }
    canvas.text(
        36,
        top + 358,
        "Aperçu : aucune application lancée",
        TextSize::Small,
        MUTED,
    );

    // Dock.
    let dock = [FOLDER, GLOBE, STORE, SETTINGS, TERMINAL, TRASH];
    let (tile, gap) = (56, 14);
    let length = (dock.len() as i32 + 1) * (tile + gap) + gap;
    let (left, top) = (width / 2 - length / 2, height - 96);
    glass(canvas, left, top, length, tile + 2 * gap, 22);
    canvas.logo(left + gap + 4, top + gap + 4, 48);
    for (i, kind) in dock.into_iter().enumerate() {
        let x = left + gap + (i as i32 + 1) * (tile + gap);
        canvas.rounded(
            x,
            top + gap,
            tile,
            tile,
            14,
            gradient(&BRAND, i as u32, 5),
            200,
        );
        icon(canvas, kind, x + 12, top + gap + 12, WHITE);
    }

    glass(canvas, width - 348, height - 184, 328, 68, 14);
    canvas.text(
        width - 328,
        height - 170,
        "Bienvenue sur Lumina OS",
        TextSize::Small,
        WHITE,
    );
    canvas.text(
        width - 328,
        height - 142,
        "Clavier et souris : à venir",
        TextSize::Small,
        MUTED,
    );
}

extern "C" fn main() -> ! {
    let mut info = abi::DisplayInfo::default();
    // SAFETY: a writable `DisplayInfo`.
    let mapped = unsafe { rt::syscall(abi::SYS_DISPLAY_MAP, &raw mut info as u64, 0, 0) }.0 == 0;
    let shape = FramebufferInfo {
        address: info.front,
        size: abi::DISPLAY_MAX_BYTES,
        width: info.width,
        height: info.height,
        stride: info.stride,
        format: info.format,
    };
    let pixels = info.stride as usize * info.height as usize;
    loop {
        let mut command = [0u8; 16];
        // SAFETY: a writable buffer of that length.
        let length = unsafe { rt::syscall(abi::SYS_RECEIVE, 0, command.as_mut_ptr() as u64, 16) }.0;
        let Some(command) = usize::try_from(length).ok().and_then(|l| command.get(..l)) else {
            rt::exit(1);
        };
        match command {
            b"desktop" if mapped => {
                // SAFETY: the kernel mapped both buffers, each at least this long.
                let back =
                    unsafe { core::slice::from_raw_parts_mut(info.back as *mut u32, pixels) };
                if let Some(mut canvas) = Canvas::new(back, &shape) {
                    desktop(&mut canvas, &info);
                }
                // SAFETY: as above; the two mappings do not overlap.
                unsafe {
                    core::ptr::copy_nonoverlapping(back.as_ptr(), info.front as *mut u32, pixels);
                }
            }
            b"desktop" => {}
            b"quit" => rt::exit(if mapped { 0 } else { 2 }),
            _ => rt::exit(3),
        }
    }
}
