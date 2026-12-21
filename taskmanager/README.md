# Task Manager Lite

![Task Manager Lite performance page on Windows 11](screenshot.png)

An independent Windows Task Manager-inspired application written in Rust, using only native Windows APIs. No Electron, WebView, WPF, GUI crates, background service, or external Rust dependencies. English by default; partial Danish localization and light mode are available under Settings.

## Build

1. Install Rust (stable, MSVC toolchain) from https://rustup.rs/.
2. Install Microsoft Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
3. Extract the entire ZIP into a folder, then double-click `build.bat`.
4. Open `dist/TaskManagerLite.exe`. The script runs unit tests before building.

Target: Windows 11 / Windows 10 version 1809 or later, x64. Windows must already supply the usual system DLLs. The executable is portable; no installation or elevation is required to view ordinary processes. Use the menu's Run as administrator option if you need additional rights. This app does not replace the original Task Manager or change Ctrl+Shift+Esc or system executable associations.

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

No third-party crates. The sampling rate defaults to 1 second, can be changed to 0.5/3/5 seconds, and falls to at least 5 seconds when minimized. The UI polls a bounded channel and repaints on fresh snapshots or interaction. A full-size bitmap is retained for flicker-free rendering and grows with window size. Large windows therefore consume more graphics memory. Local settings and history are saved under `%LOCALAPPDATA%\TaskManagerLite`. No telemetry or remote transmission.

## Validation

Source-only release. The authoring environment did not contain a Windows runtime, Windows SDK or Rust compiler; native compilation and UI verification must be performed on Windows. The included tests check units, aggregation, process identity keys and x64 FFI layout sizes. They are not a substitute for interactive Windows testing. See TESTING.md.

## Version 1.0.1

- Fixed Rust E0282 in process enumeration: explicitly type the visible-window PID set as `HashSet<u32>` and use the matching callback pointer type.
- Windows release compilation was subsequently confirmed by a user build log for 1.0.1; interactive runtime validation remains pending.

## Version 1.0.2

- Removed unused `Proc::parent`, `Snapshot::history_since` and `Palette::heat` fields and their initializers. The native process-entry layout, persisted history timestamp and row heatmap remain intact.
- Use the console subsystem for test builds so the Rust test harness can display its results; the release executable remains a GUI application.
- This patch has not been compiled or run on Windows in the authoring environment.

## Version 1.0.3

- Enumerate real GPU adapters with DXGI 1.1 and match PDH GPU engine counters by LUID. Ignore unrecognized counters and software/remote adapters; do not create placeholder GPU entries. Display the hardware name even when utilization data is unavailable. GPU index ordering follows DXGI, which can differ from Microsoft's Task Manager ordering.
- Draw navigation, toolbar, window control, search and fallback icons using DPI-scaled GDI primitives; use actual native shell icons for app history and startup items, including quoted paths, expanded environment variables and startup shortcuts. Generic icons remain for inaccessible or missing files. The icon cache is bounded and destroys evicted handles.
- Responsive table widths, compact action toolbar and wrapped performance statistics. Minimum window size is 820 × 520 logical pixels. Columns and labels may still be truncated on small windows.
- Reworked native search with a search icon, clear action, Ctrl+F, Escape, case-insensitive terms, exact numeric process-ID matching and search of process paths/user names. Publisher metadata is still not implemented.
- Added regression tests for adapter filtering/aggregation, native DXGI descriptor layout, startup executable parsing and responsive column widths. Windows compilation and manual rendering verification remain pending.

## Version 1.0.4

- Fix custom title bar and native search EDIT geometry after maximize/restore and live resizing. Window default handling no longer holds the UI reentrancy guard during the Windows move/size modal loop. Caption commands are posted rather than executed inside a paint-sensitive callback.
- Reposition the child EDIT without copying or painting old pixels; invalidate the parent and child together. Handle deferred size notifications using current client dimensions. Disable stale nonclient rectangle copying and clear all physical back-buffer pixels, including fractional-DPI edges.
- Keep native edit colors available during synchronous control notifications; bound the search rectangle away from caption controls and retain the cue while focused.
- Added geometry regression tests. No new dependencies. Windows runtime verification is still required.

## Version 1.0.5

