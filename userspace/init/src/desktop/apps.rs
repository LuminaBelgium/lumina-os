//! The applications: what each window shows and how it reacts. They talk to the shell
//! through [`Action`]. Those that need a missing system part say so and do nothing.

use lumina_wm::input::Key;
use lumina_wm::Rect;

use super::assets::*;
use super::gfx::*;
use super::shell::{Shell, Text, WALLPAPERS};

#[derive(Clone, Copy)]
pub struct App {
    pub name: &'static str,
    pub icon: usize,
    pub colour: u32,
    pub size: (i32, i32),
}

const fn app(name: &'static str, icon: usize, colour: u32, w: i32, h: i32) -> App {
    App {
        name,
        icon,
        colour,
        size: (w, h),
    }
}

pub const APPS: [App; 9] = [
    app("Fichiers", FOLDER, 0x365bff, 620, 420),
    app("Navigateur", WORLD, 0x0f8fe8, 620, 420),
    app("Store", SHOPPING_BAG, 0x7a2cf0, 620, 420),
    app("Terminal", TERMINAL_2, 0x2a3252, 680, 440),
    app("Notes", NOTES, 0x0aa6c8, 560, 440),
    app("Photos", PHOTO, 0x9b2fd0, 640, 400),
    app("Média", MUSIC, 0xc02a9c, 620, 420),
    app("Moniteur", ACTIVITY, 0x0b8f83, 600, 440),
    app("Réglages", SETTINGS, 0x5b6488, 640, 500),
];
pub const TERMINAL: usize = 3;
pub const NOTES_APP: usize = 4;
pub const MONITOR: usize = 7;

/// What an application asks of the desktop.
#[derive(Clone, Copy)]
pub enum Action {
    Open(usize),
    Workspace(usize),
    Wallpaper(usize),
    ToggleWidgets,
    ToggleAnimations,
    ToggleQuiet,
    ToggleMagnify,
    ToggleLayout,
    Accent(usize),
    Notify,
    Launcher,
    Control,
    Notifications,
    Shutdown,
}

const LINES: usize = 22;

pub struct Apps {
    lines: [Text<96>; LINES],
    used: usize,
    input: Text<72>,
    notes: Text<1600>,
}

impl Apps {
    pub const fn new() -> Self {
        Self {
            lines: [Text::new(); LINES],
            used: 0,
            input: Text::new(),
            notes: Text::new(),
        }
    }

    pub fn print(&mut self, args: core::fmt::Arguments) {
        if self.used == LINES {
            self.lines.rotate_left(1);
            self.used -= 1;
        }
        self.lines[self.used].set(args);
        self.used += 1;
    }
}

/// A switch and its label; returns nothing, the click zone is `row`.
fn switch(s: &mut Surface, row: Rect, label: &str, on: bool, accent: u32) {
    s.text(row.x, row.y + 7, label, &BODY, WHITE);
    let track = Rect::new(row.x + row.w - 44, row.y + 5, 44, 24);
    s.rounded(track, 12, if on { accent } else { 0x3a4060 }, 256);
    let knob = if on { track.x + 23 } else { track.x + 3 };
    s.rounded(Rect::new(knob, track.y + 3, 18, 18), 9, WHITE, 256);
}

/// Zones of the settings window, relative to its content.
fn setting_row(body: Rect, i: usize) -> Rect {
    Rect::new(body.x + 24, body.y + 16 + i as i32 * 40, body.w - 48, 34)
}

fn swatch(body: Rect, i: usize) -> Rect {
    Rect::new(body.x + 140 + i as i32 * 44, body.y + 224, 30, 30)
}

fn wallpaper_choice(body: Rect, i: usize, photos: bool) -> Rect {
    let w = (body.w - 48 - 2 * 16) / 3;
    let y = if photos { body.y + 56 } else { body.y + 308 };
    let h = if photos {
        w * 5 / 8
    } else {
        (w * 5 / 8).min(body.y + body.h - y - 12)
    };
    Rect::new(body.x + 24 + i as i32 * (w + 16), y, w, h)
}

impl Shell {
    fn thumbnail(&self, s: &mut Surface, r: Rect, index: usize) {
        self.paint_wallpaper(s, r, index);
        let chosen = index == self.wallpaper;
        s.outline(
            r,
            8,
            if chosen { self.accent() } else { WHITE },
            if chosen { 256 } else { 50 },
        );
        if chosen {
            s.outline(
                Rect::new(r.x - 2, r.y - 2, r.w + 4, r.h + 4),
                10,
                self.accent(),
                256,
            );
        }
    }

