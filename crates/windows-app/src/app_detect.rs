//! Foreground window process & class detection with per-HWND caching.

use crate::config::AppConfig;

/// Metadata for the currently focused application window.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ActiveAppInfo {
    /// Lowercase executable basename (e.g. `"chrome.exe"`).
    pub exe_name: String,
    /// Win32 window class name (e.g. `"Chrome_WidgetWin_1"`).
    pub window_class: String,
}

/// Extracts a normalized lowercase executable basename from a Windows or POSIX path.
pub fn extract_exe_basename(full_path: &str) -> String {
    let trimmed = full_path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let base = trimmed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(trimmed)
        .trim();
    base.to_ascii_lowercase()
}

/// Caches active window metadata keyed by `HWND` so the keyboard hook avoids calling
/// `OpenProcess` / `QueryFullProcessImageNameW` on every single keystroke.
#[derive(Debug, Clone, Default)]
pub struct AppCache {
    last_hwnd: usize,
    info: ActiveAppInfo,
    is_excluded: bool,
}

impl AppCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// Updates cache if `hwnd` changed. Returns `(hwnd_changed, &ActiveAppInfo, is_excluded)`.
    pub fn update_with<F>(&mut self, hwnd: usize, config: &AppConfig, query: F) -> (bool, &ActiveAppInfo, bool)
    where
        F: FnOnce() -> ActiveAppInfo,
    {
        if hwnd != self.last_hwnd {
            self.last_hwnd = hwnd;
            self.info = query();
            self.is_excluded = config.is_app_excluded(&self.info.exe_name);
            (true, &self.info, self.is_excluded)
        } else {
            (false, &self.info, self.is_excluded)
        }
    }

    /// Forces the next lookup to recompute `is_excluded` after an exclude-list edit.
    pub fn refresh_excluded(&mut self, config: &AppConfig) {
        self.is_excluded = config.is_app_excluded(&self.info.exe_name);
    }

    /// Forces full re-query on the next keystroke.
    #[allow(dead_code)]
    pub fn invalidate(&mut self) {
        self.last_hwnd = 0;
        self.is_excluded = false;
    }
}

/// Queries the active foreground window's `HWND`, executable basename, and window class name.
#[cfg(windows)]
pub fn query_foreground_window() -> (usize, ActiveAppInfo) {
    use crate::win32::PROCESS_QUERY_LIMITED_INFORMATION;
    use crate::win32::os::{
        CloseHandle, DWORD, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
        OpenProcess, QueryFullProcessImageNameW,
    };

    // SAFETY: All Win32 pointers point to valid stack buffers with explicit lengths,
    // and opened process handles are always closed before returning.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd == 0 {
            return (0, ActiveAppInfo::default());
        }

        let mut class_buf = [0u16; 128];
        let class_len = GetClassNameW(hwnd, class_buf.as_mut_ptr(), class_buf.len() as i32);
        let window_class = if class_len > 0 {
            let n = (class_len as usize).min(class_buf.len());
            String::from_utf16_lossy(&class_buf[..n])
        } else {
            String::new()
        };

        let mut pid: DWORD = 0;
        let _ = GetWindowThreadProcessId(hwnd, &mut pid);
        let exe_name = if pid != 0 {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if handle != 0 {
                let mut path_buf = [0u16; 520];
                let mut size = path_buf.len() as DWORD;
                let ok = QueryFullProcessImageNameW(handle, 0, path_buf.as_mut_ptr(), &mut size);
                let _ = CloseHandle(handle);
                if ok != 0 && size > 0 {
                    let n = (size as usize).min(path_buf.len());
                    let full = String::from_utf16_lossy(&path_buf[..n]);
                    extract_exe_basename(&full)
                } else {
                    String::new()
                }
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        (
            hwnd as usize,
            ActiveAppInfo {
                exe_name,
                window_class,
            },
        )
    }
}

/// Non-Windows stub used only when building/testing outside Windows.
#[cfg(not(windows))]
#[allow(dead_code)]
pub fn query_foreground_window() -> (usize, ActiveAppInfo) {
    (0, ActiveAppInfo::default())
}