- Processes and Details include Name, PID, Status, User name, CPU, Memory, Disk read (I/O), Disk write (I/O), Threads, GPU, Peak memory, CPU time, Page faults, Handles, Priority, Architecture, Command, Network and Image path. The I/O read/write values are process I/O bytes per second, not physical-disk-only traffic. Memory is private working set; peak memory is peak total working set. Status reports observed process lifetime, not thread scheduling or suspension.
- In 1.0.5–1.0.6, the process tables used horizontal navigation (replaced by the responsive fit-to-window layout in 1.0.7). The Processes menu (…) offers Show all processes (flat list) / Show grouped processes. Sorting and command-line searching remain available. On a group, expand to inspect individual values; group peak, GPU, command and other non-additive fields are intentionally unavailable.
- Unknown values are represented by `None` and displayed as empty cells. Failed or invalid measurements, first rate samples, missing GPU engine counters and incomplete group aggregates are not replaced with zeros. Positive values below display resolution show `<0.1` (or `<0:00:01` for CPU time). History records only observed CPU/I/O deltas; the previous `history.tsv` is left untouched, and `history-v2.tsv` starts a new history to avoid importing ambiguous legacy zeros. Charts break on unavailable samples.
- Process selection and mouse hit testing use the creation identity, including exact group membership. End task, priority and efficiency operations reopen the PID, verify its creation time on that same handle and refuse unverifiable/critical processes. The handle is kept open through the operation. Read-only navigation also checks creation identity. A group whose membership changes loses its action selection, but may stay expanded.
- Per-process GPU activity estimates come from the busiest observed PDH engine associated with a real DXGI adapter; only use samples after consecutive collection and matching process creation identities across scans. PDH does not supply a creation identity, so this is not a guaranteed exact attribution. Missing entries remain unknown. GPU collection now also runs on Processes and Details, which may increase sampling cost compared with 1.0.4.
- Command line uses the native `NtQueryInformationProcess` information class 60; it is not a stable documented Windows API contract and may be unavailable for protected processes or some Windows builds. No fallback fabricates a command from the executable path. Command lines are displayed locally; they are not saved to usage history.
- No external dependencies added. Source checks and ZIP integrity checks were performed; native compilation, unit-test execution and runtime verification have not been performed for this version.

## Version 1.0.6

- Remove unused aggregate network fields `Snapshot::net_recv` and `Snapshot::net_send` and their redundant summations. Individual adapter receive/send metrics and the existing UI are unchanged. No warnings suppressed.
- The user-confirmed 1.0.5 Windows build passed all 16 tests and produced a release executable with one dead-code warning. This patch removes its reported cause; 1.0.6 has not yet been compiled on Windows.

## Version 1.0.7

- Processes and Details fit all 19 columns into the available client width without horizontal scrolling. All column indices remain stable for sorting, search, heatmaps and selection. At 1,400 or more logical pixels of table space, each process occupies one line; between 900 and 1,399 it uses two bands, and below 900 it uses three bands. Each band has its own aligned headers. Vertical scrolling remains necessary for long process lists.
- Tighter column widths, compact headers and cell padding leave more room for measured values. Long text is ellipsized; right-click **View all process information** to open a resizable, read-only native text window showing the selected row's full snapshot values, including the command and image path. Text may be selected and copied. Group rows retain unavailable non-aggregate values; expand the group to inspect individual processes.
- Removed horizontal scroll state, drawing, keyboard navigation and mouse-wheel handlers. The other pages keep their existing column layout. Unknown measurements and PID plus creation-time checks are unchanged. No new dependencies.
- Added two native Rust regression tests for column geometry and order. The layout arithmetic was independently checked with a Python translation over 3,236 widths per process page. This is not a Windows rendering or Rust compilation test.

## Version 1.0.8

