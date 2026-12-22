/// Windows edition a build of the installer targets. Shared applications are
/// included in both editions; Notepad Lite and Task Manager Lite have separate
/// Windows 10 and Windows 11 editions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edition {
    Win10,
    Win11,
}

pub const EDITION_WIN10: u8 = 1;
pub const EDITION_WIN11: u8 = 2;

impl Edition {
    pub const ALL: [Edition; 2] = [Edition::Win10, Edition::Win11];

    pub const fn key(self) -> &'static str {
        match self {
            Edition::Win10 => "10",
            Edition::Win11 => "11",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Edition::Win10 => "Windows 10",
            Edition::Win11 => "Windows 11",
        }
    }

    pub const fn helper_name(self) -> &'static str {
        match self {
            Edition::Win10 => "WindowsLiteInstaller10.exe",
            Edition::Win11 => "WindowsLiteInstaller11.exe",
        }
    }

    pub const fn other(self) -> Edition {
        match self {
            Edition::Win10 => Edition::Win11,
            Edition::Win11 => Edition::Win10,
        }
    }

    pub const fn mask(self) -> u8 {
        match self {
            Edition::Win10 => EDITION_WIN10,
            Edition::Win11 => EDITION_WIN11,
        }
    }

    pub fn includes(self, app: &AppDef) -> bool {
        app.editions & self.mask() != 0
    }
}

/// Static description of one installable application.
#[derive(Clone, Copy, Debug)]
pub struct AppDef {
    /// Stable identifier used on the command line and in uninstall entries.
    pub id: &'static str,
    /// Display name used in the UI, shortcuts and Apps & Features.
    pub name: &'static str,
    /// Payload subfolder and installation subfolder under the install root.
    pub folder: &'static str,
    pub version: &'static str,
    /// Main executable file name inside the payload/installation folder.
    pub exe: &'static str,
    /// Short description stored with shortcuts and in the uninstall entry.
    pub description: &'static str,
    /// Bitmask of the editions in which this application is included.
    pub editions: u8,
}

pub static APPS: &[AppDef] = &[
    AppDef {
        id: "notepad-lite",
        name: "Notepad Lite",
        folder: "NotepadLite",
        version: "1.2.6",
        exe: "NotepadLite.exe",
        description: "Lightweight tabbed text editor",
        editions: EDITION_WIN11,
    },
    AppDef {
        id: "notepad-lite-10",
        name: "Notepad Lite 10",
        folder: "NotepadLite10",
        version: "1.0.0",
        exe: "NotepadLite10.exe",
        description: "Classic Windows 10 style text editor",
        editions: EDITION_WIN10,
    },
    AppDef {
        id: "calculator",
        name: "Calculator",
        folder: "Calculator",
        version: "2.1.0",
        exe: "Calculator.exe",
        description: "Standard, scientific, graphing and programmer calculator",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "paint-lite",
        name: "PaintLite",
        folder: "PaintLite",
        version: "1.0.1",
        exe: "PaintLite.exe",
        description: "Native layered image editor",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "photo-viewer-lite",
        name: "Photo Viewer Lite",
        folder: "PhotoViewerLite",
        version: "1.6.0",
        exe: "PhotoViewerLite.exe",
        description: "Image viewer and editor",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "snipping-tool-lite",
        name: "Snipping Tool Lite",
        folder: "SnippingToolLite",
        version: "1.0.1",
        exe: "SnippingToolLite.exe",
        description: "Screenshots, annotation, recording and OCR",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "sticky-notes-lite",
        name: "Sticky Notes Lite",
        folder: "StickyNotesLite",
        version: "1.0.9",
        exe: "StickyNotesLite.exe",
        description: "Local sticky notes with rich text",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "time",
        name: "Time",
        folder: "Time",
        version: "1.0.4",
        exe: "Time.exe",
        description: "Focus sessions, timers, alarms, stopwatch and world clock",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: "task-manager-lite",
        name: "Task Manager Lite",
        folder: "TaskManagerLite",
        version: "1.0.13",
        exe: "TaskManagerLite.exe",
        description: "Task Manager replacement with a Windows 11 layout",
        editions: EDITION_WIN11,
    },
    AppDef {
        id: "task-manager-lite-10",
        name: "Task Manager Lite 10",
        folder: "TaskManagerLite10",
        version: "1.0.13",
        exe: "TaskManagerLite10.exe",
        description: "Task Manager replacement with a Windows 10 layout",
        editions: EDITION_WIN10,
    },
    AppDef {
        id: "file-explorer-lite",
        name: "File Explorer Lite",
        folder: "FileExplorerLite",
        version: "1.0.12",
        exe: "FileExplorerLite.exe",
        description: "Tabbed file manager built on the Windows Shell",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
    AppDef {
        id: MEDIA_PLAYER_ID,
        name: "Media Player Lite",
        folder: "MediaPlayerLite",
        version: "1.0.6",
        exe: "MediaPlayerLite.exe",
        description: "Local audio and video player built on LibVLC",
        editions: EDITION_WIN10 | EDITION_WIN11,
    },
];

/// Media Player Lite is x64 only because LibVLC 3.x is x64 only. Its ARM64
/// installers embed the x64 executable, which Windows runs under emulation,
/// and the VLC runtime is downloaded during installation.
pub const MEDIA_PLAYER_ID: &str = "media-player-lite";

pub fn find(id: &str) -> Option<&'static AppDef> {
    APPS.iter().find(|app| app.id == id)
}

