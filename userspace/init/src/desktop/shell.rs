//! Desktop state, composition and input routing.

use core::fmt::Write;
use lumina_kernel_core::framebuffer::{gradient, mix};
use lumina_kernel_core::syscall::{SystemStatus, SYS_WRITE};
use lumina_wm::input::{Key, Keyboard, Mouse, Packet};
use lumina_wm::{Hit, Manager, Place, Rect, TITLE_HEIGHT, WORKSPACES};

use super::apps::{starts, Action, Apps, APPS, MONITOR, TERMINAL};
use super::assets::*;
use super::gfx::*;

pub const WIDTH: i32 = 1280;
const BAR: i32 = 36;
const ANIMATION: i32 = 5;

/// A fixed-size string; what does not fit is dropped.
#[derive(Clone, Copy)]
pub struct Text<const N: usize> {
    bytes: [u8; N],
    length: usize,
}

impl<const N: usize> Text<N> {
    pub const fn new() -> Self {
        Self {
            bytes: [0; N],
            length: 0,
        }
    }
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.length]).unwrap_or("")
    }
    pub fn clear(&mut self) {
        self.length = 0;
    }
    pub fn push(&mut self, c: char) {
        let _ = self.write_char(c);
    }
    pub fn pop(&mut self) {
        if let Some(c) = self.as_str().chars().next_back() {
            self.length -= c.len_utf8();
        }
    }
    pub fn set(&mut self, args: core::fmt::Arguments) {
        self.clear();
        let _ = self.write_fmt(args);
    }
}

impl<const N: usize> Write for Text<N> {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for c in text.chars() {
            let end = self.length + c.len_utf8();
            let space = self
                .bytes
                .get_mut(self.length..end)
                .ok_or(core::fmt::Error)?;
            c.encode_utf8(space);
            self.length = end;
        }
        Ok(())
    }
}

/// One line on the serial log: what the automated tests read.
pub fn trace(args: core::fmt::Arguments) {
    let mut line = Text::<128>::new();
    line.set(args);
    let text = line.as_str();
    // SAFETY: a readable string of that length.
    unsafe { crate::rt::syscall(SYS_WRITE, text.as_ptr() as u64, text.len() as u64, 0) };
}

pub const WALLPAPERS: [&str; 3] = ["Lumina", "Nuit", "Aurore"];
static PICTURE: &[u8] = include_bytes!("../../assets/wallpaper.565.bin");

#[derive(Clone, Copy, PartialEq)]
pub enum Popup {
    None,
    Launcher,
    Control,
    Notifications,
    Context(i32, i32),
}

#[derive(Clone, Copy, PartialEq)]
enum Drag {
    None,
    Move(i32, i32),
    Resize(i32, i32),
    Widget(usize, i32, i32),
}

#[derive(Clone, Copy)]
pub struct Note {
    text: Text<64>,
    hour: u32,
    minute: u32,
}

/// Commands offered by the search besides the applications.
const ACTIONS: [(&str, usize, Action); 7] = [
    ("Bureau 1", LAYOUT_DASHBOARD, Action::Workspace(0)),
    ("Bureau 2", LAYOUT_DASHBOARD, Action::Workspace(1)),
    ("Bureau 3", LAYOUT_DASHBOARD, Action::Workspace(2)),
    (
        "Widgets : afficher ou masquer",
        APPS_ICON,
        Action::ToggleWidgets,
    ),
    ("Centre de contrôle", ADJUSTMENTS, Action::Control),
    ("Notifications", BELL, Action::Notifications),
    ("Éteindre", POWER, Action::Shutdown),
];
const APPS_ICON: usize = super::assets::APPS;

pub struct Shell {
    pub wm: Manager,
    pub apps: Apps,
    pub keyboard: Keyboard,
    mouse: Mouse,
    pub x: i32,
    pub y: i32,
    height: i32,
    left: bool,
    right: bool,
    drag: Drag,
    popup: Popup,
    query: Text<32>,
    selected: usize,
    notes: [Note; 6],
    note_count: usize,
    unread: usize,
    toast: u32,
    pub widgets: bool,
    widget: [Rect; 2],
    pub animations: bool,
    pub magnify: bool,
    pub quiet: bool,
    pub accent: usize,
    pub wallpaper: usize,
    pub wallpaper_dirty: bool,
    pub status: SystemStatus,
    pub seconds: u64,
    pub history: [u32; 40],
    /// Frames left in the current opening animation.
    pub frames: i32,
    /// Dock tile sizes, easing towards their target.
    dock: [i32; 10],
    pub dirty: bool,
    pub shutdown: bool,
}

