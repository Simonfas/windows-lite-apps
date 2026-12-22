## 1.0.6

- Hide fullscreen transport bar and cursor after 3 seconds of inactivity; reveal on mouse movement or interaction.
- Expand the video host to the entire client area while controls are hidden, with no invisible button hit targets.
- Fullscreen-only 100 ms timer independent of playback; protect scrubbing, mouse capture and foreground changes.
- Keep deferred layout and the same LibVLC video host, without codec calls during visibility transitions.
- Add fullscreen idle and hidden-layout regression tests. Windows runtime verification remains required.

## 1.0.5

- Defer fullscreen/mini/restore transitions until after input dispatch. Trigger mode buttons on mouse release and ignore repeated mode keydown events.
- Save and restore window placement, verify monitor and fullscreen style, restore on failed fullscreen positioning.
- Resize the same video host without calling LibVLC aspect/scale functions from window geometry changes. Automatic scale is still configured when opening media.
- Keep fullscreen exit button visible, with an inward-arrow icon.
- Add mode transition diagnostics in `%TEMP%\MediaPlayerLite-window-<pid>.log` and regression unit tests.
- Windows runtime verification is still required.

# Changelog

## 1.0.4
- Explicit automatic video scaling and original aspect ratio on media open, output startup and host resize.
- Synchronize the video host to the content area, including deferred Win32 layout after reentrant size messages; skip minimized geometry.
- Video settings: Fit video to window, automatic or Direct3D 9 renderer, and read-only geometry diagnostics. Switching renderer restarts active media and attempts to restore position and paused state.
- Preserve the native rendering path and existing AC3/E-AC3 decoder support. No CPU frame-copy loop added.

## 1.0.3

- Fix Rust macro parsing for all 37 LibVLC function pointer declarations by delimiting type fragments with parentheses. Explicit `-> ()` for all void-returning functions.
- Preserve the working PowerShell build and AC3/E-AC3 runtime.
- Windows compilation and playback still require validation on Windows.

# 1.0.2

- Replaced nested batch redirection with a PowerShell build driver.
- Visual Studio setup runs in a separate cmd process; environment is imported in memory without logging environment values.
- Unique per-run diagnostic log; build.log is a best-effort copy only.
- Live command output, explicit exit-code checks, and nonfatal logging errors.
- Retained compile-only/no-pause options, Cargo checks/tests and VLC packaging.
- Playback code is unchanged apart from version metadata.

Validation: static inspection only; Windows PowerShell and Rust are not available in the authoring environment.

# 1.0.1

- Build errors now retain the console and write all command output to build.log.
- MSVC x64 environment, SDK, linker and toolchain checks; offline Cargo check, tests and release build.
- Compile-only and no-pause switches; runtime packaging isolated from compilation.
- Resource compilation uses staged ASCII filenames and a documented fallback.
- Canonical VideoLAN download URL; checksum cache handling and reduced PowerShell download overhead.
- Improved startup and LibVLC error diagnostics and modal repaint handling.
- Native Win32 UI and AC3/E-AC3 decoder support retained.

Validation: source inspected and ZIP checked. Rust and Windows are unavailable in the authoring environment; no successful compiler or playback run is claimed.
