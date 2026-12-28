//! KothaType (Rust) entry point. Developer: surjolive
//! (https://github.com/surjolive)
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    kothatype_rust::win::run();
}

#[cfg(not(windows))]
fn main() {
    println!(
        "KothaType {} (Rust) is a Windows app. Developer: {}",
        kothatype_rust::VERSION,
        kothatype_rust::DEVELOPER
    );
    println!("Phone version is Kotlin (Android IME). See README.md.");
}
