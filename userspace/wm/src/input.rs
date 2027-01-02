//! PS/2 driver, user-space half: turns the controller's raw bytes into events.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Escape,
    Tab,
    Super,
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// Scancode set 1. US QWERTY, or Belgian AZERTY when `azerty` is set.
#[derive(Default)]
pub struct Keyboard {
    extended: bool,
    pub modifiers: Modifiers,
    pub azerty: bool,
}

impl Keyboard {
    pub const fn new(azerty: bool) -> Self {
        Self {
            extended: false,
            modifiers: Modifiers {
                shift: false,
                ctrl: false,
                alt: false,
            },
            azerty,
        }
    }

    /// A key press, or `None` for releases, modifiers and unknown codes.
    pub fn feed(&mut self, byte: u8) -> Option<Key> {
        if byte == 0xe0 {
            self.extended = true;
            return None;
        }
        let extended = core::mem::take(&mut self.extended);
        let (code, down) = (byte & 0x7f, byte & 0x80 == 0);
        match code {
            0x2a | 0x36 if !extended => self.modifiers.shift = down,
            0x1d => self.modifiers.ctrl = down,
            0x38 => self.modifiers.alt = down,
            _ if !down => {}
            0x5b | 0x5c if extended => return Some(Key::Super),
            0x4b if extended => return Some(Key::Left),
            0x4d if extended => return Some(Key::Right),
            0x48 if extended => return Some(Key::Up),
            0x50 if extended => return Some(Key::Down),
            0x01 => return Some(Key::Escape),
            0x0e => return Some(Key::Backspace),
            0x0f => return Some(Key::Tab),
            0x1c => return Some(Key::Enter),
            0x39 => return Some(Key::Char(' ')),
            _ => return self.character(code).map(Key::Char),
        }
        None
    }

    fn character(&self, code: u8) -> Option<char> {
        type Row = (u8, &'static str, &'static str);
        const QWERTY: [Row; 4] = [
            (0x02, "1234567890-=", "!@#$%^&*()_+"),
            (0x10, "qwertyuiop[]", "QWERTYUIOP{}"),
            (0x1e, "asdfghjkl;'`", "ASDFGHJKL:\"~"),
            (0x2b, "\\zxcvbnm,./", "|ZXCVBNM<>?"),
        ];
        const AZERTY: [Row; 4] = [
            (0x02, "&é\"'(§è!çà)-", "1234567890°_"),
            (0x10, "azertyuiop^$", "AZERTYUIOP¨*"),
            (0x1e, "qsdfghjklmù²", "QSDFGHJKLM%³"),
            (0x2b, "µwxcvbn,;:=", "£WXCVBN?./+"),
        ];
        let rows = if self.azerty { &AZERTY } else { &QWERTY };
        rows.iter().find_map(|&(first, plain, shifted)| {
            let row = if self.modifiers.shift { shifted } else { plain };
            row.chars().nth(usize::from(code.checked_sub(first)?))
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packet {
    pub dx: i32,
    /// Positive downwards, like the screen.
    pub dy: i32,
    pub left: bool,
    pub right: bool,
}

/// Standard three-byte packets.
#[derive(Default)]
pub struct Mouse {
    bytes: [u8; 3],
    length: usize,
}

impl Mouse {
    pub const fn new() -> Self {
        Self {
            bytes: [0; 3],
            length: 0,
        }
    }

    pub fn feed(&mut self, byte: u8) -> Option<Packet> {
        // Bit 3 of the first byte is always set: use it to resynchronise.
        if self.length == 0 && byte & 8 == 0 {
            return None;
        }
        self.bytes[self.length] = byte;
        self.length += 1;
        if self.length < 3 {
            return None;
        }
        self.length = 0;
        let [flags, x, y] = self.bytes;
        if flags & 0xc0 != 0 {
            return None; // overflow
        }
        let signed =
            |value: u8, sign: u8| i32::from(value) - if flags & sign != 0 { 256 } else { 0 };
        Some(Packet {
            dx: signed(x, 0x10),
            dy: -signed(y, 0x20),
            left: flags & 1 != 0,
            right: flags & 2 != 0,
        })
    }
}
