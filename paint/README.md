# PaintLite 1.0.1

![PaintLite with its ribbon](screenshot.png)

An independent, native Rust image editor for Windows 10/11 x64, inspired by the current Microsoft Paint ribbon layout. No Electron, WebView, .NET runtime, account, network access or AI services are required at runtime.

## What's new in 1.0.1

- Removed both Windows non-client scrollbars. Wheel scrolling, Shift+wheel, space-drag and the Pan tool still navigate enlarged images.
- Toolbar clicks use capture and activate only on release over the same visible action; rapid successive clicks and dragging away are handled separately.
- Pending layout changes are painted before hit testing, and hover identity is independent of tooltip text. The menu that is actually open stays highlighted.
- Replaced toolbar glyphs with action-specific GDI vector icons; shape icons use the existing shape geometry. Undo and redo have disabled states. Color swatches have larger hit areas.
- Native popup menus have owner-drawn rows matching the selected dark/light theme, including checked items, separators and shortcuts. Native Windows menu navigation is retained.
- Added five Windows-only click-routing unit tests. These are included in `cargo test` but have not been executed in the packaging environment.

## Build and run

1. Install stable Rust (https://rustup.rs/) and Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK.
2. Extract this archive into its own folder.
3. Run `build.bat`. It initializes the MSVC environment, adds the x64 Rust target, runs tests and compiles an optimized executable into `dist\PaintLite.exe`.
4. Open `dist\PaintLite.exe`. Optional: `install.bat` copies the executable to your local Programs folder and adds a Start menu shortcut. `uninstall.bat` removes only that executable and shortcut. Neither script changes file associations or Windows defaults. If PowerShell execution policy blocks a script, launch the executable directly instead.

The executable is built locally and is not included in this source archive. GitHub Actions configuration is included for a standalone repository. If the project is in a subdirectory of a monorepo, move the workflow to the root `.github/workflows` and adjust its working directory and artifact paths.

## Features implemented in source

- Paint-style ribbon, dark/light themes, English by default, Danish option, native window controls, recent files and unsaved changes prompt.
- Pencil, five brush styles (round, square, marker, calligraphy approximation, airbrush approximation), eraser, fill bucket, color picker, text, magnification and pan.
- Primary/secondary colors, palette and native custom color dialog, stroke size and opacity.
- 21 shape tools, shape outline and optional fill. Curve is a simple arc, not a fully editable Bézier tool.
- Rectangular selection, move, crop, cut/copy/paste using native Windows CF_DIB bitmaps (24/32-bit uncompressed). Clipboard operations flatten transparency to white; pasted images are opaque.
- Resize image or canvas, rotate, flip, import to canvas, drag/drop, open image from command-line argument.
- Layers with visibility, reorder, rename, duplicate, delete, merge down and flatten; `.plite` is a custom layer-preserving format, not a Microsoft Paint project format.
- File formats: PNG, JPEG, BMP, GIF, TIFF, WebP, ICO; PNM-family reading is also supported. GIF is handled as a static frame, not an animation editor. Image format capabilities depend on the image codec.
- Zoom, rulers, pixel grid (at 400% or above), thumbnail preview, status bar, full screen, collapsible ribbon, Windows print dialog and set wallpaper.

## Keyboard shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S | New / Open / Save |
| Ctrl+Shift+S | Save project |
| Ctrl+P / Ctrl+E | Print / Canvas properties |
| Ctrl+Z / Ctrl+Y | Undo / Redo |
| Ctrl+X / Ctrl+C / Ctrl+V | Cut / Copy / Paste |
| Ctrl+Shift+C | Copy merged visible layers |
| Ctrl+A / Delete | Select all / Delete selection |
| Ctrl+R / Ctrl+G | Rulers / Grid |
| Ctrl+mouse wheel | Zoom |
| Shift+mouse wheel | Horizontal scroll |
| Space+drag / H | Pan |
| B / P / E / F / I / T / M | Brush / Pencil / Eraser / Fill / Picker / Text / Selection |
| X | Swap colors |
| + / - | Zoom in / out |
| F11 / Esc | Full screen / Leave full screen or deselect |
| Right-click Text icon | Choose text size |
| Ctrl+Enter | Commit text |

## Architecture and resource use

`src/canvas.rs` owns raster drawing, layers, history, file encoding and decoding. Pixels are 32-bit ARGB. `src/win.rs` uses direct Win32 APIs and GDI. A persistent GDI backbuffer reduces flicker; the display cache is recomposited only where pixels change, and the ribbon is not redrawn on every drawing event. The message loop blocks in `GetMessageW` while idle: no frame polling, background timers, network activity or busy loop. Undo uses bounded full document snapshots rather than an unbounded history. Standard image codecs are compiled in. Release builds enable LTO and a static MSVC CRT.

The default document is 1687 × 867. One layer uses about 5.6 MiB of raw pixel memory; display and history require additional memory. Limits are 8192 pixels per side, 16,777,216 pixels overall, 24 layers, a 256 MiB document-layer budget and a 64 MiB snapshot budget. These are engineering limits, not measured process memory or performance benchmarks. Large documents or many layers can consume substantially more RAM during operations.

## Scope and verification

This is a developing source implementation, not a binary-identical or fully feature-equivalent Microsoft Paint clone. It uses standard Win32 menus, an independently drawn ribbon, native EDIT controls and GDI raster graphics. It does not implement Copilot, AI background removal, Paint's proprietary project format, Windows Share integration, free-form selection, live Bézier editing or all Paint typography options. Small window widths, high DPI and printer/clipboard driver behavior require Windows testing. The layout and translations are approximate; some tool names and messages are English.

The included unit tests cover alpha composition, fill, undo/redo, transform/crop, shape drawing and project round-trip. This source package was prepared in a Linux environment without Rust/MSVC; no Rust compilation, Windows runtime test or performance measurement has been performed there. Use `build.bat` or the GitHub Actions workflow to compile and validate it.
