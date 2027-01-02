//! The display server, in layers: `gfx` draws, `shell` composes the desktop and routes
//! input to the window manager (`lumina_wm`), `apps` fills the windows.
pub mod apps;
#[rustfmt::skip]
pub mod assets;
pub mod gfx;
pub mod shell;
