#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
#![cfg_attr(not(windows),allow(dead_code))]
mod core;
#[cfg(windows)] mod win;
#[cfg(windows)] mod image;
#[cfg(windows)] mod ui;
#[cfg(windows)] mod recording;
#[cfg(windows)] mod ocr;
#[cfg(windows)] mod app;
#[cfg(windows)] fn main(){unsafe{app::run()}}
#[cfg(not(windows))] fn main(){eprintln!("SnippingToolLite requires Windows 10/11.");}
