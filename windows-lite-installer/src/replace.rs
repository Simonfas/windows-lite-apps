//! Optional per-user replacement of the built-in Windows apps.
//!
//! Windows ignores `Debugger` entries under the per-user Image File Execution
//! Options, so without administrator rights the replacement is implemented by
//! pointing the current user's `exefile` handler at a tiny relay executable in
//! the install root. Launches of executables through the shell (shortcuts,
//! Explorer, Run, Start-Process) then pass through the relay, which opens the
//! matching Lite app when one is installed and the target is a genuine
//! built-in Windows executable. Direct CreateProcess calls from a console and
//! package/UWP activations do not use this handler and are not affected.

use crate::apps::Edition;
use crate::install::Locations;
use crate::registry;
use crate::replace_map;
use std::fs;
use std::path::{Path, PathBuf};

pub const RELAY_FILE: &str = replace_map::RELAY_FILE;

const STATE_KEY: &str = r"Software\WindowsLiteApps\Replace";
const PREFERENCE_VALUE: &str = "Enabled";
const EXEFILE_KEY: &str = r"Software\Classes\exefile";
const EXEFILE_COMMAND_KEY: &str = r"Software\Classes\exefile\shell\open\command";

mod generated {
    include!(concat!(env!("OUT_DIR"), "/redirect_payload.rs"));
}

/// Result of applying the current preference to the installed applications.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplaceState {
    /// The user has not enabled built-in app replacement.
    Disabled,
    /// Replacement is enabled but no supported Lite app is installed yet.
    Pending,
    /// The per-user exefile handler currently points at the relay.
    Active,
}

pub fn relay_path(loc: &Locations) -> PathBuf {
    loc.root.join(RELAY_FILE)
}

/// Whether the saved preference for built-in app replacement is enabled.
/// This is independent of whether any replaceable app is currently installed.
pub fn preference_enabled() -> bool {
    registry::read_hkcu_dword(STATE_KEY, PREFERENCE_VALUE).unwrap_or(0) != 0
}

/// Saves the replacement preference without touching the exefile handler.
pub fn set_preference(enabled: bool) -> Result<(), String> {
    registry::write_hkcu_dword(STATE_KEY, PREFERENCE_VALUE, u32::from(enabled))
        .map_err(|error| format!("Could not save the replacement setting: {error}"))
}

/// The command stored in the current user's exefile handler.
pub fn relay_command(loc: &Locations, edition: Edition) -> String {
    format!(
        "\"{}\" {} \"%1\" %*",
        relay_path(loc).display(),
        edition.key()
    )
}

fn command_is_ours(command: &str, relay: &Path) -> bool {
    let command = command.trim().to_ascii_lowercase();
    let prefix = format!("\"{}\" ", relay.display()).to_ascii_lowercase();
    command.starts_with(&prefix)
}

/// True when at least one Lite app with a built-in counterpart is installed.
pub fn any_replaceable_installed(loc: &Locations) -> bool {
    replace_map::REPLACEMENTS.iter().any(|entry| {
        entry
            .win10
            .iter()
            .chain(entry.win11.iter())
            .any(|relative| replace_map::join_relative(&loc.root, relative).is_file())
    })
}

fn marker_path(loc: &Locations) -> PathBuf {
    loc.root.join(replace_map::RELAY_MARKER_FILE)
}

fn ensure_relay(loc: &Locations) -> Result<(), String> {
    let relay = relay_path(loc);
    // Enabling replacement cancels any pending self-removal requested while a
    // previous redirector instance was still in use.
    let _ = fs::remove_file(marker_path(loc));
    if fs::read(&relay).is_ok_and(|existing| existing == generated::RELAY_EXE) {
        return Ok(());
    }
    if let Some(parent) = relay.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create {}: {error}", parent.display()))?;
    }
    let temporary = relay.with_extension("tmp");
    fs::write(&temporary, generated::RELAY_EXE)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    match fs::rename(&temporary, &relay) {
        Ok(()) => Ok(()),
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            if relay.is_file() {
                // A running redirector cannot be replaced while it is in use.
                // Keep the existing copy; it provides the same mapping.
                Ok(())
            } else {
                Err(format!("Could not write {}: {error}", relay.display()))
            }
        }
    }
}

/// Removes the redirector, or asks the running copy to remove itself once the
/// last program launched through it has exited.
fn remove_relay(loc: &Locations) {
    let relay = relay_path(loc);
    let _ = fs::remove_file(marker_path(loc));
    match fs::remove_file(&relay) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(_) if relay.is_file() => {
            let _ = fs::write(marker_path(loc), b"");
        }
        Err(_) => {}
    }
}

fn remove_empty_exefile_keys() {
    for key in [
        EXEFILE_COMMAND_KEY,
        r"Software\Classes\exefile\shell\open",
        r"Software\Classes\exefile\shell",
        EXEFILE_KEY,
    ] {
        let _ = registry::delete_hkcu_key_if_empty(key);
    }
}

