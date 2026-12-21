use crate::win::{self, GUID, HRESULT};
use std::ffi::{c_void, OsString};
use std::fs;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;

const CLSID_SHELL_LINK: GUID = GUID {
    data1: 0x0002_1401,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_ISHELL_LINK_W: GUID = GUID {
    data1: 0x0002_14F9,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const IID_IPERSIST_FILE: GUID = GUID {
    data1: 0x0000_010B,
    data2: 0,
    data3: 0,
    data4: [0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46],
};

const STGM_CREATE: i32 = 0x0000_1000;

/// Minimal vtable layout for IShellLinkW up to SetPath (index 20).
/// Unused entries are kept as pointer-sized placeholders.
#[repr(C)]
struct IShellLinkWVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_path: unsafe extern "system" fn(*mut c_void, *mut u16, i32, *mut c_void, u32) -> HRESULT,
    get_id_list: usize,
    set_id_list: usize,
    get_description: usize,
    set_description: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    get_working_directory: usize,
    set_working_directory: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    get_arguments: usize,
    set_arguments: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
    get_hotkey: usize,
    set_hotkey: usize,
    get_show_cmd: usize,
    set_show_cmd: usize,
    get_icon_location: usize,
    set_icon_location: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
    set_relative_path: usize,
    resolve: usize,
    set_path: unsafe extern "system" fn(*mut c_void, *const u16) -> HRESULT,
}

/// Minimal vtable layout for IPersistFile up to Save (index 6).
#[repr(C)]
struct IPersistFileVtbl {
    query_interface:
        unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_class_id: usize,
    is_dirty: usize,
    load: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
    save: unsafe extern "system" fn(*mut c_void, *const u16, i32) -> HRESULT,
    save_completed: usize,
    get_cur_file: usize,
}

fn step(hr: HRESULT, what: &str) -> Result<(), String> {
    if hr < 0 {
        Err(format!("{what} failed (HRESULT 0x{:08X})", hr as u32))
    } else {
        Ok(())
    }
}

/// Creates a Windows shortcut (.lnk) pointing at an installed executable.
/// COM must be initialized on the calling thread with `win::co_init()`.
pub fn create_shortcut(
    lnk_path: &Path,
    target: &Path,
    working_dir: &Path,
    icon: &Path,
    description: &str,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create {}: {e}", parent.display()))?;
    }

    let w_lnk = win::wide(&lnk_path.to_string_lossy());
    let w_target = win::wide(&target.to_string_lossy());
    let w_work = win::wide(&working_dir.to_string_lossy());
    let w_icon = win::wide(&icon.to_string_lossy());
    let w_desc = win::wide(description);

    unsafe {
        let mut link: *mut c_void = null_mut();
        let hr = win::CoCreateInstance(
            &CLSID_SHELL_LINK,
            null_mut(),
            win::CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut link,
        );
        step(hr, "CoCreateInstance(ShellLink)")?;
        if link.is_null() {
            return Err("CoCreateInstance(ShellLink) returned null.".into());
        }

        let vtbl = *(link as *mut *const IShellLinkWVtbl);
        let result = (|| -> Result<(), String> {
            step(((*vtbl).set_description)(link, w_desc.as_ptr()), "IShellLinkW::SetDescription")?;
            step(
                ((*vtbl).set_working_directory)(link, w_work.as_ptr()),
                "IShellLinkW::SetWorkingDirectory",
            )?;
            step(
                ((*vtbl).set_icon_location)(link, w_icon.as_ptr(), 0),
                "IShellLinkW::SetIconLocation",
            )?;
            step(((*vtbl).set_path)(link, w_target.as_ptr()), "IShellLinkW::SetPath")?;

            let mut persist: *mut c_void = null_mut();
            step(
                ((*vtbl).query_interface)(link, &IID_IPERSIST_FILE, &mut persist),
                "QueryInterface(IPersistFile)",
            )?;
            if persist.is_null() {
                return Err("QueryInterface(IPersistFile) returned null.".into());
            }

            let persist_vtbl = *(persist as *mut *const IPersistFileVtbl);
            let mut save_hr = ((*persist_vtbl).save)(persist, w_lnk.as_ptr(), STGM_CREATE);
            if save_hr < 0 {
                save_hr = ((*persist_vtbl).save)(persist, w_lnk.as_ptr(), 0);
            }
            ((*persist_vtbl).release)(persist);
            step(save_hr, "IPersistFile::Save")?;
            Ok(())
        })();

        ((*vtbl).release)(link);
        result
    }
}