- Replaces the multi-line process table introduced in 1.0.7 with a single header and exactly one line per process, in both Processes and Details. Automatic columns prioritize the process name and key resource values; additional columns appear as the available logical table width increases. At 1,683 logical pixels of content width, all 19 fit. No horizontal scrollbar or wrapped process rows.
- The (…) menu offers Automatic columns, Resource usage, Process identity, Technical details, and Command and image path. The current view is checked. These presets together expose all 19 columns even at the minimum supported window size. The selected view is shared between Processes and Details for the current session; the default on launch is Automatic columns.
- Select a row and use the new Process info toolbar action, right-click View all process information, or double-click an individual process to open the existing read-only inspector. Expanding groups still works as before. Full command and path text are available in the inspector. Sorting, search and heatmaps use original logical column indices, not the visible column positions. Resize does not change the process identity or selection.
- Native Win32/GDI and the measurement and process-action code remain unchanged. No new dependencies. Geometry is independently checked in Python; Windows compilation and visual verification are pending.

## Version 1.0.9 — native Performance details

This version adds a dedicated native performance collector (`src/perf.rs`). No new Cargo dependencies, external executables, PowerShell, WMI subprocesses or vendor SDKs are required. The process table and PID/creation-time action guards from 1.0.8 remain unchanged.

- CPU: utilization, average speed, registry-reported base speed, system-wide process/thread/handle counts, uptime, socket and physical/logical core counts, firmware virtualization indication, L1/L2/L3 cache sizes.
- Memory: physical capacity, SMBIOS memory type, configured speed, occupied/total slots, form factor, used/available memory, commit, system cache and paged/nonpaged pools, installed-minus-OS-visible memory, composition bar. Compressed memory is currently unavailable (not measured).
- Disk: physical-drive enumeration, model and bus/seek-penalty information, per-instance PDH activity, read/write rates and response time; physical capacity where permitted; formatted capacity and system/pagefile status for mapped drive letters. Drive-letter totals exclude unmounted volumes, and complicated virtual/spanned volume configurations may not map completely. The transfer graph uses solid read and dotted write.
- Network: adapter LUID, interface name/description, IPv4/IPv6 addresses, DNS suffix, type and link speed; 64-bit interface octet deltas converted to bits/sec. The graph uses solid receive and dotted send. Each adapter is sampled independently, including idle adapters exposed by IP Helper.
- GPU: DXGI LUID identity and capacities; PDH engine utilization and dedicated/shared memory usage; four engine panels and memory graphs. A missing engine sample remains unavailable rather than becoming zero. Driver version/date, physical PCI location and temperature are queried via D3DKMT and its adapter-specific registry key. DirectX support is probed with D3D11/D3D12. Temperature is unavailable when the driver does not return a plausible sensor result; hardware-reserved GPU memory is not measured. Aggregate GPU utilization is an estimate based on available engine samples, not a byte-for-byte match for Windows Task Manager.
- Performance uses a responsive single-screen layout and an optional “View all performance information” dialog from the ellipsis menu for long values. Charts use one-second buckets with gaps for missing samples; CPU and RAM traces continue on other tabs, and specialized disk/network/GPU history starts afresh on opening Performance.
- Slower topology and firmware calls run when entering Performance; disk and network metadata are refreshed every 30 seconds; live values are collected on the existing worker. GPU feature probes run on entry, not every frame. Graph histories are limited to 60 buckets and removed when no longer active.

Data providers: Microsoft Windows SDK `GetLogicalProcessorInformationEx`, `GetSystemFirmwareTable`, `GetPhysicallyInstalledSystemMemory`, `K32GetPerformanceInfo`, `CallNtPowerInformation`, `GetAdaptersAddresses`, `GetIfEntry2`, `QueryDosDeviceW`, storage IOCTLs, `EnumPageFilesW`, PDH, DXGI, D3DKMT and Direct3D. Missing permissions, unsupported counters and missing samples are displayed as blank values. A baseline is needed before rate data is available. Static values may be absent on some virtual machines and OEM hardware. No values are copied from the supplied reference screenshots.

**Validation:** source inspection and Python geometry/ZIP checks only in the authoring environment; Rust/MSVC and Windows were not available, so Windows compilation, native ABI validation, performance measurements and visual tests remain required. See TESTING.md.

