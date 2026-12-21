use crate::apps::AppDef;
use crate::win::wide;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::{SystemTime, UNIX_EPOCH};

const HKEY_CURRENT_USER: usize = 0x8000_0001;
const KEY_ALL_ACCESS: u32 = 0x000F_003F;
const KEY_SET_VALUE: u32 = 0x0002;
const REG_SZ: u32 = 1;
const REG_EXPAND_SZ: u32 = 2;
const REG_DWORD: u32 = 4;
const UNINSTALL_PARENT: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: usize,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        security: *const c_void,
        result: *mut usize,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: usize,
        name: *const u16,
        reserved: u32,
        value_type: u32,
        data: *const u8,
        size: u32,
    ) -> i32;
    fn RegDeleteTreeW(hkey: usize, subkey: *const u16) -> i32;
    fn RegOpenKeyExW(
        hkey: usize,
        subkey: *const u16,
        options: u32,
        sam: u32,
        result: *mut usize,
    ) -> i32;
    fn RegQueryValueExW(
        hkey: usize,
        name: *const u16,
        reserved: *mut u32,
        value_type: *mut u32,
        data: *mut u8,
        size: *mut u32,
    ) -> i32;
    fn RegDeleteValueW(hkey: usize, name: *const u16) -> i32;
    fn RegDeleteKeyW(hkey: usize, subkey: *const u16) -> i32;
    fn RegCloseKey(hkey: usize) -> i32;
}

const KEY_QUERY_VALUE: u32 = 0x0001;

/// Registry path of the per-application Apps & Features entry.
pub fn uninstall_key_path(app: &AppDef) -> String {
    format!(r"{UNINSTALL_PARENT}\WindowsLiteApps.{}", app.folder)
}

pub fn uninstall_command(helper: &Path, app: &AppDef) -> String {
    format!("\"{}\" --uninstall {} --quiet", helper.display(), app.id)
}

fn set_string(key: usize, name: &str, value: &str) -> Result<(), String> {
    let w_name = wide(name);
    let w_value = wide(value);
    let code = unsafe {
        RegSetValueExW(
            key,
            w_name.as_ptr(),
            0,
            REG_SZ,
            w_value.as_ptr() as *const u8,
            (w_value.len() * 2) as u32,
        )
    };
    if code == 0 {
        Ok(())
    } else {
        Err(format!("Could not write registry value '{name}' (error {code})."))
    }
}

fn set_dword(key: usize, name: &str, value: u32) -> Result<(), String> {
    let w_name = wide(name);
    let code = unsafe {
        RegSetValueExW(
            key,
            w_name.as_ptr(),
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            4,
        )
    };
    if code == 0 {
        Ok(())
    } else {
        Err(format!("Could not write registry value '{name}' (error {code})."))
    }
}

/// Writes the per-user uninstall entry shown in Windows Settings > Apps.
pub fn write_uninstall_entry(
    app: &AppDef,
    install_dir: &Path,
    exe: &Path,
    helper: &Path,
    size_kb: u32,
) -> Result<(), String> {
    let path = uninstall_key_path(app);
    let w_path = wide(&path);
    let mut key: usize = 0;
    let code = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w_path.as_ptr(),
            0,
            null(),
            0,
            KEY_ALL_ACCESS,
            null(),
            &mut key,
            std::ptr::null_mut(),
        )
    };
    if code != 0 {
        return Err(format!("Could not create registry key '{path}' (error {code})."));
    }

    let command = uninstall_command(helper, app);
    let result = (|| -> Result<(), String> {
        set_string(key, "DisplayName", app.name)?;
        set_string(key, "DisplayVersion", app.version)?;
        set_string(key, "Publisher", "Windows Lite Apps")?;
        set_string(key, "InstallLocation", &install_dir.to_string_lossy())?;
        set_string(key, "DisplayIcon", &format!("{},0", exe.display()))?;
        set_string(key, "UninstallString", &command)?;
        set_string(key, "QuietUninstallString", &command)?;
        set_string(key, "InstallDate", &current_install_date())?;
        set_string(key, "Comments", app.description)?;
        set_dword(key, "EstimatedSize", size_kb)?;
        set_dword(key, "NoModify", 1)?;
        set_dword(key, "NoRepair", 1)?;
        Ok(())
    })();

    unsafe { RegCloseKey(key) };
    result
}

