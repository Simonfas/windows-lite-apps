# Photo Viewer Lite 1.6.0 - Rust

![Photo Viewer Lite showing an image](screenshot.png)

Native Windows 10/11 x64 image viewer. English is the default language; Danish and light/dark mode are available. The program remains native Rust with Win32/GDI and Windows Imaging Component (WIC). The Microsoft `windows` Rust crate is used only for Windows Runtime personalization bindings. No browser, Electron, .NET runtime or permanent background service is required. 

## Build
1. Install Rust from https://rustup.rs/ (MSVC toolchain). If needed, install Visual Studio Build Tools with **Desktop development with C++** (the linker and SDK only; the app is Rust).
2. Extract the ZIP and run `build.bat`. Cargo downloads the Microsoft Windows Rust bindings on first build; the script builds Windows x64 Release and copies `PhotoViewerLite.exe` into the project directory. The generated executable can be run without Rust.
3. Run `test.bat` to execute unit tests. A GitHub Actions workflow is also included for a Windows build, tests and EXE artifact. Cargo.lock is generated at the first successful dependency resolution; commit it if using Git.

## Changes in 1.6.0 — native image editor
- New Edit image toolbar button (beside the three-dot menu), Ctrl+E, and context-menu entry. Open an image first. Editor inherits English/Danish and light/dark settings.
- Crop: drag a new selection or resize with its four corners; grid and pixel dimensions, 16 aspect choices (free, original, square, and common ratios), reset crop, straighten ±45°, clockwise/counterclockwise rotation and horizontal/vertical flip. Straightening zooms enough to avoid empty corners; rotation resets the crop. The ordinary viewer still does not pan.
- Enhance: brightness, contrast, saturation, warmth, highlights and shadows; quick automatic enhancement samples image luminance. Detail: sharpening and simple local smoothing (not AI object removal, inpainting or advanced denoising).
- Filters: 12 presets including original, vivid, golden, warm, cool, monochrome and sepia, with small actual image previews. Filter and enhancement adjustments are combined.
- Cancel/Escape discards edits; Reset clears all parameters. Save a copy/Ctrl+S exports edited pixels at the original/cropped resolution to PNG, JPEG or BMP. Original file is protected. PNG retains transparency; JPEG/BMP flatten on white. Export does not retain metadata or animation. The editor remains open after saving; open the saved copy in the viewer to inspect it.
- Performance: preview allocated only while editing (long side max 900px, about 3.1 MiB maximum pixel storage). Filter thumbnails max 64px per side, only on the filter tab. Full-resolution output is allocated temporarily during export; large images can require extra RAM and CPU time. No additional dependencies, background threads or services for the editor. Existing dirty-rectangle double buffering is retained.
- Build/test status: this release contains source only. The editing environment had no Rust compiler or Windows runtime. Unit tests for geometry, aspect ratios, alpha preservation and sampling are included but not executed here.
- Windows manual checklist: open PNG/JPEG/WebP, click Edit/Ctrl+E, switch tabs and themes, crop with corner handles and all ratio presets, straighten/flip/rotate, adjust every slider, select every filter, reset, cancel, save PNG/JPEG/BMP (including a transparent PNG), reject saving to original, check output dimensions, maximize/restore/snap, then confirm ordinary viewer navigation, hover tooltips, centering, rename and recycle still work. Check large-image export and RAM/CPU using Task Manager.

## Changes in 1.5.3 — fixed image centering
- Removed image panning state and mouse-drag handling entirely. The image is always centered in the available canvas, including when zoomed beyond its bounds (centered crop).
- Mouse wheel, zoom slider, fit, rotation, folder navigation, fullscreen, window dragging, and drag-and-drop of external files still work as before.
- Added geometry tests for fitted and oversized images, resize, rotation dimensions, odd pixel sizes and fullscreen. Windows manual checks: drag an image left/right/up/down at fit and 200% zoom; it must not move. Then rotate, resize, maximize/restore, use F11, adjust the zoom slider and drag an external image file into the app. No Windows compiler or runtime was available in the editing environment.

## Changes in 1.5.2 — native resize / Windows Snap fix
- Full client invalidation on WM_SIZE and WM_EXITSIZEMOVE, including callbacks arriving while the application state is borrowed. CS_HREDRAW / CS_VREDRAW and WVR_REDRAW prevent Windows from retaining stale client pixels when the size changes.
- Default Win32 handling (in particular native title-bar dragging, Snap, and WINDOWPOSCHANGED) now executes outside the App RefCell borrow. Nested paint requests are validated and deferred until the outer borrow ends instead of being silently lost.
- Existing dirty-region double buffering remains active for normal hover events; no persistent framebuffer, polling or new dependencies. F11 fullscreen and the 1.5.1 filename hit bounds are preserved.
- Windows regression checklist: launch without an image, drag the title bar to the top edge to maximize, drag down to restore, snap left/right, resize all edges, double-click the title bar, click Maximize/Restore, minimize/restore, use Win+Up/Down and F11. Repeat with a large image, both themes, and two monitors if available. The welcome screen/image, title bar and status bar must immediately align to the current client area, with no duplicate UI or clipped stale pixels. Check hover performance after restoring. Windows compilation and interactive testing were not available in the editing environment.

