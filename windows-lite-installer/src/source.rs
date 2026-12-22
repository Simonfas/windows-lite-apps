use crate::win;
use std::ffi::c_void;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::ptr::{null, null_mut};
use std::time::{SystemTime, UNIX_EPOCH};

pub const REPO_URL: &str = "https://github.com/Simonfas/windows-lite-apps/tree/main";
pub const REPO_ARCHIVE_URL: &str =
    "https://codeload.github.com/Simonfas/windows-lite-apps/zip/refs/heads/main";

const MAX_DOWNLOAD_BYTES: usize = 64 * 1024 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

type HINTERNET = *mut c_void;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        proxy_bypass: *const u16,
        flags: u32,
    ) -> HINTERNET;
    fn WinHttpConnect(
        session: HINTERNET,
        server: *const u16,
        port: u16,
        reserved: u32,
    ) -> HINTERNET;
    fn WinHttpOpenRequest(
        connect: HINTERNET,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referrer: *const u16,
        accept_types: *const *const u16,
        flags: u32,
    ) -> HINTERNET;
    fn WinHttpSendRequest(
        request: HINTERNET,
        headers: *const u16,
        headers_len: u32,
        optional: *mut c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(request: HINTERNET, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        request: HINTERNET,
        info_level: u32,
        name: *const u16,
        buffer: *mut c_void,
        buffer_len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(request: HINTERNET, bytes_available: *mut u32) -> i32;
    fn WinHttpReadData(
        request: HINTERNET,
        buffer: *mut c_void,
        bytes_to_read: u32,
        bytes_read: *mut u32,
    ) -> i32;
    fn WinHttpSetTimeouts(
        handle: HINTERNET,
        resolve_timeout: i32,
        connect_timeout: i32,
        send_timeout: i32,
        receive_timeout: i32,
    ) -> i32;
    fn WinHttpSetOption(
        handle: HINTERNET,
        option: u32,
        buffer: *mut c_void,
        buffer_len: u32,
    ) -> i32;
    fn WinHttpCloseHandle(handle: HINTERNET) -> i32;
}

const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
const WINHTTP_ACCESS_TYPE_DEFAULT_PROXY: u32 = 0;
const WINHTTP_OPTION_SECURE_PROTOCOLS: u32 = 84;
const WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2: u32 = 0x0000_0800;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;

struct InternetHandle(HINTERNET);

impl Drop for InternetHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                WinHttpCloseHandle(self.0);
            }
        }
    }
}

struct TempDir(PathBuf);

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SourceSummary {
    pub files: usize,
    pub bytes: u64,
}

fn winhttp_error(what: &str) -> String {
    format!("{what} (Windows error {}).", win::last_error())
}

