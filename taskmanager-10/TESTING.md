# Windows verification checklist

- Run build.bat; confirm that cargo test prints its test summary and release compilation finishes successfully without warnings.
- Open TaskManagerLite10.exe alongside Windows Task Manager; compare live process counts, CPU and RAM after two samples.
- Type a process name and PID; clear search; click columns to toggle sorting; expand a process group; scroll through details.
- Start Notepad, find the correct PID, end it only after confirming it contains no unsaved work.
- Confirm the run-new-task dialog starts notepad.exe, and Cancel makes no changes.
- Select CPU, memory, disk, adapters and GPU. Unavailable counters should display a blank value; check resize/maximize/restore and 100%/150% DPI.
- Verify Services lists both running and stopped entries; test start/stop/restart only on a disposable test service. Never stop a critical Windows service to test this application.
- Verify startup enable/disable using a disposable current-user Run entry; compare with the original Task Manager and revert the change. Do not test by disabling a security tool.
- Check that light/dark theme, update speed and English/Danish selection survive reopening.
- Verify app history changes while running and resets; restart and check persistence. The history does not include activity before launch.
- Compare CPU, private memory and working set on the same machine at the same refresh cadence: idle Processes page, idle Performance page, minimized, and active scrolling. Record 60-second medians; avoid measuring during first-run icon loading.

## 1.0.3 regressions
- Compare detected GPU names/count with Device Manager and Microsoft's Task Manager on integrated + dedicated GPU systems. Idle devices must remain visible; unsupported utilization must be unavailable, not a fictional GPU. DXGI order may differ. Test software render adapter filtering.
- Check icons on all pages in dark/light themes at 100%, 125%, 150% and 200% DPI. In Startup apps compare quoted, unquoted, environment-expanded and .lnk paths; in App history check existing records after restart and missing executables.
- Resize continuously, maximize/restore, collapse navigation and change DPI. At 820 × 520, every column must remain within the content bounds; verify header sorting and row selection line up. Verify compact toolbar and wrapped disk statistics.
- Test Ctrl+F from list and native edit, exact PID search, multiword search, Escape, clear icon, no-result state and localized cue. Verify searching does not change window dragging outside the search rectangle.

## 1.0.4 window transitions
- Maximize and restore at least 10 times with the title buttons, double-clicking the draggable title region, Win+Down/Win+Up and dragging from the top of the screen. Verify all caption buttons, search outline, cue and edit text remain visible and aligned, without stale pixels.
- Drag all window edges and corners, including repeated transitions between 820 and 1250 logical pixels. Verify table/header alignment, no ghost rectangles, and correct mouse hit targets.
- Repeat with search text and caret active, on Performance (search hidden), on Settings, and with light/dark mode. Check minimize/restore and monitor changes at different DPI.
- These are manual Windows checks, not tests performed in the authoring environment.


## 1.0.5 measurement and identity regressions
- Run the added unit tests for missing deltas, measured zero, small-value formatting, strict aggregation and group identity. Verify the complete build log.
- Inspect both Processes and Details at 820×520 and maximized. Inspect all 19 columns without horizontal scrolling (use column presets in 1.0.8 and later). Sort by each numeric column. Use the Processes menu to switch grouped/flat mode. Search a command-line argument and an exact PID.
- Start a test process, check that initial CPU/I/O rates are unavailable, and verify subsequent measured zeros. Compare handle/thread counts, peak working set and cumulative CPU time with Windows Task Manager. Check inaccessible processes show blank values, not zeros. On an unsupported GPU counter, check that the app does not infer zero. Compare GPU activity to Windows with the caveat that PDH attribution is approximate.
- For a group with an unavailable member verify the aggregate is blank. Expand it to inspect each process. Verify changing group membership clears the selected group without changing the expansion state.
- With a disposable process, select it, let it exit, then attempt an action on the old selection. The action must not target a replacement process. Test priority and efficiency changes only on a disposable process. The unit test also checks the same PID with the wrong creation time and the guarded rejection of the app's own process.
- Verify memory/disk counters and graph gaps, and verify history-v2 persists independently of old history.tsv. Legacy data must remain untouched. Compare CPU/RAM benchmarks at equal sampling intervals; no benchmark claim is made for this update.

## 1.0.6 warning cleanup
- Rebuild using build.bat; expect no dead-code warning for the removed fields and all 16 existing tests to pass. Verify per-adapter Send and Receive values on Performance. Windows compilation and runtime tests for 1.0.6 are pending.

## 1.0.7 responsive process tables
- Resize Processes and Details, maximize/restore, snap left/right, and collapse/expand the navigation. All 19 logical columns must be present in their original order, with no horizontal scrollbar. Check transitions around 900 and 1,400 logical pixels of available table width.
- Confirm each band's headers line up with the cells below; click headers in all bands to sort. Verify group expansion, selection, vertical scrolling, and PID creation-identity protections.
- Inspect a long command line and image path via right-click > View all process information. Resize the inspector and copy text. Confirm unavailable values remain blank.
- Expect 18 unit tests when compiling on Windows; new tests and native rendering have not been run here.

