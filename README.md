# Windows Lite Apps

A collection of lightweight, native replacements for built-in Windows applications, written from scratch in Rust against the Win32 API for **Windows 10 and Windows 11 (x64 and ARM64)**.

Each application is an independent, self-contained Cargo project. The apps are not wrappers, Electron shells or copies of Microsoft code: they draw their own native interfaces and do real work directly through Windows APIs. The goal is small, fast, event-driven desktop software with local-only data and no accounts, telemetry or cloud services.

A per-user installer lives in [`windows-lite-installer/`](windows-lite-installer/): four self-contained executables covering the Windows 10 and Windows 11 editions on x64 and ARM64 PCs. Each embeds the 10 applications of its edition and architecture and provides a graphical window and command-line interface for installing, updating and removing them without administrator rights. Installs also download the newest source code from the `main` branch of GitHub into `Documents\windows-lite-apps` by default (disable with `--no-source`), and an optional, off-by-default built-in app replacement makes old shortcuts and shell launches of the built-in Windows apps open the installed Lite apps.

English is the default language, and most apps include an optional Danish translation. Light and dark themes are available throughout.

## Applications

| Application | Folder | Version | Target / layout | Build output | Unit tests |
|---|---|---|---|---|---|
| Notepad Lite | [`notepad/`](notepad/) | 1.2.6 | Windows 10/11, Windows 11 layout | `dist\NotepadLite.exe` | 11 |
| Notepad Lite 10 | [`NotepadLite10/`](NotepadLite10/) | 1.0.0 | Windows 10/11, classic Windows 10 layout | `dist\NotepadLite10.exe` | 11 |
| Calculator | [`calculator/`](calculator/) | 2.1.0 | Windows 10/11 | `dist\Calculator.exe` | 12 |
| PaintLite | [`paint/`](paint/) | 1.0.1 | Windows 10/11, Paint ribbon layout | `dist\PaintLite.exe` | 11 |
| Photo Viewer Lite | [`photoviewer/`](photoviewer/) | 1.6.0 | Windows 10/11 | `PhotoViewerLite.exe` | 30 |
| Snipping Tool Lite | [`SnippingTool/`](SnippingTool/) | 1.0.1 | Windows 10/11 | `dist\SnippingToolLite.exe` | 5 |
| Sticky Notes Lite | [`stickynotes/`](stickynotes/) | 1.0.9 | Windows 10/11 | `dist\StickyNotesLite.exe` | 8 |
| Time | [`time/`](time/) | 1.0.4 | Windows 10/11 | `dist\Time.exe` | 7 |
| Task Manager Lite (Windows 11) | [`taskmanager/`](taskmanager/) | 1.0.13 | Windows 10/11, Windows 11 layout | `dist\TaskManagerLite.exe` | 34 |
| Task Manager Lite 10 | [`taskmanager-10/`](taskmanager-10/) | 1.0.13 | Windows 10/11, classic Windows 10 layout | `dist\TaskManagerLite10.exe` | 39 |
| File Explorer Lite | [`fileexplorer/`](fileexplorer/) | 1.0.12 | Windows 10/11 | `dist\FileExplorerLite.exe` | 33 |
| Media Player Lite | [`mediaplayer/`](mediaplayer/) | 1.0.6 | Windows 10/11, x64 | `dist\MediaPlayerLite.exe` | 10 |

## What each app does

### Notepad Lite (`notepad/`)
Modern Windows 11–style text editor built on the native RichEdit control, with a custom-drawn tab strip, formatting toolbar, menus and status bar.

- Tabs, separate windows, session restore, recent files, drag and drop, printing
- Open/save with UTF-8, UTF-8 BOM, UTF-16 and Windows-1252; CRLF, LF and CR line endings
- Find/replace, go to line, zoom and word wrap
- Markdown source tools: headings, lists, emphasis, links and tables (source editing, not WYSIWYG)
- Light/dark editor themes, English and Danish
- Installer script with its own ProgID/"Open with" registration, unregister script and a repair script for older association entries

