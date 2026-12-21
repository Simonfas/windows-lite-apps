//! Tiny per-user redirector placed in the Windows Lite Apps install root.
//!
//! When the user enables "Replace built-in Windows apps", the installer sets
//! the per-user exefile handler to:
//!
//!     WindowsLiteRedirect.exe <edition> "%1" %*
//!
//! The relay looks at the requested executable. If it is a genuine built-in
//! Windows executable that has an installed Lite replacement, it starts the
//! Lite app instead; otherwise it starts the original executable unchanged.
//! It waits for the child and returns its exit code so callers that wait on a
//! shell launch keep working. This file is compiled on its own by build.rs so
//! the installer can embed the resulting small executable.

#![windows_subsystem = "windows"]

mod replace_map;

use std::env;
use std::ffi::{c_void, OsStr, OsString};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::null;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

enum LaunchError {
    /// The executable requires elevation (ERROR_ELEVATION_REQUIRED).
    Elevation,
    Failed,
}

fn launch(exe: &Path, args: &[OsString]) -> Result<i32, LaunchError> {
    let mut command = Command::new(exe);
    command.args(args);
    let mut child = command.spawn().map_err(|error| {
        if error.raw_os_error() == Some(740) {
            LaunchError::Elevation
        } else {
            LaunchError::Failed
        }
    })?;
    match child.wait() {
        Ok(status) => Ok(status.code().unwrap_or(0)),
        Err(_) => Ok(0),
    }
}