/// Downloads a file over HTTPS using WinHTTP, honouring the system proxy.
pub(crate) fn https_get(host: &str, path: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    let agent = win::wide("WindowsLiteInstaller/1.0");
    let mut session_raw = unsafe {
        WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        )
    };
    if session_raw.is_null() {
        session_raw = unsafe {
            WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                null(),
                null(),
                0,
            )
        };
    }
    if session_raw.is_null() {
        return Err(winhttp_error("Could not initialize WinHTTP"));
    }
    let session = InternetHandle(session_raw);

    unsafe {
        WinHttpSetTimeouts(session.0, 8_000, 8_000, 10_000, 20_000);
        let mut protocols = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2;
        WinHttpSetOption(
            session.0,
            WINHTTP_OPTION_SECURE_PROTOCOLS,
            &mut protocols as *mut u32 as *mut c_void,
            4,
        );
    }

    let host_wide = win::wide(host);
    let connect_raw = unsafe { WinHttpConnect(session.0, host_wide.as_ptr(), 443, 0) };
    if connect_raw.is_null() {
        return Err(winhttp_error(&format!("Could not connect to {host}")));
    }
    let connect = InternetHandle(connect_raw);

    let verb = win::wide("GET");
    let object = win::wide(path);
    let request_raw = unsafe {
        WinHttpOpenRequest(
            connect.0,
            verb.as_ptr(),
            object.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        )
    };
    if request_raw.is_null() {
        return Err(winhttp_error(&format!("Could not create the request to {host}")));
    }
    let request = InternetHandle(request_raw);

    if unsafe { WinHttpSendRequest(request.0, null(), 0, null_mut(), 0, 0, 0) } == 0 {
        return Err(winhttp_error(&format!("Could not send the request to {host}")));
    }
    if unsafe { WinHttpReceiveResponse(request.0, null_mut()) } == 0 {
        return Err(winhttp_error(&format!("Could not receive the response from {host}")));
    }

    let mut status: u32 = 0;
    let mut status_len: u32 = 4;
    let status_ok = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            &mut status as *mut u32 as *mut c_void,
            &mut status_len,
            null_mut(),
        )
    };
    if status_ok == 0 {
        return Err(winhttp_error(&format!("Could not read the HTTP status from {host}")));
    }
    if status != 200 {
        return Err(format!("{host} returned HTTP status {status} for {path}."));
    }

    let mut data = Vec::new();
    let mut buffer = [0u8; 32 * 1024];
    loop {
        let mut available: u32 = 0;
        if unsafe { WinHttpQueryDataAvailable(request.0, &mut available) } == 0 {
            return Err(winhttp_error(&format!("Could not read the download from {host}")));
        }
        if available == 0 {
            break;
        }
        let to_read = (available as usize).min(buffer.len()) as u32;
        let mut read: u32 = 0;
        if unsafe {
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr() as *mut c_void,
                to_read,
                &mut read,
            )
        } == 0
        {
            return Err(winhttp_error(&format!("Could not read the download from {host}")));
        }
        if read == 0 {
            break;
        }
        if data.len() + read as usize > max_bytes {
            return Err(format!(
                "The download from {host} is larger than {} MiB and was not saved.",
                max_bytes / (1024 * 1024)
            ));
        }
        data.extend_from_slice(&buffer[..read as usize]);
    }

    if data.is_empty() {
        return Err(format!("{host} returned an empty file."));
    }
    Ok(data)
}

fn download_archive() -> Result<Vec<u8>, String> {
    https_get(
        "codeload.github.com",
        "/Simonfas/windows-lite-apps/zip/refs/heads/main",
        MAX_DOWNLOAD_BYTES,
    )
}

fn ps_quote(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

/// Extracts the downloaded ZIP archive. Windows 10 and 11 include bsdtar; the
/// PowerShell Expand-Archive cmdlet is used as a fallback on systems where
/// tar.exe is unavailable or fails.
pub(crate) fn extract_archive(zip: &Path, destination: &Path) -> Result<(), String> {
    let tar = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
        .join("System32")
        .join("tar.exe");

    let tar_note = if tar.is_file() {
        match Command::new(&tar)
            .arg("-xf")
            .arg(zip)
            .arg("-C")
            .arg(destination)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
        {
            Ok(status) if status.success() => return Ok(()),
            Ok(status) => format!("tar.exe exited with {status}"),
            Err(error) => format!("tar.exe could not be started: {error}"),
        }
    } else {
        "tar.exe was not found".into()
    };

    let _ = fs::remove_dir_all(destination);
    fs::create_dir_all(destination)
        .map_err(|e| format!("Could not create {}: {e}", destination.display()))?;
    let script = format!(
        "$ErrorActionPreference='Stop'; Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        ps_quote(zip),
        ps_quote(destination)
    );
    match Command::new("powershell.exe")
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
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .status()
    {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!(
            "Could not extract the archive ({tar_note}; PowerShell exited with {status})."
        )),
        Err(error) => Err(format!(
            "Could not extract the archive ({tar_note}; PowerShell could not be started: {error})."
        )),
    }
}

