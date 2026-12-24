//! Startup conflict detection for other Vietnamese IMEs running simultaneously.

use crate::app_detect::extract_exe_basename;

/// Known Vietnamese IME executables that may conflict with VietKey-RS's `WH_KEYBOARD_LL` hook.
pub const KNOWN_IME_PROCESSES: &[&str] = &[
    "unikeynt.exe",
    "unikey.exe",
    "evkey64.exe",
    "evkey32.exe",
    "openkey64.exe",
];

/// Filters a list of running executable names and returns sorted, deduplicated conflicts.
pub fn find_conflicting_imes(running_exes: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    for exe in running_exes {
        let norm = extract_exe_basename(exe);
        if KNOWN_IME_PROCESSES.contains(&norm.as_str()) && !found.contains(&norm) {
            found.push(norm);
        }
    }
    found.sort();
    found
}

/// Scans running processes on Windows using `CreateToolhelp32Snapshot`.
#[cfg(windows)]
pub fn detect_conflicting_imes() -> Vec<String> {
    use crate::win32::os::{
        CloseHandle, CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
    };
    use crate::win32::{INVALID_HANDLE_VALUE, TH32CS_SNAPPROCESS};

    let mut exes = Vec::new();
    // SAFETY: Snapshot handle is always closed; `pe.dw_size` is initialized before iteration.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == 0 || snap == INVALID_HANDLE_VALUE {
            return exes;
        }

        let mut pe = PROCESSENTRY32W::default();
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let len = pe
                    .sz_exe_file
                    .iter()
                    .position(|&u| u == 0)
                    .unwrap_or(pe.sz_exe_file.len());
                if len > 0 {
                    exes.push(String::from_utf16_lossy(&pe.sz_exe_file[..len]));
                }
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    find_conflicting_imes(&exes)
}

#[cfg(not(windows))]
pub fn detect_conflicting_imes() -> Vec<String> {
    Vec::new()
}
