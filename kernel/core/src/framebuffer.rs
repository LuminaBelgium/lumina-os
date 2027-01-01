//! Linear framebuffer description and drawing on a pixel slice. No hardware access.
//! Colours are `0xRRGGBB`; integer arithmetic only.

use noto_sans_mono_bitmap::{get_raster, get_raster_width, FontWeight, RasterHeight};

pub const FORMAT_RGB: u32 = 1;
pub const FORMAT_BGR: u32 = 2;
/// Largest accepted width or height.
const MAX_SIDE: u32 = 8192;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct FramebufferInfo {
    pub address: u64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    /// Pixels (not bytes) per scan line.
    pub stride: u32,
    pub format: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FramebufferError {
    Absent,
    Address,
    Geometry,
    Format,
}

impl FramebufferInfo {
    pub const NONE: Self = Self {
        address: 0,
        size: 0,
        width: 0,
        height: 0,
        stride: 0,
        format: 0,
    };

    /// Checks everything before any pixel is touched. `limit` is one past the highest
    /// mapped address. Returns the number of `u32` pixels to access.
    pub fn validate(&self, limit: u64) -> Result<usize, FramebufferError> {
        if self.address == 0 {
            return Err(FramebufferError::Absent);
        }
        if self.format != FORMAT_RGB && self.format != FORMAT_BGR {
            return Err(FramebufferError::Format);
        }
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&self.width)
            || !sides.contains(&self.height)
            || self.stride < self.width
            || self.stride > MAX_SIDE
        {
            return Err(FramebufferError::Geometry);
        }
        let pixels = u64::from(self.stride) * u64::from(self.height);
        if pixels * 4 > self.size {
            return Err(FramebufferError::Geometry);
        }
        match self.address.checked_add(self.size) {
            Some(end) if end <= limit && self.address.is_multiple_of(4) => Ok(pixels as usize),
            _ => Err(FramebufferError::Address),
        }
    }
}

/// `a` towards `b` by `t / 256`.
pub fn mix(a: u32, b: u32, t: u32) -> u32 {
    let t = t.min(256);
    let channel =
        |shift: u32| (((a >> shift) & 255) * (256 - t) + ((b >> shift) & 255) * t) >> 8 << shift;
    channel(16) | channel(8) | channel(0)
}

/// Colour at `at / span` along evenly spaced `stops`.
pub fn gradient(stops: &[u32], at: u32, span: u32) -> u32 {
    let Some((&first, rest)) = stops.split_first() else {
        return 0;
    };
    if rest.is_empty() || span == 0 {
        return first;
    }
    let scaled = u64::from(at.min(span)) * rest.len() as u64 * 256 / u64::from(span);
    let index = ((scaled / 256) as usize).min(rest.len() - 1);
    mix(
        stops[index],
        stops[index + 1],
        (scaled - index as u64 * 256) as u32,
    )
}

#[derive(Clone, Copy, Debug)]
pub enum TextSize {
    Small,
    Large,
}

impl TextSize {
    fn raster(self) -> RasterHeight {
        match self {
            Self::Small => RasterHeight::Size16,
            Self::Large => RasterHeight::Size32,
        }
    }

    pub fn advance(self) -> i32 {
        get_raster_width(FontWeight::Regular, self.raster()) as i32
    }

    pub fn width(self, text: &str) -> i32 {
        text.chars().count() as i32 * self.advance()
    }
}

/// Official symbol (assets/brand/lumina-symbol.svg), in its 512-unit view box.
const LOGO_STOPS: [u32; 3] = [0x35c8ff, 0x5575ff, 0xa45bff];

pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: i32,
    height: i32,
    stride: usize,
    format: u32,
}

impl<'a> Canvas<'a> {
    /// `None` unless `pixels` holds `stride * height` entries.
    pub fn new(pixels: &'a mut [u32], info: &FramebufferInfo) -> Option<Self> {
        let needed = info.stride as usize * info.height as usize;
        (info.stride >= info.width && pixels.len() >= needed).then_some(Self {
            pixels,
            width: info.width as i32,
            height: info.height as i32,
            stride: info.stride as usize,
            format: info.format,
        })
    }

