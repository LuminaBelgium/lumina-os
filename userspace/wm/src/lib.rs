//! Window manager: placement, focus, stacking, workspaces. No drawing, no system calls.
#![cfg_attr(not(test), no_std)]

pub mod input;

pub const MAX_WINDOWS: usize = 9;
pub const WORKSPACES: usize = 3;
pub const TITLE_HEIGHT: i32 = 40;
pub const MIN_WIDTH: i32 = 360;
pub const MIN_HEIGHT: i32 = 240;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Floating,
    Maximised,
    SnappedLeft,
    SnappedRight,
}

#[derive(Clone, Copy, Debug)]
pub struct Window {
    /// Application identifier; one window per application.
    pub app: u8,
    pub rect: Rect,
    /// Where to return to from maximised or snapped.
    floating: Rect,
    pub place: Place,
    pub workspace: usize,
    pub minimised: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Close,
    Minimise,
    Maximise,
    Title,
    Resize,
    Content,
}

/// Windows in stacking order, the last one on top.
pub struct Manager {
    windows: [Option<Window>; MAX_WINDOWS],
    count: usize,
    pub workspace: usize,
    /// Screen area windows live in, between the top bar and the dock.
    pub area: Rect,
}

impl Manager {
    pub const fn new(area: Rect) -> Self {
        Self {
            windows: [None; MAX_WINDOWS],
            count: 0,
            workspace: 0,
            area,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn get(&self, index: usize) -> Option<&Window> {
        self.windows.get(index)?.as_ref()
    }

    pub fn find(&self, app: u8) -> Option<usize> {
        (0..self.count).find(|&i| self.get(i).is_some_and(|w| w.app == app))
    }

    pub fn visible(&self, index: usize) -> bool {
        self.get(index)
            .is_some_and(|w| w.workspace == self.workspace && !w.minimised)
    }

    /// The top visible window: the one that receives the keyboard.
    pub fn focused(&self) -> Option<usize> {
        (0..self.count).rev().find(|&i| self.visible(i))
    }

    fn raise(&mut self, index: usize) -> usize {
        self.windows[index..self.count].rotate_left(1);
        self.count - 1
    }

    /// Shows `app`'s window: creates it, or brings it back and follows its workspace.
    pub fn open(&mut self, app: u8, width: i32, height: i32) -> bool {
        if let Some(index) = self.find(app) {
            let top = self.raise(index);
            if let Some(window) = self.windows[top].as_mut() {
                window.minimised = false;
                self.workspace = window.workspace;
            }
            return true;
        }
        if self.count == MAX_WINDOWS {
            return false;
        }
        let step = 28 * (self.count as i32 % 6);
        let (w, h) = (width.min(self.area.w), height.min(self.area.h));
        let x = self.area.x + (self.area.w - w) / 2 + step - 60;
        let y = self.area.y + (self.area.h - h) / 2 + step - 40;
        let rect = self.clamp(Rect::new(x, y.max(self.area.y), w, h));
        self.windows[self.count] = Some(Window {
            app,
            rect,
            floating: rect,
            place: Place::Floating,
            workspace: self.workspace,
            minimised: false,
        });
        self.count += 1;
        true
    }

    /// Returns the index the window has afterwards (on top).
    pub fn focus(&mut self, index: usize) -> usize {
        if index < self.count {
            self.raise(index)
        } else {
            index
        }
    }

    pub fn close(&mut self, index: usize) {
        if index < self.count {
            self.raise(index);
            self.count -= 1;
            self.windows[self.count] = None;
        }
    }

    pub fn minimise(&mut self, index: usize) {
        if let Some(window) = self.windows.get_mut(index).and_then(Option::as_mut) {
            window.minimised = true;
        }
    }

    /// Cycles the keyboard focus on the current workspace.
    pub fn cycle(&mut self) {
        if let Some(bottom) = (0..self.count).find(|&i| self.visible(i)) {
            self.raise(bottom);
        }
    }

    /// Keeps the title bar reachable.
    fn clamp(&self, mut rect: Rect) -> Rect {
        let a = self.area;
        rect.x = rect.x.clamp(a.x + 100 - rect.w, a.x + a.w - 100);
        rect.y = rect.y.clamp(a.y, a.y + a.h - TITLE_HEIGHT);
        rect
    }

    pub fn place(&mut self, index: usize, place: Place) {
        let a = self.area;
        let Some(window) = self.windows.get_mut(index).and_then(Option::as_mut) else {
            return;
        };
        if window.place == Place::Floating {
            window.floating = window.rect;
        }
        window.place = place;
        window.rect = match place {
            Place::Floating => window.floating,
            Place::Maximised => a,
            Place::SnappedLeft => Rect::new(a.x, a.y, a.w / 2, a.h),
            Place::SnappedRight => Rect::new(a.x + a.w / 2, a.y, a.w - a.w / 2, a.h),
        };
    }

    /// Moves so that the window's corner is at (`x`, `y`). A placed window floats
    /// again first, keeping the pointer on its title bar.
    pub fn move_to(&mut self, index: usize, x: i32, y: i32) {
        let Some(mut window) = self.get(index).copied() else {
            return;
        };
        if window.place != Place::Floating {
            window.rect = window.floating;
            window.place = Place::Floating;
        }
        (window.rect.x, window.rect.y) = (x, y);
        window.rect = self.clamp(window.rect);
        self.windows[index] = Some(window);
    }

    pub fn resize(&mut self, index: usize, width: i32, height: i32) {
        let a = self.area;
        if let Some(window) = self.windows.get_mut(index).and_then(Option::as_mut) {
            window.place = Place::Floating;
            window.rect.w = width.clamp(MIN_WIDTH, a.w);
            window.rect.h = height.clamp(MIN_HEIGHT, a.y + a.h - window.rect.y);
        }
    }

    pub fn send_to(&mut self, index: usize, workspace: usize) {
        if let Some(window) = self.windows.get_mut(index).and_then(Option::as_mut) {
            window.workspace = workspace % WORKSPACES;
        }
    }

    /// The topmost visible window under the pointer, and which part of it.
    pub fn hit(&self, x: i32, y: i32) -> Option<(usize, Hit)> {
        let index = (0..self.count)
            .rev()
            .find(|&i| self.visible(i) && self.get(i).is_some_and(|w| w.rect.contains(x, y)))?;
        let r = self.get(index)?.rect;
        let (dx, dy) = (x - r.x, y - r.y);
        let hit = if dy < TITLE_HEIGHT {
            match r.w - dx {
                0..=40 => Hit::Close,
                41..=76 => Hit::Maximise,
                77..=112 => Hit::Minimise,
                _ => Hit::Title,
            }
        } else if r.w - dx <= 18 && r.h - dy <= 18 {
            Hit::Resize
        } else {
            Hit::Content
        };
        Some((index, hit))
    }
}

#[cfg(test)]
mod tests {
    use super::input::*;
    use super::*;

    fn manager() -> Manager {
        Manager::new(Rect::new(0, 36, 1280, 670))
    }

    #[test]
    fn one_window_per_app_and_reopening_raises_it() {
        let mut m = manager();
        m.open(1, 600, 400);
        m.open(2, 600, 400);
        m.open(1, 600, 400);
        assert_eq!(m.len(), 2);
        assert_eq!(m.get(m.focused().unwrap()).unwrap().app, 1);
        m.close(m.focused().unwrap());
        assert_eq!(m.get(m.focused().unwrap()).unwrap().app, 2);
    }

    #[test]
    fn maximise_restores_and_dragging_unsnaps() {
        let mut m = manager();
        m.open(1, 600, 400);
        let before = m.get(0).unwrap().rect;
        m.place(0, Place::Maximised);
        assert_eq!(m.get(0).unwrap().rect, m.area);
        m.place(0, Place::SnappedRight);
        m.place(0, Place::Floating);
        assert_eq!(m.get(0).unwrap().rect, before);
        m.place(0, Place::SnappedLeft);
        m.move_to(0, -5000, -5000);
        let r = m.get(0).unwrap().rect;
        assert_eq!((r.w, r.h, r.x, r.y), (600, 400, -500, 36));
    }

    #[test]
    fn resize_is_bounded_and_workspaces_hide_windows() {
        let mut m = manager();
        m.open(1, 600, 400);
        m.resize(0, 1, 100_000);
        let r = m.get(0).unwrap().rect;
        assert_eq!((r.w, r.y + r.h), (MIN_WIDTH, 706));
        m.workspace = 1;
        assert_eq!(m.focused(), None);
        m.open(1, 600, 400);
        assert_eq!(m.workspace, 0);
    }

    #[test]
    fn title_bar_buttons_and_grip() {
        let mut m = manager();
        m.open(1, 600, 400);
        let r = m.get(0).unwrap().rect;
        let at = |dx, dy| m.hit(r.x + dx, r.y + dy).map(|(_, h)| h);
        assert_eq!(at(590, 10), Some(Hit::Close));
        assert_eq!(at(540, 10), Some(Hit::Maximise));
        assert_eq!(at(500, 10), Some(Hit::Minimise));
        assert_eq!(at(20, 10), Some(Hit::Title));
        assert_eq!(at(595, 395), Some(Hit::Resize));
        assert_eq!(at(20, 100), Some(Hit::Content));
        assert_eq!(at(-2, 10), None);
    }

    #[test]
    fn keyboard_and_mouse_bytes() {
        let mut k = Keyboard::default();
        assert_eq!(k.feed(0x1e), Some(Key::Char('a')));
        assert_eq!(k.feed(0x9e), None);
        k.feed(0x2a);
        assert_eq!(k.feed(0x1e), Some(Key::Char('A')));
        k.feed(0xaa);
        k.feed(0xe0);
        assert_eq!(k.feed(0x4b), Some(Key::Left));

        k.azerty = true;
        assert_eq!(k.feed(0x10), Some(Key::Char('a')));
        assert_eq!(k.feed(0x03), Some(Key::Char('é')));

        let mut mouse = Mouse::default();
        assert_eq!(mouse.feed(0x00), None); // not a first byte
        assert_eq!(mouse.feed(0x39), None);
        assert_eq!(mouse.feed(0xfb), None);
        let packet = mouse.feed(0xf6).unwrap();
        assert_eq!((packet.dx, packet.dy, packet.left), (-5, 10, true));
    }
}
