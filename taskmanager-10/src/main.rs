#![cfg_attr(all(target_os="windows", not(test)),windows_subsystem="windows")]
#![allow(clippy::too_many_arguments)]
#[cfg(not(target_os="windows"))] fn main(){println!("Task Manager Lite 10 requires Windows 10 or 11.");}
#[cfg(target_os="windows")] mod win;
#[cfg(target_os="windows")] mod data;
#[cfg(target_os="windows")] mod ui;
#[cfg(any(target_os="windows",test))] mod accent;
#[cfg(target_os="windows")] fn main(){unsafe{ui::run()}}
