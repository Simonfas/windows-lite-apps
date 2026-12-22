use crate::apps::{self, AppDef, Edition};
use crate::lnk;
use crate::registry;
use crate::win::{
    self, FOLDERID_DESKTOP, FOLDERID_DOCUMENTS, FOLDERID_LOCAL_APP_DATA, FOLDERID_PROGRAMS, GUID,
};
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const START_MENU_FOLDER: &str = "Windows Lite Apps";
pub const SOURCE_FOLDER: &str = "windows-lite-apps";

/// One embedded payload file: (install subfolder, relative file path, bytes).
pub type PayloadFile = (&'static str, &'static str, &'static [u8]);

/// Per-user locations used by the installer. Kept in one struct so the
/// file operations can be tested or redirected independently of the registry.
#[derive(Clone, Debug)]
pub struct Locations {
    /// %LOCALAPPDATA%\Programs\WindowsLiteApps
    pub root: PathBuf,
    /// %APPDATA%\Microsoft\Windows\Start Menu\Programs
    pub programs: PathBuf,
    /// Desktop folder of the current user
    pub desktop: PathBuf,
    /// Documents folder of the current user
    pub documents: PathBuf,
    /// Optional WINDOWS_LITE_SOURCE_DIR override for the source-code folder.
    pub(crate) source_override: Option<PathBuf>,
}

impl Locations {
    pub fn discover() -> Self {
        let local = known_or_env(&FOLDERID_LOCAL_APP_DATA, "LOCALAPPDATA", &[]);
        let programs = known_or_env(
            &FOLDERID_PROGRAMS,
            "APPDATA",
            &["Microsoft", "Windows", "Start Menu", "Programs"],
        );
        let desktop = known_or_env(&FOLDERID_DESKTOP, "USERPROFILE", &["Desktop"]);
        let documents = known_or_env(&FOLDERID_DOCUMENTS, "USERPROFILE", &["Documents"]);
        let root = local.join("Programs").join("WindowsLiteApps");
        let source_override = std::env::var_os("WINDOWS_LITE_SOURCE_DIR")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        Self {
            root,
            programs,
            desktop,
            documents,
            source_override,
        }
    }

    /// The uninstall helper for one edition. Both editions share the install
    /// root but use separate helper executables, so removing the Windows 10
    /// installer never breaks the uninstall entries of the Windows 11 edition.
    pub fn helper(&self, edition: Edition) -> PathBuf {
        self.root.join(edition.helper_name())
    }

    pub fn start_menu_folder(&self) -> PathBuf {
        self.programs.join(START_MENU_FOLDER)
    }

    pub fn app_dir(&self, app: &AppDef) -> PathBuf {
        self.root.join(app.folder)
    }

    pub fn exe_path(&self, app: &AppDef) -> PathBuf {
        self.app_dir(app).join(app.exe)
    }

    /// Main source-code folder, matching the project folder layout used on the
    /// development machine: Documents\windows-lite-apps. Can be redirected with
    /// the WINDOWS_LITE_SOURCE_DIR environment variable.
    pub fn source_root(&self) -> PathBuf {
        self.source_override
            .clone()
            .unwrap_or_else(|| self.documents.join(SOURCE_FOLDER))
    }
}

fn known_or_env(id: &GUID, env_name: &str, suffix: &[&str]) -> PathBuf {
    if let Some(path) = win::known_folder(id) {
        return path;
    }
    let mut base = std::env::var_os(env_name)
        .map(PathBuf::from)
        .unwrap_or_default();
    for part in suffix {
        base.push(part);
    }
    base
}

/// All embedded payload files belonging to an application.
pub fn app_payload<'a>(payload: &'a [PayloadFile], app: &AppDef) -> Vec<&'a PayloadFile> {
    payload
        .iter()
        .filter(|file| file.0 == app.folder)
        .collect()
}

/// True when this installer build embeds the application's main executable.
pub fn is_available(payload: &[PayloadFile], app: &AppDef) -> bool {
    payload
        .iter()
        .any(|file| file.0 == app.folder && file.1.eq_ignore_ascii_case(app.exe))
}

