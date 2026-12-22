# Windows verification checklist

Run `build.bat` on Windows x64. Inspect all build warnings and errors. The following integration checks are manual; they have not been performed in the source authoring environment.

1. Open the app without media. Confirm it remains responsive and LibVLC does not load before a file is selected.
2. Open an MP3 and a FLAC. Verify play, pause, seek, metadata, volume, mute and stop.
3. Test an AC3 file and an E-AC3 file. Confirm audio can be heard. Test a known H.264/MKV or MP4 with AC3 5.1 audio and verify the audio tracks menu. Three generated samples are included in `test-media`: standalone AC3, standalone E-AC3, and H.264/MKV with six-channel AC3. Their stream codecs were verified with ffprobe, but not played in the app. With FFmpeg installed, you can also generate your own test files:

   ```powershell
   ffmpeg -f lavfi -i sine=frequency=440:duration=5 -c:a ac3 -b:a 192k test.ac3
   ffmpeg -f lavfi -i sine=frequency=440:duration=5 -c:a eac3 -b:a 192k test.eac3
   ffmpeg -f lavfi -i testsrc2=size=1280x720:rate=30 -f lavfi -i sine=frequency=440:duration=10 -t 10 -c:v libx264 -pix_fmt yuv420p -c:a ac3 -b:a 192k test.mkv
   ```

4. Open two different videos and check queue navigation, repeat, end-of-file, subtitle track changes, and external SRT files. Test filenames containing æ, ø, å and spaces.
5. Test resizing, maximize, mini mode, fullscreen, Esc, mouse and keyboard shortcuts and multiple monitors with differing DPI. Confirm no white background is visible around the controls.
6. Compare CPU, GPU and memory use with Windows Media Player using the same local video, playback resolution, decoder availability and window size. In Task Manager, enable GPU engine, GPU, CPU and memory columns. Record idle and playing values after 30 seconds; confirm Video Decode activity where the driver exposes it. No performance threshold is guaranteed.
7. Close during playback, reopen, and check no MediaPlayerLite process remains after exiting.
8. Check audio errors on an unsupported or corrupted file. Verify another file can still be opened.

## v1.0.3 regression

The previous Windows build reached `cargo check` but failed parsing the `api!` macro. All 37 function pointer types are now parenthesized and all void return types are explicit. Run `build.bat --compile-only` to validate all Windows targets, tests and linking before runtime packaging. This version has been statically reviewed; no Rust compiler or Windows runtime is available in the authoring environment.

## v1.0.4 video geometry regression

- Open video in a normal window; maximize during playback, restore, enter/exit fullscreen, and switch mini mode. Repeat while paused. The image should be centered, preserve the original display aspect ratio and use the largest available area. Black bars are expected when aspect ratios differ.
- Open video while already maximized. Repeat on displays at 100%, 125%, 150% scaling. Minimize and restore.
- If output stays at the upper left, use More > Video settings > Fit video to window. Try Direct3D 9 (compatibility) and check playback position, sound and pause state after renderer switch.
- Video layout diagnostics shows target, host, source and direct renderer child dimensions. Capture this dialog if the issue persists.
- This patch has not been compiled or run on Windows in the authoring environment.

## v1.0.5 fullscreen regression

- From normal and maximized windows, enter and exit fullscreen with the mouse button, F11, F and Esc. Verify original placement, title bar and playback position. Repeat at least ten times with video playing, video paused, audio only, and no media.
- Hold F11: it should toggle once per physical keypress. Press the fullscreen button and drag the pointer away before release: the mode should not change.
- Test mini-to-fullscreen and fullscreen-to-mini and verify topmost state and restore placement. Repeat on the secondary monitor with different DPI.
- Check the fullscreen exit icon and transport controls (seek, play, subtitles, volume, More). Verify AC3 5.1 still plays using the included sample.
- Confirm the newest `%TEMP%\MediaPlayerLite-window-<pid>.log` records completed host resizing; record the last line plus Reliability Monitor exception details if there is another crash.
- Two additional unit tests check mode toggle rules and fullscreen button hit geometry. They have been added to the existing Cargo test suite, not executed in the authoring environment.


## v1.0.6 fullscreen auto-hide regression

- Enter fullscreen with a playing video, place the pointer over the video, then wait at least 3.2 seconds. Controls and cursor should disappear; the video host must fill the entire client area.
- Move the mouse over the video or bottom edge. Controls should reappear within one timer interval (normally 100 ms); no decoder restart or position reset.
- Repeat over the transport bar, with a paused video, with audio-only media, and with no media. Hold/drag the timeline for over 3 seconds; it must remain visible until released and idle again.
- Open More/volume/subtitle menus and leave them open. Verify they remain usable; move the pointer to another monitor or Alt+Tab and confirm the cursor is usable outside the player.
- Exit fullscreen with Esc/F11 or the restored Full button, then enter mini mode. Normal controls must remain visible and cursor must be restored. Repeat with automatic and Direct3D 9 rendering.
- Three new Rust tests cover idle timing, hidden fullscreen hit geometry and preservation of normal/mini controls. These were added but not executed in the authoring environment (no Rust toolchain or Windows runtime).