/// Reads the target path stored in an existing shortcut.
/// COM must be initialized on the calling thread.
pub fn shortcut_target(lnk_path: &Path) -> Option<PathBuf> {
    let w_lnk = win::wide(&lnk_path.to_string_lossy());
    unsafe {
        let mut link: *mut c_void = null_mut();
        let hr = win::CoCreateInstance(
            &CLSID_SHELL_LINK,
            null_mut(),
            win::CLSCTX_INPROC_SERVER,
            &IID_ISHELL_LINK_W,
            &mut link,
        );
        if hr < 0 || link.is_null() {
            return None;
        }

        let vtbl = *(link as *mut *const IShellLinkWVtbl);
        let mut target = None;
        let mut persist: *mut c_void = null_mut();
        let qi = ((*vtbl).query_interface)(link, &IID_IPERSIST_FILE, &mut persist);
        if qi >= 0 && !persist.is_null() {
            let persist_vtbl = *(persist as *mut *const IPersistFileVtbl);
            let load_hr = ((*persist_vtbl).load)(persist, w_lnk.as_ptr(), 0);
            ((*persist_vtbl).release)(persist);
            if load_hr >= 0 {
                let mut buffer = [0u16; 1024];
                let get_hr = ((*vtbl).get_path)(
                    link,
                    buffer.as_mut_ptr(),
                    buffer.len() as i32,
                    null_mut(),
                    0,
                );
                if get_hr >= 0 {
                    let len = buffer
                        .iter()
                        .position(|&unit| unit == 0)
                        .unwrap_or(buffer.len());
                    if len > 0 {
                        target = Some(PathBuf::from(OsString::from_wide(&buffer[..len])));
                    }
                }
            }
        }
        ((*vtbl).release)(link);
        target
    }
}

/// True when the shortcut exists and its target is the expected executable.
/// Falls back to a case-insensitive path comparison when either file is gone.
pub fn shortcut_points_to(lnk_path: &Path, expected: &Path) -> bool {
    let Some(actual) = shortcut_target(lnk_path) else {
        return false;
    };
    match (fs::canonicalize(&actual), fs::canonicalize(expected)) {
        (Ok(actual), Ok(expected)) => actual
            .to_string_lossy()
            .eq_ignore_ascii_case(&expected.to_string_lossy()),
        _ => actual
            .to_string_lossy()
            .eq_ignore_ascii_case(&expected.to_string_lossy()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn creates_a_shortcut_file() {
        win::co_init();
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "windows-lite-installer-lnk-{}-{unique}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        let target = dir.join("dummy.exe");
        fs::write(&target, b"MZ").unwrap();
        let lnk = dir.join("Shortcut.lnk");

        let result = create_shortcut(&lnk, &target, &dir, &target, "Test shortcut");
        assert!(result.is_ok(), "create_shortcut failed: {result:?}");
        assert!(lnk.is_file());
        assert!(fs::metadata(&lnk).unwrap().len() > 0);
        assert!(shortcut_points_to(&lnk, &target));
        let other = dir.join("other.exe");
        fs::write(&other, b"MZ").unwrap();
        assert!(!shortcut_points_to(&lnk, &other));

        let _ = fs::remove_dir_all(&dir);
        win::co_uninit();
    }
}
