#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[allow(dead_code)]
mod core;
#[cfg(windows)]
mod native;
#[cfg(windows)]
fn main() { native::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("Notepad Lite 10 requires Windows."); }