/// Resolves the Lite executable to use for a requested built-in executable,
/// or None when the target should be started as-is.
fn resolve_lite(
    root: &Path,
    win11: bool,
    target: &Path,
    args: &[OsString],
) -> Option<PathBuf> {
    if target.file_name().is_none() || !replace_map::is_system_location(target) {
        return None;
    }
    let name = target.file_name()?.to_string_lossy().to_ascii_lowercase();
    let replacement = replace_map::find_replacement(&name)?;
    if name == "explorer.exe" && !replace_map::explorer_arguments_supported(args) {
        return None;
    }
    for candidate in replacement.candidates(win11) {
        let path = replace_map::join_relative(root, candidate);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn run(root: &Path) -> i32 {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    if args.len() < 2 {
        return 2;
    }
    let win11 = match args[0].to_str() {
        Some("10") => false,
        Some("11") => true,
        _ => return 2,
    };
    let target = PathBuf::from(&args[1]);
    let extra = &args[2..];

    if let Some(lite) = resolve_lite(root, win11, &target, extra) {
        match launch(&lite, extra) {
            Ok(code) => return code,
            Err(LaunchError::Elevation) => return run_elevated(&lite, extra),
            // If the Lite executable could not be started for another reason,
            // fall back to the original application so launching still works.
            Err(LaunchError::Failed) => {}
        }
    }

    match launch(&target, extra) {
        Ok(code) => code,
        Err(LaunchError::Elevation) => run_elevated(&target, extra),
        Err(LaunchError::Failed) => 1,
    }
}

/// When the installer removed the redirector while this process was still
/// running (because a program launched through it was still open), it leaves
/// a marker file. Once every redirector instance has exited, a hidden command
/// removes the executable and the now-unneeded install root.
fn schedule_cleanup_if_requested(root: &Path) {
    let marker = root.join(replace_map::RELAY_MARKER_FILE);
    if !marker.is_file() {
        return;
    }
    let relay_text = root
        .join(replace_map::RELAY_FILE)
        .to_string_lossy()
        .replace('"', "");
    let marker_text = marker.to_string_lossy().replace('"', "");
    let root_text = root.to_string_lossy().replace('"', "");
    let command = format!(
        "ping -n 2 127.0.0.1 >NUL & del /F /Q \"{relay_text}\" 2>NUL & if not exist \"{relay_text}\" (del /F /Q \"{marker_text}\" 2>NUL & rmdir \"{root_text}\" 2>NUL)"
    );
    let _ = Command::new("cmd.exe")
        .raw_arg(format!("/D /S /C \"{command}\""))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn main() {
    let Ok(current_exe) = env::current_exe() else {
        std::process::exit(1);
    };
    let Some(root) = current_exe.parent().map(Path::to_path_buf) else {
        std::process::exit(1);
    };
    let code = run(&root);
    schedule_cleanup_if_requested(&root);
    std::process::exit(code);
}

// ---------------------------------------------------------------------------
// Elevation fallback
// ---------------------------------------------------------------------------

const SW_SHOWNORMAL: i32 = 1;
const SEE_MASK_NOCLOSEPROCESS: u32 = 0x0000_0040;
const SEE_MASK_NOASYNC: u32 = 0x0000_0100;
const INFINITE: u32 = 0xFFFF_FFFF;
const ERROR_CANCELLED: u32 = 1223;

#[repr(C)]
struct ShellExecuteInfoW {
    cb_size: u32,
    f_mask: u32,
    hwnd: *mut c_void,
    lp_verb: *const u16,
    lp_file: *const u16,
    lp_parameters: *const u16,
    lp_directory: *const u16,
    n_show: i32,
    h_inst_app: *mut c_void,
    lp_id_list: *mut c_void,
    lp_class: *const u16,
    hkey_class: usize,
    dw_hot_key: u32,
    h_icon_or_monitor: *mut c_void,
    h_process: *mut c_void,
}

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
    fn GetExitCodeProcess(handle: *mut c_void, code: *mut u32) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Quotes one argument using the CommandLineToArgvW conventions.
fn quote_argument(argument: &OsStr) -> Vec<u16> {
    let units: Vec<u16> = argument.encode_wide().collect();
    let needs_quotes = units.is_empty()
        || units
            .iter()
            .any(|&unit| unit == b' ' as u16 || unit == b'\t' as u16 || unit == b'"' as u16);
    if !needs_quotes {
        return units;
    }

    let mut quoted = vec![b'"' as u16];
    let mut backslashes = 0usize;
    for &unit in &units {
        if unit == b'\\' as u16 {
            backslashes += 1;
        } else if unit == b'"' as u16 {
            quoted.extend(std::iter::repeat(b'\\' as u16).take(backslashes * 2 + 1));
            quoted.push(unit);
            backslashes = 0;
        } else {
            quoted.extend(std::iter::repeat(b'\\' as u16).take(backslashes));
            quoted.push(unit);
            backslashes = 0;
        }
    }
    quoted.extend(std::iter::repeat(b'\\' as u16).take(backslashes * 2));
    quoted.push(b'"' as u16);
    quoted
}

fn parameter_line(args: &[OsString]) -> Vec<u16> {
    let mut line: Vec<u16> = Vec::new();
    for (index, argument) in args.iter().enumerate() {
        if index > 0 {
            line.push(b' ' as u16);
        }
        line.extend(quote_argument(argument));
    }
    line.push(0);
    line
}

/// Starts an executable that requires elevation through the shell's `runas`
/// verb. The HKCU exefile override only replaces the `open` verb, so this
/// bypasses the relay and does not recurse.
fn run_elevated(exe: &Path, args: &[OsString]) -> i32 {
    let verb = wide("runas");
    let file = wide(&exe.to_string_lossy());
    let parameters = if args.is_empty() {
        None
    } else {
        Some(parameter_line(args))
    };
    let mut info = ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        hwnd: std::ptr::null_mut(),
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: parameters.as_ref().map_or(null(), |value| value.as_ptr()),
        lp_directory: null(),
        n_show: SW_SHOWNORMAL,
        h_inst_app: std::ptr::null_mut(),
        lp_id_list: std::ptr::null_mut(),
        lp_class: null(),
        hkey_class: 0,
        dw_hot_key: 0,
        h_icon_or_monitor: std::ptr::null_mut(),
        h_process: std::ptr::null_mut(),
    };
    let ok = unsafe { ShellExecuteExW(&mut info) };
    if ok == 0 {
        return if std::io::Error::last_os_error().raw_os_error() == Some(ERROR_CANCELLED as i32) {
            0
        } else {
            1
        };
    }
    if info.h_process.is_null() {
        return 0;
    }
    let mut code = 0u32;
    unsafe {
        WaitForSingleObject(info.h_process, INFINITE);
        GetExitCodeProcess(info.h_process, &mut code);
        CloseHandle(info.h_process);
    }
    code as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn shell_execute_info_matches_the_windows_x64_layout() {
        assert_eq!(std::mem::size_of::<ShellExecuteInfoW>(), 112);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, f_mask), 4);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, hwnd), 8);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, lp_verb), 16);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, lp_file), 24);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, lp_parameters), 32);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, lp_directory), 40);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, n_show), 48);
        assert_eq!(std::mem::offset_of!(ShellExecuteInfoW, h_process), 104);
    }

    #[test]
    fn arguments_are_quoted_for_the_shell() {
        assert_eq!(quote_argument(OsStr::new("plain")), units("plain"));
        assert_eq!(quote_argument(OsStr::new("two words")), units("\"two words\""));
        assert_eq!(quote_argument(OsStr::new("")), units("\"\""));
        assert_eq!(quote_argument(OsStr::new(r#"a"b"#)), units(r#""a\"b""#));
        assert_eq!(
            quote_argument(OsStr::new(r"C:\path with space\")),
            units(r#""C:\path with space\\""#)
        );
        let line = parameter_line(&[OsString::from("one"), OsString::from("two words")]);
        let expected: Vec<u16> = units("one \"two words\"").into_iter().chain(Some(0)).collect();
        assert_eq!(line, expected);
    }
}
