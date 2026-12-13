#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
#![allow(clippy::too_many_arguments)]
mod model;
#[cfg(windows)] mod win;
#[cfg(windows)] mod shell;
#[cfg(windows)] mod theme;
#[cfg(windows)] mod frame;
#[cfg(windows)] mod app;
#[cfg(windows)] mod scrollbar;
#[cfg(windows)] mod drives;
#[cfg(windows)] fn main(){unsafe{app::run();}}
#[cfg(not(windows))] fn main(){eprintln!("File Explorer Lite requires Windows 10 or 11.");}
