# Media Player Lite — 1.0.6

A native Rust / Win32 media player for Windows 10 and Windows 11 (x64). Inspired by the Windows Media Player layout, with an independent dark UI, large media canvas, timeline, centered transport controls and compact action menus.

## Build and run

1. Install Rust stable with the MSVC toolchain (https://rustup.rs/).
2. Install Microsoft Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
3. Extract the source ZIP and run `build.bat` in the project directory.
4. Open `dist\MediaPlayerLite.exe`. Keep `dist\vlc` beside it. The first build downloads the official VLC 3.0.24 x64 ZIP (~83 MB), validates its published SHA-256 and copies the runtime. No separate VLC installation is needed. The Rust executable is small, but the codec pack occupies more disk space.

For an offline build, extract a trusted VLC 3.x Windows x64 ZIP and place its `libvlc.dll`, `libvlccore.dll`, `plugins` directory and associated files in `vendor\vlc` before running the build. The automatic download is not required in this mode. `build.bat` does not install system codecs or modify file associations. The program accepts a media path as a command-line argument, so Windows Open With can be used manually.

### Build troubleshooting

`build.bat` delegates to `build.ps1`, streams output to the console and writes a uniquely named `build-<timestamp>-<pid>.log`. At the end it copies this to `build.log` if that file is writable. A locked `build.log` is no longer a build failure. Visual Studio environment setup runs in a separate cmd process and is captured in memory. The console remains open even on errors. No external Rust crates are needed. To isolate compiler errors from runtime downloads, run `build.bat --compile-only`; the resulting EXE is in `target\x86_64-pc-windows-msvc\release`. Run normal `build.bat` to package LibVLC. For automation, pass `--no-pause`. If the resource compiler fails, Cargo logs a warning and builds without the custom icon/manifest; set `MPL_SKIP_RESOURCES=1` to explicitly disable the resource step. If compilation fails, send the complete uniquely named log printed at the end (or `build.log` if updated).

## Supported playback

The LibVLC engine supports standalone AC3 (Dolby Digital), E-AC3 (Dolby Digital Plus), AC3/E-AC3 audio inside video containers, DTS, AAC, MP3, FLAC, WAV, Ogg, Opus and many other codecs. Common video containers include MP4, MKV, AVI, MOV, MPEG-TS, WebM and WMV. H.264, HEVC and other hardware-decodable codecs use GPU acceleration when supported by the driver and LibVLC. AV1 may use software decoding depending on the machine. AC3/E-AC3 can be decoded to PCM; the application does not currently expose a dedicated HDMI bitstream/passthrough setting. Actual multi-channel output depends on the Windows audio configuration and device.

## Features

- Local video and audio, multi-file opening, drag and drop, command-line paths.
- Native Win32 windows, GDI rendering and native Windows file dialogs/menus.
- Playback queue with previous/next, shuffle and repeat.
- Play/pause, stop, 10-second backward and 30-second forward skips, draggable seek bar.
- Volume and mute, playback speeds, equalizer presets.
- Audio track selection, embedded subtitle selection and external subtitle files.
- Metadata title/artist, file properties, playback duration, video resolution.
- Fullscreen mode, always-on-top mini player, DPI-aware sizing and dark title bar.
- One main window, no Chromium, WebView, Electron, .NET or Rust crate dependencies.

## Fullscreen auto-hide

After three seconds without mouse movement or interaction in foreground fullscreen, the transport bar and cursor are hidden and the video host fills the entire client area. Mouse movement reveals the controls again (the fullscreen timer checks every 100 ms, including over renderer child windows and during pause). The controls stay visible during timeline dragging and mouse-button interactions. Leaving fullscreen restores normal controls and stops the fullscreen-only timer. The video HWND and codec session remain unchanged; only the host geometry changes. Black letterboxing may still be present due to aspect ratio. Cursor handling uses native Win32 cursor messages and does not change Windows system cursor settings.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+O | Open media |
| Space | Play / pause |
| Left / right | Back 10 s / forward 30 s |
| Up / down | Volume |
| M | Mute / unmute |
| F / F11 | Fullscreen |
| Esc | Exit fullscreen / mini player |
| Ctrl+N / Ctrl+P | Next / previous |
| Ctrl+I | Properties |
| Ctrl+Shift+E | Equalizer presets |

## Performance design

LibVLC is loaded lazily, only when opening media; its video output targets a child HWND directly instead of passing decoded frames through Rust buffers. LibVLC's automatic hardware decoder selection is enabled. The native UI uses the Windows message loop, no continuous render loop; time/status are refreshed every 250 ms during playback and once per second while paused or minimized. The timer stops after playback ends, on errors and when stopped. GDI painting uses an offscreen bitmap the size of the invalidated region (normally only the transport bar), instead of repeatedly redrawing the whole screen. File caching is set to 300 ms. Idle startup does not load the codec runtime. No library scanning or background metadata downloads are deliberately started by the app.

## Validation and current limitations

`build.bat` runs the unit tests, builds the release executable and packages the VLC runtime into `dist`. The Windows 11 and ARM64 platforms have not been tested. The source tree is also embedded in the Windows Lite Apps installers, which download the same VLC runtime during installation.

Tested on Windows 10 x64 (build 19044): the build, the window start, playback of an AC3 audio file and an MKV file with AC3 audio, and Direct3D 11 hardware decoding. Not yet tested: E-AC3 audio, subtitles, fullscreen and the ARM64 build. No RAM or CPU numbers are claimed. See `TESTING.md` for the full smoke-test and comparison procedure.

This version implements the player view, not a complete clone of Windows Media Player's library. Album artwork is represented by a music-note placeholder; device casting, editable multi-band EQ, Clipchamp integration, persistent settings and a scanned music/video library are not implemented. Menus are native Windows menus and may use the system menu theme. The player is English by default. Some media files may need codecs not present in the shipped engine or may be damaged/DRM-protected.

## Video size and renderer

Video automatically fits the available area while retaining its aspect ratio. Under More (…) > Video settings, choose Fit video to window or Direct3D 9 (compatibility) if the default renderer has a geometry issue. Switching renderers restarts the current media and attempts to restore its position; track choices may need to be reapplied. The diagnostics option shows the video host and renderer window sizes.

## Fullscreen troubleshooting (1.0.6)

Use the fullscreen button, F or F11 to toggle borderless fullscreen, and Esc to restore the previous window placement. Fullscreen keeps the video host HWND and playback session intact; it does not explicitly change the renderer or reinitialize the decoder. Mode changes happen after input dispatch, and video size follows the host. If the application exits or hangs, open `%TEMP%` and send the newest `MediaPlayerLite-window-<pid>.log`. For a crash, also check Windows Reliability Monitor (`perfmon /rel`) for the faulting module and exception code. The log contains only window-mode transitions and dimensions. If the automatic renderer still fails, try More > Video settings > Direct3D 9 (compatibility) before entering fullscreen.
