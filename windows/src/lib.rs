//! KothaType (Rust) for Windows: system-wide Bangla/English voice
//! typing. Hidden in the system tray, Ctrl+Alt+Space to dictate into
//! whatever text field is focused, in any app.
//!
//! Phone version stays Kotlin (Android IME requires it); PC version
//! is Rust. Developer: surjolive (https://github.com/surjolive)

pub mod audio;
pub mod history;
pub mod launcher;
pub mod pipeline;
pub mod recognizer;
pub mod settings;
pub mod text;
pub mod translator;
pub mod updater;

#[cfg(windows)]
pub mod win;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const DEVELOPER: &str = "surjolive (https://github.com/surjolive)";