fn find_extracted_root(destination: &Path) -> Result<PathBuf, String> {
    let mut directories = Vec::new();
    let entries = fs::read_dir(destination)
        .map_err(|e| format!("Could not read {}: {e}", destination.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            directories.push(path);
        }
    }
    if directories.len() == 1 {
        return Ok(directories.remove(0));
    }
    Err(format!(
        "The GitHub archive did not contain the expected top-level project folder ({} directories found).",
        directories.len()
    ))
}

/// Maps repository folder names to the project layout used in the main folder.
/// Notepad Lite 10 keeps its NotepadLite10 folder name, Task Manager for
/// Windows 11 is always called taskmanager, and any accidental AppBench folder
/// is skipped.
pub fn mapped_top_level(name: &str) -> Option<String> {
    if name.eq_ignore_ascii_case("appbench") {
        return None;
    }
    if name.eq_ignore_ascii_case("notepad-10") {
        return Some("NotepadLite10".to_owned());
    }
    if name.eq_ignore_ascii_case("taskmanager") || name.eq_ignore_ascii_case("taskmanager-11") {
        return Some("taskmanager".to_owned());
    }
    Some(name.to_owned())
}

fn copy_tree(
    source: &Path,
    destination: &Path,
    top_level: bool,
    summary: &mut SourceSummary,
) -> Result<(), String> {
    let mut entries: Vec<_> = fs::read_dir(source)
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?
        .collect::<Result<_, _>>()
        .map_err(|e| format!("Could not read {}: {e}", source.display()))?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let file_type = entry
            .file_type()
            .map_err(|e| format!("Could not inspect {}: {e}", entry.path().display()))?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let destination_path = if top_level {
            let Some(mapped) = mapped_top_level(&name) else {
                continue;
            };
            destination.join(mapped)
        } else {
            destination.join(name.as_ref())
        };

        if file_type.is_dir() {
            fs::create_dir_all(&destination_path).map_err(|e| {
                format!("Could not create {}: {e}", destination_path.display())
            })?;
            copy_tree(&entry.path(), &destination_path, false, summary)?;
        } else if file_type.is_file() {
            if let Some(parent) = destination_path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
            }
            let bytes = fs::copy(entry.path(), &destination_path).map_err(|e| {
                format!(
                    "Could not write {}: {e}",
                    destination_path.display()
                )
            })?;
            summary.files += 1;
            summary.bytes += bytes;
        }
    }
    Ok(())
}