## 1.0.8 single-line responsive process tables (supersedes the 1.0.7 layout checks)
- In Processes and Details, resize from 820 logical pixels to maximized, restore, snap and collapse the navigation. Confirm exactly one header and one line per process (26 or 23 logical pixels respectively), no empty section-header bands, no horizontal scrollbar and no clipped rightmost column boundary. Automatic mode may hide lower-priority columns when they do not fit; all 19 become visible at 1,683 logical pixels of table space.
- Check the five column presets in the (…) menu at minimum size and maximized. Confirm the selected preset is checked, sorting clicks target the correct logical column, and values/heatmaps align with their headers. All 19 columns are available across the explicit presets. Search a hidden field and confirm matching still works.
- Select a process, open Process info from the toolbar (icon-only at narrow widths), double-click a leaf process, and use the existing right-click inspector. Verify full snapshot values remain available. Double-click groups to expand; check selected identities survive resize and actions still validate PID plus creation time.
- Run build.bat: expect 18 tests, including the two updated geometry tests. Native Windows compilation and rendering have not been performed in the authoring environment.

## 1.0.9 Performance provider tests

Run `build.bat`. In addition to existing tests, check `data::perf::tests` (native structure sizes, disk parsing, malformed SMBIOS and GPU LUID/engine separation) and `ui::performance_layout_tests` (history gaps and stats geometry). These new Rust tests have not been executed in the authoring environment.

Manual Windows checks:
1. Open Performance at 820×520, 950×570, 1250×760 and maximized; resize and restore at 100%, 125%, 150% and 200% DPI. CPU, Memory, each disk, each Ethernet/Wi-Fi adapter, and each GPU must remain selectable; no horizontal scrolling. Use the ellipsis inspector to read full strings.
2. Compare CPU topology, logical processors, cache, speed, process/thread/handle counts and uptime with Windows Task Manager. Registry base speed and averaged current speed can differ from Microsoft's estimates. Compare memory totals and pool sizes; compressed memory must remain unavailable rather than zero.
3. On a PC with multiple disks, perform I/O on one disk only; confirm that the matching disk changes. Compare actual drive letters, capacity and pagefile state; if access is denied, values remain unavailable.
4. Copy a large file over Ethernet and Wi-Fi independently; verify receive/send direction, idle adapter measured zero only after a baseline, IPv4/IPv6, and adapter aliases. Disconnect/reconnect and verify rediscovery.
5. On a system with NVIDIA and Intel graphics, verify that each physical adapter has its own engine and memory charts. Compare temperature if the driver supports D3DKMT. Try video playback and a 3D application on different adapters. No phantom adapters or synthetic engine samples should appear.
6. Change refresh speed; check missing seconds appear as gaps rather than zero. Compare CPU/RAM usage of Task Manager Lite 10 while on Performance, Processes, and minimized. Test Windows 10 and 11. No actual CPU/RAM performance guarantee has been benchmarked.

## 1.0.10

Run build.bat and verify 24 tests pass without the unused `process_list_valid` warning. When process enumeration fails or returns a partial snapshot, Processes, Users and Details should show an unavailable/retrying message, no partial rows, and no active process selection. A subsequent valid snapshot should restore the list. An empty search on a valid snapshot should still show the normal no-results message. These are manual regression checks, not executed tests.

## 1.0.11 accent color checks

New Rust unit tests cover sampled RGB/HSV round-trips, exact hex parsing, wheel center/edge and brightness zero, and icon alpha/mask preservation. They are included in build.bat; not executed in the packaging environment (no Rust toolchain). On Windows, test the following manually:

- Open Settings, select red/green/purple using the wheel and drag beyond the wheel edge. Verify instant color updates and mouse capture release.
- Change brightness to both extremes; use Custom RGB to enter arbitrary exact channel values and cancel to retain the previous color.
- Switch themes, resize, maximize and restore; check wheel controls, text contrast and title/taskbar icon.
- Close and reopen; confirm exact chosen color persists. Reset to default and confirm original blue returns after restart.
- Verify original three-token settings still load and hardware category chart colors remain unchanged.
- Inspect GDI object/USER object counts after repeated color changes; window icons and old edit brushes should be released.

## 1.0.12 themed task dialog

Build with build.bat; three additional unit tests check logical layout, foreground selection and DRAWITEMSTRUCT ABI. They have not been executed in the packaging environment. On Windows, manually open Run new task in dark and light mode with several custom accent colors; check the caption, edit, checkbox, primary and secondary buttons. Change theme while the dialog is open, verify Enter, Escape, Tab/Shift+Tab and Space on the checkbox, launch notepad.exe, try an invalid executable, and test the elevation checkbox with Windows UAC. Move between monitors at different DPI. Repeat open/close and check GDI resources. DWM caption color support depends on the Windows version.

## 1.0.13 – CPU / RAM and missing values

1. Run `build.bat`; verify the new normalization, memory ABI, native memory snapshot and blank formatting tests pass.
2. Open both task managers with 1-second (Normal) refresh on current Windows 11. Compare total CPU and physical memory on Performance and Processes. Allow several samples; compare 30–60-second averages rather than requiring identical instantaneous readings.
3. Run a sustained single-thread CPU load. On an 8-logical-CPU machine, one fully busy thread should contribute roughly 12.5%; compare a fully loaded machine as well. Test different refresh speeds and process creation/exit.
4. In Microsoft Task Manager Details enable Memory (private working set), not Working set or Commit size. Compare by PID with Lite. Test a browser group, a newly opened process, and shared-memory-heavy processes. Peak RAM remains peak total working set.
5. Check every tab for empty missing fields (no em dashes, no placeholder shading, no orphaned slash in compound stats). Actual measured zeros must remain visible. Missing chart samples must not become zero.
6. On an older Windows release without EX2 support, confirm it still runs and peak working set/page faults are preserved; unknown private RAM stays blank. Confirm inaccessible process actions are still guarded by creation identity.
7. On machines with more than 64 logical processors, confirm the PDH total covers all groups; if that counter is not available, CPU total is blank instead of incorrectly using just one group.

These checks require Windows. They have not been executed in the editing environment.
