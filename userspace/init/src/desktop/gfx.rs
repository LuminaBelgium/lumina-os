//! Drawing into a `0x00RRGGBB` surface. Everything is clipped.

use lumina_kernel_core::framebuffer::{gradient, mix};
use lumina_wm::Rect;

use super::assets;

pub const VIOLET: u32 = 0x8b20f5;
pub const BLUE: u32 = 0x365bff;
pub const CYAN: u32 = 0x00c8f0;
pub const BLACK: u32 = 0x080a12;
pub const NIGHT: u32 = 0x151a2e;
pub const WHITE: u32 = 0xf5f7ff;
pub const MUTED: u32 = 0x9aa0bd;
pub const BRAND: [u32; 3] = [VIOLET, BLUE, CYAN];

static ICONS: &[u8] = include_bytes!("../../assets/icons.bin");
static SYMBOL: &[u8] = include_bytes!("../../assets/symbol.rgba.bin");

/// Fixed cells of `[advance, width * height alpha]`, in the order of `assets::CHARS`.
pub struct Font {
    pub width: usize,
    pub height: usize,
    pub data: &'static [u8],
}

impl Font {
    fn glyph(&self, c: char) -> (i32, &'static [u8]) {
        let index = assets::CHARS
            .chars()
            .position(|k| k == c)
            .unwrap_or('?' as usize - 32);
        let cell = 1 + self.width * self.height;
        // The large face only holds ASCII.
        let index = if (index + 1) * cell > self.data.len() {
            '?' as usize - 32
        } else {
            index
        };
        let glyph = &self.data[index * cell..(index + 1) * cell];
        (i32::from(glyph[0]), &glyph[1..])
    }

    pub fn measure(&self, text: &str) -> i32 {
        text.chars().map(|c| self.glyph(c).0).sum()
    }
}

pub struct Surface<'a> {
    pub pixels: &'a mut [u32],
    pub width: i32,
    pub height: i32,
    pub stride: usize,
    /// Drawing is limited to this area.
    pub clip: Rect,
}

/// Coverage (0..=256) of a pixel by a rounded rectangle, anti-aliased on the corners.
fn coverage(r: Rect, radius: i32, x: i32, y: i32) -> u32 {
    // Doubled coordinates, so that pixel centres are integers.
    let (px, py) = (2 * x + 1, 2 * y + 1);
    let dx = (2 * (r.x + radius) - px).max(px - 2 * (r.x + r.w - radius));
    let dy = (2 * (r.y + radius) - py).max(py - 2 * (r.y + r.h - radius));
    if dx <= 0 || dy <= 0 {
        return 256;
    }
    let (d, edge) = (dx * dx + dy * dy, 2 * radius);
    // Linear in the squared distance across the two doubled units around the edge.
    ((edge * edge + 2 * edge - d) * 256 / (4 * edge).max(1)).clamp(0, 256) as u32
}