/// Downloads the latest main branch from GitHub and merges it into the main
/// source folder. Existing files are overwritten with the latest versions;
/// unrelated files (such as Cargo.lock or build output) are left alone.
pub fn download_source(target_root: &Path) -> Result<SourceSummary, String> {
    let archive = download_archive()?;

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let staging = std::env::temp_dir().join(format!(
        "windows-lite-installer-source-{}-{nonce}",
        std::process::id()
    ));
    fs::create_dir_all(&staging)
        .map_err(|e| format!("Could not create {}: {e}", staging.display()))?;
    let _staging = TempDir(staging.clone());

    let zip_path = staging.join("windows-lite-apps-main.zip");
    fs::write(&zip_path, &archive)
        .map_err(|e| format!("Could not write {}: {e}", zip_path.display()))?;

    let extract_dir = staging.join("extracted");
    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Could not create {}: {e}", extract_dir.display()))?;
    extract_archive(&zip_path, &extract_dir)?;

    let repository_root = find_extracted_root(&extract_dir)?;
    fs::create_dir_all(target_root)
        .map_err(|e| format!("Could not create {}: {e}", target_root.display()))?;

    let mut summary = SourceSummary { files: 0, bytes: 0 };
    copy_tree(&repository_root, target_root, true, &mut summary)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unique_temp_dir(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!(
            "windows-lite-installer-{name}-{}-{nonce}",
            std::process::id()
        ))
    }

    #[test]
    fn repository_folders_map_to_the_main_folder_layout() {
        assert_eq!(mapped_top_level("calculator").as_deref(), Some("calculator"));
        assert_eq!(
            mapped_top_level("notepad-10").as_deref(),
            Some("NotepadLite10")
        );
        assert_eq!(
            mapped_top_level("taskmanager").as_deref(),
            Some("taskmanager")
        );
        assert_eq!(
            mapped_top_level("taskmanager-11").as_deref(),
            Some("taskmanager")
        );
        assert_eq!(mapped_top_level("appbench"), None);
        assert_eq!(
            mapped_top_level("README.md").as_deref(),
            Some("README.md")
        );
    }

    #[test]
    fn source_tree_is_copied_with_layout_mapping() {
        let root = unique_temp_dir("source-tree");
        let repository = root.join("repository");
        let target = root.join("target");
        fs::create_dir_all(repository.join("notepad-10").join("src")).unwrap();
        fs::create_dir_all(repository.join("taskmanager").join("src")).unwrap();
        fs::create_dir_all(repository.join("calculator")).unwrap();
        fs::create_dir_all(repository.join("appbench")).unwrap();
        fs::write(repository.join("README.md"), b"readme").unwrap();
        fs::write(
            repository.join("notepad-10").join("src").join("main.rs"),
            b"notepad10",
        )
        .unwrap();
        fs::write(
            repository.join("taskmanager").join("src").join("main.rs"),
            b"taskmanager",
        )
        .unwrap();
        fs::write(
            repository.join("calculator").join("Cargo.toml"),
            b"calculator",
        )
        .unwrap();
        fs::write(repository.join("appbench").join("ignored.txt"), b"ignored").unwrap();
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("existing.txt"), b"keep").unwrap();

        let mut summary = SourceSummary { files: 0, bytes: 0 };
        copy_tree(&repository, &target, true, &mut summary).unwrap();

        assert!(target.join("README.md").is_file());
        assert!(target
            .join("NotepadLite10")
            .join("src")
            .join("main.rs")
            .is_file());
        assert!(target
            .join("taskmanager")
            .join("src")
            .join("main.rs")
            .is_file());
        assert!(target.join("calculator").join("Cargo.toml").is_file());
        assert!(!target.join("appbench").exists());
        assert!(!target.join("notepad-10").exists());
        assert_eq!(fs::read(target.join("existing.txt")).unwrap(), b"keep");
        assert_eq!(summary.files, 4);
        assert!(summary.bytes > 0);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    #[ignore = "requires network access to GitHub"]
    fn downloads_the_latest_main_branch() {
        let root = unique_temp_dir("live-download");
        let target = root.join("windows-lite-apps");
        let summary = download_source(&target).expect("download from GitHub");

        assert!(summary.files >= 11, "unexpectedly few files: {}", summary.files);
        assert!(summary.bytes > 100_000, "unexpectedly small archive: {}", summary.bytes);

        let mut top: Vec<String> = fs::read_dir(&target)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        top.sort();
        for expected in [
            "NotepadLite10",
            "README.md",
            "SnippingTool",
            "calculator",
            "fileexplorer",
            "notepad",
            "paint",
            "photoviewer",
            "stickynotes",
            "taskmanager",
            "taskmanager-10",
            "time",
        ] {
            assert!(
                top.iter().any(|name| name == expected),
                "missing {expected}; found {top:?}"
            );
        }
        assert!(!top.iter().any(|name| name == "notepad-10" || name == "taskmanager-11"));
        assert!(!top.iter().any(|name| name.eq_ignore_ascii_case("appbench")));
        assert!(target.join("NotepadLite10").join("Cargo.toml").is_file());
        assert!(target.join("taskmanager").join("Cargo.toml").is_file());
        assert!(target.join("README.md").is_file());

        let _ = fs::remove_dir_all(&root);
    }
}
