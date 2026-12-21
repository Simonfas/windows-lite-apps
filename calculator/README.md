# Calculator

![Calculator in standard mode](screenshot.png)

A lightweight, native Windows calculator written in Rust. Calculator combines everyday calculations, scientific tools, graphing, programmer functions, date calculations and unit conversions in a single desktop application.

Designed for Windows 10 and Windows 11 (x64), Calculator uses native Win32 and GDI instead of eframe, egui or OpenGL. It has no third-party runtime dependencies. The `winresource` crate is used only at build time to embed the application icon.

**Current version:** 2.1.0

## Features

### Calculator modes

- **Standard:** Everyday arithmetic, expression evaluation, calculation history and memory functions.
- **Scientific:** Trigonometry, DEG/RAD modes, powers, logarithms and factorials.
- **Graphing:** Plot a single function `f(x)` with direct expression input, zooming and panning. Uses numerical plotting rather than symbolic algebra.
- **Programmer:** Unsigned 64-bit arithmetic, HEX/DEC/OCT/BIN conversion, bitwise operations and bit shifts.
- **Date calculation:** Calculate the difference between dates in days and weeks, or add and subtract days using ISO-formatted dates.

### Unit converters

All 13 converter categories share the same interface, with unit selection menus, a numeric keypad and conversion results.

| Category | Description |
| --- | --- |
| Currency | Convert currencies using a manually entered exchange rate. |
| Volume | Convert units of volume. |
| Length | Convert units of distance and length. |
| Weight and mass | Convert units of mass. |
| Temperature | Convert temperature scales. |
| Energy | Convert units of energy. |
| Area | Convert units of surface area. |
| Speed | Convert units of speed. |
| Time | Convert units of time. |
| Electric current | Convert units of electrical current. |
| Data | Convert digital storage units. |
| Pressure | Convert units of pressure. |
| Angle | Convert angular measurements. |

Currency conversion requires a positive, manually entered exchange rate and does not retrieve live rates. Binary storage units are labelled KiB, MiB and so on. Mach conversions use an approximate speed of sound of 340.29 m/s. A year is treated as a Julian year of 365.25 days.

### Appearance and language

- English is the default language; Danish (Dansk) is also available.
- Dark mode is enabled by default, with an optional Light mode.
- Switch languages and themes immediately from the Settings page in the hamburger menu.
- English uses a decimal point; Danish uses a decimal comma. Both input formats are accepted internally.
- Compact window layout with support for resizing and maximization.
- Scrollable navigation menu using the mouse wheel or arrow keys.
- History panel on wider windows, with a toggle on smaller windows.
- Original Calculator application icon.

Settings are saved automatically in `%APPDATA%\Calculator\settings.ini`, with `%LOCALAPPDATA%` as a fallback. Delete the settings file to restore the defaults. The application updates its client area and supported Windows title bar when the theme changes; native popup menus follow Windows styling.

## Performance and architecture

Calculator is designed to minimize memory consumption, CPU activity and unnecessary background work.

- Native Win32 and GDI rendering without a browser engine or GPU rendering context.
- One application-managed UI thread with a blocking `GetMessageW` message loop. Windows may create additional system threads.
- No polling, timers, background workers or dedicated rendering threads.
- Redraws only in response to input, resizing or Windows paint messages.
- GDI resources are released after use.
- Temporary double buffers are released after each paint. Windows larger than 2.5 million pixels are drawn directly to limit peak memory usage.
- Graph calculations are performed only when the graphing view is rendered.
- Calculation history is limited to 100 entries.
- Release builds use link-time optimization (LTO), size optimization and stripped debug symbols.

The performance goal is to use fewer resources than the built-in Windows Calculator, with a reference measurement of 79.4 MB of memory, 34 threads and 730 handles. These are comparison targets, not verified Calculator performance results.

## Build from source

### Requirements

- Windows 10 or Windows 11 (64-bit).
- Rust with the MSVC toolchain: [rustup.rs](https://rustup.rs/).
- Microsoft Visual Studio C++ Build Tools and Windows SDK.
- An internet connection for the initial build or missing dependencies.

The build script checks for the required Microsoft C++ tools and Windows SDK and automatically downloads and installs them if missing. Administrator approval may be required.

### Build instructions

1. Download or clone the repository.
2. Install Rust if it is not already installed.
3. Run `build.bat` from the project directory.
4. Open the generated executable:

```text
dist\Calculator.exe
```

The script runs the automated tests before compiling the release build.

To build manually after installing the required toolchain:

```powershell
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

The manual release build is located in `target\x86_64-pc-windows-msvc\release\Calculator.exe`.

## Benchmarking

The project includes a benchmark script for measuring and comparing resource usage against the built-in Windows Calculator.

1. Build the release version.
2. Close any running instances of this Calculator application.
3. Open Windows Calculator in Standard mode with an empty history.
4. Run `benchmark.bat` and avoid interacting with either application during the measurement.
5. Review the generated `benchmark-results.csv` file.

Alternatively, run:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\benchmark.ps1 -CompareWindowsCalculator
```

Compare equivalent memory metrics (private working set, total working set or private bytes), window sizes and application modes. Peak working set covers the entire lifetime of the process.

## Project structure

```text
Calculator/
├── assets/
│   ├── calculator.ico
│   └── calculator.png
├── src/
│   ├── main.rs          # Application entry point
│   ├── native.rs        # Native Windows interface
│   ├── model.rs         # Calculator and converter logic
│   ├── math.rs          # Mathematical expression parser
│   └── settings.rs      # Language, theme and preferences
├── .github/workflows/  # Automated build workflow
├── Cargo.toml
├── build.rs
├── build.bat
├── benchmark.bat
├── benchmark.ps1
└── README.md
```

## Version history

### 2.1.0 — Language and themes

- English as the default language, with optional Danish translation.
- Dedicated Settings page, separate from the 18 calculator and converter views.
- Dark and Light themes with immediate switching.
- Automatic per-user settings storage.
- Localized decimal separators, without additional runtime dependencies or background threads.

### 2.0.1 — Build fix

- Fixed match-arm syntax in the native keyboard handler (`src/native.rs`).

### 2.0.0 — Native Windows

- Replaced egui, eframe and OpenGL with native Win32 and GDI.
- Retained all 18 calculator and converter views.
- Added resource benchmarking tools.

## Current limitations

- The native interface is a reimplementation, not a pixel-identical copy of the previous egui version.
- Full accessibility support and standard Windows text-editing controls are not yet implemented.
- Live currency exchange rates are not available.
- The current source package does not include a prebuilt executable.
- Windows compilation and performance measurements for version 2.1.0 have not yet been verified in the development environment.
