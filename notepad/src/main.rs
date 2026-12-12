#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg_attr(not(feature="classic"), allow(dead_code))]
mod core;
#[cfg(windows)]
mod native;
#[cfg(windows)]
fn main() { native::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("Notepad Native requires Windows."); }
