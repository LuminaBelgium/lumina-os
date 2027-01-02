//! The boot screen: drawn in a RAM back buffer, then copied to the framebuffer.
//! A component is marked ready only after its start-up check has passed.
//! No GPU acceleration: the processor draws every pixel.

use core::ptr;
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use lumina_kernel_core::framebuffer::{gradient, Canvas, FramebufferInfo, TextSize, FORMAT_RGB};
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};

use crate::io::log;

const BACKGROUND: u32 = 0x080a12;
const PANEL: u32 = 0x151a2e;
const TEXT: u32 = 0xf5f7ff;
const MUTED: u32 = 0x8a90ad;
const CYAN: u32 = 0x00c8f0;
const BRAND: [u32; 3] = [0x8b20f5, 0x365bff, CYAN];
const MIN_WIDTH: u32 = 640;
const MIN_HEIGHT: u32 = 600;

/// Front buffer for the failure banner, set once validated. 0 = none.
static FRONT: AtomicU64 = AtomicU64::new(0);
static SHAPE: AtomicU64 = AtomicU64::new(0);
/// Set once user space owns the framebuffer.
static HANDED_OVER: AtomicBool = AtomicBool::new(false);

/// The kernel draws no more, except the failure band.
pub fn hand_over() {
    HANDED_OVER.store(true, Ordering::SeqCst);
}

#[derive(Clone, Copy)]
pub enum Component {
    Display,
    Cpu,
    Memory,
    Heap,
    Timer,
    Scheduler,
    UserMode,
    Ipc,
    Init,
}

const LABELS: [&str; 9] = [
    "Framebuffer UEFI",
    "Processeur : GDT, IDT",
    "Mémoire : pagination W^X",
    "Tas du noyau",
    "Minuterie",
    "Ordonnanceur",
    "Mode utilisateur isolé",
    "IPC à capacités",
    "Processus init",
];

struct Buffers {
    front: *mut u32,
    back: &'static mut [u32],
    info: FramebufferInfo,
}

pub struct Screen {
    buffers: Option<Buffers>,
    done: usize,
}

/// Without a usable display the returned screen does nothing.
///
/// # Safety
/// Call once, after paging, with the loader's framebuffer description.
pub unsafe fn init(info: &FramebufferInfo, frames: &mut FrameAllocator) -> Screen {
    let mut screen = Screen {
        buffers: None,
        done: 0,
    };
    let pixels = match info.validate(1 << 32) {
        Ok(pixels) if info.width >= MIN_WIDTH && info.height >= MIN_HEIGHT => pixels,
        Ok(_) => {
            log!("Framebuffer: unavailable (resolution too small)");
            return screen;
        }
        Err(error) => {
            log!("Framebuffer: unavailable ({error:?})");
            return screen;
        }
    };
    let Some(back) = frames.allocate((pixels as u64 * 4).div_ceil(FRAME_SIZE)) else {
        log!("Framebuffer: unavailable (no memory for the back buffer)");
        return screen;
    };
    // SAFETY: fresh contiguous identity-mapped frames, kept for the kernel's lifetime.
    let back = unsafe {
        ptr::write_bytes(back as *mut u32, 0, pixels);
        core::slice::from_raw_parts_mut(back as *mut u32, pixels)
    };
    log!(
        "Framebuffer: {}x{}, stride {}, {} at {:#x}, double buffered",
        info.width,
        info.height,
        info.stride,
        if info.format == FORMAT_RGB {
            "RGB"
        } else {
            "BGR"
        },
        info.address
    );
    SHAPE.store(
        u64::from(info.stride) << 32 | u64::from(info.height),
        Ordering::SeqCst,
    );
    FRONT.store(info.address, Ordering::SeqCst);
    screen.buffers = Some(Buffers {
        front: info.address as *mut u32,
        back,
        info: *info,
    });
    screen.draw();
    screen
}