/// Removes the exefile handler if it is still the one created by this
/// installer. A handler set by another program is left untouched.
fn remove_override_if_ours(loc: &Locations) {
    let relay = relay_path(loc);
    if let Some(command) = registry::read_hkcu_string(EXEFILE_COMMAND_KEY, "") {
        if command_is_ours(&command, &relay) {
            let _ = registry::delete_hkcu_value(EXEFILE_COMMAND_KEY, "");
            remove_empty_exefile_keys();
        }
    }
    remove_relay(loc);
}

/// Applies the saved preference to the current installation. When replacement
/// is enabled and a supported Lite app is installed, the per-user exefile
/// handler is pointed at the relay; otherwise it is restored to the Windows
/// default.
pub fn sync(loc: &Locations, edition: Edition) -> Result<ReplaceState, String> {
    let enabled = preference_enabled();
    let any_installed = any_replaceable_installed(loc);
    let relay = relay_path(loc);

    if !enabled || !any_installed {
        remove_override_if_ours(loc);
        return Ok(if enabled {
            ReplaceState::Pending
        } else {
            ReplaceState::Disabled
        });
    }

    let existing = registry::read_hkcu_string(EXEFILE_COMMAND_KEY, "")
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if let Some(command) = existing.as_deref() {
        if !command_is_ours(command, &relay) {
            remove_relay(loc);
            return Err(format!(
                "Another program has already changed how Windows opens executable files for this user (HKCU\\{EXEFILE_COMMAND_KEY} is '{command}'). Built-in app replacement was not enabled."
            ));
        }
    }

    ensure_relay(loc)?;
    let desired = relay_command(loc, edition);
    if existing.as_deref() != Some(desired.as_str()) {
        registry::write_hkcu_string(EXEFILE_COMMAND_KEY, "", &desired)
            .map_err(|error| format!("Could not set the per-user exefile handler: {error}"))?;
    }
    Ok(ReplaceState::Active)
}

/// Restores the original handler, removes the relay and forgets the saved
/// preference. Used when the last app from both editions has been uninstalled.
pub fn reset_for_uninstall(loc: &Locations) {
    remove_override_if_ours(loc);
    let _ = registry::delete_hkcu_tree(STATE_KEY);
    let _ = registry::delete_hkcu_key_if_empty(r"Software\WindowsLiteApps");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{APPS, Edition};
    use std::path::PathBuf;

    fn fake_locations() -> Locations {
        Locations {
            root: PathBuf::from(r"C:\Users\Test\AppData\Local\Programs\WindowsLiteApps"),
            programs: PathBuf::from(
                r"C:\Users\Test\AppData\Roaming\Microsoft\Windows\Start Menu\Programs",
            ),
            desktop: PathBuf::from(r"C:\Users\Test\Desktop"),
            documents: PathBuf::from(r"C:\Users\Test\Documents"),
            source_override: None,
        }
    }

    #[test]
    fn relay_command_targets_the_relay_in_the_install_root() {
        let loc = fake_locations();
        let win10 = relay_command(&loc, Edition::Win10);
        assert_eq!(
            win10,
            r#""C:\Users\Test\AppData\Local\Programs\WindowsLiteApps\WindowsLiteRedirect.exe" 10 "%1" %*"#
        );
        let win11 = relay_command(&loc, Edition::Win11);
        assert!(win11.contains(r#"\WindowsLiteRedirect.exe" 11 "%1" %*"#));
        let relay = relay_path(&loc);
        assert!(command_is_ours(&win10, &relay));
        assert!(command_is_ours(&win11, &relay));
        assert!(command_is_ours(&win10.to_uppercase(), &relay));
        assert!(!command_is_ours(r#""C:\Other\redirect.exe" 11 "%1" %*"#, &relay));
        assert!(!command_is_ours(r#""C:\Users\Test\AppData\Local\Programs\WindowsLiteApps\WindowsLiteRedirect.exe.bak" 11 "%1" %*"#, &relay));
    }

    #[test]
    fn every_lite_app_has_a_built_in_counterpart() {
        for app in APPS {
            // Media Player Lite replaces no built-in app, so it has no mapping.
            if app.id == crate::apps::MEDIA_PLAYER_ID {
                continue;
            }
            let relative = format!("{}/{}", app.folder, app.exe);
            let mapped = replace_map::REPLACEMENTS.iter().any(|entry| {
                entry
                    .win10
                    .iter()
                    .chain(entry.win11.iter())
                    .any(|candidate| *candidate == relative)
            });
            assert!(mapped, "{} has no replacement mapping", app.id);
        }
    }

    #[test]
    fn generated_relay_looks_like_a_small_windows_executable() {
        assert!(generated::RELAY_EXE.len() > 4_096);
        assert!(generated::RELAY_EXE.len() < 1_000_000);
        assert_eq!(&generated::RELAY_EXE[..2], b"MZ");
    }
}
