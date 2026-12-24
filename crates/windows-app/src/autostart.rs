//! Windows autostart management via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
//!
//! Uses `HKEY_CURRENT_USER` so no Administrator privileges are required (`asInvoker`).

pub const RUN_SUBKEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
pub const AUTOSTART_VALUE_NAME: &str = "VietKey-RS";

/// Formats an executable path for the Windows `Run` registry value (quoted, idempotent).
pub fn format_autostart_command(exe_path: &str) -> String {
    let trimmed = exe_path.trim().trim_matches('"');
    if trimmed.is_empty() {
        return String::new();
    }
    format!("\"{trimmed}\"")
}

/// Returns `true` if `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\VietKey-RS`
/// currently exists and contains a non-empty string value.
#[cfg(windows)]
pub fn is_autostart_enabled() -> bool {
    use crate::win32::os::{DWORD, HKEY, RegCloseKey, RegOpenKeyExW, RegQueryValueExW};
    use crate::win32::{ERROR_SUCCESS, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_SZ, to_wide_null};

    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);

    // SAFETY: Stack buffers and NUL-terminated UTF-16 slices remain valid for the calls;
    // opened registry key is always closed before returning.
    unsafe {
        let mut hkey: HKEY = 0;
        let rc = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        );
        if rc != ERROR_SUCCESS || hkey == 0 {
            return false;
        }

        let mut val_type: DWORD = 0;
        let mut buf = [0u16; 520];
        let mut buf_bytes = core::mem::size_of_val(&buf) as DWORD;
        let qrc = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            core::ptr::null_mut(),
            &mut val_type,
            buf.as_mut_ptr() as *mut u8,
            &mut buf_bytes,
        );
        let _ = RegCloseKey(hkey);

        qrc == ERROR_SUCCESS && val_type == REG_SZ && buf_bytes > 2
    }
}

/// Enables or disables starting VietKey-RS automatically with Windows.
#[cfg(windows)]
pub fn set_autostart(enabled: bool) -> Result<(), i32> {
    use crate::win32::os::{
        DWORD, GetModuleFileNameW, HKEY, RegCloseKey, RegDeleteValueW, RegOpenKeyExW,
        RegSetValueExW,
    };
    use crate::win32::{
        ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, to_wide_null,
    };

    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);

    // SAFETY: Opened key is always closed; all UTF-16 buffers stay alive and NUL-terminated.
    unsafe {
        let mut hkey: HKEY = 0;
        let rc = RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut hkey,
        );
        if rc != ERROR_SUCCESS || hkey == 0 {
            return Err(rc);
        }

        let result = if enabled {
            let mut path_buf = [0u16; 520];
            let len = GetModuleFileNameW(0, path_buf.as_mut_ptr(), path_buf.len() as DWORD);
            if len == 0 || (len as usize) >= path_buf.len() {
                Err(-1)
            } else {
                let exe_path = String::from_utf16_lossy(&path_buf[..len as usize]);
                let cmd = format_autostart_command(&exe_path);
                let cmd_wide = to_wide_null(&cmd);
                let cb_data = core::mem::size_of_val(cmd_wide.as_slice()) as DWORD;
                let src = RegSetValueExW(
                    hkey,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    cmd_wide.as_ptr() as *const u8,
                    cb_data,
                );
                if src == ERROR_SUCCESS {
                    Ok(())
                } else {
                    Err(src)
                }
            }
        } else {
            let drc = RegDeleteValueW(hkey, value_name.as_ptr());
            if drc == ERROR_SUCCESS || drc == ERROR_FILE_NOT_FOUND {
                Ok(())
            } else {
                Err(drc)
            }
        };

        let _ = RegCloseKey(hkey);
        result
    }
}

#[cfg(not(windows))]
pub fn is_autostart_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_autostart(_enabled: bool) -> Result<(), i32> {
    Ok(())
}