/// True when the per-user Apps & Features entry currently exists.
pub fn has_uninstall_entry(app: &AppDef) -> bool {
    let path = uninstall_key_path(app);
    let w_path = wide(&path);
    let mut key: usize = 0;
    let code = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, w_path.as_ptr(), 0, KEY_QUERY_VALUE, &mut key) };
    if code == 0 {
        unsafe { RegCloseKey(key) };
        true
    } else {
        false
    }
}

/// Removes the Apps & Features entry. A missing key is treated as success.
pub fn remove_uninstall_entry(app: &AppDef) -> Result<(), String> {
    let path = uninstall_key_path(app);
    let w_path = wide(&path);
    let code = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w_path.as_ptr()) };
    match code {
        0 | 2 | 3 => Ok(()),
        other => Err(format!("Could not remove registry key '{path}' (error {other}).")),
    }
}

fn optional_value_name(name: &str) -> Option<Vec<u16>> {
    if name.is_empty() {
        None
    } else {
        Some(wide(name))
    }
}

fn create_hkcu_key(path: &str, sam: u32) -> Result<usize, i32> {
    let w_path = wide(path);
    let mut key: usize = 0;
    let code = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            w_path.as_ptr(),
            0,
            null(),
            0,
            sam,
            null(),
            &mut key,
            null_mut(),
        )
    };
    if code == 0 {
        Ok(key)
    } else {
        Err(code)
    }
}

fn open_hkcu_key(path: &str, sam: u32) -> Result<usize, i32> {
    let w_path = wide(path);
    let mut key: usize = 0;
    let code = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, w_path.as_ptr(), 0, sam, &mut key) };
    if code == 0 {
        Ok(key)
    } else {
        Err(code)
    }
}

/// Reads a string value below HKCU. An empty `name` addresses the key's
/// default value. Returns None when the key or value is missing or not text.
pub fn read_hkcu_string(path: &str, name: &str) -> Option<String> {
    let key = open_hkcu_key(path, KEY_QUERY_VALUE).ok()?;
    let w_name = optional_value_name(name);
    let name_ptr = w_name.as_ref().map_or(null(), |value| value.as_ptr());
    let mut result = None;
    unsafe {
        let mut value_type = 0u32;
        let mut size = 0u32;
        let code = RegQueryValueExW(
            key,
            name_ptr,
            null_mut(),
            &mut value_type,
            null_mut(),
            &mut size,
        );
        if code == 0
            && (value_type == REG_SZ || value_type == REG_EXPAND_SZ)
            && size <= 1024 * 1024
        {
            let mut data = vec![0u8; size as usize];
            let mut actual = size;
            let code = RegQueryValueExW(
                key,
                name_ptr,
                null_mut(),
                &mut value_type,
                data.as_mut_ptr(),
                &mut actual,
            );
            if code == 0 {
                data.truncate(actual as usize);
                let mut units = Vec::with_capacity(data.len() / 2);
                for chunk in data.chunks_exact(2) {
                    let unit = u16::from_le_bytes([chunk[0], chunk[1]]);
                    if unit == 0 {
                        break;
                    }
                    units.push(unit);
                }
                result = Some(String::from_utf16_lossy(&units));
            }
        }
        RegCloseKey(key);
    }
    result
}

/// Reads a DWORD value below HKCU. Returns None when it is missing or not a
/// DWORD.
pub fn read_hkcu_dword(path: &str, name: &str) -> Option<u32> {
    let key = open_hkcu_key(path, KEY_QUERY_VALUE).ok()?;
    let w_name = optional_value_name(name);
    let name_ptr = w_name.as_ref().map_or(null(), |value| value.as_ptr());
    let mut result = None;
    unsafe {
        let mut value_type = 0u32;
        let mut value = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let code = RegQueryValueExW(
            key,
            name_ptr,
            null_mut(),
            &mut value_type,
            &mut value as *mut u32 as *mut u8,
            &mut size,
        );
        if code == 0 && value_type == REG_DWORD && size >= 4 {
            result = Some(value);
        }
        RegCloseKey(key);
    }
    result
}

/// Writes a REG_SZ value below HKCU, creating the key if necessary. An empty
/// `name` writes the key's default value.
pub fn write_hkcu_string(path: &str, name: &str, value: &str) -> Result<(), String> {
    let key = create_hkcu_key(path, KEY_SET_VALUE)
        .map_err(|code| format!("Could not create registry key '{path}' (error {code})."))?;
    let w_name = optional_value_name(name);
    let name_ptr = w_name.as_ref().map_or(null(), |value| value.as_ptr());
    let w_value = wide(value);
    let code = unsafe {
        RegSetValueExW(
            key,
            name_ptr,
            0,
            REG_SZ,
            w_value.as_ptr() as *const u8,
            (w_value.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(key) };
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "Could not write registry value '{name}' under '{path}' (error {code})."
        ))
    }
}

