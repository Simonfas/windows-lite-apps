# Task Manager Lite 10

![Task Manager Lite 10 performance page on Windows 10](screenshot.png)

An independent Windows Task Manager-inspired application written in Rust, using only native Windows APIs. No Electron, WebView, WPF, GUI crates, background service, or external Rust dependencies. English by default; partial Danish localization and light mode are available under Settings.

## Build

1. Install Rust (stable, MSVC toolchain) from https://rustup.rs/.
2. Install Microsoft Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
3. Extract the entire ZIP into a folder, then double-click `build.bat`.
4. Open `dist/TaskManagerLite10.exe`. The script runs unit tests before building.

Target: Windows 10 version 1809 or later, x64. Windows 11 may also work; this edition is designed for Windows 10. Windows must already supply the usual system DLLs. The executable is portable; no installation or elevation is required to view ordinary processes. Use the menu's Run as administrator option if you need additional rights. This app does not replace the original Task Manager or change Ctrl+Shift+Esc or system executable associations.

## Features and measurement semantics

| Page | Implementation |
| --- | --- |
| Processes | Grouped executable processes, apps/background/system grouping, expand/collapse, sorting, PID/name/path search, 19 columns (including CPU, RAM, I/O, GPU, threads, handles, command line), grouped or flat view, heatmap, context menu |
| Performance | CPU, memory, aggregate physical disk busy time/throughput/latency, network adapters, GPU engine activity estimate where PDH data is available; rolling 60 samples |
| App history | Locally sampled CPU and I/O usage, persisted while the app runs; reset supported |
| Startup apps | Registry Run entries (64/32-bit machine and current user) and startup folders; Windows StartupApproved compatibility setting |
| Users | Process owner grouping and resource totals, expand to processes |
| Details | The same 19 columns as Processes, as a flat list |
| Services | Native Service Control Manager enumeration and start/stop/restart; open services.msc |
| Settings | Theme, partial Danish translation and sampling interval; persistent preferences |

Process actions check the selected PID and creation timestamp against the very same opened process handle used for the mutation; protected/critical processes and the application's own PID cannot be terminated by this app. End-task and stop/restart-service operations require confirmation. Windows may deny other operations. Efficiency mode requests EcoQoS and idle priority; disabling requests normal priority (it does not restore a previous custom priority).

**Differences from Microsoft Task Manager:** process grouping is based on executable path and visible windows, not Windows' private app identity/grouping internals. Memory uses private working set (resident private RAM), excluding shared pages. Peak memory still reports peak total working set. Private working set requires Windows 10/11 22H2 with the September 2023 update or newer; on older builds the value is left blank if unsupported. Per-process I/O includes operations other than physical disk activity. Per-process network data is not implemented and leaves the field blank. CPU uses standard time-based utilization, consistent with the newer Windows 11 Task Manager metric; older Windows versions may use CPU Utility. Independent sampling windows and internal grouping can still produce different values. The GPU activity value is an estimate based on the busiest observed engine of each DXGI hardware adapter (process contributions are aggregated per engine and capped at 100%); it is not exact GPU utilization. Some drivers do not expose counters. Disk graphs are aggregate across physical disks, while capacity refers only to the system drive. Network graphs show receive throughput with separate current send/receive values. App history does not import Windows history or record activity while closed; short-lived processes can be missed. Startup impact, publisher metadata, packaged startup tasks, BIOS time, detailed service groups, descriptions, thread controls, and per-process network accounting are not implemented. StartupApproved is a Windows compatibility convention rather than a stable documented public management API. The layout is a close recreation, not a pixel-identical clone of Windows' proprietary UI. No claim is made that measured CPU/RAM consumption is lower than the original until Windows benchmarks are performed.

## Architecture

- `src/win.rs`: minimal, explicitly declared Win32 FFI; native USER32, GDI32, Kernel32, Advapi32, PDH, Shell32, DWM.
- `src/data.rs`: a single sampling thread; Toolhelp, PSAPI, process timings, service control, registry, local history, performance counters.
- `src/ui.rs`: custom-drawn, DPI-scaled GDI UI, native search edit and run-task dialog, native context menus, cached icons, double-buffered drawing; only visible rows rendered.
- `src/main.rs`: Windows entry point.

No third-party crates. The sampling rate defaults to 1 second, can be changed to 0.5/3/5 seconds, and falls to at least 5 seconds when minimized. The UI polls a bounded channel and repaints on fresh snapshots or interaction. A full-size bitmap is retained for flicker-free rendering and grows with window size. Large windows therefore consume more graphics memory. Local settings and history are saved under `%LOCALAPPDATA%\TaskManagerLite10`. No telemetry or remote transmission.

## Validation

Source-only release. The authoring environment did not contain a Windows runtime, Windows SDK or Rust compiler; native compilation and UI verification must be performed on Windows. The included tests check units, aggregation, process identity keys and x64 FFI layout sizes. They are not a substitute for interactive Windows testing. See TESTING.md.

## Version 1.0.1

Independent Windows 10 edition with its own executable, package identity, settings and usage history. Inherits the classic Windows 10 interface and fixes from Task Manager Lite 1.0.15.

## Version 1.0.3

- Resource heatmaps now follow the selected accent color in light and dark themes.
- Added regression tests for accent changes and heat intensity.

## Version 1.0.2

Renamed to Task Manager Lite 10. The executable now embeds a default icon resource for Windows Explorer and pinned taskbar shortcuts. Runtime accent icons remain supported. Unpin the old executable and pin the new executable from its permanent location.
