# Snipping Tool Lite

![Snipping Tool Lite main window](screenshot.png)

A small, native Windows 10/11 screenshot and screen recording application written in Rust. The layout is modeled on the Windows 11 Snipping Tool reference screenshots, with a centered photo canvas and a floating capture toolbar. Uses the Windows APIs directly, without Electron, WebView, .NET, a browser or external Rust crates.

## Changes in 1.0.1

- Fixed MSVC LNK2019/LNK1120 errors for all 11 Media Foundation GUIDs by embedding the SDK GUID constants instead of importing them as DLL data.
- Removed unused `Action::Play`; the resume icon and pause/resume behavior are unchanged.
- No new dependencies or UI changes.

## Build

1. Install stable Rust from https://rustup.rs/ (MSVC toolchain).
2. Install Visual Studio Build Tools with **Desktop development with C++** and a Windows 10/11 SDK.
3. Extract the entire archive and run `build.bat`. It finds the MSVC environment, runs the Rust unit tests and builds the release executable.
4. Open `dist/SnippingToolLite.exe`.

Alternatively, in the x64 Native Tools command prompt:

```bat
rustup target add x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

A Windows GitHub Actions workflow is included. When moving the app into a monorepo, adjust the workflow's working directory and artifact path. No installer is included; the portable EXE does not change file associations, Windows default applications, registry shortcuts or system settings.

## Capture

- Rectangle, window, full virtual desktop and freeform screenshot modes.
- Floating dark capture toolbar, dimmed desktop, crosshair and selection preview.
- Multiple monitors and per-monitor DPI-aware window sizing. The overlay captures the virtual desktop in physical pixels; its toolbar is positioned over the monitor containing the cursor.
- Optional 3, 5 or 10 second delay, automatic copying and a red screenshot border.
- Color picker: click the eyedropper on the capture toolbar and then a pixel to copy its hex color.
- Text actions: select the OCR icon and capture a region, or use the OCR icon on the editor after capture.
- Esc cancels an active capture. The desktop image is released when the overlay closes.

## Editor

- Centered image display, aspect-ratio-preserving scale-to-fit (no panning or automatic enlargement).
- Pen, highlighter, configurable stroke width and pen color. Click the selected pen or right-click it for its settings.
- Eraser removes annotations, not original pixels. Right-click for erase all.
- Rectangles, ellipses, lines and arrows; choose from the shapes menu.
- Crop, undo and redo. Annotations and crop operations are stored as commands rather than full-image snapshots.
- Native open/save dialogs; PNG, JPEG and BMP export, and image copying to clipboard. Transparent freeform areas are retained in PNG; clipboard interoperability depends on the destination application's DIB handling.
- Open images supported by GDI+ (PNG/JPEG/BMP/GIF/TIFF; first frame only).
- Edit in Paint opens an exported temporary PNG in PaintLite if `PaintLite.exe` is next to SnippingToolLite, otherwise Microsoft Paint. A successful handoff leaves the temporary file in the user's temp directory so Paint can continue reading it.
- The Share icon provides copy/save actions; it is not the Windows share sheet.

## Recording

Select the video camera, click New, select a rectangle, window or full screen, then choose an MP4 destination. A floating control allows pausing, resuming and stopping. Recordings use a dedicated worker and native Media Foundation H.264 at a nominal 15 FPS. Frames are sampled via GDI; there is no FFmpeg or additional encoder to install. The encoder writes a temporary MP4 beside the destination, finalizes it and moves it to the chosen path only after successful completion. Failed encodes do not replace the original target file.

- Video-only (no microphone/system audio).
- Selected area 16–4096 pixels per dimension; odd dimensions are rounded down for H.264.
- H.264 encoder availability and frame rate depend on the machine. Windows N may require the Media Feature Pack.
- Capture control requests exclusion from capture (supported on Windows 10 2004 and later). On some systems it may still be visible or blacked out.
- GDI cannot capture DRM-protected content, the secure desktop or some exclusive fullscreen applications. Window mode captures the visible desktop rectangle, not hidden or obscured window contents.

## Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+Alt+S | Start screenshot while the app is running |
| Ctrl+Alt+R | Start recording selection while the app is running |
| Ctrl+N | New capture |
| Ctrl+O | Open image |
| Ctrl+S | Save image |
| Ctrl+C | Copy image |
| Ctrl+Z | Undo |
| Ctrl+Y / Ctrl+Shift+Z | Redo |
| Esc | Cancel capture / reset active editing tool |

Windows' own Win+Shift+S shortcut is intentionally not overridden. Global shortcuts may be unavailable if another program has registered them. The About dialog reports registration status. There is no background process after exiting.

## Settings

English is the default language. Switch between English and Danish or light and dark mode under `…`. Preferences are saved in `%LOCALAPPDATA%\SnippingToolLite\settings.ini`. No network requests, telemetry, account or cloud storage are required.

Text recognition uses the local Windows OCR engine via the inbox Windows PowerShell/WinRT bridge. It runs only when invoked and requires an installed OCR language and an available Windows PowerShell runtime. The recognized text is copied to the clipboard. OCR has not been validated on all editions or language packs.

## Architecture and performance

- Native Win32 message loop: no polling or rendering timer while idle.
- GDI DIB sections for capture and preview; a single frozen screen bitmap during selection, dropped afterwards.
- GDI/GDI+ drawing, cached antialiased icon masks, reusable editor backbuffer and clipped selection invalidation.
- Command-based editing history; temporary export buffers are created only when needed.
- Recording worker and timer run only during recording; OCR worker and timer only during OCR.
- Release build uses LTO, one codegen unit, stripped symbols and abort-on-panic.
- Actual memory/CPU consumption and pixel fidelity require measurements on a real Windows system. No benchmark or successful Windows executable is claimed for this source delivery.

## Files

- `src/app.rs`: native windows, interaction, capture, editor, menus and settings.
- `src/core.rs`: geometry, selection, annotation history and unit tests.
- `src/image.rs`: GDI capture buffers, GDI+ image I/O, compositing and clipboard.
- `src/ui.rs`: layout, theme and antialiased icon rendering.
- `src/recording.rs`: native H.264 MP4 recording worker.
- `src/ocr.rs`: local OCR bridge.
- `src/win.rs`: Windows FFI types and declarations, adapted from the supplied PhotoViewerLite code.
- `assets/`: original vector icon shapes, generated alpha masks, icon and DPI-aware Windows manifest.

## Validation checklist

Run `build.bat` to execute core tests and compile the Windows target. Then manually check screenshot modes on single and multi-monitor setups; 100%, 125%, 150% and mixed DPI; Alt+Tab, minimize, maximize and restore; drawing/cropping/undo/redo; clipboard and each file format; video stop/pause/orientation; OCR with Danish and English language packs. The source was statically checked for delimiter balance and asset completeness. The Windows compiler, Windows desktop and SDK were unavailable during this delivery, so compilation, runtime behavior and exact reference fidelity remain unverified.

Reference: Microsoft Media Foundation sink writer tutorial, https://learn.microsoft.com/en-us/windows/win32/medfound/tutorial--using-the-sink-writer-to-encode-video
