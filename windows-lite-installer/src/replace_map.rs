//! Mapping between built-in Windows executables and the Windows Lite apps that
//! can replace them. This module is shared by the installer (for status and
//! settings) and by the tiny standalone redirector that the per-user exefile
//! handler launches.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// File name of the redirector in the Windows Lite Apps install root.
pub const RELAY_FILE: &str = "WindowsLiteRedirect.exe";
/// Marker written when the redirector should delete itself after its last
/// running instance exits (for example because the installer removed it while
/// a program launched through it was still running).
pub const RELAY_MARKER_FILE: &str = "WindowsLiteRedirect.remove";

/// One built-in executable name (lowercase) and the Lite executables that can
/// stand in for it. Each list is ordered by preference for the edition; the
/// other edition's variant is kept as a fallback when both are installed.
pub struct Replacement {
    /// Lowercase file name of the built-in Windows executable.
    pub target: &'static str,
    /// Candidate Lite executables for the Windows 10 installer, most
    /// preferred first, relative to the install root with `/` separators.
    pub win10: &'static [&'static str],
    /// Candidate Lite executables for the Windows 11 installer.
    pub win11: &'static [&'static str],
}

impl Replacement {
    pub fn candidates(&self, win11: bool) -> &'static [&'static str] {
        if win11 {
            self.win11
        } else {
            self.win10
        }
    }
}

pub static REPLACEMENTS: &[Replacement] = &[
    Replacement {
        target: "notepad.exe",
        win10: &["NotepadLite10/NotepadLite10.exe", "NotepadLite/NotepadLite.exe"],
        win11: &["NotepadLite/NotepadLite.exe", "NotepadLite10/NotepadLite10.exe"],
    },
    Replacement {
        target: "taskmgr.exe",
        win10: &["TaskManagerLite10/TaskManagerLite10.exe", "TaskManagerLite/TaskManagerLite.exe"],
        win11: &["TaskManagerLite/TaskManagerLite.exe", "TaskManagerLite10/TaskManagerLite10.exe"],
    },
    Replacement {
        target: "calc.exe",
        win10: &["Calculator/Calculator.exe"],
        win11: &["Calculator/Calculator.exe"],
    },
    Replacement {
        target: "win32calc.exe",
        win10: &["Calculator/Calculator.exe"],
        win11: &["Calculator/Calculator.exe"],
    },
    Replacement {
        target: "calculatorapp.exe",
        win10: &["Calculator/Calculator.exe"],
        win11: &["Calculator/Calculator.exe"],
    },
    Replacement {
        target: "mspaint.exe",
        win10: &["PaintLite/PaintLite.exe"],
        win11: &["PaintLite/PaintLite.exe"],
    },
    Replacement {
        target: "snippingtool.exe",
        win10: &["SnippingToolLite/SnippingToolLite.exe"],
        win11: &["SnippingToolLite/SnippingToolLite.exe"],
    },
    Replacement {
        target: "screensketch.exe",
        win10: &["SnippingToolLite/SnippingToolLite.exe"],
        win11: &["SnippingToolLite/SnippingToolLite.exe"],
    },
    Replacement {
        target: "stickynotes.exe",
        win10: &["StickyNotesLite/StickyNotesLite.exe"],
        win11: &["StickyNotesLite/StickyNotesLite.exe"],
    },
    Replacement {
        target: "microsoft.notes.exe",
        win10: &["StickyNotesLite/StickyNotesLite.exe"],
        win11: &["StickyNotesLite/StickyNotesLite.exe"],
    },
    Replacement {
        target: "time.exe",
        win10: &["Time/Time.exe"],
        win11: &["Time/Time.exe"],
    },
    Replacement {
        target: "photos.exe",
        win10: &["PhotoViewerLite/PhotoViewerLite.exe"],
        win11: &["PhotoViewerLite/PhotoViewerLite.exe"],
    },
    Replacement {
        target: "explorer.exe",
        win10: &["FileExplorerLite/FileExplorerLite.exe"],
        win11: &["FileExplorerLite/FileExplorerLite.exe"],
    },
];

/// Looks up a built-in executable name. The comparison is case-insensitive.
pub fn find_replacement(file_name: &str) -> Option<&'static Replacement> {
    REPLACEMENTS
        .iter()
        .find(|entry| entry.target.eq_ignore_ascii_case(file_name))
}

/// Builds a path below the install root from a `/`-separated relative path.
pub fn join_relative(root: &Path, relative: &str) -> PathBuf {
    let mut path = root.to_path_buf();
    for part in relative.split('/') {
        path.push(part);
    }
    path
}

