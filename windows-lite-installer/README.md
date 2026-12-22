# Windows Lite Apps Installer

Small, native per-user installers and uninstallers for the Windows Lite Apps, split into a **Windows 10 edition** and a **Windows 11 edition**, each available for **x64** and **ARM64** PCs:

| Installer | Architecture | Edition | Included apps |
|---|---|---|---|
| `WindowsLiteInstaller10.exe` (about 6.3 MiB) | x64 | Windows 10 | Notepad Lite 10, Task Manager Lite 10 and the eight shared apps, including Media Player Lite (10 total) |
| `WindowsLiteInstaller11.exe` (about 6.2 MiB) | x64 | Windows 11 | Notepad Lite, Task Manager Lite and the eight shared apps, including Media Player Lite (10 total) |
| `WindowsLiteInstaller10-arm64.exe` (about 5.6 MiB) | ARM64 | Windows 10 | Notepad Lite 10, Task Manager Lite 10 and the eight shared apps, including Media Player Lite (10 total) |
| `WindowsLiteInstaller11-arm64.exe` (about 5.6 MiB) | ARM64 | Windows 11 | Notepad Lite, Task Manager Lite and the eight shared apps, including Media Player Lite (10 total) |

Each executable embeds only its own edition's applications **built for the installer's own architecture** (about 5.3–5.4 MiB of payload for x64 and 4.7 MiB for ARM64), installs for the current user only, needs **no administrator rights**, and uses no third-party Rust crates. All four include a graphical window and a command-line interface.

