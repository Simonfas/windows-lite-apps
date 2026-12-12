#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod canvas;
#[cfg(windows)]
mod win;
#[cfg(windows)]
fn main() { win::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("PaintLite is a native Windows application."); }
