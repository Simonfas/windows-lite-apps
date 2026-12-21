# File Explorer Lite 1.0.12

![File Explorer Lite showing a folder](screenshot.png)

Native Rust file manager for Windows 10/11 x64. No web runtime or third-party Rust crates. It hosts Windows Shell via IExplorerBrowser, with a custom title bar, tabs, navigation, address/search fields, quick access, status and a themed classic list. The original Explorer is not replaced or modified by this package.

## Build

1. Extract the entire ZIP into a new directory.
2. Install Rust MSVC and Visual Studio C++ Build Tools with Windows SDK if not already present.
3. Run `build.bat`. It runs Rust tests and then compiles the release.
4. Open `dist\FileExplorerLite.exe`.

The program uses `%LOCALAPPDATA%\FileExplorerLite\settings.txt`. English and dark mode are defaults. The default compatible file view uses a classic native ListView when supported; the modern view is optional and its visual behavior depends on the Windows version.

## Changes in 1.0.12

- Gallery now uses Windows' actual Pictures, Downloads and Screenshots known folders, including redirected OneDrive paths. Only existing absolute folder scopes are searched, recursively; nested and duplicate scopes are removed. No whole-drive scan.
- Both the main Gallery and filename filtering use the same restricted picture-search scope. If the combined search fails, the retry is a picture-only search in Pictures. It does not open the original Explorer or an unfiltered folder. If that also fails, navigation reports an error. Windows Search can omit unindexed or inaccessible images.
- Native gridlines are suppressed across view-mode changes, theme changes and before native mouse capture/painting. Full-row selection and other native extended styles are preserved.
- The empty-tail background is no longer skipped just because the left mouse button is down. It still yields to an actual native marquee to avoid overwriting the selection rectangle.
- Optional IVisualProperties acquisition now uses the returned non-null interface pointer rather than assuming a nonzero message result indicates success, and releases every acquired interface.
- No new dependencies, polling, timers or additional directory scanning threads.

## Existing functionality

Tabs and separate history, navigation to known folders, native file icons and thumbnails, file operations and context menus, selection and marquee, standard keyboard shortcuts, dark/light and English/Danish UI, This PC capacity tiles, and Network discovery. Some operations and visual modes depend on the native Shell provider. The application is not a pixel-identical clone of Windows Explorer; e.g. Gallery's original timeline, some shell commands and preview features are not implemented.

## Verification status

Source review and static package checks were performed in a Linux environment without Rust or the Windows SDK. Rust compilation, Rust unit tests, real GUI testing, and CPU/RAM measurements have not been performed here. Run `build.bat` on Windows and use the test checklist. Do not treat the source changes as proof of a visual fix.
