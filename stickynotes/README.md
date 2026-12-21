# StickyNotesLite 1.0.9

![Sticky Notes Lite notes list](screenshot.png)

A small native Windows sticky-notes application inspired by the supplied classic Sticky Notes screenshot. Written in Rust using direct Win32, GDI and Windows RichEdit APIs. No Electron, WebView, external Rust crates or bundled UI runtime.

## Changes in 1.0.9

- Replaced font-dependent and inconsistent custom symbols with a shared native GDI icon renderer for all 15 custom icons: Add, Close, More, Settings, Search, Back, Check, Notes, Trash, Bold, Italic, Underline, Strikethrough, Bullets and Picture.
- DPI-scaled outlines, consistent centers and theme-aware foreground colors. Existing radio buttons, switches and the multi-resolution executable icon are retained.
- Shared toolbar geometry for drawing and click detection, including narrow windows; corrected overlapping title-bar drag/click boundaries.
- No new dependencies, timers, background workers or persistent image buffers. The notes database is unchanged.
- Added toolbar boundary tests for 100%, 125%, 150% and 200% DPI. Windows compilation and visual behavior still require validation on Windows.

## Changes in 1.0.8

- Reorganize the internal settings page into Appearance, Language and Preferences sections, with grouped native GDI surfaces, radio indicators and a rounded confirmation switch.
- Add a dedicated exit button, version label, and scrollable settings content for short windows. Keep the header and back arrow visible.
- Share row geometry between drawing and hit testing, with a new DPI-boundary unit test. Windows build and visual verification remain pending.
- Preserve the local note format, borderless window style, and dependency-free native implementation.

## Changes in 1.0.7

- Fix an unclosed delimiter in `paint()` by using mutually exclusive note, Settings and list branches.
- Prevent hidden note cards from receiving right-click actions on the Settings page.
- Retain the existing database and all features. Rust-aware lexical delimiter checks passed for all Rust source files; Windows compilation and runtime remain unverified.

## Changes in 1.0.6

- Removed the main-window gear popup menu. Clicking the gear now opens an internal Settings page inside the notes-list window instead of a detached context menu.
- Added a dedicated in-window Settings view with back navigation, Dark/Light theme selection, English/Danish language selection, delete-confirmation toggle and Exit Sticky Notes action.
- The search field is hidden while the Settings page is open and restored when returning to the notes list.
- The note ellipsis menu introduced in 1.0.5 is unchanged. No new dependencies, background workers or storage-format changes were added.

## Changes in 1.0.5

- Replace the note's ellipsis popup with an in-window native GDI menu: seven equally sized color tiles, a selected-color checkmark, Notes list and Delete note actions with drawn icons.
- Dismiss the panel with Escape, by choosing an action, clicking outside it, or switching windows. The note editor is temporarily laid out below the panel and restored on dismissal; formatting buttons are dimmed while open.
- Match the screenshot's charcoal seventh swatch instead of orange. Existing notes using the old orange slot now display charcoal; the on-disk database format and text remain unchanged.
- Retain the captionless frame, language and theme settings, and existing persistence. No additional dependencies, rendering loop or background workers.
- Added unit tests for the menu's hit-test boundaries and charcoal persistence. Windows compilation and visual behavior still need verification.

## Changes in 1.0.4

- Restore the captionless `WS_POPUP` top-level window style from 1.0.2 for both the notes list and individual notes. Remove `WS_CAPTION` to prevent the standard Windows title bar and its buttons from returning.
- Retain the custom non-client paint and sizing handlers, native resize style, DWM border suppression and rounded-corner request.
- Preserve `WS_EX_APPWINDOW`, the stable AppUserModelID, icon and executable resource metadata from 1.0.3. Task Manager's Processes grouping is controlled by Windows; the executable name in Details is unchanged.
- No database or dependency changes. Windows GUI behavior and compilation still require validation on Windows.

## Changes in 1.0.3

