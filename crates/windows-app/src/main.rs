#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod app_detect;
mod autostart;
mod clipboard;
mod config;
mod conflict;
mod evkey_fixes;
mod float_badge;
mod hook;
mod sender;
mod settings_ui;
mod tray;
mod win32;

#[cfg(test)]
mod tests;

#[cfg(windows)]
fn main() {
    use win32::ERROR_ALREADY_EXISTS;
    use win32::os::{
        CloseHandle, CreateMutexW, DispatchMessageW, GetLastError, GetMessageW, MSG,
        TranslateMessage,
    };
    use win32::to_wide_null;

    // Single-instance guard so two hooks never fight over the keyboard.
    let mutex_name = to_wide_null("Local\\VietKeyRS_SingleInstance_Mutex");
    // SAFETY: `mutex_name` is a valid NUL-terminated UTF-16 string.
    let mutex = unsafe { CreateMutexW(core::ptr::null_mut(), 0, mutex_name.as_ptr()) };
    if mutex == 0 {
        return;
    }
    // SAFETY: Immediately checks the last error produced by `CreateMutexW`.
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        // SAFETY: `mutex` is a valid handle returned by `CreateMutexW`.
        unsafe {
            let _ = CloseHandle(mutex);
        }
        return;
    }

    let app_config = config::AppConfig::load();
    let _ = config::AppConfig::ensure_macros_file();
    let macros = config::AppConfig::load_macros();
    hook::init_state(app_config, macros);

    let tray_hwnd = match tray::os::create_tray() {
        Ok(hwnd) => hwnd,
        Err(_) => {
            // SAFETY: Close single-instance mutex on early exit.
            unsafe {
                let _ = CloseHandle(mutex);
            }
            return;
        }
    };

    // Warn gently if another Vietnamese IME is already running (avoid dual-hook conflicts).
    let conflicts = conflict::detect_conflicting_imes();
    if !conflicts.is_empty() {
        let msg = format!(
            "Phát hiện bộ gõ khác đang chạy ({}). Hãy tắt bớt để tránh xung đột phím.",
            conflicts.join(", ")
        );
        tray::os::show_balloon(tray_hwnd, "VietKey by FadeX - Cảnh báo xung đột", &msg, true);
    }

    let _ = float_badge::os::create_float_badge();

    let Ok(keyboard_hook) = hook::install_hook() else {
        tray::os::destroy_tray(tray_hwnd);
        // SAFETY: Close single-instance mutex on early exit.
        unsafe {
            let _ = CloseHandle(mutex);
        }
        return;
    };

    let mut msg = MSG::default();
    // SAFETY: Standard Win32 message loop for tray, settings UI, float badge, and hook.
    unsafe {
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            let _ = TranslateMessage(&msg);
            let _ = DispatchMessageW(&msg);
        }
    }

    hook::uninstall_hook(keyboard_hook);
    tray::os::destroy_tray(tray_hwnd);

    if let Some(m) = hook::global_state()
        && let Ok(state) = m.lock()
    {
        let _ = state.config.save();
    }

    // SAFETY: Close single-instance mutex before exiting.
    unsafe {
        let _ = CloseHandle(mutex);
    }
}

#[cfg(not(windows))]
fn main() {
    use vietkey_core::{ImeEngine, MacroTable, convert_raw_to_vietnamese, InputMethod, ToneStyle};

    let cfg = config::AppConfig::default();
    let macros = MacroTable::from_str_content("vn=Việt Nam\nko=không\n");
    let mut engine = ImeEngine::new(cfg.core);
    let sample = engine.process_str_and_commit("Vieetj Nam ");
    let expanded = macros.expand("KO").unwrap_or_default();
    let recovered = convert_raw_to_vietnamese("tooi ddi hocj", InputMethod::Telex, ToneStyle::New);
    let strategy = evkey_fixes::detect_send_strategy("chrome.exe", "Chrome_WidgetWin_1", true);
    let icon = tray::render_badge_icon_bgra('V');
    println!(
        "VietKey by FadeX windows-app (Phase 3.5 ready for Windows build) - core: {sample} | macro(KO): {expanded} | recover: {recovered} | strategy: {strategy:?} | icon bytes: {}",
        icon.len()
    );
}