### Notepad Lite 10 (`NotepadLite10/`)
Classic Windows 10–style Notepad edition with the standard OS frame and traditional File, Edit, Format, View, Documents and Help menus.

- Multiple independent document windows, RichEdit editing, open arbitrary filenames including binary previews
- Save, Save All, find/replace, go to line, date/time insertion, selected-text web search, printing and page setup
- Encodings and line endings as above; Markdown source formatting tools
- Recent files, optional session recovery (off by default), status bar with line/column, encoding and zoom
- English/Danish, light/dark editor, optional per-user installer and unregister script

### Calculator (`calculator/`)
Native Win32/GDI calculator with more than everyday arithmetic.

- Standard, Scientific, Graphing (`f(x)` plotting with pan/zoom), Programmer (unsigned 64-bit, HEX/DEC/OCT/BIN, bitwise operations and shifts) and Date calculation
- 13 unit converter categories, including a currency converter with a manually entered exchange rate
- Calculation history, memory functions, localized decimal separators (point/comma)
- English and Danish, dark mode by default with light mode option
- Settings in `%APPDATA%\Calculator\settings.ini` (fallback `%LOCALAPPDATA%`)

### PaintLite (`paint/`)
Native image editor with a modern Paint-style ribbon layout, layers and a wide set of drawing tools.

- Pencil, brushes, eraser, fill, color picker, text, shapes (21 shape tools with outline/fill), selection, crop, move, resize, rotate, flip, import and clipboard
- Layers with visibility, reordering, renaming, duplication, merging and flattening, saved in the `.plite` project format
- PNG, JPEG, BMP, GIF, TIFF, WebP and ICO import/export; PNM-family reading; GIF is treated as a static frame
- Rulers, pixel grid, zoom, thumbnail preview, collapsible ribbon, fullscreen, printing and wallpaper support
- English and Danish, light/dark themes, recent files and unsaved-change prompts
- Optional per-user install/uninstall scripts

### Photo Viewer Lite (`photoviewer/`)
Native image viewer and non-destructive image editor using Windows Imaging Component (WIC) codecs.

- View JPG, PNG, BMP, GIF, TIFF, ICO, WebP, HEIC and AVIF depending on installed Windows codecs; folder navigation, drag and drop, zoom, rotate, fullscreen, fit/actual size
- Editor: crop with aspect-ratio presets and corner handles, straighten ±45°, rotate/flip
- Enhancements: brightness, contrast, saturation, warmth, highlights, shadows, automatic enhancement; sharpening and local smoothing; 12 filters with previews
- Save a copy as PNG, JPEG or BMP at original or cropped resolution; the original file is protected
- Wallpaper actions for desktop and lock screen
- English and Danish, light/dark themes

### Snipping Tool Lite (`SnippingTool/`)
Native screenshot, annotation and screen-recording tool modeled on the modern Snipping Tool.

- Rectangle, window, full virtual desktop and freeform capture with a dimmed desktop overlay, multi-monitor and per-monitor DPI handling
- Optional 3/5/10 second delay, automatic clipboard copy, red capture border and a color picker
- Editor: pen, highlighter, eraser, lines, arrows, rectangles, ellipses, crop, undo/redo; open/save PNG, JPEG and BMP
- "Edit in Paint" hand-off (uses PaintLite when it sits next to the executable, otherwise Microsoft Paint)
- Video recording to H.264 MP4 through Media Foundation (video only, no audio) with pause/resume/stop; nominal 15 FPS
- OCR of selected screen regions through the local Windows OCR engine (requires Windows PowerShell/WinRT and an installed OCR language)
- Shortcuts such as Ctrl+Alt+S and Ctrl+Alt+R; English and Danish, light/dark themes

### Sticky Notes Lite (`stickynotes/`)
Lightweight sticky-notes app with independent note windows and a searchable notes list.