/// Writes a REG_DWORD value below HKCU, creating the key if necessary.
pub fn write_hkcu_dword(path: &str, name: &str, value: u32) -> Result<(), String> {
    let key = create_hkcu_key(path, KEY_SET_VALUE)
        .map_err(|code| format!("Could not create registry key '{path}' (error {code})."))?;
    let w_name = optional_value_name(name);
    let name_ptr = w_name.as_ref().map_or(null(), |value| value.as_ptr());
    let code = unsafe {
        RegSetValueExW(
            key,
            name_ptr,
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            4,
        )
    };
    unsafe { RegCloseKey(key) };
    if code == 0 {
        Ok(())
    } else {
        Err(format!(
            "Could not write registry value '{name}' under '{path}' (error {code})."
        ))
    }
}

/// Deletes a single value below HKCU. A missing key or value is treated as
/// success.
pub fn delete_hkcu_value(path: &str, name: &str) -> Result<(), String> {
    let key = match open_hkcu_key(path, KEY_SET_VALUE) {
        Ok(key) => key,
        Err(2) | Err(3) => return Ok(()),
        Err(code) => return Err(format!("Could not open registry key '{path}' (error {code}).")),
    };
    let w_name = optional_value_name(name);
    let name_ptr = w_name.as_ref().map_or(null(), |value| value.as_ptr());
    let code = unsafe { RegDeleteValueW(key, name_ptr) };
    unsafe { RegCloseKey(key) };
    match code {
        0 | 2 => Ok(()),
        other => Err(format!(
            "Could not delete registry value '{name}' under '{path}' (error {other})."
        )),
    }
}

/// Removes a key below HKCU and everything below it. A missing key is treated
/// as success.
pub fn delete_hkcu_tree(path: &str) -> Result<(), String> {
    let w_path = wide(path);
    let code = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, w_path.as_ptr()) };
    match code {
        0 | 2 | 3 => Ok(()),
        other => Err(format!("Could not remove registry key '{path}' (error {other}).")),
    }
}

/// Deletes a key below HKCU only when it has no values or subkeys. Returns
/// true when the key was removed.
pub fn delete_hkcu_key_if_empty(path: &str) -> bool {
    let w_path = wide(path);
    unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, w_path.as_ptr()) == 0 }
}

/// Returns the current local date as YYYYMMDD for the InstallDate value.
pub fn current_install_date() -> String {
    let days = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| (d.as_secs() / 86_400) as i64)
        .unwrap_or(0);
    format_install_date(days)
}

fn format_install_date(days_since_epoch: i64) -> String {
    let (year, month, day) = civil_from_days(days_since_epoch);
    format!("{year:04}{month:02}{day:02}")
}

/// Converts days since 1970-01-01 to a proleptic Gregorian date.
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if month <= 2 { y + 1 } else { y }, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::{find, APPS};

    #[test]
    fn registry_paths_are_distinct_and_stable() {
        let mut keys = std::collections::HashSet::new();
        for app in APPS {
            let path = uninstall_key_path(app);
            assert!(path.starts_with(UNINSTALL_PARENT));
            assert!(path.ends_with(app.folder));
            assert!(keys.insert(path), "duplicate uninstall key for {}", app.id);
        }
        assert_eq!(
            uninstall_key_path(find("calculator").unwrap()),
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall\WindowsLiteApps.Calculator"
        );
    }

    #[test]
    fn uninstall_command_is_quoted_and_quiet() {
        let command = uninstall_command(Path::new(r"C:\Program Files\Windows Lite\Uninstall.exe"), find("calculator").unwrap());
        assert_eq!(
            command,
            r#""C:\Program Files\Windows Lite\Uninstall.exe" --uninstall calculator --quiet"#
        );
    }

    #[test]
    fn install_dates_follow_the_gregorian_calendar() {
        assert_eq!(format_install_date(0), "19700101");
        assert_eq!(format_install_date(19_723), "20240101");
        assert_eq!(format_install_date(11_016), "20000229");
        assert_eq!(format_install_date(20_454), "20260101");
    }
}
