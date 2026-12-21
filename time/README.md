# Time 1.0.4 - Offline world clock update

![Time focus sessions screen](screenshot.png)

The full GeoNames gazetteer replaces the fixed 35-city search limit. The build downloads `allCountries.zip` and imports active populated places (feature class P, excluding historical, abandoned and destroyed places) without a minimum population. The actual count depends on the snapshot. GeoNames does not guarantee coverage of every real-world settlement. Neighborhoods may also be included.

## Build and update the database

Run `build.bat` on an up-to-date x64 Windows 10/11 computer with Visual Studio C++ Build Tools, Windows SDK and Rust. The new build step downloads the public datasets (the full archive is large), streams them into a local SQLite database, then builds search indexes. Allow sufficient free disk space (several GB recommended). The archive is cached under `city-data/`; subsequent builds reuse `dist/cities.db`. To refresh, close Time and run `powershell -NoProfile -ExecutionPolicy Bypass -File .\build-cities.ps1 -Refresh`.

Keep `dist/cities.db` alongside `dist/Time.exe` when distributing or moving Time. The app opens the database read-only only when searching; existing saved cities work without it. No network is used at runtime. No additional Rust crates or bundled DLLs are required (uses Windows' built-in winsqlite3.dll). If the database is missing or unreadable, the existing 35-city fallback is available. The database is not included in this source ZIP because the download endpoint was inaccessible in the development environment. The Windows build and full data import have not been executed here.

Search by the beginning of a city name (at least two characters for prefix search; one character matches exact names), optionally followed by comma and country, region or ISO country code: `Frederikshavn`, `Paris, France`, `Springfield, Illinois`. Native and ASCII city names are indexed. Common built-in city names retain their Danish translations. Other city and region names are from GeoNames, not fully translated. Up to 250 results per query, six per page; narrow broad searches. Select a result to pin it on the map. The app preserves previous saved cities and persists the GeoNames identifier and place details for new entries. Time conversion uses Windows timezone rules (including DST) via Unicode CLDR's IANA-to-Windows mapping; unknown or unsupported mappings show `--:--` rather than a guessed time. Keep Windows timezone updates current. The mapping is not an exact replacement for historical IANA timezone data.

Data attribution: [GeoNames](https://www.geonames.org/), CC BY 4.0, processed into a searchable subset; [Unicode CLDR](https://github.com/unicode-org/cldr/blob/main/common/supplemental/windowsZones.xml), [Unicode terms](https://www.unicode.org/license.txt); [IANA tz database](https://www.iana.org/time-zones), public-domain backward alias data.

---

# Time 1.0.4

A lightweight, native Windows clock built with Rust and Win32. Time is designed as a small alternative to the Windows Clock application, with no browser engine, external Rust crates, account or cloud service.

## Features

- **Focus sessions:** adjustable 5–180 minute sessions, pause/resume/reset, automatic 25-minute work intervals and optional 5-minute breaks, daily goal, yesterday's progress, streaks and a local task checklist.
- **Timers:** four presets (1, 3, 5 and 10 minutes), custom names and durations, simultaneous countdowns, pause/resume, reset, edit and delete. Set hours, minutes and seconds independently using +/− controls or numeric input, or choose a quick preset (1, 5, 10, 15, 30 or 60 minutes).
- **Alarms:** custom names, 24-hour time, selectable weekdays, enable/disable, edit/delete, dismissal and five-minute snooze. Alarms repeat on selected weekdays.
- **Stopwatch:** hundredths of a second, pause/resume, reset, lap splits and total lap time, plus a compact layout.
- **World clock:** local time and the full offline populated-place catalog with 35 fallback cities, time-zone and daylight-saving conversion using Windows' own time-zone database, local time differences, date and offline world map.
- **Settings:** English by default, Danish translation, dark (default) or light appearance, notification sound and background operation. No user profile.
- **System tray:** closing the window keeps active timers/alarms/focus sessions running when the background setting is enabled and the tray icon is available. Click the tray icon to reopen; right-click to exit. If nothing is active, closing exits the app.

## Build on Windows 10/11 (x64)

1. Install [Rust](https://rustup.rs/) (stable MSVC toolchain).
2. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with **Desktop development with C++**, the MSVC compiler and a Windows 10/11 SDK.
3. Extract the entire ZIP into a folder.
4. Double-click `build.bat`. It finds the compiler, checks the Rust target, runs unit tests with warnings treated as errors and creates `dist\Time.exe`.
5. Run `dist\Time.exe`. Keep `cities.db` beside the EXE for global city search; there are no app-specific DLLs. The Windows SDK resource compiler is required to embed the application icon; the build fails explicitly if it cannot be embedded.

Manual build from an x64 Developer Command Prompt:

```bat
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-cities.ps1
cargo test --locked --target x86_64-pc-windows-msvc
powershell -NoProfile -ExecutionPolicy Bypass -File .\build-release.ps1
```

The executable is unsigned. Windows may show a SmartScreen prompt; inspect or build the supplied source yourself before running it.

## Changes in 1.0.3

- Replaced the timer duration text box with three independent numeric controls and large plus/minus buttons.
- Added six one-click minute presets, optional timer name, range checks and a localized error for zero duration.
- Use Tab/Shift+Tab to move between the name and duration fields, Up/Down to adjust the selected duration segment, Enter to save and Escape to cancel. A full MM:SS or HH:MM:SS duration can still be pasted into a numeric segment.
- Existing timer definitions, both languages, both themes, and native lightweight rendering are preserved. No new dependencies.

## Changes in 1.0.2

- Replaced all font-dependent UI icon glyphs with 34 original, theme-aware GDI vector icons using a shared coordinate grid. No emoji font, external icon library or runtime asset loading is required.
- Reviewed focus, timers, alarms, stopwatch, world clock, settings, dialogs, and notification buttons. Play/pause, checkbox, alarm switch, sound and appearance icons reflect current state.
- Added day/night symbols to world clock rows (based on local hours 06:00–17:59, not actual sunrise/sunset) and map pins.
- Rebuilt the application ICO with ten sizes (16–256 px), explicitly load the small Windows title-bar and notification-area icon and release it at shutdown.
- Added a Rust regression test for every icon's geometry and stack-buffer bounds. Icon geometry was checked statically; Windows GDI rendering and the complete Windows build still need to be tested on a Windows machine.
- Existing local data and warning-as-error build settings are preserved.

## Changes in 1.0.1

- Fixed the Windows time-zone enumeration linker error by linking `advapi32.lib`.
- Removed the unused `phase_duration` function and drawing `offset` field.
- Added a Windows time-zone enumeration and winter/summer conversion regression test.
- Build script now rejects Rust compiler warnings and uses Cargo’s reported executable path.
- Existing local settings and all user-facing features remain unchanged.

## Efficiency

Time uses a single UI thread, a standard Win32 message loop, GDI rendering, cached fonts and a reusable back buffer. Countdown/stopwatch calculations use monotonic `Instant` rather than counting UI updates. A visible running stopwatch refreshes approximately 30 times per second; active countdowns and alarms are checked at roughly one-second intervals. Idle pages without active time-based operations have no recurring UI timer. The world clock redraws only when the minute changes. No polling network requests or background service are used. Release builds enable link-time optimization, size optimization and symbol stripping.

The design targets a smaller footprint than the reference Windows Clock process (92.9 MB shown in the supplied Task Manager screenshot), but no Windows RAM/CPU measurement or successful compilation is claimed. Use the same Task Manager column for a fair comparison, and compare the same idle/active workloads. `benchmark.ps1` provides extra working-set, private-bytes, CPU, threads and handles samples. Its memory metrics may differ from Task Manager's default Memory column.

```powershell
powershell -ExecutionPolicy Bypass -File .\benchmark.ps1 -Seconds 30
# Or measure another running process by its PID:
powershell -ExecutionPolicy Bypass -File .\benchmark.ps1 -ProcessId 12345 -Seconds 30
```

## Data and limitations

Preferences, timer definitions, alarms, selected cities, tasks and focus history are saved locally in `%LOCALAPPDATA%\TimeLite\settings.txt`. Running countdowns, stopwatch state and snoozes are not restored after exiting. No account, Spotify, Microsoft To Do, Windows Do Not Disturb integration or wake-from-sleep service is included. Alarms require the app to be running and the PC to be awake at the scheduled minute. World-clock city search is offline and uses the generated GeoNames database. Custom text fields support typing, backspace, Ctrl+A and Ctrl+V; Enter saves, Escape cancels. Tab navigates fields or visible controls. Mouse wheel/Page Up/Page Down scroll long pages.

The offline map uses simplified public-domain Natural Earth 1:110m geometry (https://www.naturalearthdata.com/).

## Source layout

- `src/main.rs` – Windows message loop, notification scheduling, system tray and keyboard input.
- `src/core.rs` – timing, validation, serialization helpers and unit tests.
- `src/app.rs` – application state, settings, alarms, focus sessions, city catalog.
- `src/ui.rs` – DPI-aware native GDI interface, themes and localization.
- `src/icons.rs` – shared vector icon geometry and bounds tests.
- `src/win.rs` – minimal Win32/GDI bindings.
- `src/map.rs` – embedded offline map geometry.
- `src/cities.rs` – read-only indexed city search via the Windows SQLite API.
- `build-cities.ps1`, `tools/BuildCities.cs` – build-time dataset download and streaming import.
- `assets/` – application icon and Windows resource file.

The app was authored in a Linux environment without Rust or the Windows SDK. The supplied tests and Windows build must be run on your PC. No binary is included in this source release.