/// Size of the embedded application files in KiB (for EstimatedSize).
pub fn payload_size_kb(payload: &[PayloadFile], app: &AppDef) -> u32 {
    let bytes: u64 = app_payload(payload, app)
        .iter()
        .map(|file| file.2.len() as u64)
        .sum();
    bytes.div_ceil(1024) as u32
}

/// An application counts as installed when its main executable exists.
pub fn is_installed(loc: &Locations, app: &AppDef) -> bool {
    loc.exe_path(app).is_file()
}

pub fn start_menu_shortcut(loc: &Locations, app: &AppDef) -> PathBuf {
    loc.start_menu_folder().join(format!("{}.lnk", app.name))
}

/// Desktop shortcuts get a distinctive suffix so they do not collide with
/// user-created shortcuts for the built-in Windows applications.
pub fn desktop_shortcut(loc: &Locations, app: &AppDef) -> PathBuf {
    loc.desktop
        .join(format!("{} (Windows Lite).lnk", app.name))
}

fn payload_destination(dir: &Path, rel: &str) -> PathBuf {
    let mut path = dir.to_path_buf();
    for part in rel.split('/') {
        path.push(part);
    }
    path
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()),
        _ => a.to_string_lossy().eq_ignore_ascii_case(&b.to_string_lossy()),
    }
}

/// Copies the running installer into the install root so Windows Settings can
/// uninstall apps later even if the original executable is moved or deleted.
pub fn ensure_helper(
    loc: &Locations,
    edition: Edition,
    current_exe: &Path,
) -> Result<PathBuf, String> {
    let helper = loc.helper(edition);
    if same_path(&helper, current_exe) {
        return Ok(helper);
    }
    fs::create_dir_all(&loc.root)
        .map_err(|e| format!("Could not create {}: {e}", loc.root.display()))?;

    let up_to_date = match (fs::read(&helper), fs::read(current_exe)) {
        (Ok(existing), Ok(current)) => existing == current,
        _ => false,
    };
    if up_to_date {
        return Ok(helper);
    }

    match fs::copy(current_exe, &helper) {
        Ok(_) => Ok(helper),
        Err(error) => {
            if helper.is_file() {
                // An existing helper can still serve as the uninstaller.
                Ok(helper)
            } else {
                Err(format!(
                    "Could not copy the uninstall helper to {}: {error}",
                    helper.display()
                ))
            }
        }
    }
}

/// Installs or updates one application, its Start menu shortcut, optional
/// Desktop shortcut and its Apps & Features entry.
/// COM must be initialized on the calling thread.
pub fn install_app(
    loc: &Locations,
    app: &AppDef,
    payload: &[PayloadFile],
    edition: Edition,
    desktop: bool,
    current_exe: &Path,
) -> Result<(), String> {
    if !is_available(payload, app) {
        return Err(format!(
            "{} is not included in this installer build.",
            app.name
        ));
    }

    let exe = loc.exe_path(app);
    let desktop_lnk = desktop_shortcut(loc, app);
    if desktop && desktop_lnk.exists() && !lnk::shortcut_points_to(&desktop_lnk, &exe) {
        return Err(format!(
            "A different shortcut already exists at {}. Rename or remove it, or install without Desktop shortcuts.",
            desktop_lnk.display()
        ));
    }

    let dir = loc.app_dir(app);
    if app.id == apps::MEDIA_PLAYER_ID {
        crate::vlc::install_runtime(&dir.join("vlc"))?;
    }

    let helper = ensure_helper(loc, edition, current_exe)?;
    fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;

    for file in app_payload(payload, app) {
        let destination = payload_destination(&dir, file.1);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
        }
        fs::write(&destination, file.2).map_err(|e| {
            format!(
                "Could not write {}: {e}. Close the application and try again.",
                destination.display()
            )
        })?;
    }

    lnk::create_shortcut(
        &start_menu_shortcut(loc, app),
        &exe,
        &dir,
        &exe,
        app.description,
    )?;
    if desktop {
        lnk::create_shortcut(&desktop_lnk, &exe, &dir, &exe, app.description)?;
    }

    registry::write_uninstall_entry(app, &dir, &exe, &helper, payload_size_kb(payload, app))?;
    win::shell_notify();
    Ok(())
}