    pub fn draw_app(&self, s: &mut Surface, app: usize, body: Rect) {
        let (x, y) = (body.x + 24, body.y + 20);
        match app {
            TERMINAL => {
                s.fill(body, 0x0b0e1a);
                let mut row = body.y + 10;
                let fit = ((body.h - 40) / 18).max(0) as usize;
                for line in &self.apps.lines[self.apps.used.saturating_sub(fit)..self.apps.used] {
                    s.text_to(
                        body.x + 14,
                        row,
                        line.as_str(),
                        &SMALL,
                        0xc9d2f5,
                        body.x + body.w - 8,
                    );
                    row += 18;
                }
                let at = s.text(body.x + 14, row, "lumina> ", &SMALL, CYAN);
                let at = s.text_to(
                    at,
                    row,
                    self.apps.input.as_str(),
                    &SMALL,
                    WHITE,
                    body.x + body.w - 16,
                );
                s.fill(Rect::new(at + 1, row + 1, 7, 15), self.accent());
            }
            NOTES_APP => {
                s.text(
                    x,
                    body.y + 10,
                    "Brouillon en mémoire, perdu à l'extinction (pas encore de disque)",
                    &SMALL,
                    MUTED,
                );
                let (mut cx, mut cy) = (x, body.y + 40);
                let mut utf = [0; 4];
                for c in self.apps.notes.as_str().chars() {
                    let glyph = c.encode_utf8(&mut utf);
                    if c == '\n' || cx + BODY.measure(glyph) > body.x + body.w - 24 {
                        (cx, cy) = (x, cy + 22);
                    }
                    if c != '\n' && cy + 20 < body.y + body.h {
                        cx = s.text(cx, cy, glyph, &BODY, WHITE);
                    }
                }
                if cy + 20 < body.y + body.h {
                    s.fill(Rect::new(cx + 1, cy + 1, 2, 18), self.accent());
                }
            }
            MONITOR => {
                s.text(x, y, "Mémoire libre", &SMALL, MUTED);
                let mut text = Text::<48>::new();
                text.set(format_args!("{} Mio", self.status.free_mib));
                s.text(x, y + 20, text.as_str(), &LARGE, WHITE);
                text.set(format_args!(
                    "Actif depuis {} min {:02} s",
                    self.seconds / 60,
                    self.seconds % 60
                ));
                s.text(x + 240, y + 30, text.as_str(), &BODY, MUTED);
                let graph = Rect::new(x, y + 70, body.w - 48, 110);
                s.rounded(graph, 10, BLACK, 180);
                let top = self.history.iter().copied().max().unwrap_or(1).max(1);
                let n = self.history.len() as i32;
                for (i, &v) in self.history.iter().enumerate() {
                    if v > 0 {
                        let h = (v * 96 / top) as i32;
                        let w = (graph.w - 12) / n;
                        s.brand(
                            Rect::new(
                                graph.x + 6 + i as i32 * w,
                                graph.y + graph.h - 6 - h,
                                w - 2,
                                h,
                            ),
                            2,
                            210,
                        );
                    }
                }
                s.text(x, y + 198, "Fenêtres ouvertes", &BOLD, WHITE);
                let mut row = y + 224;
                for i in 0..self.wm.len() {
                    let Some(w) = self.wm.get(i) else { break };
                    if row + 16 > body.y + body.h {
                        break;
                    }
                    text.set(format_args!(
                        "{}  ·  bureau {}{}",
                        APPS[w.app as usize].name,
                        w.workspace + 1,
                        if w.minimised { "  ·  réduite" } else { "" }
                    ));
                    s.text(x, row, text.as_str(), &SMALL, MUTED);
                    row += 19;
                }
            }
            8 => {
                let rows = [
                    ("Widgets du bureau", self.widgets),
                    ("Animations", self.animations),
                    ("Agrandissement du dock", self.magnify),
                    ("Ne pas déranger", self.quiet),
                    ("Clavier AZERTY belge (sinon QWERTY)", self.keyboard.azerty),
                ];
                for (i, (label, on)) in rows.into_iter().enumerate() {
                    switch(s, setting_row(body, i), label, on, self.accent());
                }
                s.text(x, body.y + 230, "Accent", &BODY, WHITE);
                for (i, &colour) in BRAND.iter().enumerate() {
                    let r = swatch(body, i);
                    s.rounded(r, 15, colour, 256);
                    if i == self.accent {
                        s.outline(Rect::new(r.x - 4, r.y - 4, 38, 38), 19, WHITE, 256);
                    }
                }
                s.text(x, body.y + 280, "Fond d'écran", &BODY, WHITE);
                for i in 0..WALLPAPERS.len() {
                    self.thumbnail(s, wallpaper_choice(body, i, false), i);
                }
            }
            5 => {
                s.text(
                    x,
                    y,
                    "Fonds d'écran intégrés : cliquez pour appliquer",
                    &BODY,
                    MUTED,
                );
                for (i, name) in WALLPAPERS.iter().enumerate() {
                    let r = wallpaper_choice(body, i, true);
                    self.thumbnail(s, r, i);
                    s.centred(r.x + r.w / 2, r.y + r.h + 10, name, &SMALL, WHITE);
                }
            }
            _ => {
                let (title, why) = match app {
                    0 => (
                        "Aucun système de fichiers",
                        "Il faut d'abord un pilote de disque et un système de fichiers.",
                    ),
                    1 => (
                        "Aucun réseau",
                        "Il faut un pilote réseau, TCP/IP et un moteur de rendu web.",
                    ),
                    2 => (
                        "Store indisponible",
                        "Il faut le réseau, le disque et un format de paquet.",
                    ),
                    _ => (
                        "Aucune sortie audio ni vidéo",
                        "Il faut un pilote audio et des décodeurs.",
                    ),
                };
                let (cx, cy) = (body.x + body.w / 2, body.y + body.h / 2);
                s.icon(PLUG_CONNECTED_X, cx - 24, cy - 80, 48, MUTED);
                s.centred(cx, cy - 14, title, &BOLD, WHITE);
                s.centred(cx, cy + 14, why, &SMALL, MUTED);
                s.centred(
                    cx,
                    cy + 36,
                    "Cette application n'est pas encore fonctionnelle.",
                    &SMALL,
                    MUTED,
                );
            }
        }
    }

