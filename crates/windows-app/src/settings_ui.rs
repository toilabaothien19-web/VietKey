//! Lightweight native Win32 Settings window (DPI-aware, Segoe UI, Vietnamese UI).
//!
//! Uses pure Win32 controls with zero external crates. Clicking `X` hides the window
//! back to the system tray instead of exiting the application.

#![allow(dead_code)]

pub const IDC_RADIO_TELEX: usize = 2001;
pub const IDC_RADIO_VNI: usize = 2002;
pub const IDC_RADIO_TELEX_VNI: usize = 2007;
pub const IDC_RADIO_TONE_NEW: usize = 2003;
pub const IDC_RADIO_TONE_OLD: usize = 2004;
pub const IDC_RADIO_KEY_CTRL_SHIFT: usize = 2005;
pub const IDC_RADIO_KEY_ALT_Z: usize = 2006;

pub const IDC_CHK_SPELLCHECK: usize = 2010;
pub const IDC_CHK_ENGLISH_RESTORE: usize = 2011;
pub const IDC_CHK_AUTOSUGGEST_FIX: usize = 2012;
pub const IDC_CHK_AUTOSTART: usize = 2013;
pub const IDC_CHK_MACRO_ENABLED: usize = 2014;
pub const IDC_CHK_MACRO_ENGLISH: usize = 2015;
pub const IDC_CHK_QUICK_CONSONANTS: usize = 2016;
pub const IDC_CHK_SMART_SWITCH: usize = 2017;
pub const IDC_CHK_GAME_FRIENDLY: usize = 2018;
pub const IDC_CHK_ESC_RESTORE: usize = 2019;
pub const IDC_CHK_FLOAT_BADGE: usize = 2024;
pub const IDC_RADIO_ICON_AUTO: usize = 2025;
pub const IDC_RADIO_ICON_WHITE: usize = 2026;
pub const IDC_RADIO_ICON_CLASSIC: usize = 2027;

pub const IDC_BTN_OPEN_MACROS: usize = 2020;
pub const IDC_BTN_OPEN_CONFIG: usize = 2021;
pub const IDC_BTN_RELOAD_MACROS: usize = 2022;
pub const IDC_LBL_MACRO_COUNT: usize = 2023;

pub const IDC_LIST_EXCLUDE: usize = 2030;
pub const IDC_EDIT_EXCLUDE: usize = 2031;
pub const IDC_BTN_ADD_EXCLUDE: usize = 2032;
pub const IDC_BTN_DEL_EXCLUDE: usize = 2033;

pub const BRAND_NAME: &str = "VietKey by FadeX";
pub const GITHUB_URL: &str = "https://github.com/toilabaothien19-web/VietKey";
pub const WEBSITE_URL: &str = "https://fadex.vn";

pub const IDC_BTN_SAVE: usize = 2040;
pub const IDC_BTN_CLOSE: usize = 2041;
pub const IDC_LBL_STATUS: usize = 2042;
pub const IDC_BTN_OPEN_GITHUB: usize = 2043;
pub const IDC_BTN_OPEN_WEBSITE: usize = 2044;

/// Scales a logical 96-DPI pixel coordinate to the window's active DPI.
#[inline]
pub const fn scale_dpi(px: i32, dpi: u32) -> i32 {
    if dpi == 0 {
        px
    } else {
        (px * dpi as i32 + 48) / 96
    }
}

#[cfg(windows)]
pub mod os {
    use core::sync::atomic::{AtomicIsize, Ordering};
    use std::sync::{Mutex, OnceLock};
    use vietkey_core::{InputMethod, ToneStyle};

    use super::*;
    use crate::app_detect::extract_exe_basename;
    use crate::autostart;
    use crate::config::{AppConfig, FloatBadgeMode, IconStyle, ToggleHotkey};
    use crate::hook::global_state;
    use crate::tray::WM_APP_UPDATE_TRAY;
    use crate::win32::os::*;
    use crate::win32::*;

    const SETTINGS_CLASS_NAME: &str = "VietKeyRSSettingsWindow";
    const WIN_W: i32 = 480;
    const WIN_H: i32 = 790;

