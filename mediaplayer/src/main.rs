#![cfg_attr(all(windows,not(test)),windows_subsystem="windows")]
#![cfg_attr(not(windows),allow(dead_code))]
mod core;
#[cfg(windows)] mod win;
#[cfg(windows)] mod vlc;
#[cfg(windows)] mod ui;
#[cfg(windows)] fn main(){unsafe{ui::run()}}
#[cfg(not(windows))] fn main(){eprintln!("Media Player Lite requires Windows 10/11 x64.");}