- Compact notes list with case-insensitive search, recent-first ordering, color accents and timestamps
- Native RichEdit formatting: bold, italic, underline, strikethrough, bullets, undo/redo, copy/paste
- PNG and JPEG image insertion (up to 8 MB per image)
- Seven note colors, light/dark themes, English and Danish
- Local database in `%LOCALAPPDATA%\StickyNotesLite\notes.dat`, written atomically; closing a note hides it without deleting it
- Single-instance guard; no account, cloud sync or telemetry

### Time (`time/`)
Clock and productivity app with focus sessions, timers, alarms, a stopwatch and a world clock.

- Focus sessions with adjustable work/break intervals, pause/resume/reset, daily goal, streaks and a local task checklist
- Multiple simultaneous timers with presets, custom names and durations
- Repeating alarms on selected weekdays with five-minute snooze
- Stopwatch with hundredths of a second and lap times
- World clock with an offline city catalogue, time-zone and daylight-saving conversion via Windows time-zone data, time differences, date and an offline world map
- English and Danish, dark (default) and light themes, optional notification sound and background operation in the system tray
- Preferences in `%LOCALAPPDATA%\TimeLite\settings.txt`

### Task Manager Lite — Windows 11 and Windows 10 editions (`taskmanager/`, `taskmanager-10/`)
Independent Task Manager replacements sharing the same native core, with editions styled for Windows 11 and Windows 10 respectively.

- **Processes:** executable-based groups, apps/background/system grouping, expand/collapse, sorting, PID/name/path search, 19 columns (CPU, memory, I/O, GPU estimates, threads, handles, command line and more), heatmaps, column presets and a process inspector
- **Performance:** CPU, memory, physical disks, network adapters and per-GPU engine charts with rolling history
- **App history, Startup apps, Users, Details and Services** pages
- Process actions verify PID and creation time against the same opened handle; critical/protected processes and the app itself cannot be terminated from the app
- Efficiency mode (EcoQoS/idle priority), priority changes, and service start/stop/restart with confirmation
- English/Danish localization (partial), light/dark themes and configurable sampling interval
- Local settings and history under `%LOCALAPPDATA%\TaskManagerLite10` (Windows 10 edition) and `%LOCALAPPDATA%\TaskManagerLite` (Windows 11 edition)

### Media Player Lite (`mediaplayer/`)
Native video and audio player built on the official LibVLC 3.0.24 engine, with a Win32 interface, queue, shuffle and repeat, a mini player and fullscreen.

- Runs as an x64 build. The LibVLC runtime (`dist\vlc`, about 83 MB) must sit beside the executable; `package.ps1` downloads the official VLC archive and checks its SHA-256
- Video is decoded with Direct3D 11 where the driver supports it
- In the installers the runtime is downloaded from videolan.org during installation and checked with SHA-256
- Tested so far: AC3 audio and MKV video samples. E-AC3, subtitles and fullscreen still need testing (see `mediaplayer/TESTING.md`)

### File Explorer Lite (`fileexplorer/`)
File manager that hosts the native Windows Shell view in-process behind a custom tabbed frame and themed classic list.

- Tabs with separate history, back/forward/up navigation, address and search fields, quick access
- Native file icons and thumbnails, selection and marquee, standard keyboard shortcuts, context menus and file operations as provided by the Shell
- This PC capacity tiles, Network discovery and a Gallery backed by scoped Windows Search over Pictures, Downloads and Screenshots
- Classic native ListView view by default, optional modern view; dark/light themes, English and Danish
- Settings in `%LOCALAPPDATA%\FileExplorerLite\settings.txt`
- Does not replace or modify Windows Explorer itself

## Windows 10 and Windows 11

- **Dedicated Windows 10 layout:** Notepad Lite 10 and Task Manager Lite 10 have classic Windows 10 frames, menus and controls.
- **Windows 11 layout:** Notepad Lite and Task Manager Lite (`taskmanager/`) follow the Windows 11 visual design and also run on Windows 10.
- **Single codebase for both:** Calculator, PaintLite, Photo Viewer Lite, Snipping Tool Lite, Sticky Notes Lite, Time and File Explorer Lite target both Windows 10 and Windows 11 from the same source, with DPI-aware rendering and API fallbacks where needed.

