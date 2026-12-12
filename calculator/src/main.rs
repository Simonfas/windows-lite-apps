#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(any(windows, test))]
mod math;
#[cfg(any(windows, test))]
mod model;
#[cfg(any(windows, test))]
mod settings;
#[cfg(windows)]
mod native;
#[cfg(windows)]
fn main() { native::run(); }
#[cfg(not(windows))]
fn main() { eprintln!("Calculator is a native Windows application."); }