    static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);
    static SETTINGS_HANDLES: OnceLock<Mutex<Controls>> = OnceLock::new();

    #[derive(Clone, Copy, Default)]
    struct Controls {
        font: HFONT,
        radio_telex: HWND,
        radio_vni: HWND,
        radio_telex_vni: HWND,
        radio_tone_new: HWND,
        radio_tone_old: HWND,
        radio_key_ctrl_shift: HWND,
        radio_key_alt_z: HWND,
        chk_spellcheck: HWND,
        chk_english_restore: HWND,
        chk_autosuggest_fix: HWND,
        chk_quick_consonants: HWND,
        chk_esc_restore: HWND,
        chk_autostart: HWND,
        chk_smart_switch: HWND,
        chk_game_friendly: HWND,
        chk_float_badge: HWND,
        radio_icon_auto: HWND,
        radio_icon_white: HWND,
        radio_icon_classic: HWND,
        chk_macro_enabled: HWND,
        chk_macro_english: HWND,
        lbl_macro_count: HWND,
        list_exclude: HWND,
        edit_exclude: HWND,
        lbl_status: HWND,
    }

    /// Opens the Settings window, or brings the existing window to the foreground.
    pub fn open_settings_window() {
        let existing = SETTINGS_HWND.load(Ordering::Acquire);
        if existing != 0 {
            // SAFETY: Checking `IsWindow` before focusing/showing our cached HWND.
            unsafe {
                if IsWindow(existing) != 0 {
                    load_state_into_controls();
                    let _ = ShowWindow(existing, SW_SHOW);
                    let _ = ShowWindow(existing, SW_RESTORE);
                    let _ = SetForegroundWindow(existing);
                    return;
                }
            }
            SETTINGS_HWND.store(0, Ordering::Release);
        }

        let class_wide = to_wide_null(SETTINGS_CLASS_NAME);
        let title_wide = to_wide_null(BRAND_NAME);

        // SAFETY: Class registration and window creation use valid NUL-terminated UTF-16 strings.
        unsafe {
            let hinst = GetModuleHandleW(core::ptr::null());
            let cursor = LoadCursorW(0, IDC_ARROW as *const u16);
            let wc = WNDCLASSEXW {
                cb_size: core::mem::size_of::<WNDCLASSEXW>() as UINT,
                style: 0,
                lpfn_wnd_proc: Some(settings_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: 0,
                h_cursor: cursor,
                hbr_background: (COLOR_BTNFACE + 1) as HBRUSH,
                lpsz_menu_name: core::ptr::null(),
                lpsz_class_name: class_wide.as_ptr(),
                h_icon_sm: 0,
            };
            let _ = RegisterClassExW(&wc);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let init_x = ((screen_w - WIN_W) / 2).max(0);
            let init_y = ((screen_h - WIN_H) / 2).max(0);

            let hwnd = CreateWindowExW(
                0,
                class_wide.as_ptr(),
                title_wide.as_ptr(),
                style,
                init_x,
                init_y,
                WIN_W,
                WIN_H,
                0,
                0,
                hinst,
                core::ptr::null_mut(),
            );
            if hwnd == 0 {
                return;
            }

            SETTINGS_HWND.store(hwnd, Ordering::Release);
            build_controls(hwnd, hinst);
            load_state_into_controls();
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(hwnd);
        }
    }

    /// Destroys the Settings window and its GDI font during application shutdown.
    pub fn destroy_settings_window() {
        let hwnd = SETTINGS_HWND.swap(0, Ordering::AcqRel);
        if hwnd != 0 {
            // SAFETY: Valid HWND owned by this thread.
            unsafe {
                if IsWindow(hwnd) != 0 {
                    let _ = DestroyWindow(hwnd);
                }
            }
        }
        if let Some(m) = SETTINGS_HANDLES.get()
            && let Ok(mut ctrls) = m.lock()
            && ctrls.font != 0
        {
            // SAFETY: Font was created via `CreateFontW` and destroyed once.
            unsafe {
                let _ = DeleteObject(ctrls.font);
            }
            ctrls.font = 0;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn create_child(
        parent: HWND,
        hinst: HINSTANCE,
        font: HFONT,
        class_name: &str,
        text: &str,
        ex_style: DWORD,
        style: DWORD,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        id: usize,
        dpi: u32,
    ) -> HWND {
        let cls = to_wide_null(class_name);
        let txt = to_wide_null(text);
        // SAFETY: All pointers are valid for the duration of `CreateWindowExW`.
        unsafe {
            let child = CreateWindowExW(
                ex_style,
                cls.as_ptr(),
                txt.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                scale_dpi(x, dpi),
                scale_dpi(y, dpi),
                scale_dpi(w, dpi),
                scale_dpi(h, dpi),
                parent,
                id as HMENU,
                hinst,
                core::ptr::null_mut(),
            );
            if child != 0 && font != 0 {
                let _ = SendMessageW(child, WM_SETFONT, font as WPARAM, 1);
            }
            child
        }
    }

    fn build_controls(hwnd: HWND, hinst: HINSTANCE) {
        // SAFETY: Reads DPI of our newly created window; falls back to 96 if 0.
        let dpi = unsafe {
            let d = GetDpiForWindow(hwnd);
            if d == 0 { 96 } else { d }
        };

        let face = to_wide_null("Segoe UI");
        // SAFETY: Creates standard Segoe UI font scaled for window DPI.
        let font = unsafe {
            let fh = CreateFontW(
                -scale_dpi(12, dpi),
                0,
                0,
                0,
                FW_NORMAL,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                DEFAULT_PITCH | FF_SWISS,
                face.as_ptr(),
            );
            if fh != 0 {
                fh
            } else {
                GetStockObject(DEFAULT_GUI_FONT)
            }
        };

        let mut c = Controls {
            font,
            ..Default::default()
        };

        // Group 1: Cơ bản
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Cơ bản", 0, BS_GROUPBOX, 16, 12, 432, 248, 0, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "STATIC", "Kiểu gõ:", 0, 0, 30, 38, 78, 20, 0, dpi,
        );
        c.radio_telex = create_child(
            hwnd, hinst, font, "BUTTON", "Telex", 0, BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
            115, 36, 75, 22, IDC_RADIO_TELEX, dpi,
        );
        c.radio_vni = create_child(
            hwnd, hinst, font, "BUTTON", "VNI", 0, BS_AUTORADIOBUTTON,
            200, 36, 65, 22, IDC_RADIO_VNI, dpi,
        );
        c.radio_telex_vni = create_child(
            hwnd, hinst, font, "BUTTON", "Telex + VNI", 0, BS_AUTORADIOBUTTON,
            275, 36, 115, 22, IDC_RADIO_TELEX_VNI, dpi,
        );

        let _ = create_child(
            hwnd, hinst, font, "STATIC", "Đặt dấu:", 0, 0, 30, 66, 78, 20, 0, dpi,
        );
        c.radio_tone_new = create_child(
            hwnd, hinst, font, "BUTTON", "Mới (hoà, tuý)", 0,
            BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
            115, 64, 125, 22, IDC_RADIO_TONE_NEW, dpi,
        );
        c.radio_tone_old = create_child(
            hwnd, hinst, font, "BUTTON", "Cũ (hòa, túy)", 0, BS_AUTORADIOBUTTON,
            275, 64, 125, 22, IDC_RADIO_TONE_OLD, dpi,
        );

        let _ = create_child(
            hwnd, hinst, font, "STATIC", "Phím V/E:", 0, 0, 30, 94, 78, 20, 0, dpi,
        );
        c.radio_key_ctrl_shift = create_child(
            hwnd, hinst, font, "BUTTON", "Ctrl + Shift", 0,
            BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
            115, 92, 110, 22, IDC_RADIO_KEY_CTRL_SHIFT, dpi,
        );
        c.radio_key_alt_z = create_child(
            hwnd, hinst, font, "BUTTON", "Alt + Z", 0, BS_AUTORADIOBUTTON,
            275, 92, 100, 22, IDC_RADIO_KEY_ALT_Z, dpi,
        );

        c.chk_spellcheck = create_child(
            hwnd, hinst, font, "BUTTON", "Bật kiểm tra chính tả tiếng Việt", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 124, 380, 22, IDC_CHK_SPELLCHECK, dpi,
        );
        c.chk_english_restore = create_child(
            hwnd, hinst, font, "BUTTON", "Tự động khôi phục từ tiếng Anh (rust, window...)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 150, 395, 22, IDC_CHK_ENGLISH_RESTORE, dpi,
        );
        c.chk_autosuggest_fix = create_child(
            hwnd, hinst, font, "BUTTON", "Sửa lỗi thanh địa chỉ trình duyệt / Excel (EVKey fix)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 176, 400, 22, IDC_CHK_AUTOSUGGEST_FIX, dpi,
        );
        c.chk_quick_consonants = create_child(
            hwnd, hinst, font, "BUTTON", "Gõ tắt phụ âm (f→ph, j→gi, w→qu, g→ng, h→nh, k→ch)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 202, 410, 22, IDC_CHK_QUICK_CONSONANTS, dpi,
        );
        c.chk_esc_restore = create_child(
            hwnd, hinst, font, "BUTTON", "Nhấn Esc hoàn nguyên từ đang gõ về ASCII gốc", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 228, 400, 22, IDC_CHK_ESC_RESTORE, dpi,
        );

        // Group 2: Hệ thống & Gõ tắt
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Hệ thống, Nâng cao && Gõ tắt (Macro)", 0, BS_GROUPBOX,
            16, 270, 432, 242, 0, dpi,
        );
        c.chk_autostart = create_child(
            hwnd, hinst, font, "BUTTON", "Khởi động cùng Windows (HKCU\\...\\Run)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 294, 380, 22, IDC_CHK_AUTOSTART, dpi,
        );
        c.chk_smart_switch = create_child(
            hwnd, hinst, font, "BUTTON", "Smart Switch (tự nhớ V/E theo từng ứng dụng)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 320, 395, 22, IDC_CHK_SMART_SWITCH, dpi,
        );
        c.chk_game_friendly = create_child(
            hwnd, hinst, font, "BUTTON", "Game-Friendly Telex (bỏ qua phím lặp khi giữ W/A/S/D)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 346, 405, 22, IDC_CHK_GAME_FRIENDLY, dpi,
        );
        c.chk_float_badge = create_child(
            hwnd, hinst, font, "BUTTON", "Float Badge (icon V/E nổi ở góc màn hình khi Fullscreen)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 372, 405, 22, IDC_CHK_FLOAT_BADGE, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "STATIC", "Kiểu icon:", 0, 0, 30, 400, 68, 20, 0, dpi,
        );
        c.radio_icon_auto = create_child(
            hwnd, hinst, font, "BUTTON", "Tự động", 0,
            BS_AUTORADIOBUTTON | WS_GROUP | WS_TABSTOP,
            100, 398, 86, 22, IDC_RADIO_ICON_AUTO, dpi,
        );
        c.radio_icon_white = create_child(
            hwnd, hinst, font, "BUTTON", "Chữ trắng (EVKey)", 0, BS_AUTORADIOBUTTON,
            188, 398, 130, 22, IDC_RADIO_ICON_WHITE, dpi,
        );
        c.radio_icon_classic = create_child(
            hwnd, hinst, font, "BUTTON", "Nền Đỏ-Xanh", 0, BS_AUTORADIOBUTTON,
            322, 398, 112, 22, IDC_RADIO_ICON_CLASSIC, dpi,
        );
        c.chk_macro_enabled = create_child(
            hwnd, hinst, font, "BUTTON", "Bật gõ tắt (Macro từ macros.txt)", 0,
            BS_AUTOCHECKBOX | WS_GROUP | WS_TABSTOP, 30, 426, 260, 22, IDC_CHK_MACRO_ENABLED, dpi,
        );
        c.lbl_macro_count = create_child(
            hwnd, hinst, font, "STATIC", "", 0, 0, 305, 428, 130, 20, IDC_LBL_MACRO_COUNT, dpi,
        );
        c.chk_macro_english = create_child(
            hwnd, hinst, font, "BUTTON", "Cho phép gõ tắt cả khi ở chế độ Tiếng Anh (E)", 0,
            BS_AUTOCHECKBOX | WS_TABSTOP, 30, 452, 395, 22, IDC_CHK_MACRO_ENGLISH, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Mở macros.txt", 0, BS_PUSHBUTTON | WS_TABSTOP,
            30, 478, 125, 26, IDC_BTN_OPEN_MACROS, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Mở config.ini", 0, BS_PUSHBUTTON | WS_TABSTOP,
            165, 478, 125, 26, IDC_BTN_OPEN_CONFIG, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Tải lại gõ tắt", 0, BS_PUSHBUTTON | WS_TABSTOP,
            300, 478, 130, 26, IDC_BTN_RELOAD_MACROS, dpi,
        );

        // Group 3: Danh sách loại trừ ứng dụng
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Danh sách loại trừ ứng dụng (.exe)", 0, BS_GROUPBOX,
            16, 522, 432, 132, 0, dpi,
        );
        c.list_exclude = create_child(
            hwnd, hinst, font, "LISTBOX", "", WS_EX_CLIENTEDGE,
            LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_BORDER | WS_VSCROLL | WS_TABSTOP,
            30, 546, 295, 68, IDC_LIST_EXCLUDE, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Xóa mục chọn", 0, BS_PUSHBUTTON | WS_TABSTOP,
            335, 546, 98, 28, IDC_BTN_DEL_EXCLUDE, dpi,
        );
        c.edit_exclude = create_child(
            hwnd, hinst, font, "EDIT", "", WS_EX_CLIENTEDGE,
            ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP,
            30, 620, 295, 24, IDC_EDIT_EXCLUDE, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Thêm .exe", 0, BS_PUSHBUTTON | WS_TABSTOP,
            335, 619, 98, 26, IDC_BTN_ADD_EXCLUDE, dpi,
        );

        // Bottom bar
        c.lbl_status = create_child(
            hwnd, hinst, font, "STATIC", "", 0, 0, 16, 672, 235, 22, IDC_LBL_STATUS, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Lưu / Áp dụng", 0, BS_DEFPUSHBUTTON | WS_TABSTOP,
            258, 666, 110, 30, IDC_BTN_SAVE, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "Đóng", 0, BS_PUSHBUTTON | WS_TABSTOP,
            376, 666, 72, 30, IDC_BTN_CLOSE, dpi,
        );

        // Footer: branding & external links
        let _ = create_child(
            hwnd, hinst, font, "STATIC", BRAND_NAME, 0, 0,
            16, 710, 240, 20, 0, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "GitHub", 0, BS_PUSHBUTTON | WS_TABSTOP,
            278, 706, 80, 26, IDC_BTN_OPEN_GITHUB, dpi,
        );
        let _ = create_child(
            hwnd, hinst, font, "BUTTON", "fadex.vn", 0, BS_PUSHBUTTON | WS_TABSTOP,
            366, 706, 82, 26, IDC_BTN_OPEN_WEBSITE, dpi,
        );

        if let Some(m) = SETTINGS_HANDLES.get() {
            if let Ok(mut guard) = m.lock() {
                *guard = c;
            }
        } else {
            let _ = SETTINGS_HANDLES.set(Mutex::new(c));
        }
    }

    fn set_check(ctrl: HWND, checked: bool) {
        if ctrl != 0 {
            let state = if checked { BST_CHECKED } else { BST_UNCHECKED };
            // SAFETY: Valid button control HWND.
            unsafe {
                let _ = SendMessageW(ctrl, BM_SETCHECK, state, 0);
            }
        }
    }

    fn is_checked(ctrl: HWND) -> bool {
        if ctrl == 0 {
            return false;
        }
        // SAFETY: Valid button control HWND.
        unsafe { SendMessageW(ctrl, BM_GETCHECK, 0, 0) == BST_CHECKED as isize }
    }

    fn set_text(ctrl: HWND, text: &str) {
        if ctrl != 0 {
            let w = to_wide_null(text);
            // SAFETY: Valid control HWND and NUL-terminated UTF-16 slice.
            unsafe {
                let _ = SetWindowTextW(ctrl, w.as_ptr());
            }
        }
    }

    fn get_text(ctrl: HWND) -> String {
        if ctrl == 0 {
            return String::new();
        }
        // SAFETY: Queries required text length before reading into Vec buffer.
        unsafe {
            let len = GetWindowTextLengthW(ctrl);
            if len <= 0 {
                return String::new();
            }
            let mut buf = vec![0u16; len as usize + 1];
            let copied = GetWindowTextW(ctrl, buf.as_mut_ptr(), buf.len() as i32);
            if copied <= 0 {
                return String::new();
            }
            String::from_utf16_lossy(&buf[..copied as usize])
        }
    }

    fn load_state_into_controls() {
        let Some(handles_m) = SETTINGS_HANDLES.get() else {
            return;
        };
        let c = match handles_m.lock() {
            Ok(g) => *g,
            Err(_) => return,
        };
        let Some(state_m) = global_state() else {
            return;
        };
        let (cfg, macro_count) = match state_m.lock() {
            Ok(s) => (s.config.clone(), s.macros.len()),
            Err(_) => return,
        };

        set_check(c.radio_telex, cfg.core.input_method == InputMethod::Telex);
        set_check(c.radio_vni, cfg.core.input_method == InputMethod::Vni);
        set_check(
            c.radio_telex_vni,
            cfg.core.input_method == InputMethod::TelexVni,
        );
        set_check(c.radio_tone_new, cfg.core.tone_style == ToneStyle::New);
        set_check(c.radio_tone_old, cfg.core.tone_style == ToneStyle::Old);
        set_check(
            c.radio_key_ctrl_shift,
            cfg.toggle_hotkey == ToggleHotkey::CtrlShift,
        );
        set_check(c.radio_key_alt_z, cfg.toggle_hotkey == ToggleHotkey::AltZ);

        set_check(c.chk_spellcheck, cfg.core.spell_check);
        set_check(c.chk_english_restore, cfg.core.auto_restore_english);
        set_check(c.chk_autosuggest_fix, cfg.fix_browser_autosuggest);
        set_check(c.chk_quick_consonants, cfg.core.quick_consonants);
        set_check(c.chk_esc_restore, cfg.esc_restore_raw);
        set_check(c.chk_autostart, autostart::is_autostart_enabled());
        set_check(c.chk_smart_switch, cfg.smart_switch);
        set_check(c.chk_game_friendly, cfg.game_friendly_telex);
        set_check(c.chk_float_badge, cfg.float_badge != FloatBadgeMode::Off);
        set_check(c.radio_icon_auto, cfg.icon_style == IconStyle::Auto);
        set_check(c.radio_icon_white, cfg.icon_style == IconStyle::LightText);
        set_check(
            c.radio_icon_classic,
            cfg.icon_style == IconStyle::ClassicBadge,
        );
        set_check(c.chk_macro_enabled, cfg.macro_enabled);
        set_check(c.chk_macro_english, cfg.macro_in_english);
        set_text(c.lbl_macro_count, &format!("({macro_count} mục)"));
        set_text(c.lbl_status, "");

        if c.list_exclude != 0 {
            // SAFETY: Valid listbox HWND.
            unsafe {
                let _ = SendMessageW(c.list_exclude, LB_RESETCONTENT, 0, 0);
                for app in &cfg.excluded_apps {
                    let w = to_wide_null(app);
                    let _ = SendMessageW(c.list_exclude, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
                }
            }
        }
    }

    fn read_listbox_items(listbox: HWND) -> Vec<String> {
        if listbox == 0 {
            return Vec::new();
        }
        // SAFETY: Valid listbox HWND; uses LB_GETCOUNT + LB_GETTEXT safely.
        unsafe {
            let count = SendMessageW(listbox, LB_GETCOUNT, 0, 0);
            if count <= 0 {
                return Vec::new();
            }
            let mut items = Vec::with_capacity(count as usize);
            const LB_GETTEXT: u32 = 0x0189;
            const LB_GETTEXTLEN: u32 = 0x018A;
            for i in 0..count {
                let len = SendMessageW(listbox, LB_GETTEXTLEN, i as WPARAM, 0);
                if len <= 0 {
                    continue;
                }
                let mut buf = vec![0u16; len as usize + 1];
                let got = SendMessageW(listbox, LB_GETTEXT, i as WPARAM, buf.as_mut_ptr() as LPARAM);
                if got > 0 {
                    let s = String::from_utf16_lossy(&buf[..got as usize]);
                    let clean = extract_exe_basename(&s);
                    if !clean.is_empty() && !items.contains(&clean) {
                        items.push(clean);
                    }
                }
            }
            items
        }
    }

    fn apply_and_save() {
        let Some(handles_m) = SETTINGS_HANDLES.get() else {
            return;
        };
        let c = match handles_m.lock() {
            Ok(g) => *g,
            Err(_) => return,
        };

        let want_autostart = is_checked(c.chk_autostart);
        let reg_res = autostart::set_autostart(want_autostart);
        let actual_autostart = autostart::is_autostart_enabled();
        set_check(c.chk_autostart, actual_autostart);

        let excluded = read_listbox_items(c.list_exclude);
        let mut tray_hwnd = 0usize;
        let mut macro_count = 0usize;
        let mut saved_ok = false;

        if let Some(state_m) = global_state()
            && let Ok(mut s) = state_m.lock()
        {
            s.config.core.input_method = if is_checked(c.radio_telex_vni) {
                InputMethod::TelexVni
            } else if is_checked(c.radio_vni) {
                InputMethod::Vni
            } else {
                InputMethod::Telex
            };
            s.config.core.tone_style = if is_checked(c.radio_tone_old) {
                ToneStyle::Old
            } else {
                ToneStyle::New
            };
            s.config.toggle_hotkey = if is_checked(c.radio_key_alt_z) {
                ToggleHotkey::AltZ
            } else {
                ToggleHotkey::CtrlShift
            };
            s.config.core.spell_check = is_checked(c.chk_spellcheck);
            s.config.core.auto_restore_english = is_checked(c.chk_english_restore);
            s.config.core.quick_consonants = is_checked(c.chk_quick_consonants);
            s.config.fix_browser_autosuggest = is_checked(c.chk_autosuggest_fix);
            s.config.esc_restore_raw = is_checked(c.chk_esc_restore);
            s.config.smart_switch = is_checked(c.chk_smart_switch);
            s.config.game_friendly_telex = is_checked(c.chk_game_friendly);
            s.config.float_badge = if is_checked(c.chk_float_badge) {
                FloatBadgeMode::FullscreenOnly
            } else {
                FloatBadgeMode::Off
            };
            s.config.icon_style = if is_checked(c.radio_icon_white) {
                IconStyle::LightText
            } else if is_checked(c.radio_icon_classic) {
                IconStyle::ClassicBadge
            } else {
                IconStyle::Auto
            };
            s.config.macro_enabled = is_checked(c.chk_macro_enabled);
            s.config.macro_in_english = is_checked(c.chk_macro_english);
            s.config.excluded_apps = excluded;

            let core_cfg = s.config.core;
            s.engine.set_config(core_cfg);
            let cfg_clone = s.config.clone();
            s.app_cache.refresh_excluded(&cfg_clone);
            s.reload_macros();
            macro_count = s.macros.len();
            saved_ok = s.config.save();
            tray_hwnd = s.tray_hwnd;
        }

        if tray_hwnd != 0 {
            // SAFETY: Async notification to update tray tooltip/icon.
            unsafe {
                let _ = PostMessageW(tray_hwnd as HWND, WM_APP_UPDATE_TRAY, 0, 0);
            }
        }
        crate::float_badge::os::refresh_float_badge();

        set_text(c.lbl_macro_count, &format!("({macro_count} mục)"));
        if saved_ok && reg_res.is_ok() {
            set_text(c.lbl_status, "Đã lưu & áp dụng thành công.");
        } else if reg_res.is_err() {
            set_text(c.lbl_status, "Đã lưu cài đặt (lỗi ghi Registry).");
        } else {
            set_text(c.lbl_status, "Đã áp dụng (lỗi ghi config.ini).");
        }
    }

    fn open_in_notepad(path: &std::path::Path) {
        let op = to_wide_null("open");
        let app = to_wide_null("notepad.exe");
        let arg = format!("\"{}\"", path.display());
        let arg_w = to_wide_null(&arg);
        // SAFETY: Valid NUL-terminated UTF-16 strings passed to `ShellExecuteW`.
        unsafe {
            let _ = ShellExecuteW(
                0,
                op.as_ptr(),
                app.as_ptr(),
                arg_w.as_ptr(),
                core::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    fn open_url_in_browser(url: &str) {
        let op = to_wide_null("open");
        let target = to_wide_null(url);
        // SAFETY: Valid NUL-terminated UTF-16 strings passed to `ShellExecuteW`.
        unsafe {
            let _ = ShellExecuteW(
                0,
                op.as_ptr(),
                target.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }

    fn handle_command(hwnd: HWND, id: usize) {
        let Some(handles_m) = SETTINGS_HANDLES.get() else {
            return;
        };
        let c = match handles_m.lock() {
            Ok(g) => *g,
            Err(_) => return,
        };

        match id {
            IDC_BTN_SAVE => apply_and_save(),
            IDC_BTN_CLOSE => {
                // SAFETY: Hide settings window to tray without quitting app.
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            IDC_BTN_OPEN_MACROS => {
                let path = AppConfig::ensure_macros_file();
                open_in_notepad(&path);
            }
            IDC_BTN_OPEN_CONFIG => {
                if let Some(state_m) = global_state()
                    && let Ok(s) = state_m.lock()
                    && !AppConfig::config_path().exists()
                {
                    let _ = s.config.save();
                }
                let path = AppConfig::config_path();
                open_in_notepad(&path);
            }
            IDC_BTN_RELOAD_MACROS => {
                let mut count = 0usize;
                if let Some(state_m) = global_state()
                    && let Ok(mut s) = state_m.lock()
                {
                    s.reload_macros();
                    count = s.macros.len();
                }
                set_text(c.lbl_macro_count, &format!("({count} mục)"));
                set_text(c.lbl_status, &format!("Đã tải lại {count} mục gõ tắt."));
            }
            IDC_BTN_ADD_EXCLUDE => {
                let raw = get_text(c.edit_exclude);
                let exe = extract_exe_basename(&raw);
                if exe.is_empty() {
                    return;
                }
                let existing = read_listbox_items(c.list_exclude);
                if !existing.contains(&exe) {
                    let w = to_wide_null(&exe);
                    // SAFETY: Valid listbox HWND and NUL-terminated UTF-16 string.
                    unsafe {
                        let _ = SendMessageW(c.list_exclude, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
                    }
                }
                set_text(c.edit_exclude, "");
            }
            IDC_BTN_DEL_EXCLUDE if c.list_exclude != 0 => {
                // SAFETY: Removes currently selected item if any.
                unsafe {
                    let sel = SendMessageW(c.list_exclude, LB_GETCURSEL, 0, 0);
                    if sel != LB_ERR && sel >= 0 {
                        let _ = SendMessageW(c.list_exclude, LB_DELETESTRING, sel as WPARAM, 0);
                    }
                }
            }
            IDC_BTN_OPEN_GITHUB => open_url_in_browser(GITHUB_URL),
            IDC_BTN_OPEN_WEBSITE => open_url_in_browser(WEBSITE_URL),
            _ => {}
        }
    }

    unsafe extern "system" fn settings_wnd_proc(
        hwnd: HWND,
        msg: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_CREATE => 0,
            WM_COMMAND => {
                handle_command(hwnd, w_param & 0xFFFF);
                0
            }
            WM_CLOSE => {
                // Hide window back to tray instead of closing/exiting app.
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                0
            }
            WM_DESTROY => {
                SETTINGS_HWND.store(0, Ordering::Release);
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }
}