impl Surface<'_> {
    fn span(&self, r: Rect) -> (i32, i32, i32, i32) {
        let c = self.clip;
        (
            r.x.max(c.x).max(0),
            r.y.max(c.y).max(0),
            (r.x + r.w).min(c.x + c.w).min(self.width),
            (r.y + r.h).min(c.y + c.h).min(self.height),
        )
    }

    pub fn blend(&mut self, x: i32, y: i32, colour: u32, alpha: u32) {
        let c = self.clip;
        if !c.contains(x, y) || x < 0 || y < 0 || x >= self.width || y >= self.height {
            return;
        }
        let at = y as usize * self.stride + x as usize;
        self.pixels[at] = mix(self.pixels[at], colour, alpha);
    }

    /// A rounded rectangle whose colour may vary with the column.
    fn paint(&mut self, r: Rect, radius: i32, alpha: u32, colour: impl Fn(i32) -> u32) {
        let (left, top, right, bottom) = self.span(r);
        let radius = radius.min(r.w / 2).min(r.h / 2);
        for y in top..bottom {
            let row = y as usize * self.stride;
            let corner = y < r.y + radius || y >= r.y + r.h - radius;
            for x in left..right {
                let covered = if corner {
                    coverage(r, radius, x, y)
                } else {
                    256
                };
                let a = alpha * covered / 256;
                let pixel = &mut self.pixels[row + x as usize];
                if a >= 256 {
                    *pixel = colour(x);
                } else if a > 0 {
                    *pixel = mix(*pixel, colour(x), a);
                }
            }
        }
    }

    pub fn rounded(&mut self, r: Rect, radius: i32, colour: u32, alpha: u32) {
        self.paint(r, radius, alpha, |_| colour);
    }

    pub fn fill(&mut self, r: Rect, colour: u32) {
        self.paint(r, 0, 256, |_| colour);
    }

    /// The brand gradient from left to right.
    pub fn brand(&mut self, r: Rect, radius: i32, alpha: u32) {
        self.paint(r, radius, alpha, |x| {
            gradient(&BRAND, (x - r.x).max(0) as u32, r.w.max(1) as u32)
        });
    }

    /// A soft shadow: a few growing, faint layers.
    pub fn shadow(&mut self, r: Rect, radius: i32) {
        for i in 1..=6 {
            let grow = i * 3;
            let ring = Rect::new(r.x - grow, r.y - grow + 8, r.w + 2 * grow, r.h + 2 * grow);
            let (left, top, right, bottom) = self.span(ring);
            for y in top..bottom {
                let mut x = left;
                while x < right {
                    // The inside is covered by the panel itself: skip it.
                    if x == r.x + radius && y >= r.y + radius && y < r.y + r.h - radius {
                        x = (r.x + r.w - radius).max(x + 1);
                        continue;
                    }
                    let covered = coverage(ring, radius + grow, x, y);
                    self.blend(x, y, 0, 13 * covered / 256);
                    x += 1;
                }
            }
        }
    }

    /// Frosted glass: the area behind is blurred by averaging 12 px blocks and
    /// interpolating between them, then tinted.
    pub fn glass(&mut self, r: Rect, radius: i32, alpha: u32) {
        const B: i32 = 12;
        const COLS: usize = 64;
        const ROWS: usize = 56;
        self.shadow(r, radius);
        let cols = ((r.w / B + 2) as usize).min(COLS);
        let rows = ((r.h / B + 2) as usize).min(ROWS);
        let mut blocks = [[0u32; COLS]; 1];
        // Two block rows at a time keeps the stack small (one 4 KiB page).
        let mut previous = [0u32; COLS];
        let average = |s: &Self, row: usize, out: &mut [u32; COLS]| {
            for (col, slot) in out.iter_mut().enumerate().take(cols) {
                let (mut red, mut green, mut blue) = (0, 0, 0);
                for j in 0..4 {
                    for i in 0..4 {
                        let x = (r.x + col as i32 * B + i * 3 - B / 2).clamp(0, s.width - 1);
                        let y = (r.y + row as i32 * B + j * 3 - B / 2).clamp(0, s.height - 1);
                        let p = s.pixels[y as usize * s.stride + x as usize];
                        red += p >> 16 & 0xff;
                        green += p >> 8 & 0xff;
                        blue += p & 0xff;
                    }
                }
                *slot = (red / 16) << 16 | (green / 16) << 8 | (blue / 16);
            }
        };
        average(self, 0, &mut previous);
        for row in 0..rows - 1 {
            let next = &mut blocks[0];
            average(self, row + 1, next);
            let top_of_band = r.y + row as i32 * B;
            let band = Rect::new(r.x, top_of_band, r.w, B.min(r.y + r.h - top_of_band));
            let (left, top, right, bottom) = self.span(band);
            for y in top..bottom {
                let t = ((y - band.y) * 256 / B) as u32;
                for x in left..right {
                    let col = (((x - r.x) / B) as usize).min(COLS - 2);
                    let u = (((x - r.x) % B) * 256 / B) as u32;
                    let above = mix(previous[col], previous[col + 1], u);
                    let below = mix(next[col], next[col + 1], u);
                    let colour = mix(mix(above, below, t), NIGHT, alpha);
                    self.blend(x, y, colour, coverage(r, radius, x, y));
                }
            }
            previous = *next;
        }
        self.outline(r, radius, WHITE, 30);
    }

    /// A one pixel light edge.
    pub fn outline(&mut self, r: Rect, radius: i32, colour: u32, alpha: u32) {
        let inner = Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h - 2);
        let (left, top, right, bottom) = self.span(r);
        for y in top..bottom {
            let mut x = left;
            while x < right {
                if y > r.y + radius && y < r.y + r.h - radius && x == r.x + 1 {
                    x = (r.x + r.w - 1).max(x + 1);
                    continue;
                }
                let edge =
                    coverage(r, radius, x, y).saturating_sub(coverage(inner, radius - 1, x, y));
                self.blend(x, y, colour, alpha * edge / 256);
                x += 1;
            }
        }
    }

    /// Returns the x after the text. Stops before `limit`.
    pub fn text_to(
        &mut self,
        x: i32,
        y: i32,
        text: &str,
        font: &Font,
        colour: u32,
        limit: i32,
    ) -> i32 {
        let mut left = x;
        for c in text.chars() {
            let (advance, glyph) = font.glyph(c);
            if left + advance > limit {
                break;
            }
            for (i, &a) in glyph.iter().enumerate() {
                if a != 0 {
                    let (dx, dy) = ((i % font.width) as i32, (i / font.width) as i32);
                    self.blend(left + dx, y + dy, colour, u32::from(a) + u32::from(a >> 7));
                }
            }
            left += advance;
        }
        left
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, font: &Font, colour: u32) -> i32 {
        self.text_to(x, y, text, font, colour, self.width)
    }

    pub fn centred(&mut self, cx: i32, y: i32, text: &str, font: &Font, colour: u32) {
        self.text(cx - font.measure(text) / 2, y, text, font, colour);
    }

    /// A Tabler icon scaled to `size` by averaging.
    pub fn icon(&mut self, index: usize, x: i32, y: i32, size: i32, colour: u32) {
        let Some(mask) = ICONS.get(index * 2304..(index + 1) * 2304) else {
            return;
        };
        for dy in 0..size {
            let (y0, y1) = (
                dy * 48 / size,
                ((dy + 1) * 48 / size).max(dy * 48 / size + 1),
            );
            for dx in 0..size {
                let (x0, x1) = (
                    dx * 48 / size,
                    ((dx + 1) * 48 / size).max(dx * 48 / size + 1),
                );
                let mut sum = 0;
                for sy in y0..y1.min(48) {
                    for sx in x0..x1.min(48) {
                        sum += u32::from(mask[(sy * 48 + sx) as usize]);
                    }
                }
                let a = sum / ((y1 - y0) * (x1 - x0)) as u32;
                self.blend(x + dx, y + dy, colour, a + (a >> 7));
            }
        }
    }

    /// The brand symbol.
    pub fn symbol(&mut self, x: i32, y: i32, size: i32) {
        for dy in 0..size {
            for dx in 0..size {
                let (mut r, mut g, mut b, mut a) = (0, 0, 0, 0);
                // Four samples per pixel are enough down to a quarter size.
                for (ox, oy) in [(1, 1), (3, 1), (1, 3), (3, 3)] {
                    let sx = ((dx * 4 + ox) * 24 / size) as usize;
                    let sy = ((dy * 4 + oy) * 24 / size) as usize;
                    let p = &SYMBOL[(sy.min(95) * 96 + sx.min(95)) * 4..];
                    let w = u32::from(p[3]);
                    r += u32::from(p[0]) * w;
                    g += u32::from(p[1]) * w;
                    b += u32::from(p[2]) * w;
                    a += w;
                }
                if let Some(red) = r.checked_div(a) {
                    let colour = red << 16 | (g / a) << 8 | (b / a);
                    self.blend(x + dx, y + dy, colour, a / 4);
                }
            }
        }
    }
}