impl Shell {
    pub const fn new() -> Self {
        const EMPTY: Note = Note {
            text: Text::new(),
            hour: 0,
            minute: 0,
        };
        Self {
            wm: Manager::new(Rect::new(0, BAR, WIDTH, 678)),
            apps: Apps::new(),
            keyboard: Keyboard::new(true),
            mouse: Mouse::new(),
            x: WIDTH / 2,
            y: 400,
            height: 800,
            left: false,
            right: false,
            drag: Drag::None,
            popup: Popup::None,
            query: Text::new(),
            selected: 0,
            notes: [EMPTY; 6],
            note_count: 0,
            unread: 0,
            toast: 0,
            widgets: true,
            widget: [
                Rect::new(WIDTH - 272, 56, 248, 112),
                Rect::new(WIDTH - 272, 184, 248, 104),
            ],
            animations: true,
            magnify: true,
            quiet: false,
            accent: 0,
            wallpaper: 0,
            wallpaper_dirty: true,
            status: SystemStatus {
                year: 0,
                month: 0,
                day: 0,
                hour: 0,
                minute: 0,
                free_mib: 0,
                autoquit: 0,
            },
            seconds: 0,
            history: [0; 40],
            frames: 0,
            dock: [48; 10],
            dirty: true,
            shutdown: false,
        }
    }

    pub fn set_screen(&mut self, height: i32) {
        self.height = height;
        self.wm.area = Rect::new(0, BAR, WIDTH, height - BAR - 86);
    }

    pub fn accent(&self) -> u32 {
        BRAND[self.accent]
    }

    pub fn notify(&mut self, args: core::fmt::Arguments) {
        self.notes.rotate_right(1);
        self.notes[0].text.set(args);
        (self.notes[0].hour, self.notes[0].minute) = (self.status.hour, self.status.minute);
        self.note_count = (self.note_count + 1).min(self.notes.len());
        if !self.quiet {
            self.unread += 1;
            self.toast = 4;
        }
        self.dirty = true;
    }

    /// Once a second.
    pub fn tick(&mut self, status: SystemStatus) {
        self.seconds += 1;
        let minute = status.minute != self.status.minute;
        self.status = status;
        self.history.rotate_left(1);
        self.history[39] = status.free_mib;
        if self.toast > 0 {
            self.toast -= 1;
            self.dirty |= self.toast == 0;
        }
        self.dirty |= minute
            || self
                .wm
                .find(MONITOR as u8)
                .is_some_and(|i| self.wm.visible(i));
    }

    fn open_popup(&mut self, popup: Popup) {
        if self.popup != popup {
            self.popup = popup;
            self.start_animation();
            if popup == Popup::Launcher {
                self.query.clear();
                self.selected = 0;
                trace(format_args!("ui: launcher open"));
            }
            if popup == Popup::Notifications {
                self.unread = 0;
                self.toast = 0;
            }
        } else {
            self.popup = Popup::None;
        }
        self.dirty = true;
    }

    fn start_animation(&mut self) {
        self.frames = if self.animations { ANIMATION } else { 0 };
    }

    pub fn act(&mut self, action: Action) {
        self.dirty = true;
        if !matches!(
            action,
            Action::Launcher | Action::Control | Action::Notifications
        ) {
            self.popup = Popup::None;
        }
        match action {
            Action::Open(app) => {
                let (w, h) = APPS[app].size;
                let new = self.wm.find(app as u8).is_none();
                if self.wm.open(app as u8, w, h) {
                    trace(format_args!("wm: open {}", APPS[app].name));
                    if new {
                        self.start_animation();
                        if app == TERMINAL {
                            self.apps
                                .print(format_args!("Terminal Lumina. Tapez help."));
                        }
                    }
                }
            }
            Action::Workspace(n) => {
                self.wm.workspace = n % WORKSPACES;
                self.start_animation();
                trace(format_args!("wm: workspace {}", self.wm.workspace + 1));
            }
            Action::Wallpaper(n) => {
                self.wallpaper = n % WALLPAPERS.len();
                self.wallpaper_dirty = true;
                trace(format_args!("ui: wallpaper {}", WALLPAPERS[self.wallpaper]));
            }
            Action::ToggleWidgets => self.widgets = !self.widgets,
            Action::ToggleAnimations => self.animations = !self.animations,
            Action::ToggleMagnify => self.magnify = !self.magnify,
            Action::ToggleQuiet => self.quiet = !self.quiet,
            Action::ToggleLayout => self.keyboard.azerty = !self.keyboard.azerty,
            Action::Accent(n) => self.accent = n % 3,
            Action::Notify => self.notify(format_args!("Notification de test")),
            Action::Launcher => self.open_popup(Popup::Launcher),
            Action::Control => self.open_popup(Popup::Control),
            Action::Notifications => self.open_popup(Popup::Notifications),
            Action::Shutdown => self.shutdown = true,
        }
    }

    // ---- geometry shared by drawing and clicking ----

    /// Dock entries: `None` is the launcher button.
    fn dock_item(i: usize) -> Option<usize> {
        i.checked_sub(1)
    }

    fn dock_panel(&self) -> Rect {
        let w: i32 = self.dock.iter().map(|s| s + 10).sum::<i32>() + 14;
        Rect::new((WIDTH - w) / 2, self.height - 76, w, 66)
    }

    fn dock_tile(&self, i: usize) -> Rect {
        let panel = self.dock_panel();
        let x = panel.x + 12 + self.dock[..i].iter().map(|s| s + 10).sum::<i32>();
        let size = self.dock[i];
        Rect::new(x, panel.y + panel.h - 11 - size, size, size)
    }

    fn launcher(&self) -> Rect {
        Rect::new((WIDTH - 600) / 2, 96, 600, 500)
    }

