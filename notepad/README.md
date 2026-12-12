# Notepad 1.2.5 — Exact UI Edition

A lightweight Rust text editor for Windows 10/11, part of Windows Lite Apps. Version 1.2 prioritizes the supplied Windows 11 Notepad reference: the tab strip and caption buttons occupy the same top row; File, Edit and View share the formatting toolbar; the editor fills the remaining space; and a compact status bar spans the bottom. The native RichEdit text engine and event-driven architecture from 1.1 remain in place.

## 1.2.5 — Executable rename

The main executable is now `NotepadLite.exe`. Build, install, benchmark, Windows resource metadata and CI artifact paths use this name. Run `build.bat` and then `install.bat` to upgrade. If the previous version registered `WindowsLiteNotepad.exe`, its existing application entry is redirected to the new executable for compatibility and hidden from new Open with selections where Windows honors `NoOpenWith`. Existing default-app choices are not overwritten. Old executable files are left untouched.

## Windows Explorer integration

The release executable is now `NotepadLite.exe` rather than `Notepad.exe`, to avoid sharing the executable identity of the built-in Windows editor. Its display name in Windows is **Notepad Lite**; the existing editor UI and session storage remain unchanged.

1. Close any running Notepad Lite instances and run `build.bat`.
2. Run `install.bat`. It copies the executable to `%LOCALAPPDATA%\Programs\WindowsLiteApps\Notepad\NotepadLite.exe` and registers it for the current Windows user. Administrator permissions are not needed. Run this again after building a new version.
3. Right-click a file, choose Open with > Choose another app, and select Notepad Lite. If it is not shown immediately, choose an app on your PC and browse to the installed executable. Windows controls the ordering and visibility of suggested apps.
4. Optionally select it as the default for a given extension using the Windows dialog. The installer never changes existing defaults or the protected UserChoice registry key. For arbitrary files, use Show more options > Open with Notepad Lite.

Portable alternative: run `powershell -NoProfile -ExecutionPolicy Bypass -File install.ps1 -RegisterDist` to register the built executable in place. Do not move or delete the registered executable afterwards; rerun installation if its location changes. The default installation is recommended because its path stays stable across builds. `unregister.bat` removes this application's registrations only (it does not delete the executable or user documents). If you made this app a default handler, choose another handler in Windows Settings before unregistering.

The registration creates an application entry, a distinct ProgID, OpenWithProgids entries for common text and code extensions (including .gitignore and .env), default-app capabilities, and an explicit all-files context menu verb. There is no SupportedTypes whitelist. All file paths are passed in quotes to the existing native startup loader. No runtime dependencies or worker threads were added. Windows runtime registration and Explorer behaviour require local testing.

## 1.2.3 — open any filename

- Both frontends default to All files in Open and Save As. Text documents remain an optional Open filter. Files with arbitrary extensions, dotfiles and extensionless files share the same loader; no extension whitelist. Markdown extensions only select the editing mode.
- Standard text files remain editable using the existing UTF-8, UTF-8 BOM, UTF-16 BOM and Windows-1252 decoding. Detected binary data (NUL or invalid BOM-encoded text) opens as a read-only escaped-byte preview, capped at 256 KiB of input. The original cannot be saved over by this preview. This is not a hex editor or a renderer for PDF, Office, images or executables; binary data without NUL may still be interpreted as text by the existing ANSI fallback.
- Added regression tests for arbitrary extensions, dotfiles, extensionless files and binary previews. No new dependencies or background activity. Windows build and dialog behaviour still require local verification.

## 1.2.2 hotfix

- The new-tab (+) button now follows the rightmost visible tab instead of being anchored beside the window controls. With overflow, the right scroll arrow follows the plus; the left arrow appears when earlier tabs are hidden. The same geometry drives drawing, click targets and scrolling.
- Refresh the custom chrome and native editor after activation, focus, showing or restoring the window. Suppress default non-client activation painting, remove the default class background brush and defer redraws if a nested Windows message arrives while app state is borrowed. Minimized windows are not laid out or repainted.
- Added tab layout regression tests at multiple DPI settings. No new dependencies, timers or rendering threads.
- Windows validation still required: Alt+Tab repeatedly, minimize/restore via the taskbar, switch light/dark mode, open file dialogs, and test tab overflow at different window widths and DPI settings.

