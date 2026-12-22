//! Installs the official LibVLC runtime used by Media Player Lite. The runtime
//! is about 83 MB, so it is downloaded from videolan.org during installation
//! instead of being embedded in the installer. The archive must match the
//! pinned SHA-256 before anything is copied into the application folder.

use crate::source::{extract_archive, https_get};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

pub const VLC_VERSION: &str = "3.0.24";
pub const VLC_HOST: &str = "download.videolan.org";
pub const VLC_PATH: &str = "/videolan/vlc/3.0.24/win64/vlc-3.0.24-win64.zip";
pub const VLC_SHA256: &str = "FCF30850371AD10C9373CC4F0F4501E7DEE49E3E9AE9F20C72FB2661A1CA6323";

const MAX_VLC_BYTES: usize = 128 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sha256_of(path: &Path) -> Result<String, String> {
    let script = format!(
        "(Get-FileHash -LiteralPath '{}' -Algorithm SHA256).Hash",
        path.to_string_lossy().replace('\'', "''")
    );
    let output = Command::new("powershell.exe")
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &script,
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Could not start PowerShell to check the VLC archive: {e}"))?;
    if !output.status.success() {
        return Err("Could not calculate the SHA-256 of the VLC archive.".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn find_runtime_root(extracted: &Path) -> Result<PathBuf, String> {
    let entries = fs::read_dir(extracted)
        .map_err(|e| format!("Could not read {}: {e}", extracted.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.join("libvlc.dll").is_file() {
            return Ok(path);
        }
    }
    Err(format!("The VLC {VLC_VERSION} archive has an unexpected layout."))
}

fn copy_dir(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|e| format!("Could not create {}: {e}", destination.display()))?;
    let entries = fs::read_dir(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let target = destination.join(entry.file_name());
        if path.is_dir() {
            copy_dir(&path, &target)?;
        } else {
            fs::copy(&path, &target)
                .map_err(|e| format!("Could not write {}: {e}", target.display()))?;
        }
    }
    Ok(())
}

/// Copies the same runtime files that package.ps1 places beside the
/// Media Player Lite executable: the DLLs, plugins, locale, Lua scripts and
/// the license notices.
fn copy_runtime(source: &Path, destination: &Path) -> Result<(), String> {
    fs::create_dir_all(destination)
        .map_err(|e| format!("Could not create {}: {e}", destination.display()))?;
    let entries = fs::read_dir(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let upper = name.to_ascii_uppercase();
        let wanted_file = path.is_file()
            && (upper.ends_with(".DLL")
                || ["COPYING", "LICENSE", "AUTHORS", "THANKS", "NOTICE", "README"]
                    .iter()
                    .any(|prefix| upper.starts_with(prefix)));
        let wanted_dir = path.is_dir() && ["plugins", "locale", "lua"].contains(&name.as_str());
        if wanted_file {
            fs::copy(&path, destination.join(&name))
                .map_err(|e| format!("Could not write {name}: {e}"))?;
        } else if wanted_dir {
            copy_dir(&path, &destination.join(&name))?;
        }
    }
    Ok(())
}

fn is_complete(runtime: &Path) -> bool {
    runtime.join("libvlc.dll").is_file()
        && runtime.join("libvlccore.dll").is_file()
        && runtime.join("plugins").join("codec").is_dir()
}

/// Downloads, verifies and installs LibVLC into `destination`, replacing any
/// earlier runtime there. Nothing is written to `destination` unless the
/// archive passes the SHA-256 check.
pub fn install_runtime(destination: &Path) -> Result<(), String> {
    let bytes = https_get(VLC_HOST, VLC_PATH, MAX_VLC_BYTES)
        .map_err(|error| format!("Could not download VLC {VLC_VERSION}. {error}"))?;

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let staging = std::env::temp_dir().join(format!(
        "windows-lite-installer-vlc-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&staging)
        .map_err(|e| format!("Could not create {}: {e}", staging.display()))?;
    let _staging = TempDir(staging.clone());

    let archive = staging.join("vlc.zip");
    fs::write(&archive, &bytes)
        .map_err(|e| format!("Could not write {}: {e}", archive.display()))?;
    drop(bytes);

    let actual = sha256_of(&archive)?;
    if !actual.eq_ignore_ascii_case(VLC_SHA256) {
        return Err(format!(
            "The downloaded VLC {VLC_VERSION} archive failed its SHA-256 check, so it was not installed."
        ));
    }

    let extracted = staging.join("extracted");
    fs::create_dir_all(&extracted)
        .map_err(|e| format!("Could not create {}: {e}", extracted.display()))?;
    extract_archive(&archive, &extracted)?;
    let source = find_runtime_root(&extracted)?;

    if destination.exists() {
        fs::remove_dir_all(destination).map_err(|e| {
            format!(
                "Could not replace {}: {e}. Close Media Player Lite and try again.",
                destination.display()
            )
        })?;
    }
    copy_runtime(&source, destination)?;
    if !is_complete(destination) {
        return Err(format!("The VLC {VLC_VERSION} runtime is incomplete."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "windows-lite-installer-vlc-test-{name}-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn pinned_hash_is_a_sha256_digest() {
        assert_eq!(VLC_SHA256.len(), 64);
        assert!(VLC_SHA256.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(VLC_PATH.ends_with(&format!("vlc-{VLC_VERSION}-win64.zip")));
    }

    #[test]
    fn runtime_files_are_copied_and_unrelated_files_are_skipped() {
        let root = unique_dir("copy");
        let source = root.join("vlc-3.0.24");
        fs::create_dir_all(source.join("plugins").join("codec")).unwrap();
        fs::create_dir_all(source.join("sdk")).unwrap();
        fs::write(source.join("libvlc.dll"), b"a").unwrap();
        fs::write(source.join("libvlccore.dll"), b"b").unwrap();
        fs::write(source.join("plugins").join("codec").join("x.dll"), b"c").unwrap();
        fs::write(source.join("COPYING.txt"), b"license").unwrap();
        fs::write(source.join("vlc.exe"), b"skip").unwrap();
        fs::write(source.join("sdk").join("skip.h"), b"skip").unwrap();

        assert_eq!(find_runtime_root(&root).unwrap(), source);
        let destination = root.join("out");
        copy_runtime(&source, &destination).unwrap();

        assert!(is_complete(&destination));
        assert!(destination.join("COPYING.txt").is_file());
        assert!(!destination.join("vlc.exe").exists());
        assert!(!destination.join("sdk").exists());

        let _ = fs::remove_dir_all(&root);
    }
}