The app build scripts target x64 Windows; the same sources also cross-compile for ARM64, which the ARM64 installers embed. Some features depend on Windows components such as RichEdit (`Msftedit.dll`), WIC codecs, Media Foundation, PDH performance counters, Windows Search or the Windows OCR language packs; where a provider is unavailable, the app either shows an empty/unavailable value or falls back as described in its own README.

## Design and technology

- **Native UI:** direct Win32, GDI, GDI+, RichEdit, Shell, WIC and Media Foundation APIs. No Electron, WebView2, WPF, .NET runtime, browser engine or third-party UI toolkit.
- **Event-driven:** blocking `GetMessageW` message loops; no continuous render loop, idle polling or background service. RichEdit and other native controls do the heavy lifting where possible.
- **Small binaries:** release builds use LTO, one codegen unit, symbol stripping and size/optimization settings. The apps are portable; the MSVC runtime may be required depending on the toolchain.
- **Local-first data:** settings, history and notes stay on the local machine under `%APPDATA%` or `%LOCALAPPDATA%`. The apps make no network requests at runtime; there is no telemetry and no online account. Only the installer's optional source download contacts GitHub.
- **Language and theme:** English by default, Danish available in most apps, light and dark themes, DPI-aware layouts.
- **Per-user installers (x64 and ARM64):** `windows-lite-installer/` builds `WindowsLiteInstaller10.exe` and `WindowsLiteInstaller11.exe` for x64 plus `WindowsLiteInstaller10-arm64.exe` and `WindowsLiteInstaller11-arm64.exe` for ARM64. Each embeds only its own edition and architecture's 10 release executables (about 5.6 MiB x64 / 5.0 MiB ARM64 app payload; Media Player Lite's VLC runtime is downloaded during installation) plus a matching redirector, installs under `%LOCALAPPDATA%\Programs\WindowsLiteApps`, creates Start menu and optional Desktop shortcuts plus per-user Apps & Features entries, and uses only Win32 APIs and the Rust standard library. Installing can also merge the newest source code from GitHub `main` into `Documents\windows-lite-apps`. See [`windows-lite-installer/README.md`](windows-lite-installer/README.md).

Most projects have no third-party Rust dependencies. The exceptions are:

- **Calculator:** `winresource` at build time only (embeds the application icon).
- **Notepad Lite:** `serde`; an optional legacy Classic frontend (built only with `build.ps1 -Classic`) additionally uses `eframe` and `arboard`.
- **PaintLite:** the `image` crate for image codecs.
- **Photo Viewer Lite:** the `windows` crate for Windows Runtime wallpaper APIs.