## 1.2.1 hotfix

- Fix Rust compiler error E0382 in `shell.rs`: the Win32 `Point` type now implements `Clone` and `Copy`, so converting a local point to screen coordinates does not move the original anchor. The C-compatible memory layout is unchanged.
- No UI or runtime dependency changes.

## Build

Install Rust (MSVC toolchain), Visual Studio C++ Build Tools, and the Windows SDK. Run `build.bat`. It runs the Rust tests and builds `dist/NotepadLite.exe` for x64. To also build the old graphical frontend, run `powershell -ExecutionPolicy Bypass -File build.ps1 -Classic`.

## Exact UI changes

- Custom GDI-painted window chrome, with working minimize, maximize/restore, close, caption dragging, and edge resizing. Tab strip scroll arrows, active and unsaved tab states, and a new-tab button.
- Custom File, Edit, View, and Settings menus; heading typography, list options, and a 5 × 5 Markdown table picker with live hover selection and keyboard navigation. Larger tables can be entered via the Insert table command.
- Custom status bar with line/column, character count, file type, zoom, line ending and encoding. The final three fields open their corresponding menus.
- Reference colors sampled from the original screenshot; 32 px tab strip, 33 px toolbar and 29 px status strip at 96 DPI, scaled for high-DPI displays.
- English by default, Danish and light/dark theme selectable from the gear menu. The native editor remains a Unicode RichEdit control.
- No eframe, OpenGL, WebView, or continuous UI rendering in the default build. Paint work is triggered by Windows invalidation; status updates do not repaint the tab strip. The classic renderer remains optional.

## Existing functionality

Tabs, separate windows, session restoration, recent files, open/save/save as/save all, undo/redo within the active tab, clipboard, find/replace, go to line, date/time, drag-and-drop, UTF-8/UTF-16/Windows-1252, CRLF/LF/CR, zoom, word wrap, status bar, light/dark editor, English/Danish menus, Markdown source formatting (headings, lists, emphasis, links and tables), and printing via the existing Windows PowerShell helper when requested.

## Scope and limitations

This is a custom approximation of the reference, not a copy of Microsoft's internal UI implementation. Pixel-perfect fidelity has not been verified by rendering it on Windows. The Microsoft Copilot, feedback, and account controls are omitted; settings is retained. The toolbar inserts Markdown source, not a WYSIWYG document; formatted Markdown preview remains available only in the optional Classic build. Table insertion is implemented, but graphical editing of existing tables is not. Find/replace and file dialogs still use native Windows controls. Custom menus support click, arrow keys, Enter, and Escape; submenus replace the current popup rather than opening a cascading panel. Native undo history resets when changing tabs. Status character count uses UTF-16 code units. Native and Classic use separate session files; 1.2 keeps the native session path from 1.1. Windows-owned threads may still be present. No Windows compilation or runtime test has been performed in the authoring environment.

## Verify after building

1. Open a blank tab; compare the maximized window at 100% scaling to the supplied reference.
2. Restore the window; resize all edges; drag the empty tab strip and maximize/restore with its button.
3. Open enough tabs to trigger overflow; navigate with arrows and test unsaved indicators and close.
4. Open File/Edit/View and each Markdown dropdown. Select a 3 × 3 table by hover and click; test arrow keys, Enter and Escape.
5. Test saving, session restoration, search, Unicode, keyboard shortcuts, dark/light themes, language changes and display scaling.
6. Run `powershell -ExecutionPolicy Bypass -File benchmark.ps1 -ProcessId 1234 -Seconds 15` using the PID from Task Manager. Compare the same files in the prior release. Compare average CPU, working set, private bytes and threads; Task Manager's Memory column may use a different metric. No performance number is asserted before testing.