    fn control(&self) -> Rect {
        Rect::new(WIDTH - 332, BAR + 8, 320, 300)
    }

    fn panel_notes(&self) -> Rect {
        Rect::new(
            WIDTH - 372,
            BAR + 8,
            360,
            70 + self.note_count.max(1) as i32 * 58,
        )
    }

    fn context(x: i32, y: i32, height: i32) -> Rect {
        Rect::new(x.min(WIDTH - 248), y.min(height - 200), 240, 132)
    }

    fn workspace_dot(i: usize) -> Rect {
        Rect::new(WIDTH / 2 - 42 + i as i32 * 30, 8, 24, 20)
    }

    const SEARCH_BUTTON: Rect = Rect::new(WIDTH - 250, 4, 30, 28);
    const BELL_BUTTON: Rect = Rect::new(WIDTH - 214, 4, 30, 28);
    const CONTROL_BUTTON: Rect = Rect::new(WIDTH - 178, 4, 30, 28);
    const LOGO_BUTTON: Rect = Rect::new(8, 3, 96, 30);

    /// The `n`-th search result: applications first, then commands.
    fn result(&self, n: usize) -> Option<(&'static str, usize, Action)> {
        let query = self.query.as_str();
        let matches = |name: &str| {
            query.is_empty() || starts(name, query) || name.split(' ').any(|w| starts(w, query))
        };
        let apps = APPS
            .iter()
            .enumerate()
            .map(|(i, a)| (a.name, a.icon, Action::Open(i)));
        apps.chain(ACTIONS.iter().copied())
            .filter(|e| matches(e.0))
            .nth(n)
    }

    fn grid_cell(panel: Rect, i: usize) -> Rect {
        Rect::new(
            panel.x + 30 + (i as i32 % 3) * 182,
            panel.y + 88 + (i as i32 / 3) * 104,
            176,
            96,
        )
    }

    fn result_row(panel: Rect, i: usize) -> Rect {
        Rect::new(panel.x + 16, panel.y + 84 + i as i32 * 44, panel.w - 32, 40)
    }

    fn footer(panel: Rect, i: usize) -> Rect {
        Rect::new(
            panel.x + 20 + i as i32 * 140,
            panel.y + panel.h - 60,
            130,
            38,
        )
    }

    fn control_tile(panel: Rect, i: usize) -> Rect {
        Rect::new(
            panel.x + 16 + (i as i32 % 2) * 148,
            panel.y + 52 + (i as i32 / 2) * 62,
            140,
            52,
        )
    }

    // ---- input ----

    pub fn keyboard_byte(&mut self, byte: u8) {
        let Some(key) = self.keyboard.feed(byte) else {
            return;
        };
        self.dirty = true;
        let m = self.keyboard.modifiers;
        let focused = self.wm.focused();
        match key {
            Key::Super => self.act(Action::Launcher),
            Key::Char(' ') if m.ctrl => self.act(Action::Launcher),
            Key::Tab if m.alt => self.wm.cycle(),
            Key::Left | Key::Right if m.ctrl && m.alt => {
                let step = if key == Key::Left { WORKSPACES - 1 } else { 1 };
                let next = (self.wm.workspace + step) % WORKSPACES;
                if let (true, Some(i)) = (m.shift, focused) {
                    self.wm.send_to(i, next);
                }
                self.act(Action::Workspace(next));
            }
            Key::Left | Key::Right | Key::Up | Key::Down if m.ctrl => {
                if let Some(i) = focused {
                    let place = match key {
                        Key::Left => Place::SnappedLeft,
                        Key::Right => Place::SnappedRight,
                        Key::Up => Place::Maximised,
                        _ => Place::Floating,
                    };
                    self.wm.place(i, place);
                }
            }
            Key::Char('w' | 'W') if m.ctrl => {
                if let Some(i) = focused {
                    self.wm.close(i);
                }
            }
            Key::Escape => self.popup = Popup::None,
            _ if self.popup == Popup::Launcher => self.search_key(key),
            _ => {
                if let (Popup::None, Some(i)) = (self.popup, focused) {
                    if let Some(app) = self.wm.get(i).map(|w| usize::from(w.app)) {
                        if !m.ctrl && !m.alt {
                            self.key_app(app, key);
                        }
                    }
                }
            }
        }
    }

    fn search_key(&mut self, key: Key) {
        match key {
            Key::Char(c) => {
                self.query.push(c);
                self.selected = 0;
            }
            Key::Backspace => self.query.pop(),
            Key::Down if self.result(self.selected + 1).is_some() && self.selected < 7 => {
                self.selected += 1
            }
            Key::Up => self.selected = self.selected.saturating_sub(1),
            Key::Enter => {
                if let Some((_, _, action)) = self.result(self.selected) {
                    self.popup = Popup::None;
                    self.act(action);
                }
            }
            _ => {}
        }
    }

    pub fn mouse_byte(&mut self, byte: u8) {
        if let Some(packet) = self.mouse.feed(byte) {
            self.pointer(packet);
        }
    }

