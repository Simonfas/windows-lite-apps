# Notepad Lite 10 - 1.0.0

![Notepad Lite 10 on Windows 10](screenshot.png)

A classic, lightweight Windows text editor from the Windows Lite Apps project. This is a separate Windows 10-inspired edition of Notepad Lite, written in Rust using native Win32 controls.

## Design

- Standard operating-system caption, system menu, window buttons, resizing, maximize, snap and Alt+Tab.
- Traditional File, Edit, Format, View, Documents and Help menus. No visible tabs, ribbon or modern formatting toolbar.
- Large, white editing surface by default, a narrow blue accent, the original Notepad Lite icon and a compact blue-grey status bar.
- The active filename and an unsaved-change indicator appear in the caption.
- Light editor by default; optional dark editor and Danish interface (View menu). Native menus follow the Windows system appearance.
- The Documents menu switches between open documents without using a tab strip. Ctrl+N creates another document; Ctrl+Shift+N creates a separate window.
- Word wrap is initially off. Consolas is the initial font; Format offers proportional text and font sizing. View offers keyboard-controlled zoom.

## Build and run

Test target: Windows 10 22H2 and Windows 11, x64. The native DPI APIs require Windows 10 version 1703 or later. Actual compatibility and runtime behaviour need local verification.

1. Install the Rust MSVC toolchain from https://rustup.rs/.
2. Install Visual Studio C++ Build Tools, including Desktop development with C++ and Windows SDK.
3. Extract the source archive and run `build.bat`. The script runs the Rust test suite, then creates the release executable at `dist\NotepadLite10.exe`.
4. Start that executable. Optionally run `install.bat` to register it for Windows Open with.

This distribution contains source code, not a precompiled executable.

The standard build uses Win32/RichEdit and GDI. No Eframe, embedded browser, OpenGL renderer or background rendering loop is included. Rendering uses the Windows message pump. Printing invokes the Windows printing helper only when requested. No CPU/RAM measurements have been taken for this edition.

## Main features

- Open arbitrary filenames, including code files, dotfiles and files with no extension; drag and drop; recent files.
- Save, Save As, Save All, independent windows, undo/redo, cut/copy/paste, delete and select all.
- Find, replace, replace all, go to line, date/time insertion and selected-text web search.
- UTF-8, UTF-8 BOM, UTF-16 LE/BE and Windows-1252; CRLF, LF and CR line endings.
- Status bar with line/column, document mode/count at larger widths, zoom, line endings and encoding.
- Markdown source tools under Format > Markdown (not WYSIWYG).
- Page setup and printing.
- Binary files detected by the existing NUL/decoding checks open in a truncated, read-only escaped-byte preview, not a binary editor. Some non-text files without those checks may still decode as Windows-1252.
- Undo history resets when changing documents; the native editor counts columns in UTF-16 code units.

## Data and safe installation

Settings, recent files and optional recovery for the primary window use `%APPDATA%\WindowsLiteApps\Notepad10\session.json`. Document recovery is off by default, so closing the editor asks before discarding unsaved changes. Enable it from View. Only one primary process writes the shared session. Other windows load preferences at startup, keep independent documents and ask about unsaved edits on exit; their changing preferences are not saved to the shared session.

The optional per-user installer uses `%LOCALAPPDATA%\Programs\WindowsLiteApps\Notepad10\NotepadLite10.exe` and registers separate NotepadLite10 application/ProgID/capability keys. It does not modify Microsoft Notepad, the existing Notepad Lite app, protected UserChoice entries or global extension defaults. Run `unregister.bat` to remove those registrations (the executable and settings are retained). If already selected as a default handler, change that default in Windows Settings before unregistering.

## Verification checklist

The source contains regression tests for encoding, editing, search/replace, extension-independent opening, UTF-16 offsets and responsive status widths. Run them on your Windows build machine with `cargo test` or `build.bat`. The GitHub Actions workflow also builds the release on a Windows runner when placed at a repository's workflow root.

Manual Windows verification:

1. Open a blank document at 100% scaling; maximize, restore, minimize and Alt+Tab. Check the native frame, caption and editor.
2. Resize to a narrow window; try multiple DPI settings. Check the status labels, scrollbars, search/replace controls and menus.
3. Type Unicode, open arbitrary filenames via the dialog and drag/drop, test save, encoding/line endings, clipboard, undo/redo and binary preview.
4. Open multiple documents; switch with Documents, save all, close documents, cancel unsaved-change prompts, and use Ctrl+Shift+N to create an independent window.
5. Enable session recovery, restart the primary window, and ensure the old Notepad Lite session is untouched.
6. Toggle light/dark editor and Danish/English, word wrap, status and zoom. Try printing and page setup.
7. Test install/unregister alongside the original Notepad Lite, including .bat and .url shell associations.
8. Compare idle performance with `powershell -ExecutionPolicy Bypass -File benchmark.ps1 -Seconds 15` or AppBench Lite. Use matching files, window sizes and metrics across versions.

The package was statically checked when prepared; Rust/MSVC compilation and an interactive Windows test were not available in the authoring environment.