Native API reference links for the added providers:
- https://learn.microsoft.com/windows/win32/api/sysinfoapi/nf-sysinfoapi-getlogicalprocessorinformationex
- https://learn.microsoft.com/windows/win32/api/psapi/nf-psapi-getperformanceinfo
- https://learn.microsoft.com/windows/win32/api/iptypes/ns-iptypes-ip_adapter_addresses_lh
- https://learn.microsoft.com/windows/win32/api/netioapi/ns-netioapi-mib_if_row2
- https://learn.microsoft.com/windows/win32/api/pdh/nf-pdh-pdhgetformattedcounterarrayw
- https://learn.microsoft.com/windows-hardware/drivers/ddi/d3dkmthk/ns-d3dkmthk-_d3dkmt_adapter_perfdata

## Version 1.0.10 — process snapshot validity

Processes, Users and Details now use `Snapshot::process_list_valid`. An incomplete or unavailable enumeration is not presented as a complete list: rows, selection and cached row hit targets are cleared, and a localized retry message is displayed until a valid snapshot arrives. This resolves the unused-field warning without suppressing warnings or removing the validity flag. No changes to the performance providers, process identity checks or dependencies. The 1.0.9 Windows build log reported 24 passing tests; 1.0.10 has not been compiled here.

## 1.0.11 – Custom accent color

Open **Settings → Accent color**. Drag on the HSV color wheel to choose hue and saturation, and on the brightness strip to choose the value. The preview displays the exact RGB hex color. **Custom RGB…** opens the native Windows color dialog for precise channel entry; **Reset to default** restores the original blue. Both English and Danish labels are available.

The navigation tint, active indicator, selection, search focus and process heatmap follow the chosen color. The running window's title logo, taskbar/Alt+Tab icon (WM_SETICON) and its own process icon are recolored at runtime. Windows may cache pinned shortcut icons; Explorer's static executable icon is not rewritten. Hardware graphs keep their separate category colors. Very dark or light colors are automatically contrast-adjusted for certain strokes and the logo. Settings are persisted in the existing LocalAppData settings file (older three-field settings remain readable). The wheel raster is cached per light/dark theme, and no new Cargo dependencies are introduced.

## 1.0.12 – Themed Run new task

The owned Run new task window uses the same dark/light palette and live accent color as the main window. The text field remains a native EDIT control; the checkbox and action buttons use owner-drawn native BUTTON controls. Its caption uses DWM theme attributes where supported. The window follows the selected English/Danish language and monitor DPI, supports Tab/Shift+Tab, Enter and Escape, and stays open with an inline error if ShellExecuteW fails. The Windows UAC confirmation itself remains controlled by Windows. Other system dialogs are unchanged.

## 1.0.13 – Blank fields and Windows-aligned CPU/RAM

- Missing values render as empty cells, not dashes, including startup, service, history, users, details and performance views. Empty numeric fields have no heatmap shading. A measured zero still shows zero. Missing graph samples remain gaps; graph axes and grid lines are retained.
- Process RAM uses `K32GetProcessMemoryInfo` with `PROCESS_MEMORY_COUNTERS_EX2.PrivateWorkingSetSize`. The older EX structure is used only for peak working set and page faults if necessary; it is not substituted for private RAM. The program still opens on older Windows, but the private RAM column may be blank there. Active/suspended app accounting and grouping can differ from Microsoft's private APIs.
- Total CPU uses the English PDH `Processor Information(_Total)\% Processor Time` counter, covering all processor groups, with `GetSystemTimes` fallback on machines with up to 64 logical CPUs. Per-process CPU uses kernel + user CPU time, divided by its actual monotonic sampling interval and total logical processors. No frequency multiplier. First samples, failed queries and recycled process IDs do not invent values.
- Total physical RAM, used RAM and system commit come from one `K32GetPerformanceInfo` snapshot. Physical usage falls back to `GlobalMemoryStatusEx` if needed; commit is left blank if unavailable. All views share the same sample.
- Refresh cadence accounts for time spent collecting data; at least 25 ms of sleep is retained to avoid continuous polling under heavy load.
- No new Rust dependencies. Added regression tests for CPU normalization, memory structure ABI, system memory sampling, and blank-vs-zero formatting.

References: [Microsoft CPU metric change](https://blogs.windows.com/windowsexperience/2025/10/16/new-experiences-currently-rolling-out-for-windows-11/), [Microsoft private working set API](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2).

Validation: source changes and ZIP integrity checked; Windows compilation and live side-by-side measurements are not verified in the Linux editing environment. Run `build.bat` to execute tests and compile.