    fn pointer(&mut self, p: Packet) {
        let before = self.hovered();
        self.x = (self.x + p.dx).clamp(0, WIDTH - 1);
        self.y = (self.y + p.dy).clamp(0, self.height - 1);
        let (pressed, released) = (p.left && !self.left, !p.left && self.left);
        let menu = p.right && !self.right;
        (self.left, self.right) = (p.left, p.right);
        if pressed {
            self.press();
        } else if released {
            self.release();
        } else if p.left {
            self.dragging();
        }
        if menu
            && self.wm.hit(self.x, self.y).is_none()
            && self.y > BAR
            && !self.dock_panel().contains(self.x, self.y)
        {
            self.popup = Popup::None;
            self.open_popup(Popup::Context(self.x, self.y));
        }
        if self.hovered() != before {
            self.dirty = true;
        }
    }

    /// What the pointer lights up: a change means a redraw.
    fn hovered(&self) -> usize {
        let (x, y) = (self.x, self.y);
        if let Some(i) = (0..10).find(|&i| self.dock_tile(i).contains(x, y)) {
            return 1 + i;
        }
        match self.popup {
            Popup::Launcher => {
                let p = self.launcher();
                (0..9)
                    .find(|&i| Self::grid_cell(p, i).contains(x, y))
                    .map_or(0, |i| 20 + i)
            }
            Popup::Context(cx, cy) => {
                let p = Self::context(cx, cy, self.height);
                if p.contains(x, y) {
                    40 + ((y - p.y) / 42) as usize
                } else {
                    0
                }
            }
            _ => self
                .wm
                .hit(x, y)
                .map_or(0, |(i, h)| 50 + i * 8 + h as usize),
        }
    }

    fn press(&mut self) {
        let (x, y) = (self.x, self.y);
        self.dirty = true;
        // Top bar.
        if y < BAR {
            if Self::LOGO_BUTTON.contains(x, y) || Self::SEARCH_BUTTON.contains(x, y) {
                self.act(Action::Launcher);
            } else if Self::BELL_BUTTON.contains(x, y) {
                self.act(Action::Notifications);
            } else if Self::CONTROL_BUTTON.contains(x, y) {
                self.act(Action::Control);
            } else if let Some(n) = (0..WORKSPACES).find(|&n| Self::workspace_dot(n).contains(x, y))
            {
                self.act(Action::Workspace(n));
            }
            return;
        }
        // Open panel: it takes the click, and a click outside closes it.
        match self.popup {
            Popup::Launcher if self.launcher().contains(x, y) => {
                let p = self.launcher();
                if self.query.as_str().is_empty() {
                    if let Some(i) = (0..9).find(|&i| Self::grid_cell(p, i).contains(x, y)) {
                        self.act(Action::Open(i));
                    }
                } else if let Some((_, _, action)) = (0..8)
                    .find(|&i| Self::result_row(p, i).contains(x, y))
                    .and_then(|i| self.result(i))
                {
                    self.popup = Popup::None;
                    self.act(action);
                }
                if Self::footer(p, 0).contains(x, y) {
                    self.act(Action::Open(8));
                } else if Self::footer(p, 1).contains(x, y) {
                    self.act(Action::Shutdown);
                }
                return;
            }
            Popup::Control if self.control().contains(x, y) => {
                let p = self.control();
                let actions = [
                    Action::ToggleWidgets,
                    Action::ToggleAnimations,
                    Action::ToggleMagnify,
                    Action::ToggleQuiet,
                    Action::Notify,
                    Action::Shutdown,
                ];
                if let Some(i) = (0..6).find(|&i| Self::control_tile(p, i).contains(x, y)) {
                    self.act(actions[i]);
                    // The panel stays open for switches.
                    if i < 5 {
                        self.popup = Popup::Control;
                    }
                }
                return;
            }
            Popup::Notifications if self.panel_notes().contains(x, y) => {
                let p = self.panel_notes();
                if y < p.y + 48 && x > p.x + p.w - 100 {
                    self.note_count = 0;
                }
                return;
            }
            Popup::Context(cx, cy) => {
                let p = Self::context(cx, cy, self.height);
                self.popup = Popup::None;
                if p.contains(x, y) {
                    match (y - p.y - 4) / 42 {
                        0 => self.act(Action::Wallpaper(self.wallpaper + 1)),
                        1 => self.act(Action::ToggleWidgets),
                        _ => self.act(Action::Open(8)),
                    }
                    return;
                }
            }
            Popup::None => {}
            _ => {
                self.popup = Popup::None;
                if !self.dock_panel().contains(x, y) {
                    return;
                }
            }
        }
        // Dock.
        if self.dock_panel().contains(x, y) {
            if let Some(i) = (0..10).find(|&i| self.dock_tile(i).contains(x, y)) {
                match Self::dock_item(i) {
                    None => self.act(Action::Launcher),
                    Some(app) => {
                        // Clicking the focused application's icon minimises it.
                        match self.wm.find(app as u8) {
                            Some(w) if self.wm.focused() == Some(w) => self.wm.minimise(w),
                            _ => self.act(Action::Open(app)),
                        }
                    }
                }
            }
            return;
        }
        // Windows.
        if let Some((index, hit)) = self.wm.hit(x, y) {
            let index = self.wm.focus(index);
            let Some(window) = self.wm.get(index).copied() else {
                return;
            };
            let r = window.rect;
            match hit {
                Hit::Close => {
                    self.wm.close(index);
                    trace(format_args!("wm: close {}", APPS[window.app as usize].name));
                }
                Hit::Minimise => self.wm.minimise(index),
                Hit::Maximise => {
                    let next = if window.place == Place::Maximised {
                        Place::Floating
                    } else {
                        Place::Maximised
                    };
                    self.wm.place(index, next);
                }
                Hit::Title => self.drag = Drag::Move(x - r.x, y - r.y),
                Hit::Resize => self.drag = Drag::Resize(r.x + r.w - x, r.y + r.h - y),
                Hit::Content => {
                    let body = Rect::new(r.x, r.y + TITLE_HEIGHT, r.w, r.h - TITLE_HEIGHT);
                    self.click_app(window.app.into(), body, x, y);
                }
            }
            return;
        }
        // Widgets can be dragged anywhere on the desktop.
        if self.widgets {
            if let Some(i) = (0..2).find(|&i| self.widget[i].contains(x, y)) {
                self.drag = Drag::Widget(i, x - self.widget[i].x, y - self.widget[i].y);
            }
        }
    }