Optionally, the installer can make the installed Lite apps open when the matching built-in Windows apps are launched, so old shortcuts such as one pointing at `notepad.exe` open the Lite replacement. This replacement is off by default, is per-user and is fully reversible; see [Replacing the built-in Windows apps](#replacing-the-built-in-windows-apps).

The installers can also download the newest source code from the `main` branch of [Simonfas/windows-lite-apps](https://github.com/Simonfas/windows-lite-apps/tree/main) into the user's main project folder (`Documents\windows-lite-apps`). This source download is enabled by default when installing (an option in the window and `--no-source` on the command line disable it) and can be run on its own with `--update-source`.

## Included applications

The payload is a snapshot of the release executables built from the sibling projects (versions as of December 2026). The install folder and executable names are the same in both editions and architectures for shared apps; the x64 installers contain x64 executables and the `-arm64` installers contain ARM64 executables built from the same source.

| App ID | Application | Version | Installed folder | Executable | Included in |
|---|---|---|---|---|---|
| `notepad-lite` | Notepad Lite | 1.2.6 | `NotepadLite` | `NotepadLite.exe` | Windows 11 |
| `notepad-lite-10` | Notepad Lite 10 | 1.0.0 | `NotepadLite10` | `NotepadLite10.exe` | Windows 10 |
| `task-manager-lite` | Task Manager Lite | 1.0.13 | `TaskManagerLite` | `TaskManagerLite.exe` | Windows 11 |
| `task-manager-lite-10` | Task Manager Lite 10 | 1.0.13 | `TaskManagerLite10` | `TaskManagerLite10.exe` | Windows 10 |
| `calculator` | Calculator | 2.1.0 | `Calculator` | `Calculator.exe` | Both |
| `paint-lite` | PaintLite | 1.0.1 | `PaintLite` | `PaintLite.exe` | Both |
| `photo-viewer-lite` | Photo Viewer Lite | 1.6.0 | `PhotoViewerLite` | `PhotoViewerLite.exe` | Both |
| `snipping-tool-lite` | Snipping Tool Lite | 1.0.1 | `SnippingToolLite` | `SnippingToolLite.exe` | Both |
| `sticky-notes-lite` | Sticky Notes Lite | 1.0.9 | `StickyNotesLite` | `StickyNotesLite.exe` | Both |
| `time` | Time | 1.0.4 | `Time` | `Time.exe` | Both |
| `file-explorer-lite` | File Explorer Lite | 1.0.12 | `FileExplorerLite` | `FileExplorerLite.exe` | Both |
| `media-player-lite` | Media Player Lite | 1.0.6 | `MediaPlayerLite` | `MediaPlayerLite.exe` | Both (x64 build; ARM64 runs it under emulation) |

Edition-specific applications are not embedded in, listed by, or installable from the other edition's installer, and the x64 installers never embed ARM64 executables (or vice versa). Pick the installer that matches the computer's Windows version and processor architecture: use `WindowsLiteInstaller11-arm64.exe` or `WindowsLiteInstaller10-arm64.exe` on Windows on ARM, and the un-suffixed files on x64 PCs. The ARM64 builds were cross-compiled and checked as ARM64 executables; they were not run on ARM64 hardware in this test pass.

**Time database note:** The prebuilt payloads contain `Time.exe` only. Time therefore uses its built-in 35-city fallback for world-clock search. If `time\dist\cities.db` exists when you run `refresh-payload.ps1`, it is copied into `payload\win10\Time\cities.db`, `payload\win11\Time\cities.db`, `payload\win10-arm64\Time\cities.db` and `payload\win11-arm64\Time\cities.db`, embedded in the respective installers, and installed beside `Time.exe`.

## Quick start

1. Open `dist\WindowsLiteInstaller11.exe` on x64 Windows 11, `dist\WindowsLiteInstaller10.exe` on x64 Windows 10, or the matching `-arm64` installer on Windows on ARM (`WindowsLiteInstaller11-arm64.exe` for the Windows 11 edition, `WindowsLiteInstaller10-arm64.exe` for the Windows 10 edition).
2. Tick the applications you want (or use **Select all**).
3. Leave **Download the latest source code from GitHub into Documents\windows-lite-apps** ticked if this computer should also receive the newest source files (default: ticked).
4. Optionally tick **Replace built-in Windows apps with the installed Lite apps (old shortcuts open the new apps)** to make launches of the built-in Windows apps open the installed Lite apps (default: unticked; applies immediately and can be changed at any time).
5. Optionally tick **Create Desktop shortcuts**, then choose **Install selected**.
6. The right-hand column changes to **Installed** for each installed app.

Re-running the installer updates the selected apps in place. Settings and documents are kept. Close a running app before updating or removing it if Windows reports that a file is in use.

Run `build.bat` to build all four installers (x64 and ARM64) from source (see [Building](#building)).

## What gets installed

Everything is per-user; no elevated permissions are requested and no machine-wide registry keys or system files are touched.

- **Program files:** `%LOCALAPPDATA%\Programs\WindowsLiteApps\<Folder>\<Executable>`
- **Uninstall helper:** `%LOCALAPPDATA%\Programs\WindowsLiteApps\WindowsLiteInstaller10.exe` or `WindowsLiteInstaller11.exe`
  - A copy of the running edition's installer, used for later removal from Windows Settings. It is refreshed whenever an app is installed or updated. The other edition's helper is neither copied nor overwritten.
- **Start menu shortcuts:** `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Windows Lite Apps\<Application>.lnk`
- **Desktop shortcuts (optional):** `<Desktop>\<Application> (Windows Lite).lnk`
  - The suffix avoids colliding with shortcuts for Microsoft's built-in apps.
- **Settings > Apps > Installed apps entries:**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\WindowsLiteApps.<Folder>`
  - Each entry stores the display name, version, publisher (`Windows Lite Apps`), install location, icon, estimated size, install date, description and a quiet uninstall command pointing at the matching edition's helper.
  - `NoModify` and `NoRepair` are set because there is no Modify or Repair action.
- **Built-in app replacement (optional, only while enabled):**
  - `%LOCALAPPDATA%\Programs\WindowsLiteApps\WindowsLiteRedirect.exe` (about 0.24 MB) while the preference is on and at least one replaceable Lite app is installed.
  - `HKCU\Software\WindowsLiteApps\Replace\Enabled` stores the preference (`1` or `0`).
  - `HKCU\Software\Classes\exefile\shell\open\command` temporarily points executable launches at the redirector. See [Replacing the built-in Windows apps](#replacing-the-built-in-windows-apps).

### Default file associations

The installer does **not** change default apps, file associations or protected `UserChoice` entries. Start menu shortcuts and the Apps & Features entries are created, but choosing a Lite app as a default handler is left to Windows Settings. Existing shortcuts and running instances of Microsoft's apps are not touched or rewritten. The optional built-in app replacement described below changes only the per-user `exefile` handler; it does not edit document associations.

### Existing shortcuts and Desktop safety

- Installing or updating with Desktop shortcuts only overwrites `<Application> (Windows Lite).lnk` when it already points at the app being installed.
- If a shortcut with that name points somewhere else, the install for that app fails before any files are copied, with a message explaining which shortcut is in the way. Rename or remove it, or install without Desktop shortcuts.
- Uninstalling removes a Desktop shortcut only when it still points at the installed app. An unrelated shortcut is left alone.

### What uninstalling removes

Uninstalling an app removes:

- its installed program files under `%LOCALAPPDATA%\Programs\WindowsLiteApps\<Folder>`
- its Start menu shortcut and, when it is the installer's shortcut, its Desktop shortcut
- its entry in Settings > Apps

Cleanup is edition-aware. When nothing from the installer's edition remains installed or registered, it removes the `Windows Lite Apps` Start menu folder (when empty), its own helper executable, and the shared `WindowsLiteApps` root folder when no app from either edition remains. The other edition's helper and applications are left in place. If the last uninstall was started from the installed helper (for example from Settings > Apps), the running helper cannot delete itself immediately; a hidden background command removes the helper and empty folder about a second after the uninstaller exits. The GUI also re-runs the cleanup check when its window closes, so closing the window after an uninstall removes the helper and empty root reliably.

When every app from both editions is uninstalled, the original per-user `exefile` handler is restored, the redirector and the replacement preference are removed as well. If a program launched through the redirector is still running, the redirector removes itself when that program exits. Removing only some apps restores those apps' original built-in counterparts while the remaining Lite apps stay redirected.

Uninstalling does **not** delete application data such as settings, notes, histories or documents stored elsewhere under `%APPDATA%`, `%LOCALAPPDATA%` or your documents folders. Remove those folders manually if you want a completely fresh start. Uninstalling also does **not** delete the downloaded source code in `Documents\windows-lite-apps`.

## Replacing the built-in Windows apps

The installer can optionally make the installed Lite apps open when the matching built-in Windows apps are launched, so old shortcuts that point at `notepad.exe`, `mspaint.exe`, `taskmgr.exe` and similar continue to work with the Lite app. This is **off by default**, per-user and reversible. It needs no administrator rights, does not replace files in `C:\Windows`, and does not change document associations.

### Turning it on and off

- **Window:** tick **Replace built-in Windows apps with the installed Lite apps (old shortcuts open the new apps)**. The checkbox applies immediately, before or after installing apps, and its state is remembered until every Lite app is uninstalled. Unticking it restores the original apps at once. If no supported Lite app is installed yet, the setting is stored and takes effect after the next install.
- **Command line:** `--replace` turns it on, either on its own for the installed apps or together with `--install` / `--install-all`. `--no-replace` turns it off without uninstalling anything. `--quiet` suppresses console output; errors and warnings appear in a message box.
- Installing or updating while the preference is on automatically activates it for the installed replaceable apps. Removing individual apps only removes their redirect behaviour: their original Windows apps open again while the remaining Lite apps stay redirected. Uninstalling every Lite app from both editions restores the original handler, removes the redirector and forgets the preference.
- If another program has already set the per-user `exefile` handler in the registry, the installer refuses to overwrite it. The apps still install; the replacement failure is reported as a warning during an install (exit code `0`) or as an error for standalone `--replace` (exit code `1`).

### What gets redirected

Only launches of genuine Windows executables under `%SystemRoot%` or WindowsApps are considered; a user's own `notepad.exe` or `mspaint.exe` elsewhere is never redirected. File names are matched case-insensitively:

| Built-in executable(s) | Lite app opened instead | Windows 10 installer | Windows 11 installer |
|---|---|---|---|
| `notepad.exe` | Notepad Lite | Notepad Lite 10 | Notepad Lite |
| `calc.exe`, `win32calc.exe`, `CalculatorApp.exe` | Calculator | Calculator | Calculator |
| `mspaint.exe` | PaintLite | PaintLite | PaintLite |
| `taskmgr.exe` | Task Manager Lite | Task Manager Lite 10 | Task Manager Lite |
| `SnippingTool.exe`, `ScreenSketch.exe` | Snipping Tool Lite | Snipping Tool Lite | Snipping Tool Lite |
| `StickyNotes.exe`, `Microsoft.Notes.exe` | Sticky Notes Lite | Sticky Notes Lite | Sticky Notes Lite |
| `Time.exe` | Time | Time | Time |
| `Photos.exe` | Photo Viewer Lite | Photo Viewer Lite | Photo Viewer Lite |
| `explorer.exe` (no arguments or one existing folder) | File Explorer Lite | File Explorer Lite | File Explorer Lite |

- If both editions are installed for testing, the redirector prefers the variant of the edition it was started by and falls back to the other installed variant.
- If the matching Lite executable is missing or cannot be started, the original Windows executable is started instead.
- Other `explorer.exe` command lines (such as `/select,...` or `shell:...`) are passed to the real Explorer.
- Arguments, including document paths, are passed to the Lite app. Extra switches such as the `/7` that the built-in Task Manager shortcut passes are passed through as well.

### How it works

- The per-user Image File Execution Options `Debugger` mechanism is ignored by Windows without administrator rights, so the installer uses the per-user executable file association instead. While replacement is active it sets:
  - `HKCU\Software\Classes\exefile\shell\open\command` = `"<install root>\WindowsLiteRedirect.exe" <10|11> "%1" %*`
  - `HKCU\Software\WindowsLiteApps\Replace\Enabled` = `1` while the preference is on (`0` when off).
- `WindowsLiteRedirect.exe` (about 0.24 MB for x64, 0.23 MB for ARM64) is embedded in all four installers as a separate tiny program compiled by `build.rs` for the installer's architecture, written to `%LOCALAPPDATA%\Programs\WindowsLiteApps\WindowsLiteRedirect.exe` while needed, and removed when replacement is turned off and no longer in use. The ARM64 installers write the ARM64 redirector and redirect to the ARM64 Lite apps.
- `src/redirect.rs` receives the edition, the requested executable and its arguments. It starts the matching Lite executable, or the original, waits for it to exit and returns its exit code. If the target requires elevation, the relay uses the shell's `runas` verb so the UAC prompt is shown normally; the `runas` verb is not overridden, so this does not recurse.
- A small `WindowsLiteRedirect.exe` process stays in the background for as long as a program launched through the relay is running (for example the Lite app or any other shell-launched app). It shows in Task Manager as a tiny process and exits when the launched program exits.
- When replacement is turned off or the apps are uninstalled while a relayed program is still open, the redirector cannot delete itself immediately. The installer writes `WindowsLiteRedirect.remove`; the last exiting relay removes the executable and, when empty, the install root. The original `exefile` handler is restored immediately in any case.
- Only the installer's default value and empty keys are removed on restore; unrelated values under `HKCU\Software\Classes\exefile` are kept.

### What is not redirected

- **File associations:** opening a document (for example double-clicking a `.txt` file) uses Windows' default file association and its command directly; protected `UserChoice` hashes are never changed. Choose a Lite app as default in Windows Settings if wanted.
- **Store/UWP Start menu tiles and app activation:** Calculator, Photos, Snipping Tool, Sticky Notes and Alarms & Clock on regular Windows 10/11 are packaged apps started by package identity/AppUserModelID rather than by launching an `.exe` through the shell. Those Start menu tiles and pinned app entries continue to open the Microsoft apps; the Lite apps' own shortcuts open the Lite apps.
- **Direct CreateProcess launches:** typing `notepad` in `cmd.exe`, `cmd /c start ...`, or running `notepad.exe` directly from PowerShell (rather than `Start-Process`) bypasses the shell's `exefile` handler. `Start-Process`, Explorer double-clicks of `.exe` and `.lnk` files, and existing shortcuts do go through it.
- **Microsoft's app files:** nothing in `%SystemRoot%`, WindowsApps or other installed Microsoft apps is modified or deleted. Running instances of the Microsoft apps are not closed; only new shell launches are redirected.

## Media Player Lite and the VLC runtime

Media Player Lite is embedded in all four installers, but the LibVLC runtime it needs is about 83 MB and is not embedded. During installation of Media Player Lite the installer downloads the official VLC 3.0.24 Windows x64 archive from `https://download.videolan.org/videolan/vlc/3.0.24/win64/vlc-3.0.24-win64.zip`, checks its SHA-256 (`FCF30850371AD10C9373CC4F0F4501E7DEE49E3E9AE9F20C72FB2661A1CA6323`) and copies only the runtime files (DLLs, `plugins`, `locale`, `lua` and the license notices) into `%LOCALAPPDATA%\Programs\WindowsLiteApps\MediaPlayerLite\vlc`. Nothing is installed if the download or the check fails. Uninstalling Media Player Lite removes the `vlc` folder with it. This is the only install-time download besides the optional source download.

Media Player Lite is an x64 build because LibVLC 3.x has no ARM64 build. The ARM64 installers embed the same x64 executable, which Windows runs under emulation. That path has not been tested on ARM64 hardware.

## Latest source code download

When a GUI install or a CLI install runs, the installer can update the source tree in the current user's main project folder:

```text
Documents\windows-lite-apps\
```

The Documents folder is resolved with the Windows Documents known folder, so it works when the user has redirected Documents. For testing or advanced use, set the environment variable `WINDOWS_LITE_SOURCE_DIR` to another folder; it overrides only the source destination, not app installation.

### How it works

1. Downloads the current `main` branch archive from `https://codeload.github.com/Simonfas/windows-lite-apps/zip/refs/heads/main` over HTTPS with Windows WinHTTP (no third-party HTTP library or TLS bundle).
2. Extracts the archive in a temporary staging folder with the built-in `tar.exe` from `%SystemRoot%\System32`. If `tar.exe` is unavailable or fails, PowerShell `Expand-Archive` is used as a fallback.
3. Merges the repository root into the destination folder. Existing files are overwritten with the latest versions from `main`; files and folders that are not in the archive (for example local build output, `Cargo.lock` files or the installer project) are left untouched.
4. Deletes the temporary staging folder.

The downloaded top-level layout matches the main folder on the development PC, with these name mappings:

| Folder in the GitHub `main` archive | Folder created under `Documents\windows-lite-apps` |
|---|---|
| `notepad-10` | `NotepadLite10` |
| `taskmanager` | `taskmanager` (Windows 11 Task Manager keeps this name) |
| `taskmanager-10` | `taskmanager-10` |
| `calculator`, `fileexplorer`, `notepad`, `paint`, `photoviewer`, `SnippingTool`, `stickynotes`, `time` | Same name |
| `README.md` (and any other top-level file) | Same name |

The resulting top-level folder set is: `NotepadLite10`, `calculator`, `fileexplorer`, `notepad`, `paint`, `photoviewer`, `SnippingTool`, `stickynotes`, `taskmanager`, `taskmanager-10`, `time`, plus `README.md`.

### When it runs and what happens on failure

- **GUI:** controlled by the checkbox **Download the latest source code from GitHub into Documents\windows-lite-apps**, ticked by default. It runs after the selected applications have been installed and only if the application install step had no errors.
- **CLI installs (`--install`, `--install-all`):** enabled by default. `--no-source` skips it; `--source` is also accepted and explicitly selects the default. As in the GUI, it runs after the app step and is skipped when an app installation fails.
- **CLI source-only update (`--update-source`):** downloads and merges the source code without installing any applications.
- **Uninstall actions:** never download source code.
- If the download or extraction fails during an install, the failure is reported as a warning but the installed applications remain installed and the install exits with code `0`. With `--quiet`, the warning is shown in a message box. The status area in the GUI also records that the download failed.
- If `--update-source` fails, it exits with code `1` and reports the error.
- Network access happens only for this user-triggered source download. No account, telemetry or update check is involved. A machine without internet access can still install and uninstall apps by unticking the checkbox or passing `--no-source`.

## Graphical interface

`WindowsLiteInstaller10.exe` or `WindowsLiteInstaller11.exe` with no arguments opens the installer window titled **Windows Lite Apps Installer - Windows 10** or **Windows Lite Apps Installer - Windows 11**.

- **Application list:** one checkbox per app included in this edition (10 rows) with name, version and a short description. The right-hand label shows **Installed** or **Not installed**.
- **Select all / Select none:** tick or clear every app.
- **Create Desktop shortcuts:** applies to the apps installed in that operation.
- **GitHub source checkbox:** ticked by default; controls whether the latest source code is downloaded into `Documents\windows-lite-apps` after a successful app install.
- **Built-in app replacement checkbox:** **Replace built-in Windows apps with the installed Lite apps (old shortcuts open the new apps)**. Unticked by default; reflects the saved setting and applies immediately when clicked. See [Replacing the built-in Windows apps](#replacing-the-built-in-windows-apps).
- **Install selected:** installs or updates the ticked apps. The list of checked apps is not changed afterwards.
- **Uninstall selected:** asks for confirmation, then removes the ticked apps, their shortcuts and their Apps & Features entries. Saved app settings and documents are kept.
- **Status area:** shows the last operation summary, including the source download and replacement results. Failures and source-download or replacement warnings are also listed in a message box.
- **Close:** exits the installer. Standard dialog navigation (Tab and Enter for the default button) is supported.

Operations run synchronously in the window; the action buttons and checkboxes are disabled while files are being copied, removed or downloaded. Partial failures do not stop the remaining apps: the status area and a message box list exactly which apps failed and why. The window scales with the system DPI and is automatically reduced to fit small or heavily scaled displays so the action buttons stay visible.

## Command line

Each executable can be driven from PowerShell (or from `cmd` with `start "" /wait`) without opening a window. They are GUI-subsystem executables, so use PowerShell or `start /wait` if you need the shell to wait for completion and show console output.

```powershell
# Show help for the Windows 11 installer (Windows 10 uses the same options)
.\dist\WindowsLiteInstaller11.exe --help

# List app IDs, versions and current per-user install status
.\dist\WindowsLiteInstaller11.exe --list
.\dist\WindowsLiteInstaller10.exe --list

# Install selected apps and create Desktop shortcuts (also downloads source code)
.\dist\WindowsLiteInstaller11.exe --install calculator,notepad-lite --desktop

# Install everything in this edition without the GitHub source download
.\dist\WindowsLiteInstaller10.exe --install-all --desktop --no-source

# Install and make the new apps replace the built-in Windows apps
.\dist\WindowsLiteInstaller10.exe --install-all --desktop --no-source --replace

# Turn the built-in app replacement on or off for installed apps (no reinstall)
.\dist\WindowsLiteInstaller11.exe --replace
.\dist\WindowsLiteInstaller11.exe --no-replace

# Download or update only the source code
.\dist\WindowsLiteInstaller11.exe --update-source

# Remove one app with no console output (errors, if any, appear in a message box)
.\dist\WindowsLiteInstaller11.exe --uninstall time --quiet

# Remove everything installed by this edition
.\dist\WindowsLiteInstaller11.exe --uninstall-all
```

Options:

| Option | Meaning |
|---|---|
| `--install <id>[,<id>...]` | Install or update the listed application IDs from this edition. Duplicate and blank comma-separated parts are ignored. |
| `--install-all` | Install or update all 10 apps included in this edition. |
| `--update-source` | Download the latest `main` source code into `Documents\windows-lite-apps` without installing or removing apps. |
| `--uninstall <id>[,<id>...]` | Remove the listed apps, their shortcuts and their Apps & Features entries. |
| `--uninstall-all` | Remove every app installed by this edition (all 10 known edition IDs regardless of whether this installer originally installed them). |
| `--desktop` | With an install action, also create Desktop shortcuts. It is rejected for uninstall and non-install actions. |
| `--no-source` | With an install action, skip the default GitHub source download. |
| `--source` | With an install action, explicitly request the default source download. |
| `--replace` | Enable built-in app replacement for installed Lite apps. On its own it changes no apps; with an install action it also saves the preference. Rejected for uninstall, source-update, list and help actions. |
| `--no-replace` | Disable built-in app replacement and restore the original Windows apps. Works like `--replace`, without uninstalling anything. |
| `--quiet`, `-q` | Suppress console output. Errors and source-download or replacement warnings are shown in a message box instead. |
| `--list` | Print a table of this edition's app IDs, versions, install status and names. |
| `--help`, `-h`, `/?` | Print help, including the app IDs available in this executable. |

Exit codes:

| Code | Meaning |
|---|---|
| `0` | Success (including an install whose optional source download or built-in app replacement only reported a warning) |
| `1` | One or more install, uninstall or source-update operations failed, or standalone `--replace`/`--no-replace` failed |
| `2` | Invalid command line or an application ID that is not included in this installer |

Notes:

- Invalid or wrong-edition IDs are reported before anything is installed or removed. For example, `WindowsLiteInstaller11.exe --install notepad-lite-10` explains that Notepad Lite 10 belongs to the Windows 10 installer and lists the valid IDs for the Windows 11 installer.
- `--uninstall-all` removes all 10 known apps of that edition regardless of whether they were installed by this installer, but it never removes unrelated shortcuts or user data.
- If built-in app replacement fails during an install (for example because another program already controls the per-user `exefile` handler), the apps are still installed, a warning is printed and the exit code is `0`. Standalone `--replace` reports the error and exits with `1`.
- The CLI attaches to the parent console for output. When output is redirected (for example in PowerShell), normal pipes and exit codes work as expected.
- Set `WINDOWS_LITE_SOURCE_DIR` before running the executable to override the source destination folder.

## Building

### Requirements

- Windows 10 or Windows 11, x64 (the build machine; ARM64 executables are cross-compiled here)
- Stable Rust with the MSVC toolchain ([rustup.rs](https://rustup.rs/)) and the `x86_64-pc-windows-msvc` and `aarch64-pc-windows-msvc` targets
- Visual Studio Build Tools with **Desktop development with C++** and a Windows SDK (for the linker and x64/ARM64 libraries)
- For the ARM64 installers: the MSVC ARM64 build tools component and the Windows SDK ARM64 libraries. In Visual Studio Installer, add **MSVC v143 - VS 2022 C++ ARM64/ARM64EC build tools** (or the matching ARM64 component for your Visual Studio version) and the ARM64 Windows SDK component. `build.bat` stops with instructions if they are missing; pass `--skip-arm64` to build only the x64 installers.

The installer has no third-party Rust crates; building needs no network access once the toolchain and Rust targets are installed. At runtime, network access is only used when the source-code download runs (enabled by default for installs and via `--update-source`; see above).

### Build with `build.bat`

```bat
build.bat
```

The script locates Visual Studio, adds both Rust targets if needed, runs the x64 unit tests, builds the x64 and ARM64 release executables, and copies them to:

- `dist\WindowsLiteInstaller10.exe` and `dist\WindowsLiteInstaller11.exe` (x64)
- `dist\WindowsLiteInstaller10-arm64.exe` and `dist\WindowsLiteInstaller11-arm64.exe` (ARM64)

Pass `--no-pause` to skip the final pause when running from another script. Pass `--skip-arm64` to build only the x64 installers (the existing `-arm64` files in `dist\` are then left untouched). Unit tests run on the x64 host; ARM64 test executables are not run on an x64 machine.

For an extracted or custom ARM64 toolchain, set `WLI_ARM64_LINK_DIR` to the folder containing the ARM64 `link.exe` (for example `...\bin\Hostx64\arm64`) and `WLI_ARM64_LIB` to the ARM64 library folders (for example the `lib\onecore\arm64` and `lib\arm64` directories). Normally these variables are not needed; the installed Visual Studio ARM64 component is detected automatically.

`build.rs` also compiles `src\redirect.rs` into the small `WindowsLiteRedirect.exe` redirector with the same `rustc` for the target architecture and embeds it in the installers, so no separately built helper file is needed in `dist\`. `build.rs` checks that the compiled redirector has the expected PE machine type (x64 or ARM64). The redirector's quoting, structure layout and mapping tests are compiled into `redirect.rs` itself; they can be run with:

```powershell
rustc --edition=2021 --test src\redirect.rs -o "$env:TEMP\redirect-tests.exe"
& "$env:TEMP\redirect-tests.exe"
```

Manual x64 equivalent from an initialized x64 MSVC environment:

```powershell
cargo test --locked --target x86_64-pc-windows-msvc
cargo build --release --locked --target x86_64-pc-windows-msvc
copy target\x86_64-pc-windows-msvc\release\WindowsLiteInstaller10.exe dist\WindowsLiteInstaller10.exe
copy target\x86_64-pc-windows-msvc\release\WindowsLiteInstaller11.exe dist\WindowsLiteInstaller11.exe
```

ARM64 cross-build (from an environment where an ARM64 linker and ARM64 MSVC/Windows SDK libraries are first in `PATH`/`LIB`, with x64 libraries still available for host build scripts):

```powershell
cargo build --release --locked --target aarch64-pc-windows-msvc
copy target\aarch64-pc-windows-msvc\release\WindowsLiteInstaller10.exe dist\WindowsLiteInstaller10-arm64.exe
copy target\aarch64-pc-windows-msvc\release\WindowsLiteInstaller11.exe dist\WindowsLiteInstaller11-arm64.exe
```

To also run the optional live GitHub download test (requires internet access; ignored by default):

```powershell
cargo test --locked --target x86_64-pc-windows-msvc --lib downloads_the_latest_main_branch -- --ignored
```

### Updating the embedded apps

The embedded executables live in `payload\win10\`, `payload\win11\` (x64) and `payload\win10-arm64\`, `payload\win11-arm64\` (ARM64). `build.rs` generates a separate static table for each combination (`payload_win10.rs`, `payload_win11.rs`, `payload_win10_arm64.rs`, `payload_win11_arm64.rs`), and each binary includes only its own edition and architecture table, so no installer embeds the other edition's apps or the other architecture's executables. To refresh them after updating the apps:

```powershell
# After rebuilding the x64 apps in release mode as usual:
.\build-apps-arm64.ps1
.\refresh-payload.ps1
.\build.bat
```

- `build-apps-arm64.ps1` builds all 11 sibling app projects with `cargo build --release --locked --target aarch64-pc-windows-msvc --bin <name>` into their own `target\aarch64-pc-windows-msvc\release\` folders. It uses the Visual Studio ARM64 tools and Windows SDK automatically, or the `WLI_ARM64_LINK_DIR` / `WLI_ARM64_LIB` overrides; it checks that every output is an ARM64 executable. No app source files are modified.
- `refresh-payload.ps1` validates every expected x64 and ARM64 release executable first, then copies each app's executable from the sibling projects' `target\x86_64-pc-windows-msvc\release\` and `target\aarch64-pc-windows-msvc\release\` folders into the four payload folders:
  - `win10` (x64): `NotepadLite10` (from `NotepadLite10`), `TaskManagerLite10` (from `taskmanager-10`), plus the seven shared apps.
  - `win11` (x64): `NotepadLite` (from `notepad`), `TaskManagerLite` (from `taskmanager`), plus the seven shared apps.
  - `win10-arm64` and `win11-arm64`: the same apps built for ARM64.
  - It renames PaintLite's `paint_lite.exe` to `PaintLite.exe`, optionally copies `time\dist\cities.db` into all four `Time` folders, and prints the total payload size. The script stops with a clear error listing any missing x64 or ARM64 executable.
- `build.bat` then rebuilds and copies all four installers.

Current release binaries and payload sizes on this machine:

- `dist\WindowsLiteInstaller10.exe` (x64): 6,588,416 bytes; embedded app payload 5,914,112 bytes (10 files) plus the x64 redirector (246,784 bytes).
- `dist\WindowsLiteInstaller11.exe` (x64): 6,552,576 bytes; embedded app payload 5,878,272 bytes (10 files) plus the x64 redirector (246,784 bytes).
- `dist\WindowsLiteInstaller10-arm64.exe` (ARM64): 5,835,776 bytes; embedded app payload 5,209,600 bytes (10 files) plus the ARM64 redirector (230,912 bytes).
- `dist\WindowsLiteInstaller11-arm64.exe` (ARM64): 5,856,768 bytes; embedded app payload 5,230,592 bytes (10 files) plus the ARM64 redirector (230,912 bytes).
- Combined app payload across all four installers: 20.12 MiB across 36 files (no Time city database).

## Project layout

```text
windows-lite-installer/
├── .gitignore
├── build.bat                    Tests and builds the x64 and ARM64 release installers
├── build-apps-arm64.ps1         Builds all sibling apps for ARM64 release
├── Cargo.toml                   Shared library plus WindowsLiteInstaller10/11 bins
├── Cargo.lock
├── build.rs                     Compiles WindowsLiteRedirect.exe and generates the four payload indexes
├── refresh-payload.ps1          Refreshes the x64 and ARM64 payload folders from the sibling projects
├── payload/
│   ├── win10/
│   │   ├── Calculator\Calculator.exe
│   │   ├── FileExplorerLite\FileExplorerLite.exe
│   │   ├── NotepadLite10\NotepadLite10.exe
│   │   ├── PaintLite\PaintLite.exe
│   │   ├── PhotoViewerLite\PhotoViewerLite.exe
│   │   ├── SnippingToolLite\SnippingToolLite.exe
│   │   ├── StickyNotesLite\StickyNotesLite.exe
│   │   ├── TaskManagerLite10\TaskManagerLite10.exe
│   │   └── Time\Time.exe
│   ├── win11/
│   │   ├── Calculator\Calculator.exe
│   │   ├── FileExplorerLite\FileExplorerLite.exe
│   │   ├── NotepadLite\NotepadLite.exe
│   │   ├── PaintLite\PaintLite.exe
│   │   ├── PhotoViewerLite\PhotoViewerLite.exe
│   │   ├── SnippingToolLite\SnippingToolLite.exe
│   │   ├── StickyNotesLite\StickyNotesLite.exe
│   │   ├── TaskManagerLite\TaskManagerLite.exe
│   │   └── Time\Time.exe
│   ├── win10-arm64/             Same 10 app folders as win10, ARM64 executables
│   └── win11-arm64/             Same 10 app folders as win11, ARM64 executables
├── src/
│   ├── bin/
│   │   ├── win10.rs             WindowsLiteInstaller10 entry point (x64 or ARM64 payload by target)
│   │   └── win11.rs             WindowsLiteInstaller11 entry point (x64 or ARM64 payload by target)
│   ├── lib.rs                   Shared entry point, Win32 GUI, CLI orchestration
│   ├── apps.rs                  Application definitions, edition membership and payload checks
│   ├── cli.rs                   Command-line parser and edition-specific help
│   ├── install.rs               Per-user install, uninstall, helper copy and cleanup
│   ├── lnk.rs                   Shell shortcut creation and target verification
│   ├── redirect.rs              Standalone redirector source compiled and embedded by build.rs
│   ├── registry.rs              Apps & Features entries, per-user registry helpers and install dates
│   ├── replace.rs               Built-in app replacement preference, exefile handler and cleanup
│   ├── replace_map.rs           Built-in executable to Lite app mapping shared with the redirector
│   ├── source.rs                GitHub main download, extraction and folder mapping
│   └── win.rs                   Win32 FFI declarations and helpers
└── dist/
    ├── RELEASE-NOTES.txt
    ├── WindowsLiteInstaller10.exe
    ├── WindowsLiteInstaller11.exe
    ├── WindowsLiteInstaller10-arm64.exe
    └── WindowsLiteInstaller11-arm64.exe
```

## Design notes

- **Native Win32:** the GUI is created directly with `CreateWindowExW`, standard child controls, `IsDialogMessageW` for tab/default-button handling, owner-drawn-free text colors via `WM_CTLCOLORSTATIC`, and Segoe UI fonts scaled by the system DPI. The process opts into per-monitor DPI awareness v2 where available and reduces the effective layout DPI if needed to keep the whole window inside the primary work area.
- **No third-party crates:** only the Rust standard library is used. COM (`IShellLinkW` and `IPersistFile`) is called through minimal hand-written vtable layouts to create and inspect `.lnk` files; registry access uses `advapi32`; the GitHub download uses `winhttp`.
- **Per-user by design:** files go under `%LOCALAPPDATA%`, shortcuts under the user's Start menu and Desktop folders, and entries under `HKCU`. `SHGetKnownFolderPath` is used for the install, Start menu, Desktop and Documents locations, with environment-variable fallbacks.
- **Split embedded payload by edition and architecture:** `build.rs` walks each of the four payload folders and emits a separate static table using `include_bytes!` (`payload_win10.rs`, `payload_win11.rs`, `payload_win10_arm64.rs`, `payload_win11_arm64.rs`). The bin entry points choose the x64 or ARM64 table with `#[cfg(target_arch)]`, so each executable needs no external files at runtime, ships only its own edition's apps, and contains only executables of its own architecture. Unit tests inspect every embedded executable's PE machine type to confirm x64 (`0x8664`) or ARM64 (`0xAA64`).
- **Edition-aware uninstalling:** each edition copies its own helper name into the shared install root, and its uninstall registry commands point to that helper. Uninstalling one edition never deletes or breaks the other edition's helper. Cleanup removes the shared root only when no app from either edition remains.
- **Built-in app replacement:** `src/replace.rs` stores the opt-in preference, writes the embedded `WindowsLiteRedirect.exe` and sets only the per-user `HKCU\Software\Classes\exefile\shell\open\command` value. `src/replace_map.rs` holds the built-in-to-Lite mapping shared with `src/redirect.rs`, the standalone redirector compiled by `build.rs` for the installer's target architecture (x64 or ARM64). The redirector and `install.rs` use the same marker-file approach to remove a running redirector after its last launched program exits. No machine-wide keys or system files are modified.
- **Safe removal:** uninstall checks that a Desktop shortcut still targets the installed executable before deleting it, keeps unrelated user files in the app folder, and removes the registry entry only after files and shortcuts are handled.
- **Source updates:** `src/source.rs` validates the HTTP status, caps the download size, extracts the GitHub archive with the Windows built-in tools into a temporary folder, copies top-level entries with the folder-name mapping, and removes the staging folder afterwards. Only top-level names are mapped; nested repository structure is preserved.
- **Installer size:** each x64 release binary is about 6.0 MiB, dominated by its ~5.3–5.4 MiB embedded app payload plus the ~0.24 MiB embedded x64 redirector. Each ARM64 release binary is about 5.3 MiB, with a ~4.7 MiB app payload plus the ~0.23 MiB ARM64 redirector.

## Verification status

Verified on Windows 10 x64 (build 19044) in December 2026:

- `build.bat` passes all **31 unit tests** (with one additional live GitHub download test ignored by default; that test was run separately and passed) and builds all four release files:
  - `dist\WindowsLiteInstaller10.exe` (x64, 6,279,680 bytes)
  - `dist\WindowsLiteInstaller11.exe` (x64, 6,243,840 bytes)
  - `dist\WindowsLiteInstaller10-arm64.exe` (ARM64, 5,526,016 bytes)
  - `dist\WindowsLiteInstaller11-arm64.exe` (ARM64, 5,547,008 bytes)
- **Redirector tests:** the 6 tests inside `src\redirect.rs` (argument quoting, the shell structure layout and the shared mapping) pass when compiled separately with `rustc --test`. `build.rs` checks that each compiled redirector matches the target PE machine type (the embedded redirectors are 246,784 bytes x64 / 0x8664 and 230,912 bytes ARM64 / 0xAA64).
- **Edition and architecture split:** unit tests confirm 12 total app definitions, 10 apps per edition (2 edition-specific plus 8 shared), and four payloads that each contain exactly the 9 matching embedded executables. Every embedded executable's PE header is checked: x64 payloads contain only x64 executables (`0x8664`), ARM64 payloads contain only ARM64 executables (`0xAA64`), and neither edition contains the other edition's Notepad Lite or Task Manager Lite.
- **ARM64 builds:** all 11 sibling apps were cross-compiled in release mode for `aarch64-pc-windows-msvc` from the unchanged, locked sources with `build-apps-arm64.ps1`; `refresh-payload.ps1` copied them into `payload\win10-arm64` and `payload\win11-arm64` (9 files each), and `build.bat` built the two ARM64 installers (PE machine `0xAA64`). The ARM64 installers, apps and redirector were **not executed** in this test pass because no ARM64 Windows machine or emulator was available.
- **CLI:** `--help` and `--list` for both editions; edition-specific ID rejection with exit code `2` when using the wrong edition's ID; `--install-all --desktop --no-source` for both editions; verified installed files, Start menu shortcuts, Desktop shortcuts and registry entries (each pointing at the matching edition helper); `--install` and `--uninstall` for selected apps; `--quiet` install/uninstall was exercised in the command-line checks.
- **Split uninstall/cleanup:** after installing both editions for the test, uninstalling everything through the installed Windows 10 helper removed the Windows 10 apps and helper while leaving the Windows 11 helper and its two edition-specific apps intact; running the remaining Windows 11 helper then removed the rest and the shared install root. Installing both editions on one PC is only a test setup; real PCs use the single installer matching their Windows version.
- **GUI:** the real windows for both editions were opened and captured; the replacement checkbox was exercised with real clicks for pending, active and disabled states, **Install selected** installed apps with replacement active, and **Uninstall selected** with its confirmation dialog removed the apps, restored the original handler and cleaned the install root. Status text and layout, including the new checkbox, fit at 125% scaling (1920×1080 display, 1920×1030 work area). Fit-scaling calculations for smaller work areas are covered by unit tests.
- **Built-in app replacement:** tested live with both editions and their default source/desktop options where relevant:
  - Enabling `--replace` with no apps installed saved the preference and changed nothing until an app was installed; a normal `--install-all` then activated the redirector automatically.
  - Existing shell launches were redirected to the Lite apps: `notepad.exe` (including a document argument and old Start menu Notepad shortcuts, a temporary desktop shortcut, Explorer and `Start-Process`), `mspaint.exe`, `win32calc.exe`, `taskmgr.exe /7`, `SnippingTool.exe` and `explorer.exe`; old Calculator and Task Manager Start menu shortcuts opened the Lite apps too.
  - The Windows 10 edition opened Notepad Lite 10 and Task Manager Lite 10 from old Notepad and Task Manager shortcuts; the Windows 11 edition opened Notepad Lite and Task Manager Lite.
  - Launching an unrelated executable through `Start-Process` (including `-Wait`) still ran the original executable, waited for it and returned its output. When the Lite executable was temporarily missing, launching the old app started the original Windows app instead.
  - A foreign per-user `exefile` handler was left untouched: standalone `--replace` exited with `1`; an install with `--replace` still succeeded (exit `0`) and reported a warning.
  - `--no-replace` and unticking the GUI checkbox restored the original handler; the GUI re-enabled it without reinstalling. A relayed program that was still running during uninstall kept its tiny redirector process until it exited; the redirector then removed itself and the empty root.
  - Uninstalling every app with replacement active removed the `exefile` handler, the redirector, the preference key, helper, shortcuts, Apps & Features entries and install root.
- **Source download:** the live ignored test downloaded `main` and confirmed the mapped layout; `--update-source` and a default-on install were also run against a temporary destination using `WINDOWS_LITE_SOURCE_DIR`, producing the expected 12 top-level items (`NotepadLite10`, `taskmanager`, `taskmanager-10`, the other eight project folders and `README.md`) with existing files overwritten and local extra files preserved. A blocked destination was used to verify the source-download warning path during install (apps still installed, exit code `0`) and the error path for `--update-source` (exit code `1`).
- **Cleanup:** after testing, the install root, Start menu folder, Desktop shortcuts, replacement registry keys and `exefile` handler were all gone on this machine.

Not covered by this test pass:

- The x64 installers (including the Windows 11 edition) were built and exercised on Windows 10 only; none were run on a computer actually running Windows 11.
- The ARM64 installers and ARM64 apps were cross-compiled and verified as ARM64 PE binaries, but were not run on Windows on ARM hardware. Multi-user, domain-managed machines and non-default known-folder locations were not tested.
- Visual layout was inspected at 125% scaling on a 1920×1080 display; other DPI and scaling combinations rely on the DPI/work-area layout code and its unit tests.
- The UAC elevation fallback (`runas`) in the redirector was not exercised interactively; direct launches from `cmd.exe`/PowerShell, document file associations and Store/UWP Start menu tiles are intentionally not redirected (see [What is not redirected](#what-is-not-redirected)).
- Time's full GeoNames database (`cities.db`) was not embedded in the test build; the 35-city fallback is used.
- The executables are unsigned, so Windows SmartScreen may show a warning on other machines.

## Security and trust

- The installer executables and the embedded apps are unsigned. SmartScreen or security software may warn about an unknown publisher.
- The installer copies itself to `%LOCALAPPDATA%\Programs\WindowsLiteApps\WindowsLiteInstaller10.exe` or `WindowsLiteInstaller11.exe` to serve as the per-app uninstaller (the copy has the architecture of the installer that was run), writes per-user shortcuts and `HKCU` uninstall keys, and spawns a hidden `cmd.exe` cleanup command after the last app of that edition is removed from the installed helper. These behaviours are visible in `src\install.rs` and are easy to audit or rebuild with `build.bat`.
- **Built-in app replacement is opt-in and off by default.** When enabled, the installer writes the embedded `WindowsLiteRedirect.exe` to the install root and sets the current user's `HKCU\Software\Classes\exefile\shell\open\command` value so that shell-launched executables pass through that relay; it also stores the preference in `HKCU\Software\WindowsLiteApps\Replace` and may write `WindowsLiteRedirect.remove` so a running redirector removes itself after its last launched program exits. This is the only way to redirect the old executables without administrator rights, but security software may treat a per-user `exefile` handler override or an embedded relay executable as suspicious. The handler is removed immediately when replacement is turned off or the last Lite app is uninstalled. The code is in `src\replace.rs`, `src\replace_map.rs` and `src\redirect.rs`.
- When the source download runs (default during installs, or via `--update-source`), the installer makes an HTTPS request with WinHTTP to `codeload.github.com` for the repository's `main` archive, writes temporary files under the user's temp folder, runs the system `tar.exe` (or Windows PowerShell `Expand-Archive` as a fallback) to extract it, and copies the files into `Documents\windows-lite-apps` (or `WINDOWS_LITE_SOURCE_DIR`). No other network requests are made.
- No telemetry, accounts, background services or scheduled tasks are created. The redirector process only waits for a program launched through it and exits with it; hidden `cmd.exe` commands are short-lived cleanup steps for removed helpers/redirectors.