/// Removes one application's files, shortcuts and Apps & Features entry.
/// A locked executable is reported without deleting the registry entry.
pub fn uninstall_app(
    loc: &Locations,
    app: &AppDef,
    payload: &[PayloadFile],
) -> Result<(), String> {
    let dir = loc.app_dir(app);
    let exe = loc.exe_path(app);

    for file in app_payload(payload, app) {
        let path = payload_destination(&dir, file.1);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| {
                format!(
                    "Could not remove {}: {e}. Close the application and try again.",
                    path.display()
                )
            })?;
        }
    }
    if app.id == apps::MEDIA_PLAYER_ID {
        let runtime = dir.join("vlc");
        if runtime.exists() {
            fs::remove_dir_all(&runtime).map_err(|e| {
                format!(
                    "Could not remove {}: {e}. Close the application and try again.",
                    runtime.display()
                )
            })?;
        }
    }
    // Removes the folder only when empty, so unrelated user files are kept.
    let _ = fs::remove_dir(&dir);

    // The Start menu shortcut lives in the installer's own folder. The Desktop
    // shortcut is only removed when it still points at the installed app, so
    // an unrelated shortcut with the same name is never deleted.
    let start_lnk = start_menu_shortcut(loc, app);
    if start_lnk.exists() {
        fs::remove_file(&start_lnk)
            .map_err(|e| format!("Could not remove {}: {e}", start_lnk.display()))?;
    }
    let desktop_lnk = desktop_shortcut(loc, app);
    if desktop_lnk.exists() && lnk::shortcut_points_to(&desktop_lnk, &exe) {
        fs::remove_file(&desktop_lnk)
            .map_err(|e| format!("Could not remove {}: {e}", desktop_lnk.display()))?;
    }

    registry::remove_uninstall_entry(app)?;
    win::shell_notify();
    Ok(())
}

fn app_present(loc: &Locations, app: &AppDef) -> bool {
    is_installed(loc, app) || registry::has_uninstall_entry(app)
}

