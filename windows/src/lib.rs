//! KothaType (Rust) for Windows: system-wide Bangla/English/Hindi
//! voice typing. A proper app window (mirroring the phone setup
//! screen) with a big ON/OFF button: ON keeps listening and types
//! everything spoken into whatever text field is focused, in any
//! app, until OFF. F9 toggles ON/OFF anywhere. Closing the window hides
//! it to the system tray.
//!
//! Phone version stays Kotlin (Android IME requires it); PC version
//! is Rust. Developer: SURJO LIVE (https://github.com/surjolive)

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