## Changes in 1.5.1
- The Recycle Bin confirmation no longer darkens the canvas or draws a drop shadow. It remains modal, with the same Cancel and confirmation actions.
- The rename hit area is centered around the measured filename plus small padding, rather than filling the title bar. Blank title-bar space remains available for dragging the window. The rename field is wider than short filenames for convenient editing. Long names are clipped with an ellipsis when necessary.
- Double-clicking the image no longer enters fullscreen. F11 and the fullscreen button remain available; native title-bar double-click maximize/restore is unchanged.
- Added regression tests for filename hit bounds. Windows manual checks: drag the blank title bar on both sides of the filename, rename a short/long/Unicode name, double-click the image, use F11, and confirm/cancel deletion in both themes. Windows build and runtime tests not executed here.

## Changes in 1.5.0
- Hover tooltips appear after 550 ms for toolbar, zoom, navigation and title buttons. Localized and themed; one on-demand timer, no polling or background service. Tooltips disappear on mouse leave, click or key input.
- Rotate, trash, ellipsis, fit, zoom, chevron and fullscreen glyphs use small tinted coverage masks from the supplied reference screenshots. Both themes supported. Other glyphs use thin native GDI strokes. Zoom dropdown offers Fit and 25–400% presets.
- Click the filename or press F2 to rename the original file in place. Only the name stem is editable; extension stays unchanged. Enter commits, Escape or losing focus cancels. Existing files are never overwritten by renaming.
- More menu → Save as (Ctrl+S) opens a native Save dialog. Original file (copy) copies the original bytes, retaining metadata and animation but not applying view rotation. PNG/JPEG/BMP export the displayed first frame including rotation, without zoom. PNG preserves alpha; JPEG/BMP flatten on white. Exported images do not retain original metadata. Saving to the source file is blocked; existing destinations require the Windows overwrite confirmation. Encoding stages a temporary file before replacing the destination.
- Menu headings remain noninteractive; dirty-region double buffering is retained. No new crates.
- Windows verification checklist: hover each toolbar button in both themes; verify tooltip hides and never flickers. Rename with Unicode and duplicate names, cancel with Escape, then open a different image. Test all four Save as choices, including rotated transparent PNG, cancel and overwrite. Test zoom dropdown and menu keyboard navigation.
- Source inspection only; Windows build and runtime tests not executed in this environment.

## Changes in 1.4.2 — menu hover fix
- Mouse-opened menus start with no highlighted row. Moving over Language, Appearance, separators, empty space or outside the menu clears the pointer highlight instead of falling back to the first row.
- Keyboard focus is activated explicitly by Ctrl+M or arrow navigation and is cleared by mouse input. Arrow navigation skips disabled items and wraps; Enter activates only a selected item.
- Clicking a heading or other empty menu space does nothing; clicking outside closes the menu. Check marks for the current language and theme remain visible independently of hover.
- Dirty-region double buffering from 1.4.1 is retained. Added regression tests for neutral hover and keyboard navigation. Windows test: move from the first row to Language, Appearance and blank margins, then out of the window; verify no action row is highlighted. Repeat in both themes and with no image loaded, then test Ctrl+M, arrow keys and Enter.
- Source changes inspected; Windows compilation and runtime tests not executed here.

## Changes in 1.4.1 — flicker fix
- WM_PAINT now draws into a temporary GDI bitmap covering only the invalidated rectangle, then presents with a single BitBlt. Background erasure stays disabled. The bitmap and DC are released on every paint; direct painting remains as a fallback if GDI allocation or presentation fails.
- Mouse movement invalidates only the old/new hovered or pressed controls, including menu rows and confirmation buttons. No repaint when the hovered item is unchanged. Keyboard focus updates invalidate only affected items.
- Hover inside the opaque menu or dialog skips drawing the underlying image. Mouse-leave tracking is registered once per entry instead of for every move.
- No new dependencies, permanent frame buffer, animations or background thread. A 42×40 dirty rectangle needs roughly 6.6 KiB at 32 bits per pixel (before GDI overhead); initial or full-window paints may temporarily need more.
- Windows regression checklist: open a large image, move the pointer repeatedly over toolbar icons, navigation arrows, all menu rows and modal buttons; move out of the window, click/cancel, navigate the menu with keyboard, zoom, resize/maximize/restore and switch themes. Verify the image is not disturbed and no stale highlights or black strips appear. Check Task Manager during idle and continuous hover. New unit tests cover dirty geometry and hover-damage selection. These tests are supplied but have not been executed in this environment.

