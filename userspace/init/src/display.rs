//! The display server. It owns the framebuffer, draws into the back buffer and copies
//! it whole. Commands arrive on handle 0: `desktop`, `quit`.
//!
//! shortcut: no client surfaces yet; the desktop is a static scene.
#![no_std]
#![no_main]

mod rt;

use lumina_kernel_core::framebuffer::{gradient, Canvas, FramebufferInfo, TextSize};
use lumina_kernel_core::syscall as abi;

const NIGHT: u32 = 0x151a2e;
const WHITE: u32 = 0xf5f7ff;
const MUTED: u32 = 0x8a90ad;
const BRAND: [u32; 3] = [0x8b20f5, 0x365bff, 0x00c8f0];

/// A soft ribbon: one parabola up, one down, per screen width.
fn ribbon(canvas: &mut Canvas, width: i32, base: i32, height: i32, phase: i32, alpha: u32) {
    let period = width.max(2);
    for x in 0..width {
        let at = (x + phase) % period;
        let half = period / 2;
        let t = at % half;
        let bump = (4 * i64::from(height) * i64::from(t) * i64::from(half - t)
            / (i64::from(half) * i64::from(half))) as i32;
        let y = base + if at < half { -bump } else { bump };
        let colour = gradient(&BRAND, x as u32, width as u32);
        for d in 0..48 {
            canvas.blend(x, y + d, colour, alpha * (48 - d as u32) / 48);
        }
        canvas.blend(x, y - 1, colour, alpha * 2);
    }
}

fn centred(canvas: &mut Canvas, centre: i32, y: i32, text: &str, size: TextSize, colour: u32) {
    canvas.text(centre - size.width(text) / 2, y, text, size, colour);
}

fn desktop(canvas: &mut Canvas, width: i32, height: i32) {
    canvas.fill(0, 0, width, height, 0x080a12);
    canvas.glow(width / 5, height, width / 2, BRAND[0], 80);
    canvas.glow(width * 4 / 5, height / 3, width / 3, BRAND[1], 60);
    ribbon(canvas, width, height * 3 / 5, height / 8, 0, 90);
    ribbon(canvas, width, height * 2 / 3, height / 10, width / 3, 60);

    canvas.fill(0, 0, width, 44, NIGHT);
    canvas.logo(12, 8, 28);
    canvas.text(48, 14, "Lumina OS", TextSize::Small, WHITE);
    let note = "Horloge et réseau : pas encore disponibles";
    let x = width - 16 - TextSize::Small.width(note);
    canvas.text(x, 14, note, TextSize::Small, MUTED);

    let centre = width / 2;
    let y = height / 4;
    canvas.logo(centre - 80, y, 160);
    centred(canvas, centre, y + 176, "LUMINA OS", TextSize::Large, WHITE);
    let line = "Dessiné par le serveur d'affichage, en espace utilisateur";
    centred(canvas, centre, y + 216, line, TextSize::Small, MUTED);

    // Dock: placeholders, nothing can be clicked until there is input.
    let names = ["Fich.", "Web", "Store", "Réglg", "Term.", "Corb."];
    let (tile, gap) = (64, 16);
    let dock = names.len() as i32 * (tile + gap) + gap;
    let (left, top) = (centre - dock / 2, height - tile - 2 * gap - 20);
    canvas.rounded(left, top, dock, tile + 2 * gap, 20, NIGHT, 210);
    for (i, name) in names.iter().enumerate() {
        let x = left + gap + i as i32 * (tile + gap);
        let colour = gradient(&BRAND, i as u32, names.len() as u32 - 1);
        canvas.rounded(x, top + gap, tile, tile, 14, colour, 230);
        centred(
            canvas,
            x + tile / 2,
            top + gap + 24,
            name,
            TextSize::Small,
            WHITE,
        );
    }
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
                    desktop(&mut canvas, info.width as i32, info.height as i32);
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