- Use ordinary top-level overlapped application windows with a caption style and explicit taskbar eligibility, while retaining the existing full-client drawing and DWM border suppression.
- Register a stable Windows shell AppUserModelID before creating windows; this helps taskbar grouping, not Task Manager process enumeration.
- Use StickyNotesLite consistently in window titles and executable resource metadata. Resource compiler errors now fail the build rather than silently omitting the metadata.
- The running executable should be listed as StickyNotesLite.exe under Task Manager > Details; the Processes tab may group or label it differently. Windows runtime classification and border appearance require verification on Windows.
- No note database changes, new threads or background processes.

## Changes in 1.0.2

- Suppressed the Windows-drawn border around note windows and the notes list using the native DWM border-color setting and custom non-client paint handling.
- Recalculated the custom window frame before showing each window and reapplied the border setting when changing themes.
- Retained native edge/corner resizing, window movement, and existing note storage.
- The DWM border-color setting is supported on Windows 11; custom non-client paint handling also applies on Windows 10.
- Windows runtime appearance has not been verified in this build environment.

## Changes in 1.0.1

- Fixed two invalid Rust comparison tokens in window geometry validation (`< -20000`).
- Updated package and executable version metadata. No changes to note storage.

## Build (Windows 10/11 x64)

1. Install Rust with rustup and Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
2. Extract this folder and double-click `build.bat`.
3. The script runs the Rust unit tests, compiles the release and copies it to `dist\StickyNotesLite.exe`.
4. Open that executable. Installation is not required. No file associations or registry changes are made.

Alternatively, in an x64 Developer Command Prompt:

```bat
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

## Features implemented in source

- Compact notes list with case-insensitive search, recent-first ordering, color accents, timestamps, scrolling and independent note windows.
- Seven note colors, dark/light themes, English (default) and Danish, configurable delete confirmation.
- Native RichEdit editing: bold, italic, underline, strikethrough, bullets, copy/paste, selection, undo/redo; PNG/JPEG insertion via RTF (up to 8 MB per image; verify in Windows).
- Automatic local persistence of RTF, plain-text previews, colors, theme and window bounds. Closing a note hides it without deleting it. Reopen from the list. The note menu opens the list again if it was closed.
- Resize from window edges and drag the title area. DPI-aware windows and monitor work-area clamping on startup.
- Single-instance guard. No account, telemetry, network calls or cloud sync.

## Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N | New note |
| Ctrl+F | Open notes list and focus search |
| Ctrl+S | Save |
| Ctrl+W | Close current window |
| Ctrl+B / I / U / T | Bold / italic / underline / strikethrough |
| Ctrl+L | Toggle bullets |
| Ctrl+Z / Y | Native undo / redo |
| Ctrl+C / X / V | Native copy / cut / paste |

## Storage

`%LOCALAPPDATA%\StickyNotesLite\notes.dat`

The database is local and unencrypted. Back it up while the app is closed. Notes are saved after a 750 ms idle debounce, and on normal close. The file is written to a temporary file, synced and replaced. A malformed existing database is not overwritten on launch. The database is limited to 128 MiB. No migration from Microsoft Sticky Notes is implemented.

## Performance design

- Single UI thread with a blocking Win32 message loop, no continuous render loop or polling timer.
- GDI renders chrome and visible note cards only in response to paint messages; RichEdit handles text input.
- Debounced RTF serialization and disk writes; note previews are cached.
- Release profile: size optimization, LTO, one codegen unit, stripped symbols, abort on panic.
- System DLLs provided by Windows. The executable is portable; the Microsoft VC runtime may be required depending on the installed Rust toolchain.

## Validation and limitations

This package is source code, not a prebuilt Windows executable. The development environment used to assemble it had no Rust compiler or Windows SDK. The unit tests in `src/core.rs` and the Windows CI/build scripts are included but have not been executed. GUI appearance, RichEdit image handling, DPI behavior, memory/CPU usage and actual binary size must be validated on Windows. The UI is an independent recreation, not Microsoft's original app; exact pixel parity, accessibility parity, Microsoft account sync and Windows Ink are not claimed.
