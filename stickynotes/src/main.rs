#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod core;
#[cfg(windows)] mod win;
#[cfg(windows)] mod icons;
#[cfg(windows)] mod app;
#[cfg(windows)] fn main(){unsafe{app::run();}}
#[cfg(not(windows))] fn main(){eprintln!("StickyNotesLite is a native Windows application.");}