pub fn find_in_edition(id: &str, edition: Edition) -> Option<&'static AppDef> {
    find(id).filter(|app| edition.includes(app))
}

pub fn for_edition(edition: Edition) -> Vec<&'static AppDef> {
    APPS.iter().filter(|app| edition.includes(app)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::install::{app_payload, is_available, payload_size_kb, PayloadFile};
    use std::collections::HashSet;

    mod win10_payload {
        include!(concat!(env!("OUT_DIR"), "/payload_win10.rs"));
    }

    mod win11_payload {
        include!(concat!(env!("OUT_DIR"), "/payload_win11.rs"));
    }

    mod win10_arm64_payload {
        include!(concat!(env!("OUT_DIR"), "/payload_win10_arm64.rs"));
    }

    mod win11_arm64_payload {
        include!(concat!(env!("OUT_DIR"), "/payload_win11_arm64.rs"));
    }

    const MACHINE_X64: u16 = 0x8664;
    const MACHINE_ARM64: u16 = 0xAA64;

    fn pe_machine(bytes: &[u8]) -> Option<u16> {
        if bytes.len() < 0x40 || &bytes[..2] != b"MZ" {
            return None;
        }
        let pe = u32::from_le_bytes(bytes[0x3C..0x40].try_into().ok()?) as usize;
        if pe + 6 > bytes.len() || &bytes[pe..pe + 4] != b"PE\0\0" {
            return None;
        }
        Some(u16::from_le_bytes([bytes[pe + 4], bytes[pe + 5]]))
    }

    #[test]
    fn ids_folders_and_exes_are_unique() {
        let mut ids = HashSet::new();
        let mut folders = HashSet::new();
        let mut exes = HashSet::new();
        for app in APPS {
            assert!(ids.insert(app.id), "duplicate id {}", app.id);
            assert!(folders.insert(app.folder), "duplicate folder {}", app.folder);
            assert!(exes.insert(app.exe), "duplicate exe {}", app.exe);
            assert!(app.exe.to_ascii_lowercase().ends_with(".exe"));
            assert!(!app.name.is_empty());
            assert!(!app.version.is_empty());
            assert_ne!(app.editions, 0, "{} has no edition", app.id);
        }
    }

    #[test]
    fn editions_have_the_expected_members() {
        let win10 = for_edition(Edition::Win10);
        let win11 = for_edition(Edition::Win11);
        assert_eq!(win10.len(), 10);
        assert_eq!(win11.len(), 10);
        assert_eq!(APPS.len(), 12);

        assert!(win10.iter().any(|app| app.id == "notepad-lite-10"));
        assert!(win10.iter().any(|app| app.id == "task-manager-lite-10"));
        assert!(!win10.iter().any(|app| app.id == "notepad-lite"));
        assert!(!win10.iter().any(|app| app.id == "task-manager-lite"));

        assert!(win11.iter().any(|app| app.id == "notepad-lite"));
        assert!(win11.iter().any(|app| app.id == "task-manager-lite"));
        assert!(!win11.iter().any(|app| app.id == "notepad-lite-10"));
        assert!(!win11.iter().any(|app| app.id == "task-manager-lite-10"));

        let shared: Vec<_> = APPS
            .iter()
            .filter(|app| app.editions == (EDITION_WIN10 | EDITION_WIN11))
            .collect();
        assert_eq!(shared.len(), 8);
        for id in [
            "calculator",
            "paint-lite",
            "photo-viewer-lite",
            "snipping-tool-lite",
            "sticky-notes-lite",
            "time",
            "file-explorer-lite",
            MEDIA_PLAYER_ID,
        ] {
            assert!(win10.iter().any(|app| app.id == id), "{id} missing from 10");
            assert!(win11.iter().any(|app| app.id == id), "{id} missing from 11");
        }
    }

    fn assert_payload_matches(edition: Edition, payload: &[PayloadFile], expected_machine: u16) {
        let apps = for_edition(edition);
        assert_eq!(payload.len(), apps.len(), "{edition:?} payload size");
        let expected: HashSet<_> = apps.iter().map(|app| app.folder).collect();
        let actual: HashSet<_> = payload.iter().map(|file| file.0).collect();
        assert_eq!(actual, expected, "{edition:?} payload folders");
        for app in apps {
            assert!(is_available(payload, app), "{} is not available", app.name);
            assert!(
                payload_size_kb(payload, app) > 100,
                "{} has a suspiciously small payload",
                app.name
            );
            let exe = app_payload(payload, app)
                .into_iter()
                .find(|file| file.1.eq_ignore_ascii_case(app.exe))
                .unwrap_or_else(|| panic!("{} is missing {}", app.name, app.exe));
            let expected_app_machine = if app.id == MEDIA_PLAYER_ID {
                MACHINE_X64
            } else {
                expected_machine
            };
            assert_eq!(
                pe_machine(exe.2),
                Some(expected_app_machine),
                "{}/{} has the wrong architecture",
                app.folder,
                app.exe
            );
        }
    }

    #[test]
    fn payloads_match_their_editions_and_architectures() {
        assert_payload_matches(Edition::Win10, win10_payload::PAYLOAD, MACHINE_X64);
        assert_payload_matches(Edition::Win11, win11_payload::PAYLOAD, MACHINE_X64);
        assert_payload_matches(
            Edition::Win10,
            win10_arm64_payload::PAYLOAD,
            MACHINE_ARM64,
        );
        assert_payload_matches(
            Edition::Win11,
            win11_arm64_payload::PAYLOAD,
            MACHINE_ARM64,
        );
        for payload in [win10_payload::PAYLOAD, win10_arm64_payload::PAYLOAD] {
            assert!(!payload
                .iter()
                .any(|file| file.0 == "NotepadLite" || file.0 == "TaskManagerLite"));
        }
        for payload in [win11_payload::PAYLOAD, win11_arm64_payload::PAYLOAD] {
            assert!(!payload
                .iter()
                .any(|file| file.0 == "NotepadLite10" || file.0 == "TaskManagerLite10"));
        }
    }

    #[test]
    fn payload_only_references_known_apps() {
        for (edition, payload) in [
            (Edition::Win10, win10_payload::PAYLOAD),
            (Edition::Win11, win11_payload::PAYLOAD),
            (Edition::Win10, win10_arm64_payload::PAYLOAD),
            (Edition::Win11, win11_arm64_payload::PAYLOAD),
        ] {
            for file in payload {
                let app = APPS
                    .iter()
                    .find(|app| app.folder == file.0)
                    .unwrap_or_else(|| panic!("unknown payload folder {}", file.0));
                assert!(edition.includes(app), "{} is not in {edition:?}", app.id);
                assert!(!file.1.is_empty());
                assert!(!file.2.is_empty(), "empty payload file {}/{}", file.0, file.1);
                assert!(
                    app_payload(payload, app)
                        .iter()
                        .any(|entry| entry.1.eq_ignore_ascii_case(app.exe)),
                    "{} is missing {}",
                    app.name,
                    app.exe
                );
            }
        }
    }

    #[test]
    fn lookup_is_exact() {
        assert_eq!(find("calculator").map(|a| a.name), Some("Calculator"));
        assert!(find("Calculator").is_none());
        assert!(find("missing").is_none());
        assert_eq!(
            find_in_edition("notepad-lite", Edition::Win11).map(|a| a.name),
            Some("Notepad Lite")
        );
        assert!(find_in_edition("notepad-lite", Edition::Win10).is_none());
        assert!(find_in_edition("notepad-lite-10", Edition::Win11).is_none());
    }
}