/// True when `text` is strictly inside `directory` (both lowercase and using
/// backslash separators).
fn is_under(text: &str, directory: &str) -> bool {
    let directory = directory.trim_end_matches('\\');
    text.len() > directory.len()
        && text.as_bytes().starts_with(directory.as_bytes())
        && text.as_bytes()[directory.len()] == b'\\'
}

/// Only genuine Windows executables are redirected. A user's own copy of
/// `notepad.exe` or `mspaint.exe` outside the Windows folders is left alone.
pub fn is_system_location(path: &Path) -> bool {
    let text = path.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let text = text.strip_prefix(r"\\?\").unwrap_or(&text);
    let system_root = std::env::var_os("SystemRoot")
        .map(|value| value.to_string_lossy().to_ascii_lowercase())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| r"c:\windows".to_string());

    if is_under(text, &system_root) {
        return true;
    }
    // Packaged Store/UWP executables below WindowsApps, and the per-user
    // WindowsApps execution-alias folder.
    text.contains(r"\windowsapps\")
}

/// File Explorer Lite accepts no argument (opens Home) or one existing folder.
/// Other Explorer command lines such as `/select,...` or `shell:...` are left
/// to the real Explorer.
pub fn explorer_arguments_supported(args: &[OsString]) -> bool {
    if args.is_empty() {
        return true;
    }
    if args.len() != 1 {
        return false;
    }
    let value = args[0].to_string_lossy();
    if value.starts_with('/') || value.starts_with('-') {
        return false;
    }
    if value.to_ascii_lowercase().starts_with("shell:") {
        return false;
    }
    Path::new(&args[0]).is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn replacement_targets_and_candidates_are_well_formed() {
        let mut targets = HashSet::new();
        for entry in REPLACEMENTS {
            assert_eq!(entry.target, entry.target.to_ascii_lowercase());
            assert!(entry.target.ends_with(".exe"));
            assert!(targets.insert(entry.target), "duplicate target {}", entry.target);
            for list in [entry.win10, entry.win11] {
                assert!(!list.is_empty());
                for candidate in list {
                    assert!(candidate.ends_with(".exe"), "not an executable: {candidate}");
                    assert!(!candidate.starts_with('/'));
                    assert!(!candidate.contains('\\'));
                }
            }
        }
    }

    #[test]
    fn edition_specific_apps_prefer_their_own_variant() {
        let notepad = find_replacement("notepad.exe").unwrap();
        assert!(notepad.candidates(true)[0].starts_with("NotepadLite/"));
        assert!(notepad.candidates(false)[0].starts_with("NotepadLite10/"));
        let taskmgr = find_replacement("TASKMGR.EXE").unwrap();
        assert!(taskmgr.candidates(true)[0].starts_with("TaskManagerLite/"));
        assert!(taskmgr.candidates(false)[0].starts_with("TaskManagerLite10/"));
    }

    #[test]
    fn only_windows_folders_are_considered_system_locations() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        assert!(is_system_location(Path::new(&format!(r"{root}\System32\notepad.exe"))));
        assert!(is_system_location(Path::new(&format!(r"{root}\explorer.exe"))));
        assert!(is_system_location(Path::new(
            r"C:\Program Files\WindowsApps\Microsoft.ScreenSketch_1.0_x64__8wekyb3d8bbwe\ScreenSketch.exe"
        )));
        assert!(is_system_location(Path::new(
            r"C:\Users\Test\AppData\Local\Microsoft\WindowsApps\snippingtool.exe"
        )));
        assert!(!is_system_location(Path::new(r"C:\Tools\notepad.exe")));
        assert!(!is_system_location(Path::new(r"C:\Users\Test\Downloads\mspaint.exe")));
        assert!(!is_system_location(Path::new(&format!(r"{root}.old\System32\notepad.exe"))));
    }

    #[test]
    fn explorer_only_accepts_no_argument_or_one_folder() {
        assert!(explorer_arguments_supported(&[]));
        let temp = std::env::temp_dir();
        assert!(explorer_arguments_supported(&[temp.into_os_string()]));
        assert!(!explorer_arguments_supported(&[OsString::from("/select,C:\\Temp")]));
        assert!(!explorer_arguments_supported(&[OsString::from("shell:AppsFolder")]));
        assert!(!explorer_arguments_supported(&[
            OsString::from("C:\\"),
            OsString::from("C:\\Windows")
        ]));
        assert!(!explorer_arguments_supported(&[OsString::from(r"C:\definitely-missing-folder-xyz")]));
    }
}