    fn dragging(&mut self) {
        let (x, y) = (self.x, self.y);
        self.dirty |= self.drag != Drag::None;
        match self.drag {
            Drag::None => {}
            Drag::Move(dx, dy) => {
                if let Some(i) = self.wm.focused() {
                    // A placed window floats again under the pointer once really moved.
                    self.wm.move_to(i, x - dx, y - dy);
                }
            }
            Drag::Resize(dx, dy) => {
                if let Some((i, r)) = self
                    .wm
                    .focused()
                    .and_then(|i| Some((i, self.wm.get(i)?.rect)))
                {
                    self.wm.resize(i, x + dx - r.x, y + dy - r.y);
                }
            }
            Drag::Widget(i, dx, dy) => {
                self.widget[i].x = (x - dx).clamp(0, WIDTH - self.widget[i].w);
                self.widget[i].y = (y - dy).clamp(BAR, self.height - 80 - self.widget[i].h);
            }
        }
    }

    fn release(&mut self) {
        let drag = core::mem::replace(&mut self.drag, Drag::None);
        let Some(i) = self.wm.focused() else {
            return;
        };
        if matches!(drag, Drag::Move(..)) {
            // Dropping against an edge snaps.
            if self.x <= 2 {
                self.wm.place(i, Place::SnappedLeft);
            } else if self.x >= WIDTH - 3 {
                self.wm.place(i, Place::SnappedRight);
            } else if self.y <= BAR {
                self.wm.place(i, Place::Maximised);
            }
        }
        if matches!(drag, Drag::Move(..) | Drag::Resize(..)) {
            if let Some(w) = self.wm.get(i) {
                let r = w.rect;
                trace(format_args!(
                    "wm: {} at {},{} size {}x{}",
                    APPS[w.app as usize].name, r.x, r.y, r.w, r.h
                ));
            }
            self.dirty = true;
        }
    }

    /// Eases dock tiles towards their size under the pointer. `true` while moving.
    pub fn animate_dock(&mut self) -> bool {
        let panel = self.dock_panel();
        let near = self.magnify && self.popup == Popup::None && panel.contains(self.x, self.y);
        let mut moving = false;
        for i in 0..10 {
            let tile = self.dock_tile(i);
            let distance = (self.x - (tile.x + tile.w / 2)).abs();
            let target = if near {
                48 + (16 - distance / 6).max(0)
            } else {
                48
            };
            let step = (target - self.dock[i]).clamp(-5, 5);
            self.dock[i] += step;
            moving |= step != 0;
        }
        moving
    }

    // ---- drawing ----