    pub fn click_app(&mut self, app: usize, body: Rect, x: i32, y: i32) {
        let photos = app == 5;
        if app == 8 {
            let toggles = [
                Action::ToggleWidgets,
                Action::ToggleAnimations,
                Action::ToggleMagnify,
                Action::ToggleQuiet,
                Action::ToggleLayout,
            ];
            for (i, action) in toggles.into_iter().enumerate() {
                if setting_row(body, i).contains(x, y) {
                    self.act(action);
                }
            }
            for i in 0..3 {
                if swatch(body, i).contains(x, y) {
                    self.act(Action::Accent(i));
                }
            }
        }
        if app == 8 || photos {
            for i in 0..WALLPAPERS.len() {
                if wallpaper_choice(body, i, photos).contains(x, y) {
                    self.act(Action::Wallpaper(i));
                }
            }
        }
    }

    pub fn key_app(&mut self, app: usize, key: Key) {
        match (app, key) {
            (NOTES_APP, Key::Char(c)) => self.apps.notes.push(c),
            (NOTES_APP, Key::Enter) => self.apps.notes.push('\n'),
            (NOTES_APP, Key::Backspace) => self.apps.notes.pop(),
            (TERMINAL, Key::Char(c)) => self.apps.input.push(c),
            (TERMINAL, Key::Backspace) => self.apps.input.pop(),
            (TERMINAL, Key::Enter) => {
                let line = self.apps.input;
                self.apps.input.clear();
                self.apps.print(format_args!("lumina> {}", line.as_str()));
                self.command(line.as_str().trim());
            }
            _ => {}
        }
    }

    fn command(&mut self, line: &str) {
        let (name, rest) = line.split_once(' ').unwrap_or((line, ""));
        let status = self.status;
        match name {
            "" => {}
            "help" => {
                self.apps.print(format_args!(
                    "help ver mem date uptime apps open NOM ws 1-3"
                ));
                self.apps
                    .print(format_args!("notify TEXTE  echo TEXTE  clear  shutdown"));
            }
            "ver" => self.apps.print(format_args!(
                "Lumina OS 0.1.0, ABI {}",
                lumina_kernel_core::syscall::ABI_VERSION
            )),
            "mem" => self
                .apps
                .print(format_args!("{} Mio libres", status.free_mib)),
            "date" => self.apps.print(format_args!(
                "{:02}/{:02}/{} {:02}:{:02} UTC",
                status.day, status.month, status.year, status.hour, status.minute
            )),
            "uptime" => {
                let s = self.seconds;
                self.apps
                    .print(format_args!("{} min {:02} s", s / 60, s % 60));
            }
            "echo" => self.apps.print(format_args!("{rest}")),
            "apps" => {
                for app in APPS {
                    self.apps.print(format_args!("  {}", app.name));
                }
            }
            "open" => match APPS.iter().position(|a| starts(a.name, rest)) {
                Some(i) => self.act(Action::Open(i)),
                None => self
                    .apps
                    .print(format_args!("application inconnue : {rest}")),
            },
            "ws" => match rest.parse::<usize>() {
                Ok(n @ 1..=3) => self.act(Action::Workspace(n - 1)),
                _ => self.apps.print(format_args!("ws 1, 2 ou 3")),
            },
            "notify" => {
                self.notify(format_args!("{rest}"));
            }
            "clear" => self.apps.used = 0,
            "shutdown" => self.act(Action::Shutdown),
            _ => self
                .apps
                .print(format_args!("commande inconnue : {name} (help)")),
        }
    }
}

/// Case-insensitive prefix test; an empty prefix matches nothing.
pub fn starts(name: &str, prefix: &str) -> bool {
    let mut chars = name.chars().flat_map(char::to_lowercase);
    !prefix.is_empty()
        && prefix
            .chars()
            .flat_map(char::to_lowercase)
            .all(|p| chars.next() == Some(p))
}