fn schedule_self_cleanup(helper: &Path, extra: &str) {
    let command = format!(
        "ping -n 2 127.0.0.1 >NUL & del /F /Q \"{}\"{}",
        helper.display(),
        extra
    );
    let _ = Command::new("cmd.exe")
        .raw_arg(format!("/D /S /C \"{command}\""))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

/// Removes the Start menu folder, this edition's helper executable and the
/// shared install root once nothing from the edition remains installed or
/// registered. The other edition's helper and applications are left in place.
/// When every app from both editions is gone, the built-in app replacement is
/// reset as well. The running helper schedules its own deletion shortly after
/// it exits.
pub fn cleanup_if_empty(loc: &Locations, edition: Edition, current_exe: &Path) {
    cleanup_if_empty_inner(loc, edition, current_exe, true);
}

/// Cleanup when the GUI window closes. Unlike `cleanup_if_empty` after an
/// uninstall, this keeps a saved replacement preference when no replaceable
/// app is installed yet, so ticking the box and closing the window does not
/// silently discard the setting.
pub fn cleanup_on_gui_close(loc: &Locations, edition: Edition, current_exe: &Path) {
    cleanup_if_empty_inner(loc, edition, current_exe, false);
}

fn cleanup_if_empty_inner(
    loc: &Locations,
    edition: Edition,
    current_exe: &Path,
    reset_replacement: bool,
) {
    if apps::for_edition(edition)
        .iter()
        .any(|app| app_present(loc, app))
    {
        return;
    }

    let _ = fs::remove_dir(loc.start_menu_folder());
    let all_gone = !apps::APPS.iter().any(|app| app_present(loc, app));
    if all_gone {
        if reset_replacement {
            // Restore the original exefile handler, remove the redirector and
            // forget the replacement preference before removing the install
            // root.
            crate::replace::reset_for_uninstall(loc);
        } else {
            // Keep the preference, but make sure no stale handler or redirector
            // points into a root that is about to be removed.
            let _ = crate::replace::sync(loc, edition);
        }
    }
    let own_helper = loc.helper(edition);
    let other_helper = loc.helper(edition.other());
    let mut self_scheduled = false;

    if own_helper.is_file() {
        if same_path(&own_helper, current_exe) {
            // The uninstall was started from the installed helper itself, so
            // the running file cannot be deleted yet. Let a hidden cmd process
            // remove it shortly after this process exits. When every app from
            // both editions is gone, remove the other helper and the root too.
            let mut extra = String::new();
            if all_gone {
                if other_helper.is_file() {
                    extra.push_str(&format!(" & del /F /Q \"{}\"", other_helper.display()));
                }
                extra.push_str(&format!(" & rmdir \"{}\"", loc.root.display()));
            }
            schedule_self_cleanup(&own_helper, &extra);
            self_scheduled = true;
        } else {
            let _ = fs::remove_file(&own_helper);
        }
    }

    if all_gone {
        if other_helper.is_file() && !same_path(&other_helper, current_exe) {
            let _ = fs::remove_file(&other_helper);
        }
        if !self_scheduled {
            let _ = fs::remove_dir(&loc.root);
        }
    }
    win::shell_notify();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_locations() -> Locations {
        Locations {
            root: PathBuf::from(r"C:\Users\Test\AppData\Local\Programs\WindowsLiteApps"),
            programs: PathBuf::from(
                r"C:\Users\Test\AppData\Roaming\Microsoft\Windows\Start Menu\Programs",
            ),
            desktop: PathBuf::from(r"C:\Users\Test\Desktop"),
            documents: PathBuf::from(r"C:\Users\Test\Documents"),
            source_override: None,
        }
    }

    #[test]
    fn paths_are_built_under_the_expected_folders() {
        let loc = fake_locations();
        let calc = crate::apps::find("calculator").unwrap();
        assert_eq!(
            loc.root,
            PathBuf::from(r"C:\Users\Test\AppData\Local\Programs\WindowsLiteApps")
        );
        assert_eq!(
            loc.helper(Edition::Win10),
            loc.root.join("WindowsLiteInstaller10.exe")
        );
        assert_eq!(
            loc.helper(Edition::Win11),
            loc.root.join("WindowsLiteInstaller11.exe")
        );
        assert_eq!(loc.app_dir(calc), loc.root.join("Calculator"));
        assert_eq!(
            loc.exe_path(calc),
            loc.root.join("Calculator").join("Calculator.exe")
        );
        assert_eq!(
            loc.source_root(),
            PathBuf::from(r"C:\Users\Test\Documents\windows-lite-apps")
        );
        assert_eq!(
            start_menu_shortcut(&loc, calc),
            loc.programs
                .join("Windows Lite Apps")
                .join("Calculator.lnk")
        );
        assert_eq!(
            desktop_shortcut(&loc, calc),
            loc.desktop.join("Calculator (Windows Lite).lnk")
        );
    }

    #[test]
    fn source_folder_can_be_redirected() {
        let mut loc = fake_locations();
        loc.source_override = Some(PathBuf::from(r"D:\Temp\source-test"));
        assert_eq!(loc.source_root(), PathBuf::from(r"D:\Temp\source-test"));
        loc.source_override = None;
        assert_eq!(
            loc.source_root(),
            PathBuf::from(r"C:\Users\Test\Documents\windows-lite-apps")
        );
    }

    #[test]
    fn nested_payload_paths_map_to_files() {
        let dir = PathBuf::from(r"C:\Apps\Calculator");
        assert_eq!(
            payload_destination(&dir, "Calculator.exe"),
            dir.join("Calculator.exe")
        );
        assert_eq!(
            payload_destination(&dir, "data/example.txt"),
            dir.join("data").join("example.txt")
        );
    }
}