## Changes in 1.4
- Original supplied logo as the application icon (Explorer, taskbar, Alt+Tab and window icon), and on the empty viewer screen.
- Eight icon resolutions (16, 24, 32, 48, 64, 96, 128 and 256 px) with transparency. The original WebP and ICO are included under `assets/`.
- Cargo links the bundled Windows resource through `build.rs`; no additional crate, resource compiler or runtime image file is required. The Windows MSVC build target remains unchanged. To replace the icon later, regenerate `PhotoViewerLite.res` from the ICO and the accompanying RC file (run `rc /fo PhotoViewerLite.res PhotoViewerLite.rc` in `assets` from a Visual Studio Developer Command Prompt).
- Check the compiled EXE icon in Explorer and the taskbar, and the empty screen in both themes. Windows may cache icons from older EXE files.

## Changes in 1.3
- Three-dot menu beside Recycle Bin, drawn inside the app rather than an operating-system popup. Open using Ctrl+M or click the icon. Up/down, Enter and Escape work in the menu.
- Set current image as desktop background or lock screen. Interprets "startskærm" as Windows desktop wallpaper (not the Start menu). Disabled until an image is loaded.
- Language: English (default) or Dansk; appearance: Dark (default) or Light. All application-owned labels, errors and dialogs are localized; native Windows file picker and context-menu appearance may follow OS settings. Theme and language change immediately.
- Settings persist in `%LOCALAPPDATA%\PhotoViewerLite\settings.ini`. Remove that file to reset preferences.
- Transparent images use the current canvas color without changing original image data. The menu, slider, toolbar and confirmation dialogs use the chosen palette.
- Wallpaper export uses the current image including rotation (not the zoom crop). Transparency is flattened onto white for wallpapers. Windows desktop uses the native SystemParametersInfo API with BMP; lock screen uses Windows UserProfilePersonalizationSettings.TrySetLockScreenImageAsync with PNG. A short-lived worker waits for the Windows result and exits; no idle worker or periodic polling. The image is exported synchronously before the request, so large images may take a moment to prepare.
- Unique exported wallpaper filenames under `%LOCALAPPDATA%\PhotoViewerLite\wallpapers` avoid the Windows restriction on reusing filenames. Successful exports are retained so the original can be moved without breaking wallpaper references; older exports can be removed manually when no longer used. Failed exports are removed when possible. Windows may block personalization on managed or restricted devices; the app reports failure rather than changing system policies. No admin access is requested.

## Existing functionality
Open JPG, PNG, BMP, GIF (first frame), TIFF, ICO, WebP/HEIC/AVIF with compatible installed Windows codecs; drag and drop; navigation in folder; zoom; rotate; fullscreen; fit/actual size; image dimensions and size; custom Recycle Bin confirmation. One decoded image bitmap during normal use; no preloaded image gallery. Windows Shell may display an additional warning if recycling is unavailable; decline permanent deletion if you wish to keep the image. Native file dialog and right-click menu remain OS-provided.

## Keyboard shortcuts
Ctrl+O Open; Ctrl+M More; Left/Right previous/next; +/- or wheel zoom; 0 fit; 1 actual size; R rotate; Delete recycle dialog; F11/Enter fullscreen; Escape close menu/dialog/fullscreen. Images always remain centered; dragging the image does not move it.

## Validation and limitations
Source-only release: Rust and Windows are unavailable in the delivery environment, so this version has not been compiled or run. Unit tests cover settings defaults/parse, extension list, number formatting, ABI sizes and alpha export. Test on a real Windows 10/11 PC before release:
1. Start without settings.ini: English and dark theme. Switch to Danish and Light, inspect dialog and transparent PNG, then restart. Verify both values persist. Return to English and Dark.
2. Open JPEG, PNG, WebP; rotate, zoom, navigate and use fullscreen. Open the menu via button and keyboard, check disabled wallpaper commands when empty and dismissal on outside click/Escape.
3. Apply each wallpaper action; verify real desktop and Win+L. Try a second image, a rotated image and WebP; check source is unchanged. Check policy-blocked behavior.
4. Check recycling with disposable copy (Cancel/Escape must preserve it). Verify 100/125/150% DPI; fixed physical pixel layout is retained from 1.2, not full per-monitor DPI scaling.
5. Measure CPU and RAM in Task Manager; actual usage has not been measured. No benchmarks are claimed.

Microsoft API documentation: https://learn.microsoft.com/en-us/uwp/api/windows.system.userprofile.userprofilepersonalizationsettings.trysetlockscreenimageasync ; https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow ; https://learn.microsoft.com/en-us/windows/win32/wic/-wic-creating-encoder