    /// Wallpaper `index` scaled into `r`.
    pub fn paint_wallpaper(&self, s: &mut Surface, r: Rect, index: usize) {
        for y in 0..r.h {
            let v = (y * 299 * 16 / r.h.max(1)) as u32;
            for x in 0..r.w {
                let u = (x * 479 * 16 / r.w.max(1)) as u32;
                let colour = match index {
                    0 => {
                        let at = |i: u32, j: u32| {
                            let k = (j.min(299) * 480 + i.min(479)) as usize * 2;
                            let p = u32::from(u16::from_le_bytes([PICTURE[k], PICTURE[k + 1]]));
                            let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31);
                            (r << 3 | r >> 2) << 16 | (g << 2 | g >> 4) << 8 | (b << 3 | b >> 2)
                        };
                        let (i, j, tx, ty) = (u / 16, v / 16, (u % 16) * 16, (v % 16) * 16);
                        mix(
                            mix(at(i, j), at(i + 1, j), tx),
                            mix(at(i, j + 1), at(i + 1, j + 1), tx),
                            ty,
                        )
                    }
                    1 => mix(BLACK, 0x1d2444, (y * 256 / r.h.max(1)) as u32),
                    _ => {
                        let sweep = gradient(&BRAND, (x + y) as u32, (r.w + r.h) as u32);
                        let dx = (x * 512 / r.w.max(1) - 256).abs();
                        let wave = y * 512 / r.h.max(1) - 300 + dx * dx / 512;
                        let glow = (200 - wave.abs()).max(0) as u32;
                        mix(BLACK, sweep, glow * glow / 300)
                    }
                };
                s.blend(r.x + x, r.y + y, colour, 256);
            }
        }
    }

    fn draw_widgets(&self, s: &mut Surface) {
        let mut text = Text::<48>::new();
        let clock = self.widget[0];
        s.glass(clock, 18, 150);
        text.set(format_args!(
            "{:02}:{:02}",
            self.status.hour, self.status.minute
        ));
        s.centred(
            clock.x + clock.w / 2,
            clock.y + 20,
            text.as_str(),
            &LARGE,
            WHITE,
        );
        text.set(format_args!(
            "{:02}/{:02}/{} · UTC",
            self.status.day, self.status.month, self.status.year
        ));
        s.centred(
            clock.x + clock.w / 2,
            clock.y + 70,
            text.as_str(),
            &SMALL,
            MUTED,
        );
        let system = self.widget[1];
        s.glass(system, 18, 150);
        s.icon(CPU, system.x + 18, system.y + 16, 22, CYAN);
        s.text(system.x + 48, system.y + 18, "Système", &BOLD, WHITE);
        text.set(format_args!("{} Mio libres", self.status.free_mib));
        s.text(system.x + 18, system.y + 50, text.as_str(), &BODY, WHITE);
        text.set(format_args!(
            "{} fenêtre(s) · bureau {}",
            self.wm.len(),
            self.wm.workspace + 1
        ));
        s.text(system.x + 18, system.y + 74, text.as_str(), &SMALL, MUTED);
    }

    fn draw_windows(&self, s: &mut Surface) {
        let focused = self.wm.focused();
        for i in 0..self.wm.len() {
            let Some(window) = self.wm.get(i).copied() else {
                break;
            };
            if !self.wm.visible(i) {
                continue;
            }
            let active = focused == Some(i);
            let mut r = window.rect;
            if active {
                // Opening animation: the window rises into place.
                r.y += self.frames * self.frames * 2;
            }
            let app = APPS[window.app as usize];
            s.shadow(r, 14);
            s.rounded(r, 14, if active { 0x161b30 } else { 0x121627 }, 256);
            if active {
                s.brand(Rect::new(r.x + 14, r.y, r.w - 28, 2), 1, 256);
            }
            s.outline(r, 14, WHITE, if active { 45 } else { 22 });
            s.rounded(Rect::new(r.x + 12, r.y + 9, 22, 22), 6, app.colour, 256);
            s.icon(app.icon, r.x + 15, r.y + 12, 16, WHITE);
            s.text_to(
                r.x + 44,
                r.y + 11,
                app.name,
                &BOLD,
                if active { WHITE } else { MUTED },
                r.x + r.w - 112,
            );
            let maximise = if window.place == Place::Maximised {
                COPY
            } else {
                SQUARE
            };
            for (slot, glyph, warn) in [(94, MINUS, false), (58, maximise, false), (22, X, true)] {
                let b = Rect::new(r.x + r.w - slot - 14, r.y + 6, 28, 28);
                let hover = b.contains(self.x, self.y);
                if hover {
                    s.rounded(
                        b,
                        14,
                        if warn { 0xe0365c } else { WHITE },
                        if warn { 256 } else { 32 },
                    );
                }
                s.icon(glyph, b.x + 6, b.y + 6, 16, WHITE);
            }
            let body = Rect::new(
                r.x + 1,
                r.y + TITLE_HEIGHT,
                r.w - 2,
                r.h - TITLE_HEIGHT - 12,
            );
            let clip = s.clip;
            s.clip = body;
            self.draw_app(
                s,
                window.app.into(),
                Rect::new(r.x, body.y, r.w, r.h - TITLE_HEIGHT),
            );
            s.clip = clip;
            s.icon(ARROWS_DIAGONAL_2, r.x + r.w - 15, r.y + r.h - 15, 11, MUTED);
        }
    }

    fn draw_bar(&self, s: &mut Surface) {
        s.fill(Rect::new(0, 0, WIDTH, BAR), NIGHT);
        s.fill(Rect::new(0, BAR - 1, WIDTH, 1), 0x262d4a);
        if self.popup == Popup::Launcher {
            s.rounded(Self::LOGO_BUTTON, 8, WHITE, 30);
        }
        s.symbol(14, 7, 22);
        s.text(44, 9, "Lumina", &BOLD, WHITE);
        let title = self
            .wm
            .focused()
            .and_then(|i| self.wm.get(i))
            .map_or("Bureau", |w| APPS[w.app as usize].name);
        s.text(122, 9, title, &BODY, MUTED);
        for n in 0..WORKSPACES {
            let d = Self::workspace_dot(n);
            let current = n == self.wm.workspace;
            let used = (0..self.wm.len()).any(|i| self.wm.get(i).is_some_and(|w| w.workspace == n));
            if current {
                s.brand(Rect::new(d.x + 2, d.y + 6, 20, 8), 4, 256);
            } else {
                s.rounded(
                    Rect::new(d.x + 8, d.y + 6, 8, 8),
                    4,
                    WHITE,
                    if used { 190 } else { 70 },
                );
            }
        }
        for (button, glyph, on) in [
            (Self::SEARCH_BUTTON, SEARCH, false),
            (Self::BELL_BUTTON, BELL, self.popup == Popup::Notifications),
            (
                Self::CONTROL_BUTTON,
                ADJUSTMENTS,
                self.popup == Popup::Control,
            ),
        ] {
            if on || button.contains(self.x, self.y) {
                s.rounded(button, 8, WHITE, 30);
            }
            s.icon(glyph, button.x + 6, button.y + 5, 18, WHITE);
        }
        if self.unread > 0 {
            s.rounded(Rect::new(Self::BELL_BUTTON.x + 18, 7, 8, 8), 4, CYAN, 256);
        }
        let mut text = Text::<48>::new();
        text.set(format_args!(
            "{:02}/{:02}  {:02}:{:02} UTC",
            self.status.day, self.status.month, self.status.hour, self.status.minute
        ));
        s.text(
            WIDTH - 14 - BODY.measure(text.as_str()),
            9,
            text.as_str(),
            &BODY,
            WHITE,
        );
    }

    fn draw_dock(&self, s: &mut Surface) {
        s.glass(self.dock_panel(), 22, 140);
        for i in 0..10 {
            let t = self.dock_tile(i);
            let hover = t.contains(self.x, self.y);
            let Some(index) = Self::dock_item(i) else {
                s.rounded(t, t.w / 4, BLACK, 256);
                s.outline(t, t.w / 4, self.accent(), 220);
                s.symbol(t.x + t.w / 8, t.y + t.w / 8, t.w * 3 / 4);
                continue;
            };
            let app = APPS[index];
            s.rounded(t, t.w / 4, app.colour, 256);
            s.rounded(Rect::new(t.x, t.y, t.w, t.h / 2), t.w / 4, WHITE, 18);
            s.icon(
                app.icon,
                t.x + t.w / 5,
                t.y + t.w / 5,
                t.w - 2 * (t.w / 5),
                WHITE,
            );
            if let Some(w) = self.wm.find(index as u8) {
                let active = self.wm.focused() == Some(w);
                let width = if active { 18 } else { 6 };
                s.rounded(
                    Rect::new(t.x + (t.w - width) / 2, t.y + t.h + 4, width, 4),
                    2,
                    if active { self.accent() } else { MUTED },
                    256,
                );
            }
            if hover {
                let w = SMALL.measure(app.name) + 20;
                let tip = Rect::new(t.x + (t.w - w) / 2, self.dock_panel().y - 34, w, 24);
                s.rounded(tip, 8, NIGHT, 245);
                s.text(tip.x + 10, tip.y + 4, app.name, &SMALL, WHITE);
            }
        }
    }

    fn draw_popup(&self, s: &mut Surface) {
        let slide = self.frames * self.frames;
        match self.popup {
            Popup::None => {}
            Popup::Launcher => {
                let p = self.launcher();
                let mut q = p;
                q.y += slide;
                s.glass(q, 24, 190);
                let field = Rect::new(q.x + 20, q.y + 20, q.w - 40, 46);
                s.rounded(field, 14, BLACK, 190);
                s.outline(field, 14, self.accent(), 200);
                s.icon(SEARCH, field.x + 14, field.y + 13, 20, MUTED);
                let empty = self.query.as_str().is_empty();
                let at = if empty {
                    s.text(
                        field.x + 46,
                        field.y + 13,
                        "Rechercher une application ou une action",
                        &BODY,
                        MUTED,
                    );
                    field.x + 46
                } else {
                    s.text(
                        field.x + 46,
                        field.y + 13,
                        self.query.as_str(),
                        &BODY,
                        WHITE,
                    )
                };
                s.fill(Rect::new(at + 1, field.y + 13, 2, 20), self.accent());
                if empty {
                    for (i, app) in APPS.iter().enumerate() {
                        let c = Self::grid_cell(q, i);
                        if c.contains(self.x, self.y) {
                            s.rounded(c, 14, WHITE, 24);
                        }
                        let tile = Rect::new(c.x + 60, c.y + 12, 52, 52);
                        s.rounded(tile, 14, app.colour, 256);
                        s.icon(app.icon, tile.x + 11, tile.y + 11, 30, WHITE);
                        s.centred(c.x + 86, c.y + 70, app.name, &SMALL, WHITE);
                    }
                } else {
                    let mut any = false;
                    for i in 0..8 {
                        let Some((name, glyph, _)) = self.result(i) else {
                            break;
                        };
                        any = true;
                        let row = Self::result_row(q, i);
                        if i == self.selected {
                            s.brand(row, 10, 90);
                        }
                        s.icon(glyph, row.x + 12, row.y + 9, 22, WHITE);
                        s.text(row.x + 48, row.y + 10, name, &BODY, WHITE);
                    }
                    if !any {
                        s.centred(q.x + q.w / 2, q.y + 140, "Aucun résultat", &BODY, MUTED);
                    }
                }
                for (i, (name, glyph)) in [("Réglages", SETTINGS), ("Éteindre", POWER)]
                    .into_iter()
                    .enumerate()
                {
                    let f = Self::footer(q, i);
                    s.rounded(
                        f,
                        10,
                        WHITE,
                        if f.contains(self.x, self.y) { 45 } else { 18 },
                    );
                    s.icon(glyph, f.x + 14, f.y + 10, 18, WHITE);
                    s.text(f.x + 42, f.y + 10, name, &BODY, WHITE);
                }
            }
            Popup::Control => {
                let mut p = self.control();
                p.y += slide;
                s.glass(p, 20, 190);
                s.text(p.x + 16, p.y + 18, "Centre de contrôle", &BOLD, WHITE);
                let tiles = [
                    ("Widgets", APPS_ICON, self.widgets),
                    ("Animations", WAND, self.animations),
                    ("Loupe dock", DEVICE_DESKTOP, self.magnify),
                    ("Silence", MOON, self.quiet),
                    ("Tester notif.", BELL, false),
                    ("Éteindre", POWER, false),
                ];
                for (i, (name, glyph, on)) in tiles.into_iter().enumerate() {
                    let t = Self::control_tile(self.control(), i);
                    let t = Rect::new(t.x, t.y + slide, t.w, t.h);
                    if on {
                        s.rounded(t, 14, self.accent(), 220);
                    } else {
                        s.rounded(t, 14, WHITE, 24);
                    }
                    s.icon(glyph, t.x + 12, t.y + 16, 20, WHITE);
                    s.text(t.x + 40, t.y + 17, name, &SMALL, WHITE);
                }
                s.text(
                    p.x + 16,
                    p.y + 250,
                    "Son, réseau et luminosité : pilotes absents",
                    &SMALL,
                    MUTED,
                );
            }
            Popup::Notifications => {
                let mut p = self.panel_notes();
                p.y += slide;
                s.glass(p, 20, 190);
                s.text(p.x + 16, p.y + 18, "Notifications", &BOLD, WHITE);
                s.text(p.x + p.w - 70, p.y + 19, "Effacer", &SMALL, CYAN);
                if self.note_count == 0 {
                    s.text(p.x + 16, p.y + 64, "Aucune notification", &BODY, MUTED);
                }
                for (i, note) in self.notes[..self.note_count].iter().enumerate() {
                    let row = Rect::new(p.x + 10, p.y + 52 + i as i32 * 58, p.w - 20, 52);
                    s.rounded(row, 12, WHITE, 20);
                    s.text_to(
                        row.x + 12,
                        row.y + 8,
                        note.text.as_str(),
                        &BODY,
                        WHITE,
                        row.x + row.w - 8,
                    );
                    let mut when = Text::<16>::new();
                    when.set(format_args!("{:02}:{:02} UTC", note.hour, note.minute));
                    s.text(row.x + 12, row.y + 30, when.as_str(), &SMALL, MUTED);
                }
            }
            Popup::Context(x, y) => {
                let p = Self::context(x, y, self.height);
                s.glass(p, 14, 200);
                let items = [
                    ("Fond d'écran suivant", PALETTE),
                    ("Widgets", APPS_ICON),
                    ("Personnaliser…", SETTINGS),
                ];
                for (i, (name, glyph)) in items.into_iter().enumerate() {
                    let row = Rect::new(p.x + 6, p.y + 5 + i as i32 * 42, p.w - 12, 38);
                    if row.contains(self.x, self.y) {
                        s.rounded(row, 9, self.accent(), 150);
                    }
                    s.icon(glyph, row.x + 10, row.y + 10, 18, WHITE);
                    s.text(row.x + 38, row.y + 10, name, &BODY, WHITE);
                }
            }
        }
    }

    pub fn compose(&self, s: &mut Surface) {
        if self.widgets {
            self.draw_widgets(s);
        }
        self.draw_windows(s);
        self.draw_dock(s);
        self.draw_bar(s);
        self.draw_popup(s);
        if self.toast > 0 && self.popup != Popup::Notifications && self.note_count > 0 {
            let t = Rect::new(WIDTH - 372, BAR + 10, 360, 62);
            s.glass(t, 16, 210);
            s.icon(BELL, t.x + 16, t.y + 20, 22, CYAN);
            s.text_to(t.x + 52, t.y + 12, "Lumina", &BOLD, WHITE, t.x + t.w - 12);
            s.text_to(
                t.x + 52,
                t.y + 34,
                self.notes[0].text.as_str(),
                &SMALL,
                MUTED,
                t.x + t.w - 12,
            );
        }
    }
}

/// The pointer: a white arrow with a dark edge, drawn over the finished frame.
pub fn cursor(s: &mut Surface, x: i32, y: i32) {
    const ARROW: [&[u8]; 18] = [
        b"#",
        b"##",
        b"#.#",
        b"#..#",
        b"#...#",
        b"#....#",
        b"#.....#",
        b"#......#",
        b"#.......#",
        b"#........#",
        b"#.....#####",
        b"#..#..#",
        b"#.# #..#",
        b"##  #..#",
        b"#    #..#",
        b"     #..#",
        b"      #..#",
        b"      ####",
    ];
    for (dy, row) in ARROW.iter().enumerate() {
        for (dx, &c) in row.iter().enumerate() {
            let colour = match c {
                b'#' => BLACK,
                b'.' => WHITE,
                _ => continue,
            };
            s.blend(x + dx as i32, y + dy as i32, colour, 256);
        }
    }
}