impl Screen {
    /// Components are reported in declaration order.
    pub fn ready(&mut self, component: Component) {
        self.done = self.done.max(component as usize + 1);
        self.draw();
    }

    fn draw(&mut self) {
        if HANDED_OVER.load(Ordering::SeqCst) {
            return;
        }
        let done = self.done;
        let Some(buffers) = self.buffers.as_mut() else {
            return;
        };
        let (width, height) = (buffers.info.width as i32, buffers.info.height as i32);
        let Some(mut canvas) = Canvas::new(buffers.back, &buffers.info) else {
            return;
        };
        canvas.fill(0, 0, width, height, BACKGROUND);
        canvas.glow(0, height, width / 2, BRAND[0], 70);
        canvas.glow(width, height / 5, width / 3, BRAND[2], 38);

        let centre = width / 2;
        let top = (height - 600) / 2 + 12;
        canvas.logo(centre - 64, top, 128);
        let centred = |canvas: &mut Canvas, y, text: &str, size: TextSize, colour| {
            canvas.text(centre - size.width(text) / 2, y, text, size, colour);
        };
        centred(&mut canvas, top + 134, "LUMINA OS", TextSize::Large, TEXT);
        centred(
            &mut canvas,
            top + 172,
            "Plus qu'un système, une nouvelle expérience.",
            TextSize::Small,
            MUTED,
        );
        centred(
            &mut canvas,
            top + 194,
            concat!("noyau ", env!("CARGO_PKG_VERSION"), "  ·  x86_64  ·  UEFI"),
            TextSize::Small,
            CYAN,
        );

        let (left, panel_top, panel_width) = (centre - 240, top + 224, 480);
        canvas.rounded(left, panel_top, panel_width, 9 * 30 + 20, 16, PANEL, 225);
        for (index, label) in LABELS.iter().enumerate() {
            let y = panel_top + 16 + index as i32 * 30;
            let ok = index < done;
            canvas.rounded(
                left + 20,
                y + 4,
                8,
                8,
                4,
                if ok { CYAN } else { MUTED },
                256,
            );
            canvas.text(
                left + 40,
                y,
                label,
                TextSize::Small,
                if ok { TEXT } else { MUTED },
            );
            let state = if ok { "OK" } else { "en attente" };
            let x = left + panel_width - 20 - TextSize::Small.width(state);
            canvas.text(x, y, state, TextSize::Small, if ok { CYAN } else { MUTED });
        }

        let bar = panel_top + 9 * 30 + 36;
        canvas.rounded(left, bar, panel_width, 6, 3, PANEL, 256);
        let filled = panel_width * done as i32 / LABELS.len() as i32;
        for x in 0..filled {
            let colour = gradient(&BRAND, x as u32, panel_width as u32);
            canvas.fill(left + x, bar, 1, 6, colour);
        }
        let status = if done == LABELS.len() {
            "Noyau initialisé. Bureau graphique : pas encore disponible."
        } else {
            "Initialisation du noyau..."
        };
        centred(&mut canvas, bar + 20, status, TextSize::Small, MUTED);

        // SAFETY: both buffers hold `stride * height` pixels (checked by `validate`).
        unsafe {
            ptr::copy_nonoverlapping(buffers.back.as_ptr(), buffers.front, buffers.back.len())
        };
    }
}

/// A red band across the top when the kernel stops on an error. Draws straight to the
/// framebuffer and allocates nothing; details are on the serial port.
pub fn failure() {
    let front = FRONT.swap(0, Ordering::SeqCst) as *mut u32;
    if front.is_null() {
        return;
    }
    let shape = SHAPE.load(Ordering::SeqCst);
    let (stride, height) = ((shape >> 32) as usize, shape as u32 as usize);
    for i in 0..stride * height.min(12) {
        // Magenta: identical in both channel orders.
        // SAFETY: inside the validated framebuffer.
        unsafe { front.add(i).write_volatile(0x00e0_20e0) };
    }
}