    /// Red and blue swap for RGB memory order; the swap is its own inverse.
    fn encode(&self, colour: u32) -> u32 {
        if self.format == FORMAT_RGB {
            (colour & 0x00ff00) | (colour >> 16 & 0xff) | ((colour & 0xff) << 16)
        } else {
            colour
        }
    }

    /// Blends `colour` over one pixel with `alpha` in 0..=256. Off-screen is ignored.
    pub fn blend(&mut self, x: i32, y: i32, colour: u32, alpha: u32) {
        if x < 0 || y < 0 || x >= self.width || y >= self.height || alpha == 0 {
            return;
        }
        let at = y as usize * self.stride + x as usize;
        let below = self.encode(self.pixels[at]);
        self.pixels[at] = self.encode(mix(below, colour, alpha));
    }

    pub fn fill(&mut self, x: i32, y: i32, width: i32, height: i32, colour: u32) {
        self.rounded(x, y, width, height, 0, colour, 256);
    }

    /// A rectangle with corners of `radius`, clipped to the screen.
    #[allow(clippy::too_many_arguments)]
    pub fn rounded(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        radius: i32,
        colour: u32,
        alpha: u32,
    ) {
        let (right, bottom) = (x.saturating_add(width), y.saturating_add(height));
        for row in y.max(0)..bottom.min(self.height) {
            for column in x.max(0)..right.min(self.width) {
                let dx = (x + radius - column)
                    .max(column - (right - 1 - radius))
                    .max(0);
                let dy = (y + radius - row).max(row - (bottom - 1 - radius)).max(0);
                if dx * dx + dy * dy <= radius * radius {
                    self.blend(column, row, colour, alpha);
                }
            }
        }
    }

    /// A soft circular light.
    pub fn glow(&mut self, cx: i32, cy: i32, radius: i32, colour: u32, strength: u32) {
        let square = i64::from(radius) * i64::from(radius);
        for y in (cy - radius).max(0)..(cy + radius).min(self.height) {
            for x in (cx - radius).max(0)..(cx + radius).min(self.width) {
                let (dx, dy) = (i64::from(x - cx), i64::from(y - cy));
                let left = square - dx * dx - dy * dy;
                if left > 0 {
                    let alpha = i64::from(strength) * left / square * left / square;
                    self.blend(x, y, colour, alpha as u32);
                }
            }
        }
    }

    pub fn text(&mut self, x: i32, y: i32, text: &str, size: TextSize, colour: u32) {
        let mut left = x;
        for c in text.chars() {
            let glyph = get_raster(c, FontWeight::Regular, size.raster())
                .or_else(|| get_raster('?', FontWeight::Regular, size.raster()));
            if let Some(glyph) = glyph {
                for (row, line) in glyph.raster().iter().enumerate() {
                    for (column, &value) in line.iter().enumerate() {
                        let alpha = u32::from(value) + u32::from(value >> 7);
                        self.blend(left + column as i32, y + row as i32, colour, alpha);
                    }
                }
            }
            left += size.advance();
        }
    }