Applications also rely on Windows-provided libraries and services (for example `winsqlite3.dll` for Time's city search and Windows PowerShell only when OCR or printing helpers are invoked). Time's offline map uses public-domain Natural Earth geometry, city data comes from GeoNames (CC BY 4.0) and time-zone mapping from Unicode CLDR/IANA; details and attributions are in `time/README.md`.

## Building

### Requirements

- Windows 10 or Windows 11, x64
- Stable Rust with the MSVC toolchain ([rustup.rs](https://rustup.rs/))
- Visual Studio Build Tools with the **Desktop development with C++** workload and a Windows SDK (provides the linker and `rc.exe` for embedded icons/manifests)
- For the ARM64 app and installer builds: the MSVC ARM64 build tools component and Windows SDK ARM64 libraries from Visual Studio Installer (see [`windows-lite-installer/README.md`](windows-lite-installer/README.md))

### Steps

1. Install Rust and the `x86_64-pc-windows-msvc` target:
   ```powershell
   rustup target add x86_64-pc-windows-msvc
   ```
2. Open a project folder, for example `calculator\`, and run `build.bat`.
3. The script locates the Visual Studio environment, runs the unit tests and builds the optimized executable, copying it to `dist\` (Photo Viewer Lite places `PhotoViewerLite.exe` in its project folder).
4. Run the built executable.

Equivalent manual commands from an x64 Native Tools Command Prompt:

```powershell
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Notes:

- Running `cargo` directly requires the MSVC environment (for `rc.exe` and the linker) to be initialized. The `build.bat` scripts handle this; several also locate Visual Studio automatically.
- Calculator's build script can download and install the Visual Studio Build Tools if the C++ tools are missing (requires administrator approval and internet access).
- PaintLite, Photo Viewer Lite and Notepad Lite download crates from crates.io on their first build. Most other projects build with the Rust standard library alone.
- Time can build a full offline GeoNames city database with `build-cities.ps1` or `build.bat` (needs internet access and several GB of free disk space). Without `dist\cities.db` it falls back to a built-in 35-city list.
- The installers in `windows-lite-installer\` embed the release executables already copied into `payload\win10\`, `payload\win11\` (x64) and `payload\win10-arm64\`, `payload\win11-arm64\` (ARM64). After updating and rebuilding the x64 apps in release mode, run `windows-lite-installer\build-apps-arm64.ps1` to build the ARM64 apps, then `windows-lite-installer\refresh-payload.ps1` and `build.bat` in `windows-lite-installer\` to rebuild all four installers (`--skip-arm64` builds only the x64 pair).
- Some projects include GitHub Actions workflow files for Windows CI builds.

## Verification status

Verified on Windows 10 x64 (build 19044) in December 2026:

- All 11 applications compile, and all **201 unit tests pass** (per-app counts are in the table above). All 11 also cross-compile in release mode for ARM64 (`aarch64-pc-windows-msvc`) from the unchanged locked sources.
- The per-user installers in `windows-lite-installer/` compile, pass their **31 unit tests** plus the redirector's 6 standalone tests (and one optional live GitHub download test that was run separately), and their GUI and CLI install/uninstall flows were exercised end to end for both editions on x64, including Start menu and Desktop shortcuts, Apps & Features entries, edition-specific helpers and cleanup. The GitHub `main` source download was tested live with the expected `Documents\windows-lite-apps` folder layout and failure handling. The opt-in built-in app replacement was tested live on Windows 10 for both editions: old Notepad, Paint, Calculator, Task Manager, Snipping Tool and File Explorer launches and old shortcuts opened the installed Lite apps, while fallbacks, conflict handling, disabling and cleanup were verified.
- Four prebuilt release installers are included: `windows-lite-installer\dist\WindowsLiteInstaller10.exe` and `WindowsLiteInstaller11.exe` (x64) and `WindowsLiteInstaller10-arm64.exe` and `WindowsLiteInstaller11-arm64.exe` (ARM64), each with its edition's and architecture's 10 executables embedded. Unit tests verify every embedded executable's PE architecture. The ARM64 installers and apps were cross-compiled and architecture-checked but not run on ARM64 Windows hardware in this test pass; the x64 installers were exercised on Windows 10 only.
- Basic launch/close smoke tests passed for the applications that were started (x64).
- Some applications have prebuilt release executables in their `dist\` folder.

This is not the same as exhaustive interactive validation. DPI scaling, multi-monitor setups, shell integration, codecs, recording hardware, OCR language packs and long-running behaviour should be checked against the manual checklists in each app's `README.md` and, where present, `TESTING.md`. Performance versus Microsoft's built-in applications has not been measured or published, so no claim of lower CPU or memory use is made. Some READMEs still contain historical statements from their original packaging that a version had not been compiled; the status above reflects the current verified state.

## Scope and limitations

- These apps are independent re-creations, not pixel-identical clones of the Microsoft applications. Each project README lists what is intentionally omitted (for example Copilot/AI, cloud sync, Microsoft account integration, telemetry, certain proprietary formats or integrations).
- Accessibility is limited: the UIs provide ordinary keyboard navigation and native controls where used, but full UI Automation/Narrator parity with Windows built-in apps is not implemented.
- File Explorer Lite and Snipping Tool Lite depend on Windows Shell and Media Foundation behaviour that can vary by Windows build and installed codecs.
- None of the apps replace system components or change Windows settings on their own. The installer's optional, opt-in built-in app replacement redirects shell launches of the built-in Windows executables to installed Lite apps for the current user without modifying Windows files, and file associations remain managed by Windows Settings.
- Builds are unsigned, so Windows SmartScreen may show a warning when running a self-built or downloaded executable.

## Usage and safety notes

- The easiest way to install or remove the apps for the current user is `windows-lite-installer\dist\WindowsLiteInstaller11.exe` or `WindowsLiteInstaller10.exe` on x64 PCs, or `WindowsLiteInstaller11-arm64.exe` / `WindowsLiteInstaller10-arm64.exe` on Windows on ARM. Each requires no administrator rights, installs its 10 apps under `%LOCALAPPDATA%\Programs\WindowsLiteApps`, adds Start menu shortcuts and optional Desktop shortcuts, registers per-user entries in Settings > Apps, and does not change default file associations. Installing also downloads the newest source code from GitHub `main` into `Documents\windows-lite-apps` by default; untick the source checkbox or pass `--no-source` to skip it. To let old shortcuts and launches of the built-in Windows apps open the installed Lite apps, tick **Replace built-in Windows apps with the installed Lite apps** or pass `--replace`; this is off by default, per-user, reversible with `--no-replace`, and does not redirect direct `cmd.exe`/PowerShell launches, document file associations or Store/UWP Start menu tiles. See [`windows-lite-installer/README.md`](windows-lite-installer/README.md).
- Most apps are also portable: run the executable directly. Notepad Lite, Notepad Lite 10 and PaintLite additionally provide their own optional per-user install scripts (and unregister/uninstall scripts) that copy the app to `%LOCALAPPDATA%\Programs\...` and register Start-menu/Open-with entries.
- Task Manager Lite can end processes and start, stop or restart services; use it carefully and never test on critical system processes or services.
- PaintLite, Sticky Notes Lite, Notepad and Snipping Tool Lite edit or create real files and notes. Use disposable data when testing, especially with recording, OCR or image-export features.
- Existing file associations and running instances of Microsoft's apps are not touched automatically. Choosing a Lite app as a default handler is done through Windows Settings. With the installer's opt-in replacement enabled, new shell launches of the built-in Windows executables open the installed Lite apps for the current user, while the Microsoft app files themselves and their running processes are left alone.

## Repository layout

```text
windows-lite-apps/
├── notepad/          Notepad Lite (Windows 11 layout)
├── NotepadLite10/    Notepad Lite 10 (Windows 10 layout)
├── calculator/       Calculator
├── paint/            PaintLite
├── photoviewer/      Photo Viewer Lite
├── SnippingTool/     Snipping Tool Lite
├── stickynotes/      Sticky Notes Lite
├── time/             Time
├── taskmanager/      Task Manager Lite (Windows 11 layout)
├── taskmanager-10/   Task Manager Lite 10 (Windows 10 layout)
├── fileexplorer/     File Explorer Lite
└── windows-lite-installer/ Per-user installers for the Windows 10 and Windows 11 editions (x64 and ARM64; 10 apps each)
```

Each app folder contains its own `README.md` with full feature lists, keyboard shortcuts, build notes, limitations and verification checklists. Some also include `TESTING.md` or `AUDIT.md`. The installer folder has its own `README.md`, `build.bat`, `build-apps-arm64.ps1`, `refresh-payload.ps1`, embedded `payload\win10\`, `payload\win11\`, `payload\win10-arm64\` and `payload\win11-arm64\` folders, and `dist\` with the four prebuilt installers and `RELEASE-NOTES.txt`.

## License

Windows Lite Apps is released under the MIT License. See [`LICENSE`](LICENSE) for the full text. The third-party Rust crates used by individual projects keep their own licences, as listed in their Cargo metadata.