    /// The Lumina symbol in a `side` x `side` box, 4x4 supersampled.
    pub fn logo(&mut self, x: i32, y: i32, side: i32) {
        /// Squared distance from a point to an axis-aligned segment.
        fn distance(px: i64, py: i64, x0: i64, y0: i64, x1: i64, y1: i64) -> i64 {
            let (dx, dy) = (px - px.clamp(x0, x1), py - py.clamp(y0, y1));
            dx * dx + dy * dy
        }
        if side <= 0 {
            return;
        }
        for row in 0..side {
            for column in 0..side {
                let (mut body, mut dot) = (0u32, 0u32);
                for sample in 0..16 {
                    // View-box units times 16.
                    let u = i64::from(column * 8 + 2 * (sample % 4) + 1) * 1024 / i64::from(side);
                    let v = i64::from(row * 8 + 2 * (sample / 4) + 1) * 1024 / i64::from(side);
                    let s = |n: i64| n * 16;
                    let vertical = distance(u, v, s(206), s(88), s(206), s(352));
                    let foot = distance(u, v, s(206), s(352), s(338), s(352));
                    body += u32::from(vertical.min(foot) <= s(32) * s(32));
                    dot +=
                        u32::from(distance(u, v, s(350), s(128), s(350), s(128)) <= s(30) * s(30));
                }
                // Projection on the gradient axis (88,80) -> (412,432).
                let (u, v) = (column * 512 / side - 88, row * 512 / side - 80);
                let along = (u * 324 + v * 352).clamp(0, 228_880) as u32;
                let colour = gradient(&LOGO_STOPS, along, 228_880);
                self.blend(x + column, y + row, colour, body * 16);
                self.blend(x + column, y + row, LOGO_STOPS[0], dot * 16);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INFO: FramebufferInfo = FramebufferInfo {
        address: 0x8000_0000,
        size: 10 * 8 * 4,
        width: 8,
        height: 8,
        stride: 10,
        format: FORMAT_BGR,
    };

    fn check(change: impl FnOnce(&mut FramebufferInfo)) -> Result<usize, FramebufferError> {
        let mut info = INFO;
        change(&mut info);
        info.validate(1 << 32)
    }

    #[test]
    fn rejects_unsafe_descriptions() {
        use FramebufferError::*;
        assert_eq!(check(|_| {}), Ok(80));
        assert_eq!(check(|i| i.address = 0), Err(Absent));
        assert_eq!(check(|i| i.address += 1), Err(Address));
        assert_eq!(check(|i| i.address = u64::MAX - 3), Err(Address));
        assert_eq!(check(|i| i.address = (1 << 32) - 16), Err(Address));
        assert_eq!(check(|i| i.size -= 1), Err(Geometry));
        assert_eq!(check(|i| i.stride = 7), Err(Geometry));
        assert_eq!(check(|i| i.width = 0), Err(Geometry));
        assert_eq!(check(|i| i.height = u32::MAX), Err(Geometry));
        assert_eq!(check(|i| i.format = 3), Err(Format));
    }

    #[test]
    fn drawing_is_clipped_to_the_visible_area() {
        let mut pixels = [0; 100];
        let mut canvas = Canvas::new(&mut pixels[..80], &INFO).unwrap();
        canvas.fill(-5, -5, 100, 100, 0xffffff);
        canvas.text(-3, 5, "Lumina", TextSize::Large, 0xff0000);
        canvas.logo(4, 4, 64);
        canvas.glow(0, 0, 50, 0xffffff, 256);
        // Padding between `width` and `stride`, and memory past the end, stay untouched.
        assert!(pixels[..80].chunks(10).all(|line| line[8..] == [0, 0]));
        assert!(pixels[80..].iter().all(|&p| p == 0));
    }

    #[test]
    fn both_pixel_formats() {
        for (format, expected) in [(FORMAT_BGR, 0x112233), (FORMAT_RGB, 0x332211)] {
            let info = FramebufferInfo { format, ..INFO };
            let mut pixels = [0; 80];
            Canvas::new(&mut pixels, &info)
                .unwrap()
                .fill(0, 0, 1, 1, 0x112233);
            assert_eq!(pixels[0], expected);
        }
        assert!(Canvas::new(&mut [0; 79], &INFO).is_none());
    }

    #[test]
    fn text_marks_pixels_and_gradient_hits_its_stops() {
        let info = FramebufferInfo {
            width: 32,
            height: 32,
            stride: 32,
            ..INFO
        };
        let mut pixels = [0; 1024];
        Canvas::new(&mut pixels, &info)
            .unwrap()
            .text(0, 0, "é", TextSize::Small, 0xffffff);
        assert!(pixels.iter().any(|&p| p != 0));
        let stops = [0x8b20f5, 0x365bff, 0x00c8f0];
        assert_eq!(gradient(&stops, 0, 100), stops[0]);
        assert_eq!(gradient(&stops, 50, 100), stops[1]);
        assert_eq!(gradient(&stops, 100, 100), stops[2]);
    }
}
