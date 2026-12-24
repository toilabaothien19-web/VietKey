//! Modern Dark/Light 3-tab native Win32 Settings window (DPI-aware, Segoe UI, Vietnamese UI).
//!
//! Uses pure Win32 GDI controls and owner-draw styling with zero external crates.
//! Clicking `Đóng` or `X` hides the window back to the system tray; clicking `Thoát` exits the app.

#![allow(dead_code)]

use crate::config::ThemeMode;

pub const APP_NAME: &str = "VietKey";
pub const BRAND_NAME: &str = "VietKey by FadeX";
pub const GITHUB_URL: &str = "https://github.com/toilabaothien19-web/VietKey";
pub const WEBSITE_URL: &str = "https://fadex.vn";

// Header controls
pub const IDC_COMBO_METHOD: usize = 2001;
pub const IDC_RADIO_TONE_NEW: usize = 2003;
pub const IDC_RADIO_TONE_OLD: usize = 2004;
pub const IDC_BTN_CLOSE: usize = 2041;
pub const IDC_BTN_EXIT: usize = 2045;

// Tab selector buttons
pub const IDC_TAB_BASIC: usize = 2050;
pub const IDC_TAB_HOTKEY: usize = 2051;
pub const IDC_TAB_SYSTEM: usize = 2052;

// Tab 1: Cơ bản
pub const IDC_CHK_SPELLCHECK: usize = 2010;
pub const IDC_CHK_ENGLISH_RESTORE: usize = 2011;
pub const IDC_CHK_AUTOSUGGEST_FIX: usize = 2012;
pub const IDC_CHK_QUICK_CONSONANTS: usize = 2016;
pub const IDC_CHK_ESC_RESTORE: usize = 2019;
pub const IDC_CHK_SMART_SWITCH: usize = 2017;
pub const IDC_CHK_MACRO_ENABLED: usize = 2014;
pub const IDC_CHK_MACRO_ENGLISH: usize = 2015;
pub const IDC_LBL_MACRO_COUNT: usize = 2023;
pub const IDC_BTN_OPEN_MACROS: usize = 2020;
pub const IDC_BTN_RELOAD_MACROS: usize = 2022;

// Tab 2: Phím tắt
pub const IDC_RADIO_KEY_CTRL_SHIFT: usize = 2005;
pub const IDC_RADIO_KEY_ALT_Z: usize = 2006;
pub const IDC_BTN_OPEN_CONFIG: usize = 2021;

// Tab 3: Hệ thống
pub const IDC_CHK_AUTOSTART: usize = 2013;
pub const IDC_CHK_GAME_FRIENDLY: usize = 2018;
pub const IDC_CHK_FLOAT_BADGE: usize = 2024;
pub const IDC_COMBO_ICON_STYLE: usize = 2025;
pub const IDC_COMBO_THEME: usize = 2026;
pub const IDC_LIST_EXCLUDE: usize = 2030;
pub const IDC_EDIT_EXCLUDE: usize = 2031;
pub const IDC_BTN_ADD_EXCLUDE: usize = 2032;
pub const IDC_BTN_DEL_EXCLUDE: usize = 2033;

// Footer controls
pub const IDC_BTN_RESET_DEFAULT: usize = 2046;
pub const IDC_BTN_SAVE: usize = 2040;
pub const IDC_LBL_STATUS: usize = 2042;
pub const IDC_LBL_BY_FADEX: usize = 2047;
pub const IDC_BTN_OPEN_GITHUB: usize = 2043;
pub const IDC_BTN_OPEN_WEBSITE: usize = 2044;

/// Packs RGB bytes into a Win32 `COLORREF` (`0x00BBGGRR`).
#[inline]
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

/// Color palette for the Modern Dark / Light Settings UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub window_bg: u32,
    pub card_bg: u32,
    pub card_border: u32,
    pub divider: u32,
    pub input_bg: u32,
    pub btn_bg: u32,
    pub btn_pressed_bg: u32,
    pub btn_border: u32,
    pub accent: u32,
    pub accent_pressed: u32,
    pub accent_text: u32,
    pub danger_bg: u32,
    pub danger_pressed_bg: u32,
    pub danger_border: u32,
    pub danger_text: u32,
    pub text_primary: u32,
    pub text_secondary: u32,
    pub link_text: u32,
    pub checkbox_border: u32,
}

impl ThemePalette {
    pub const fn dark() -> Self {
        Self {
            is_dark: true,
            window_bg: rgb(0x1C, 0x1C, 0x1C),
            card_bg: rgb(0x26, 0x26, 0x26),
            card_border: rgb(0x38, 0x38, 0x38),
            divider: rgb(0x38, 0x38, 0x38),
            input_bg: rgb(0x1E, 0x1E, 0x1E),
            btn_bg: rgb(0x32, 0x32, 0x32),
            btn_pressed_bg: rgb(0x2A, 0x2A, 0x2A),
            btn_border: rgb(0x45, 0x45, 0x45),
            accent: rgb(0x4C, 0xC2, 0xFF),
            accent_pressed: rgb(0x34, 0xA8, 0xE6),
            accent_text: rgb(0x0D, 0x19, 0x22),
            danger_bg: rgb(0x35, 0x24, 0x24),
            danger_pressed_bg: rgb(0x4A, 0x28, 0x28),
            danger_border: rgb(0x6E, 0x3B, 0x3B),
            danger_text: rgb(0xFF, 0x9E, 0x9E),
            text_primary: rgb(0xF3, 0xF3, 0xF3),
            text_secondary: rgb(0xA0, 0xA0, 0xA0),
            link_text: rgb(0x4C, 0xC2, 0xFF),
            checkbox_border: rgb(0x6A, 0x6A, 0x6A),
        }
    }

    pub const fn light() -> Self {
        Self {
            is_dark: false,
            window_bg: rgb(0xF3, 0xF3, 0xF3),
            card_bg: rgb(0xFF, 0xFF, 0xFF),
            card_border: rgb(0xE0, 0xE0, 0xE0),
            divider: rgb(0xE5, 0xE5, 0xE5),
            input_bg: rgb(0xFA, 0xFA, 0xFA),
            btn_bg: rgb(0xF7, 0xF7, 0xF7),
            btn_pressed_bg: rgb(0xE9, 0xE9, 0xE9),
            btn_border: rgb(0xCF, 0xCF, 0xCF),
            accent: rgb(0x00, 0x67, 0xC0),
            accent_pressed: rgb(0x00, 0x52, 0x9B),
            accent_text: rgb(0xFF, 0xFF, 0xFF),
            danger_bg: rgb(0xFD, 0xEE, 0xEE),
            danger_pressed_bg: rgb(0xF8, 0xD7, 0xD7),
            danger_border: rgb(0xE3, 0xA8, 0xA8),
            danger_text: rgb(0x9E, 0x1F, 0x1F),
            text_primary: rgb(0x1A, 0x1A, 0x1A),
            text_secondary: rgb(0x5E, 0x5E, 0x5E),
            link_text: rgb(0x00, 0x67, 0xC0),
            checkbox_border: rgb(0x88, 0x88, 0x88),
        }
    }
}

/// Resolves the concrete palette from user theme preference and Windows app theme.
pub const fn palette_for(mode: ThemeMode, apps_light_theme: bool) -> ThemePalette {
    match mode {
        ThemeMode::Dark => ThemePalette::dark(),
        ThemeMode::Light => ThemePalette::light(),
        ThemeMode::Auto => {
            if apps_light_theme {
                ThemePalette::light()
            } else {
                ThemePalette::dark()
            }
        }
    }
}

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
    use crate::config::{AppConfig, FloatBadgeMode, IconStyle, ThemeMode, ToggleHotkey};
    use crate::hook::global_state;
    use crate::tray::{WM_APP_UPDATE_TRAY, is_apps_light_theme};
    use crate::win32::os::*;
    use crate::win32::*;

    const SETTINGS_CLASS_NAME: &str = "VietKeyRSSettingsWindow";
    const CLIENT_W: i32 = 540;
    const CLIENT_H: i32 = 504;

    const TAB_BASIC: usize = 0;
    const TAB_HOTKEY: usize = 1;
    const TAB_SYSTEM: usize = 2;

    const IDC_LBL_HEADER_TITLE: usize = 2101;
    const IDC_LBL_METHOD: usize = 2102;
    const IDC_LBL_TONE: usize = 2103;
    const IDC_LBL_TAB0_MAIN: usize = 2110;
    const IDC_LBL_TAB0_MACRO: usize = 2111;
    const IDC_LBL_TAB1_SWITCH: usize = 2120;
    const IDC_LBL_TAB1_FUNC: usize = 2121;
    const IDC_LBL_TAB1_ESC_KEY: usize = 2122;
    const IDC_LBL_TAB1_ESC_DESC: usize = 2123;
    const IDC_LBL_TAB1_F9_KEY: usize = 2124;
    const IDC_LBL_TAB1_F9_DESC: usize = 2125;
    const IDC_LBL_TAB1_TRAY_KEY: usize = 2126;
    const IDC_LBL_TAB1_TRAY_DESC: usize = 2127;
    const IDC_LBL_TAB2_ICON: usize = 2130;
    const IDC_LBL_TAB2_THEME: usize = 2131;
    const IDC_LBL_TAB2_EXCLUDE: usize = 2132;

    static SETTINGS_HWND: AtomicIsize = AtomicIsize::new(0);
    static SETTINGS_STATE: OnceLock<Mutex<UiState>> = OnceLock::new();

    #[derive(Clone, Copy)]
    struct UiState {
        dpi: u32,
        active_tab: usize,
        theme_mode: ThemeMode,
        palette: ThemePalette,
        // Fonts & brushes owned by the Settings window
        font: HFONT,
        font_bold: HFONT,
        font_small: HFONT,
        font_link: HFONT,
        br_window: HBRUSH,
        br_card: HBRUSH,
        br_input: HBRUSH,
        fallback_icon: HICON,
        // Shadow state for owner-draw checkboxes & radios
        tone_new: bool,
        key_ctrl_shift: bool,
        chk_spellcheck: bool,
        chk_english_restore: bool,
        chk_autosuggest_fix: bool,
        chk_quick_consonants: bool,
        chk_esc_restore: bool,
        chk_smart_switch: bool,
        chk_macro_enabled: bool,
        chk_macro_english: bool,
        chk_autostart: bool,
        chk_game_friendly: bool,
        chk_float_badge: bool,
        // Control handles
        combo_method: HWND,
        radio_tone_new: HWND,
        radio_tone_old: HWND,
        btn_close: HWND,
        btn_exit: HWND,
        tab_basic: HWND,
        tab_hotkey: HWND,
        tab_system: HWND,
        // Tab 0 handles
        lbl_tab0_main: HWND,
        ctrl_chk_spellcheck: HWND,
        ctrl_chk_english_restore: HWND,
        ctrl_chk_autosuggest_fix: HWND,
        ctrl_chk_quick_consonants: HWND,
        ctrl_chk_esc_restore: HWND,
        ctrl_chk_smart_switch: HWND,
        lbl_tab0_macro: HWND,
        lbl_macro_count: HWND,
        ctrl_chk_macro_enabled: HWND,
        ctrl_chk_macro_english: HWND,
        btn_open_macros: HWND,
        btn_reload_macros: HWND,
        // Tab 1 handles
        lbl_tab1_switch: HWND,
        radio_key_ctrl_shift: HWND,
        radio_key_alt_z: HWND,
        lbl_tab1_func: HWND,
        lbl_tab1_esc_key: HWND,
        lbl_tab1_esc_desc: HWND,
        lbl_tab1_f9_key: HWND,
        lbl_tab1_f9_desc: HWND,
        lbl_tab1_tray_key: HWND,
        lbl_tab1_tray_desc: HWND,
        btn_open_config: HWND,
        // Tab 2 handles
        ctrl_chk_autostart: HWND,
        ctrl_chk_game_friendly: HWND,
        ctrl_chk_float_badge: HWND,
        lbl_tab2_icon: HWND,
        combo_icon_style: HWND,
        lbl_tab2_theme: HWND,
        combo_theme: HWND,
        lbl_tab2_exclude: HWND,
        list_exclude: HWND,
        edit_exclude: HWND,
        btn_add_exclude: HWND,
        btn_del_exclude: HWND,
        // Footer handles
        btn_reset_default: HWND,
        btn_save: HWND,
        lbl_status: HWND,
        lbl_by_fadex: HWND,
        link_github: HWND,
        link_website: HWND,
    }

    impl Default for UiState {
        fn default() -> Self {
            Self {
                dpi: 96,
                active_tab: TAB_BASIC,
                theme_mode: ThemeMode::Dark,
                palette: ThemePalette::dark(),
                font: 0,
                font_bold: 0,
                font_small: 0,
                font_link: 0,
                br_window: 0,
                br_card: 0,
                br_input: 0,
                fallback_icon: 0,
                tone_new: true,
                key_ctrl_shift: true,
                chk_spellcheck: true,
                chk_english_restore: true,
                chk_autosuggest_fix: true,
                chk_quick_consonants: false,
                chk_esc_restore: true,
                chk_smart_switch: true,
                chk_macro_enabled: true,
                chk_macro_english: false,
                chk_autostart: false,
                chk_game_friendly: true,
                chk_float_badge: true,
                combo_method: 0,
                radio_tone_new: 0,
                radio_tone_old: 0,
                btn_close: 0,
                btn_exit: 0,
                tab_basic: 0,
                tab_hotkey: 0,
                tab_system: 0,
                lbl_tab0_main: 0,
                ctrl_chk_spellcheck: 0,
                ctrl_chk_english_restore: 0,
                ctrl_chk_autosuggest_fix: 0,
                ctrl_chk_quick_consonants: 0,
                ctrl_chk_esc_restore: 0,
                ctrl_chk_smart_switch: 0,
                lbl_tab0_macro: 0,
                lbl_macro_count: 0,
                ctrl_chk_macro_enabled: 0,
                ctrl_chk_macro_english: 0,
                btn_open_macros: 0,
                btn_reload_macros: 0,
                lbl_tab1_switch: 0,
                radio_key_ctrl_shift: 0,
                radio_key_alt_z: 0,
                lbl_tab1_func: 0,
                lbl_tab1_esc_key: 0,
                lbl_tab1_esc_desc: 0,
                lbl_tab1_f9_key: 0,
                lbl_tab1_f9_desc: 0,
                lbl_tab1_tray_key: 0,
                lbl_tab1_tray_desc: 0,
                btn_open_config: 0,
                ctrl_chk_autostart: 0,
                ctrl_chk_game_friendly: 0,
                ctrl_chk_float_badge: 0,
                lbl_tab2_icon: 0,
                combo_icon_style: 0,
                lbl_tab2_theme: 0,
                combo_theme: 0,
                lbl_tab2_exclude: 0,
                list_exclude: 0,
                edit_exclude: 0,
                btn_add_exclude: 0,
                btn_del_exclude: 0,
                btn_reset_default: 0,
                btn_save: 0,
                lbl_status: 0,
                lbl_by_fadex: 0,
                link_github: 0,
                link_website: 0,
            }
        }
    }

    fn snapshot_state() -> Option<UiState> {
        SETTINGS_STATE
            .get()
            .and_then(|m| m.lock().ok())
            .map(|g| *g)
    }

    fn with_state_mut<R>(f: impl FnOnce(&mut UiState) -> R) -> Option<R> {
        let mutex = SETTINGS_STATE.get_or_init(|| Mutex::new(UiState::default()));
        mutex.lock().ok().map(|mut g| f(&mut g))
    }

    /// Opens the Settings window, or brings the existing window to the foreground.
    pub fn open_settings_window() {
        let existing = SETTINGS_HWND.load(Ordering::Acquire);
        if existing != 0 {
            // SAFETY: Verify cached HWND is still alive before refreshing and focusing it.
            unsafe {
                if IsWindow(existing) != 0 {
                    load_state_into_controls(existing);
                    let _ = ShowWindow(existing, SW_SHOW);
                    let _ = ShowWindow(existing, SW_RESTORE);
                    let _ = SetForegroundWindow(existing);
                    return;
                }
            }
            SETTINGS_HWND.store(0, Ordering::Release);
        }

        let class_wide = to_wide_null(SETTINGS_CLASS_NAME);
        let title_wide = to_wide_null(APP_NAME);

        // SAFETY: Valid NUL-terminated UTF-16 class/title strings and Win32 handles.
        unsafe {
            let hinst = GetModuleHandleW(core::ptr::null());
            let cursor = LoadCursorW(0, IDC_ARROW as *const u16);
            let loaded_icon = LoadIconW(hinst, IDI_APP_ICON as *const u16);
            let (window_icon, fallback_icon) = if loaded_icon != 0 {
                (loaded_icon, 0)
            } else {
                let px = crate::tray::render_icon_bgra('V', IconStyle::Hollow, false, 32);
                let created = crate::tray::os::create_hicon_from_bgra(&px, 32);
                (created, created)
            };

            let wc = WNDCLASSEXW {
                cb_size: core::mem::size_of::<WNDCLASSEXW>() as UINT,
                style: 0,
                lpfn_wnd_proc: Some(settings_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: window_icon,
                h_cursor: cursor,
                hbr_background: 0,
                lpsz_menu_name: core::ptr::null(),
                lpsz_class_name: class_wide.as_ptr(),
                h_icon_sm: window_icon,
            };
            let _ = RegisterClassExW(&wc);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let hwnd = CreateWindowExW(
                0,
                class_wide.as_ptr(),
                title_wide.as_ptr(),
                style,
                0,
                0,
                CLIENT_W,
                CLIENT_H,
                0,
                0,
                hinst,
                core::ptr::null_mut(),
            );
            if hwnd == 0 {
                if fallback_icon != 0 {
                    let _ = DestroyIcon(fallback_icon);
                }
                return;
            }

            if window_icon != 0 {
                let _ = SendMessageW(hwnd, WM_SETICON, ICON_SMALL, window_icon);
                let _ = SendMessageW(hwnd, WM_SETICON, ICON_BIG, window_icon);
            }

            let dpi = {
                let d = GetDpiForWindow(hwnd);
                if d == 0 { 96 } else { d }
            };
            let mut rect = RECT {
                left: 0,
                top: 0,
                right: scale_dpi(CLIENT_W, dpi),
                bottom: scale_dpi(CLIENT_H, dpi),
            };
            let _ = AdjustWindowRectExForDpi(&mut rect, style, 0, 0, dpi);
            let outer_w = rect.right - rect.left;
            let outer_h = rect.bottom - rect.top;
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let init_x = ((screen_w - outer_w) / 2).max(0);
            let init_y = ((screen_h - outer_h) / 2).max(0);
            let _ = SetWindowPos(
                hwnd,
                0,
                init_x,
                init_y,
                outer_w,
                outer_h,
                SWP_NOZORDER | SWP_FRAMECHANGED,
            );

            let init_theme = global_state()
                .and_then(|m| m.lock().ok())
                .map(|s| s.config.ui_theme)
                .unwrap_or_default();

            SETTINGS_HWND.store(hwnd, Ordering::Release);
            build_controls(hwnd, hinst, dpi, init_theme, fallback_icon);
            load_state_into_controls(hwnd);
            apply_tab_visibility(TAB_BASIC);
            let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
            let _ = SetForegroundWindow(hwnd);
        }
    }

    /// Destroys the Settings window and releases all owned GDI resources.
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
        let _ = with_state_mut(|s| {
            // SAFETY: Each GDI object and fallback icon is owned by this window and freed once.
            unsafe {
                for h in [s.font, s.font_bold, s.font_small, s.font_link] {
                    if h != 0 {
                        let _ = DeleteObject(h);
                    }
                }
                for br in [s.br_window, s.br_card, s.br_input] {
                    if br != 0 {
                        let _ = DeleteObject(br);
                    }
                }
                if s.fallback_icon != 0 {
                    let _ = DestroyIcon(s.fallback_icon);
                }
            }
            *s = UiState::default();
        });
    }

    fn create_ui_font(px_96: i32, weight: i32, underline: bool, dpi: u32) -> HFONT {
        let face = to_wide_null("Segoe UI");
        // SAFETY: Valid NUL-terminated font face name.
        unsafe {
            let fh = CreateFontW(
                -scale_dpi(px_96, dpi),
                0,
                0,
                0,
                weight,
                0,
                if underline { 1 } else { 0 },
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
        // SAFETY: All pointers remain valid for `CreateWindowExW`.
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

    fn apply_theme_resources(hwnd: HWND, mode: ThemeMode) {
        let pal = palette_for(mode, is_apps_light_theme());
        let (br_window, br_card, br_input) = {
            // SAFETY: Creates fresh GDI solid brushes for active theme colors.
            unsafe {
                (
                    CreateSolidBrush(pal.window_bg),
                    CreateSolidBrush(pal.card_bg),
                    CreateSolidBrush(pal.input_bg),
                )
            }
        };

        let controls = with_state_mut(|s| {
            // SAFETY: Frees previous brushes before replacing them.
            unsafe {
                if s.br_window != 0 {
                    let _ = DeleteObject(s.br_window);
                }
                if s.br_card != 0 {
                    let _ = DeleteObject(s.br_card);
                }
                if s.br_input != 0 {
                    let _ = DeleteObject(s.br_input);
                }
            }
            s.theme_mode = mode;
            s.palette = pal;
            s.br_window = br_window;
            s.br_card = br_card;
            s.br_input = br_input;
            *s
        });

        let dark_flag: i32 = if pal.is_dark { 1 } else { 0 };
        let combo_theme = to_wide_null(if pal.is_dark { "DarkMode_CFD" } else { "CFD" });
        let explorer_theme = to_wide_null(if pal.is_dark {
            "DarkMode_Explorer"
        } else {
            "Explorer"
        });

        // SAFETY: Best-effort DWM dark title bar and UxTheme styling on valid HWNDs.
        unsafe {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&dark_flag as *const i32).cast(),
                core::mem::size_of::<i32>() as DWORD,
            );
            if let Some(c) = controls {
                for cb in [c.combo_method, c.combo_icon_style, c.combo_theme] {
                    if cb != 0 {
                        let _ = SetWindowTheme(cb, combo_theme.as_ptr(), core::ptr::null());
                    }
                }
                if c.list_exclude != 0 {
                    let _ =
                        SetWindowTheme(c.list_exclude, explorer_theme.as_ptr(), core::ptr::null());
                }
                if c.edit_exclude != 0 {
                    let _ =
                        SetWindowTheme(c.edit_exclude, explorer_theme.as_ptr(), core::ptr::null());
                }
            }
            let _ = RedrawWindow(
                hwnd,
                core::ptr::null(),
                0,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
        }
    }

    fn populate_combobox(hwnd: HWND, items: &[&str]) {
        if hwnd == 0 {
            return;
        }
        // SAFETY: Valid ComboBox HWND and NUL-terminated UTF-16 item labels.
        unsafe {
            let _ = SendMessageW(hwnd, CB_RESETCONTENT, 0, 0);
            for item in items {
                let w = to_wide_null(item);
                let _ = SendMessageW(hwnd, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
            }
        }
    }

    fn set_combo_sel(hwnd: HWND, idx: usize) {
        if hwnd != 0 {
            // SAFETY: Valid ComboBox HWND.
            unsafe {
                let _ = SendMessageW(hwnd, CB_SETCURSEL, idx, 0);
            }
        }
    }

    fn get_combo_sel(hwnd: HWND) -> usize {
        if hwnd == 0 {
            return 0;
        }
        // SAFETY: Valid ComboBox HWND; returns -1 on no selection.
        let sel = unsafe { SendMessageW(hwnd, CB_GETCURSEL, 0, 0) };
        if sel < 0 { 0 } else { sel as usize }
    }

    fn build_controls(
        hwnd: HWND,
        hinst: HINSTANCE,
        dpi: u32,
        init_theme: ThemeMode,
        fallback_icon: HICON,
    ) {
        let font = create_ui_font(12, FW_NORMAL, false, dpi);
        let font_bold = create_ui_font(12, FW_SEMIBOLD, false, dpi);
        let font_small = create_ui_font(11, FW_NORMAL, false, dpi);
        let font_link = create_ui_font(11, FW_NORMAL, true, dpi);

        let mut s = UiState {
            dpi,
            active_tab: TAB_BASIC,
            theme_mode: init_theme,
            palette: palette_for(init_theme, is_apps_light_theme()),
            font,
            font_bold,
            font_small,
            font_link,
            fallback_icon,
            ..Default::default()
        };

        // --- Header Card ("Điều khiển") ---
        let _ = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Điều khiển",
            0,
            0,
            32,
            24,
            150,
            20,
            IDC_LBL_HEADER_TITLE,
            dpi,
        );
        let _ = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Kiểu gõ:",
            0,
            0,
            32,
            51,
            64,
            20,
            IDC_LBL_METHOD,
            dpi,
        );
        s.combo_method = create_child(
            hwnd,
            hinst,
            font,
            "COMBOBOX",
            "",
            0,
            CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_TABSTOP | WS_VSCROLL,
            102,
            47,
            290,
            140,
            IDC_COMBO_METHOD,
            dpi,
        );
        populate_combobox(s.combo_method, &["Telex", "VNI", "Telex + VNI"]);

        let _ = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Đặt dấu:",
            0,
            0,
            32,
            80,
            64,
            20,
            IDC_LBL_TONE,
            dpi,
        );
        s.radio_tone_new = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Mới (hoà, tuý)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            102,
            78,
            136,
            24,
            IDC_RADIO_TONE_NEW,
            dpi,
        );
        s.radio_tone_old = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Cũ (hòa, túy)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            250,
            78,
            136,
            24,
            IDC_RADIO_TONE_OLD,
            dpi,
        );

        // Header Right: Stacked Primary "Đóng" + Secondary "Thoát"
        s.btn_close = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Đóng",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            424,
            16,
            100,
            42,
            IDC_BTN_CLOSE,
            dpi,
        );
        s.btn_exit = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Thoát",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            424,
            66,
            100,
            40,
            IDC_BTN_EXIT,
            dpi,
        );

        // --- 3-Tab Strip ---
        s.tab_basic = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Cơ bản",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            16,
            122,
            118,
            32,
            IDC_TAB_BASIC,
            dpi,
        );
        s.tab_hotkey = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Phím tắt",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            138,
            122,
            118,
            32,
            IDC_TAB_HOTKEY,
            dpi,
        );
        s.tab_system = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Hệ thống",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            260,
            122,
            118,
            32,
            IDC_TAB_SYSTEM,
            dpi,
        );

        // --- Tab 1: Cơ bản ---
        s.lbl_tab0_main = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Tùy chọn gõ tiếng Việt",
            0,
            0,
            32,
            166,
            240,
            20,
            IDC_LBL_TAB0_MAIN,
            dpi,
        );
        s.ctrl_chk_spellcheck = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Kiểm tra chính tả",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            192,
            228,
            24,
            IDC_CHK_SPELLCHECK,
            dpi,
        );
        s.ctrl_chk_english_restore = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Tự khôi phục từ tiếng Anh",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            220,
            228,
            24,
            IDC_CHK_ENGLISH_RESTORE,
            dpi,
        );
        s.ctrl_chk_autosuggest_fix = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Sửa lỗi thanh địa chỉ trình duyệt / Excel",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            248,
            240,
            24,
            IDC_CHK_AUTOSUGGEST_FIX,
            dpi,
        );

        s.ctrl_chk_quick_consonants = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Gõ tắt phụ âm (f→ph, j→gi...)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            278,
            192,
            234,
            24,
            IDC_CHK_QUICK_CONSONANTS,
            dpi,
        );
        s.ctrl_chk_esc_restore = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Nhấn Esc hoàn nguyên từ gốc",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            278,
            220,
            234,
            24,
            IDC_CHK_ESC_RESTORE,
            dpi,
        );
        s.ctrl_chk_smart_switch = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Smart Switch (nhớ V/E theo app)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            278,
            248,
            234,
            24,
            IDC_CHK_SMART_SWITCH,
            dpi,
        );

        s.lbl_tab0_macro = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Gõ tắt (Macro)",
            0,
            0,
            32,
            294,
            110,
            20,
            IDC_LBL_TAB0_MACRO,
            dpi,
        );
        s.lbl_macro_count = create_child(
            hwnd,
            hinst,
            font_small,
            "STATIC",
            "",
            0,
            0,
            142,
            295,
            120,
            18,
            IDC_LBL_MACRO_COUNT,
            dpi,
        );
        s.ctrl_chk_macro_enabled = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Bật gõ tắt từ macros.txt",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            322,
            230,
            24,
            IDC_CHK_MACRO_ENABLED,
            dpi,
        );
        s.ctrl_chk_macro_english = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Cho phép gõ tắt ở chế độ Tiếng Anh (E)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            350,
            340,
            24,
            IDC_CHK_MACRO_ENGLISH,
            dpi,
        );
        s.btn_open_macros = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Mở macros.txt",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            386,
            132,
            30,
            IDC_BTN_OPEN_MACROS,
            dpi,
        );
        s.btn_reload_macros = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Tải lại",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            174,
            386,
            92,
            30,
            IDC_BTN_RELOAD_MACROS,
            dpi,
        );

        // --- Tab 2: Phím tắt ---
        s.lbl_tab1_switch = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Phím chuyển chế độ V / E",
            0,
            0,
            32,
            168,
            260,
            20,
            IDC_LBL_TAB1_SWITCH,
            dpi,
        );
        s.radio_key_ctrl_shift = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Ctrl + Shift",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            196,
            148,
            24,
            IDC_RADIO_KEY_CTRL_SHIFT,
            dpi,
        );
        s.radio_key_alt_z = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Alt + Z",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            200,
            196,
            148,
            24,
            IDC_RADIO_KEY_ALT_Z,
            dpi,
        );

        s.lbl_tab1_func = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Phím tắt chức năng",
            0,
            0,
            32,
            250,
            260,
            20,
            IDC_LBL_TAB1_FUNC,
            dpi,
        );
        s.lbl_tab1_esc_key = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Esc",
            0,
            0,
            32,
            278,
            142,
            20,
            IDC_LBL_TAB1_ESC_KEY,
            dpi,
        );
        s.lbl_tab1_esc_desc = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Hoàn nguyên từ đang gõ về ASCII gốc",
            0,
            0,
            182,
            278,
            320,
            20,
            IDC_LBL_TAB1_ESC_DESC,
            dpi,
        );
        s.lbl_tab1_f9_key = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Ctrl + Shift + F9",
            0,
            0,
            32,
            306,
            142,
            20,
            IDC_LBL_TAB1_F9_KEY,
            dpi,
        );
        s.lbl_tab1_f9_desc = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Cứu chữ quên bật dấu từ văn bản đang chọn",
            0,
            0,
            182,
            306,
            320,
            20,
            IDC_LBL_TAB1_F9_DESC,
            dpi,
        );
        s.lbl_tab1_tray_key = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Nháy đúp icon khay",
            0,
            0,
            32,
            334,
            142,
            20,
            IDC_LBL_TAB1_TRAY_KEY,
            dpi,
        );
        s.lbl_tab1_tray_desc = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Mở nhanh cửa sổ cài đặt VietKey",
            0,
            0,
            182,
            334,
            320,
            20,
            IDC_LBL_TAB1_TRAY_DESC,
            dpi,
        );
        s.btn_open_config = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Mở config.ini",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            386,
            136,
            30,
            IDC_BTN_OPEN_CONFIG,
            dpi,
        );

        // --- Tab 3: Hệ thống ---
        s.ctrl_chk_autostart = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Khởi động cùng Windows",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            170,
            224,
            24,
            IDC_CHK_AUTOSTART,
            dpi,
        );
        s.ctrl_chk_game_friendly = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Game-Friendly Telex",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            200,
            224,
            24,
            IDC_CHK_GAME_FRIENDLY,
            dpi,
        );
        s.ctrl_chk_float_badge = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Float Badge (Fullscreen)",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            32,
            230,
            224,
            24,
            IDC_CHK_FLOAT_BADGE,
            dpi,
        );

        s.lbl_tab2_icon = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Kiểu icon:",
            0,
            0,
            270,
            174,
            82,
            20,
            IDC_LBL_TAB2_ICON,
            dpi,
        );
        s.combo_icon_style = create_child(
            hwnd,
            hinst,
            font,
            "COMBOBOX",
            "",
            0,
            CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_TABSTOP | WS_VSCROLL,
            354,
            170,
            154,
            140,
            IDC_COMBO_ICON_STYLE,
            dpi,
        );
        populate_combobox(
            s.combo_icon_style,
            &["Viền mảnh tối giản", "Nét đặc tối giản", "Nền Đỏ-Xanh"],
        );

        s.lbl_tab2_theme = create_child(
            hwnd,
            hinst,
            font,
            "STATIC",
            "Chế độ màu:",
            0,
            0,
            270,
            212,
            82,
            20,
            IDC_LBL_TAB2_THEME,
            dpi,
        );
        s.combo_theme = create_child(
            hwnd,
            hinst,
            font,
            "COMBOBOX",
            "",
            0,
            CBS_DROPDOWNLIST | CBS_HASSTRINGS | WS_TABSTOP | WS_VSCROLL,
            354,
            208,
            154,
            140,
            IDC_COMBO_THEME,
            dpi,
        );
        populate_combobox(s.combo_theme, &["Tối", "Sáng", "Tự động (Windows)"]);

        s.lbl_tab2_exclude = create_child(
            hwnd,
            hinst,
            font_bold,
            "STATIC",
            "Danh sách loại trừ ứng dụng (.exe)",
            0,
            0,
            32,
            278,
            280,
            20,
            IDC_LBL_TAB2_EXCLUDE,
            dpi,
        );
        s.list_exclude = create_child(
            hwnd,
            hinst,
            font,
            "LISTBOX",
            "",
            0,
            LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_BORDER | WS_VSCROLL | WS_TABSTOP,
            32,
            302,
            378,
            82,
            IDC_LIST_EXCLUDE,
            dpi,
        );
        s.btn_del_exclude = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Xóa",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            420,
            302,
            88,
            30,
            IDC_BTN_DEL_EXCLUDE,
            dpi,
        );
        s.edit_exclude = create_child(
            hwnd,
            hinst,
            font,
            "EDIT",
            "",
            0,
            ES_AUTOHSCROLL | WS_BORDER | WS_TABSTOP,
            32,
            392,
            378,
            26,
            IDC_EDIT_EXCLUDE,
            dpi,
        );
        s.btn_add_exclude = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Thêm",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            420,
            391,
            88,
            28,
            IDC_BTN_ADD_EXCLUDE,
            dpi,
        );

        // --- Footer ---
        s.btn_reset_default = create_child(
            hwnd,
            hinst,
            font,
            "BUTTON",
            "Thiết lập mặc định",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            16,
            446,
            142,
            30,
            IDC_BTN_RESET_DEFAULT,
            dpi,
        );
        s.btn_save = create_child(
            hwnd,
            hinst,
            font_bold,
            "BUTTON",
            "Lưu",
            0,
            BS_OWNERDRAW | WS_TABSTOP,
            166,
            446,
            84,
            30,
            IDC_BTN_SAVE,
            dpi,
        );
        s.lbl_by_fadex = create_child(
            hwnd,
            hinst,
            font_small,
            "STATIC",
            "by FadeX",
            0,
            0,
            352,
            453,
            56,
            18,
            IDC_LBL_BY_FADEX,
            dpi,
        );
        s.link_github = create_child(
            hwnd,
            hinst,
            font_link,
            "STATIC",
            "GitHub",
            0,
            SS_NOTIFY,
            412,
            453,
            46,
            18,
            IDC_BTN_OPEN_GITHUB,
            dpi,
        );
        s.link_website = create_child(
            hwnd,
            hinst,
            font_link,
            "STATIC",
            "fadex.vn",
            0,
            SS_NOTIFY,
            464,
            453,
            60,
            18,
            IDC_BTN_OPEN_WEBSITE,
            dpi,
        );
        s.lbl_status = create_child(
            hwnd,
            hinst,
            font_small,
            "STATIC",
            "",
            0,
            0,
            16,
            481,
            508,
            18,
            IDC_LBL_STATUS,
            dpi,
        );

        let _ = with_state_mut(|guard| {
            *guard = s;
        });
        apply_theme_resources(hwnd, init_theme);
    }

    fn apply_tab_visibility(tab: usize) {
        let Some(s) = with_state_mut(|g| {
            g.active_tab = tab;
            *g
        }) else {
            return;
        };

        let show = |h: HWND, vis: bool| {
            if h != 0 {
                // SAFETY: Valid child control HWND.
                unsafe {
                    let _ = ShowWindow(h, if vis { SW_SHOW } else { SW_HIDE });
                }
            }
        };

        let t0 = tab == TAB_BASIC;
        let t1 = tab == TAB_HOTKEY;
        let t2 = tab == TAB_SYSTEM;

        for h in [
            s.lbl_tab0_main,
            s.ctrl_chk_spellcheck,
            s.ctrl_chk_english_restore,
            s.ctrl_chk_autosuggest_fix,
            s.ctrl_chk_quick_consonants,
            s.ctrl_chk_esc_restore,
            s.ctrl_chk_smart_switch,
            s.lbl_tab0_macro,
            s.lbl_macro_count,
            s.ctrl_chk_macro_enabled,
            s.ctrl_chk_macro_english,
            s.btn_open_macros,
            s.btn_reload_macros,
        ] {
            show(h, t0);
        }

        for h in [
            s.lbl_tab1_switch,
            s.radio_key_ctrl_shift,
            s.radio_key_alt_z,
            s.lbl_tab1_func,
            s.lbl_tab1_esc_key,
            s.lbl_tab1_esc_desc,
            s.lbl_tab1_f9_key,
            s.lbl_tab1_f9_desc,
            s.lbl_tab1_tray_key,
            s.lbl_tab1_tray_desc,
            s.btn_open_config,
        ] {
            show(h, t1);
        }

        for h in [
            s.ctrl_chk_autostart,
            s.ctrl_chk_game_friendly,
            s.ctrl_chk_float_badge,
            s.lbl_tab2_icon,
            s.combo_icon_style,
            s.lbl_tab2_theme,
            s.combo_theme,
            s.lbl_tab2_exclude,
            s.list_exclude,
            s.edit_exclude,
            s.btn_add_exclude,
            s.btn_del_exclude,
        ] {
            show(h, t2);
        }

        let hwnd = SETTINGS_HWND.load(Ordering::Acquire);
        if hwnd != 0 {
            // SAFETY: Repaints tab highlight strip and body divider lines.
            unsafe {
                let _ = InvalidateRect(hwnd, core::ptr::null(), 0);
            }
        }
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
        // SAFETY: Queries required text length before copying into Vec buffer.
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

    fn invalidate(ctrl: HWND) {
        if ctrl != 0 {
            // SAFETY: Requests repaint of owner-draw control.
            unsafe {
                let _ = InvalidateRect(ctrl, core::ptr::null(), 0);
            }
        }
    }

    fn load_config_into_controls(hwnd: HWND, cfg: &AppConfig, macro_count: usize, autostart_on: bool) {
        let Some(s) = with_state_mut(|g| {
            g.tone_new = cfg.core.tone_style == ToneStyle::New;
            g.key_ctrl_shift = cfg.toggle_hotkey == ToggleHotkey::CtrlShift;
            g.chk_spellcheck = cfg.core.spell_check;
            g.chk_english_restore = cfg.core.auto_restore_english;
            g.chk_autosuggest_fix = cfg.fix_browser_autosuggest;
            g.chk_quick_consonants = cfg.core.quick_consonants;
            g.chk_esc_restore = cfg.esc_restore_raw;
            g.chk_smart_switch = cfg.smart_switch;
            g.chk_macro_enabled = cfg.macro_enabled;
            g.chk_macro_english = cfg.macro_in_english;
            g.chk_autostart = autostart_on;
            g.chk_game_friendly = cfg.game_friendly_telex;
            g.chk_float_badge = cfg.float_badge != FloatBadgeMode::Off;
            *g
        }) else {
            return;
        };

        let method_idx = match cfg.core.input_method {
            InputMethod::Telex => 0,
            InputMethod::Vni => 1,
            InputMethod::TelexVni => 2,
        };
        set_combo_sel(s.combo_method, method_idx);

        let icon_idx = match cfg.icon_style {
            IconStyle::Hollow => 0,
            IconStyle::Solid => 1,
            IconStyle::ClassicBadge => 2,
        };
        set_combo_sel(s.combo_icon_style, icon_idx);

        let theme_idx = match cfg.ui_theme {
            ThemeMode::Dark => 0,
            ThemeMode::Light => 1,
            ThemeMode::Auto => 2,
        };
        set_combo_sel(s.combo_theme, theme_idx);

        set_text(s.lbl_macro_count, &format!("({macro_count} mục)"));
        set_text(s.lbl_status, "");

        if s.list_exclude != 0 {
            // SAFETY: Valid ListBox HWND.
            unsafe {
                let _ = SendMessageW(s.list_exclude, LB_RESETCONTENT, 0, 0);
                for app in &cfg.excluded_apps {
                    let w = to_wide_null(app);
                    let _ = SendMessageW(s.list_exclude, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
                }
            }
        }

        if cfg.ui_theme != s.theme_mode {
            apply_theme_resources(hwnd, cfg.ui_theme);
        } else {
            // SAFETY: Refresh all owner-draw checkboxes/radios cleanly.
            unsafe {
                let _ = RedrawWindow(
                    hwnd,
                    core::ptr::null(),
                    0,
                    RDW_INVALIDATE | RDW_ALLCHILDREN,
                );
            }
        }
    }

    fn load_state_into_controls(hwnd: HWND) {
        let Some(state_m) = global_state() else {
            return;
        };
        let (cfg, macro_count) = match state_m.lock() {
            Ok(st) => (st.config.clone(), st.macros.len()),
            Err(_) => return,
        };
        let autostart_on = autostart::is_autostart_enabled();
        load_config_into_controls(hwnd, &cfg, macro_count, autostart_on);
    }

    fn read_listbox_items(listbox: HWND) -> Vec<String> {
        if listbox == 0 {
            return Vec::new();
        }
        // SAFETY: Valid ListBox HWND; queries item count/lengths before reading text.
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
                    let text = String::from_utf16_lossy(&buf[..got as usize]);
                    let clean = extract_exe_basename(&text);
                    if !clean.is_empty() && !items.contains(&clean) {
                        items.push(clean);
                    }
                }
            }
            items
        }
    }

    fn apply_and_save() {
        let Some(s) = snapshot_state() else {
            return;
        };

        let reg_res = autostart::set_autostart(s.chk_autostart);
        let actual_autostart = autostart::is_autostart_enabled();
        let _ = with_state_mut(|g| g.chk_autostart = actual_autostart);
        invalidate(s.ctrl_chk_autostart);

        let method = match get_combo_sel(s.combo_method) {
            1 => InputMethod::Vni,
            2 => InputMethod::TelexVni,
            _ => InputMethod::Telex,
        };
        let icon_style = match get_combo_sel(s.combo_icon_style) {
            1 => IconStyle::Solid,
            2 => IconStyle::ClassicBadge,
            _ => IconStyle::Hollow,
        };
        let ui_theme = match get_combo_sel(s.combo_theme) {
            1 => ThemeMode::Light,
            2 => ThemeMode::Auto,
            _ => ThemeMode::Dark,
        };
        let excluded = read_listbox_items(s.list_exclude);

        let mut tray_hwnd = 0usize;
        let mut macro_count = 0usize;
        let mut saved_ok = false;

        if let Some(state_m) = global_state()
            && let Ok(mut st) = state_m.lock()
        {
            st.config.core.input_method = method;
            st.config.core.tone_style = if s.tone_new {
                ToneStyle::New
            } else {
                ToneStyle::Old
            };
            st.config.toggle_hotkey = if s.key_ctrl_shift {
                ToggleHotkey::CtrlShift
            } else {
                ToggleHotkey::AltZ
            };
            st.config.core.spell_check = s.chk_spellcheck;
            st.config.core.auto_restore_english = s.chk_english_restore;
            st.config.core.quick_consonants = s.chk_quick_consonants;
            st.config.fix_browser_autosuggest = s.chk_autosuggest_fix;
            st.config.esc_restore_raw = s.chk_esc_restore;
            st.config.smart_switch = s.chk_smart_switch;
            st.config.game_friendly_telex = s.chk_game_friendly;
            st.config.float_badge = if s.chk_float_badge {
                FloatBadgeMode::FullscreenOnly
            } else {
                FloatBadgeMode::Off
            };
            st.config.icon_style = icon_style;
            st.config.ui_theme = ui_theme;
            st.config.macro_enabled = s.chk_macro_enabled;
            st.config.macro_in_english = s.chk_macro_english;
            st.config.excluded_apps = excluded;

            let core_cfg = st.config.core;
            st.engine.set_config(core_cfg);
            let cfg_clone = st.config.clone();
            st.app_cache.refresh_excluded(&cfg_clone);
            st.reload_macros();
            macro_count = st.macros.len();
            saved_ok = st.config.save();
            tray_hwnd = st.tray_hwnd;
        }

        if tray_hwnd != 0 {
            // SAFETY: Async notification to update tray icon/tooltip immediately.
            unsafe {
                let _ = PostMessageW(tray_hwnd as HWND, WM_APP_UPDATE_TRAY, 0, 0);
            }
        }
        crate::float_badge::os::refresh_float_badge();

        set_text(s.lbl_macro_count, &format!("({macro_count} mục)"));
        if saved_ok && reg_res.is_ok() {
            set_text(s.lbl_status, "Đã lưu và áp dụng thành công.");
        } else if reg_res.is_err() {
            set_text(s.lbl_status, "Đã lưu cài đặt (lỗi ghi Registry).");
        } else {
            set_text(s.lbl_status, "Đã áp dụng (lỗi ghi config.ini).");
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

    fn handle_command(hwnd: HWND, id: usize, notify: usize) {
        if notify == CBN_SELCHANGE && id == IDC_COMBO_THEME {
            if let Some(s) = snapshot_state() {
                let mode = match get_combo_sel(s.combo_theme) {
                    1 => ThemeMode::Light,
                    2 => ThemeMode::Auto,
                    _ => ThemeMode::Dark,
                };
                apply_theme_resources(hwnd, mode);
            }
            return;
        }

        let Some(s) = snapshot_state() else {
            return;
        };

        match id {
            IDC_TAB_BASIC => apply_tab_visibility(TAB_BASIC),
            IDC_TAB_HOTKEY => apply_tab_visibility(TAB_HOTKEY),
            IDC_TAB_SYSTEM => apply_tab_visibility(TAB_SYSTEM),
            IDC_BTN_CLOSE => {
                // SAFETY: Hide settings window to tray without quitting app.
                unsafe {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
            }
            IDC_BTN_EXIT => {
                // SAFETY: Exits application message loop cleanly.
                unsafe {
                    PostQuitMessage(0);
                }
            }
            IDC_BTN_SAVE => apply_and_save(),
            IDC_BTN_RESET_DEFAULT => {
                let def = AppConfig::default();
                let macro_count = global_state()
                    .and_then(|m| m.lock().ok())
                    .map(|st| st.macros.len())
                    .unwrap_or(0);
                load_config_into_controls(hwnd, &def, macro_count, false);
                set_text(s.lbl_status, "Đã nạp thiết lập mặc định — nhấn Lưu để áp dụng.");
            }
            IDC_RADIO_TONE_NEW => {
                let _ = with_state_mut(|g| g.tone_new = true);
                invalidate(s.radio_tone_new);
                invalidate(s.radio_tone_old);
            }
            IDC_RADIO_TONE_OLD => {
                let _ = with_state_mut(|g| g.tone_new = false);
                invalidate(s.radio_tone_new);
                invalidate(s.radio_tone_old);
            }
            IDC_RADIO_KEY_CTRL_SHIFT => {
                let _ = with_state_mut(|g| g.key_ctrl_shift = true);
                invalidate(s.radio_key_ctrl_shift);
                invalidate(s.radio_key_alt_z);
            }
            IDC_RADIO_KEY_ALT_Z => {
                let _ = with_state_mut(|g| g.key_ctrl_shift = false);
                invalidate(s.radio_key_ctrl_shift);
                invalidate(s.radio_key_alt_z);
            }
            IDC_CHK_SPELLCHECK => {
                let _ = with_state_mut(|g| g.chk_spellcheck = !g.chk_spellcheck);
                invalidate(s.ctrl_chk_spellcheck);
            }
            IDC_CHK_ENGLISH_RESTORE => {
                let _ = with_state_mut(|g| g.chk_english_restore = !g.chk_english_restore);
                invalidate(s.ctrl_chk_english_restore);
            }
            IDC_CHK_AUTOSUGGEST_FIX => {
                let _ = with_state_mut(|g| g.chk_autosuggest_fix = !g.chk_autosuggest_fix);
                invalidate(s.ctrl_chk_autosuggest_fix);
            }
            IDC_CHK_QUICK_CONSONANTS => {
                let _ = with_state_mut(|g| g.chk_quick_consonants = !g.chk_quick_consonants);
                invalidate(s.ctrl_chk_quick_consonants);
            }
            IDC_CHK_ESC_RESTORE => {
                let _ = with_state_mut(|g| g.chk_esc_restore = !g.chk_esc_restore);
                invalidate(s.ctrl_chk_esc_restore);
            }
            IDC_CHK_SMART_SWITCH => {
                let _ = with_state_mut(|g| g.chk_smart_switch = !g.chk_smart_switch);
                invalidate(s.ctrl_chk_smart_switch);
            }
            IDC_CHK_MACRO_ENABLED => {
                let _ = with_state_mut(|g| g.chk_macro_enabled = !g.chk_macro_enabled);
                invalidate(s.ctrl_chk_macro_enabled);
            }
            IDC_CHK_MACRO_ENGLISH => {
                let _ = with_state_mut(|g| g.chk_macro_english = !g.chk_macro_english);
                invalidate(s.ctrl_chk_macro_english);
            }
            IDC_CHK_AUTOSTART => {
                let _ = with_state_mut(|g| g.chk_autostart = !g.chk_autostart);
                invalidate(s.ctrl_chk_autostart);
            }
            IDC_CHK_GAME_FRIENDLY => {
                let _ = with_state_mut(|g| g.chk_game_friendly = !g.chk_game_friendly);
                invalidate(s.ctrl_chk_game_friendly);
            }
            IDC_CHK_FLOAT_BADGE => {
                let _ = with_state_mut(|g| g.chk_float_badge = !g.chk_float_badge);
                invalidate(s.ctrl_chk_float_badge);
            }
            IDC_BTN_OPEN_MACROS => {
                let path = AppConfig::ensure_macros_file();
                open_in_notepad(&path);
            }
            IDC_BTN_OPEN_CONFIG => {
                if let Some(state_m) = global_state()
                    && let Ok(st) = state_m.lock()
                    && !AppConfig::config_path().exists()
                {
                    let _ = st.config.save();
                }
                let path = AppConfig::config_path();
                open_in_notepad(&path);
            }
            IDC_BTN_RELOAD_MACROS => {
                let mut count = 0usize;
                if let Some(state_m) = global_state()
                    && let Ok(mut st) = state_m.lock()
                {
                    st.reload_macros();
                    count = st.macros.len();
                }
                set_text(s.lbl_macro_count, &format!("({count} mục)"));
                set_text(s.lbl_status, &format!("Đã tải lại {count} mục gõ tắt."));
            }
            IDC_BTN_ADD_EXCLUDE => {
                let raw = get_text(s.edit_exclude);
                let exe = extract_exe_basename(&raw);
                if exe.is_empty() {
                    return;
                }
                let existing = read_listbox_items(s.list_exclude);
                if !existing.contains(&exe) {
                    let w = to_wide_null(&exe);
                    // SAFETY: Valid ListBox HWND and NUL-terminated UTF-16 string.
                    unsafe {
                        let _ = SendMessageW(s.list_exclude, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
                    }
                }
                set_text(s.edit_exclude, "");
            }
            IDC_BTN_DEL_EXCLUDE if s.list_exclude != 0 => {
                // SAFETY: Removes currently selected item if any.
                unsafe {
                    let sel = SendMessageW(s.list_exclude, LB_GETCURSEL, 0, 0);
                    if sel != LB_ERR && sel >= 0 {
                        let _ = SendMessageW(s.list_exclude, LB_DELETESTRING, sel as WPARAM, 0);
                    }
                }
            }
            IDC_BTN_OPEN_GITHUB => open_url_in_browser(GITHUB_URL),
            IDC_BTN_OPEN_WEBSITE => open_url_in_browser(WEBSITE_URL),
            _ => {}
        }
    }

    fn draw_round_box(
        hdc: HDC,
        rc: &RECT,
        fill_color: u32,
        border_color: u32,
        border_width: i32,
        radius: i32,
    ) {
        // SAFETY: All temporary GDI objects are restored and deleted before returning.
        unsafe {
            let brush = CreateSolidBrush(fill_color);
            let pen = if border_width > 0 {
                CreatePen(PS_SOLID, border_width, border_color)
            } else {
                GetStockObject(NULL_PEN)
            };
            let old_brush = SelectObject(hdc, brush);
            let old_pen = SelectObject(hdc, pen);
            let _ = RoundRect(hdc, rc.left, rc.top, rc.right, rc.bottom, radius, radius);
            let _ = SelectObject(hdc, old_brush);
            let _ = SelectObject(hdc, old_pen);
            if brush != 0 {
                let _ = DeleteObject(brush);
            }
            if border_width > 0 && pen != 0 {
                let _ = DeleteObject(pen);
            }
        }
    }

    fn draw_checkbox_item(dis: &DRAWITEMSTRUCT, s: &UiState, checked: bool) {
        let hdc = dis.hdc;
        let rc = dis.rc_item;
        let p = s.palette;
        let box_sz = scale_dpi(16, s.dpi);
        let top = rc.top + ((rc.bottom - rc.top - box_sz) / 2).max(0);
        let box_rc = RECT {
            left: rc.left,
            top,
            right: rc.left + box_sz,
            bottom: top + box_sz,
        };

        // SAFETY: Valid `DRAWITEMSTRUCT` HDC with all GDI objects restored/deleted.
        unsafe {
            let _ = FillRect(hdc, &rc, s.br_card);
            if checked {
                draw_round_box(hdc, &box_rc, p.accent, p.accent, 1, scale_dpi(6, s.dpi));
                let pen = CreatePen(PS_SOLID, scale_dpi(2, s.dpi).max(1), p.accent_text);
                let old_pen = SelectObject(hdc, pen);
                let x1 = box_rc.left + scale_dpi(4, s.dpi);
                let y1 = box_rc.top + scale_dpi(8, s.dpi);
                let x2 = box_rc.left + scale_dpi(7, s.dpi);
                let y2 = box_rc.top + scale_dpi(11, s.dpi);
                let x3 = box_rc.left + scale_dpi(12, s.dpi);
                let y3 = box_rc.top + scale_dpi(5, s.dpi);
                let _ = MoveToEx(hdc, x1, y1, core::ptr::null_mut());
                let _ = LineTo(hdc, x2, y2);
                let _ = LineTo(hdc, x3, y3);
                let _ = SelectObject(hdc, old_pen);
                if pen != 0 {
                    let _ = DeleteObject(pen);
                }
            } else {
                draw_round_box(
                    hdc,
                    &box_rc,
                    p.input_bg,
                    p.checkbox_border,
                    1,
                    scale_dpi(6, s.dpi),
                );
            }

            let text = get_text(dis.hwnd_item);
            let wide = to_wide_null(&text);
            let mut text_rc = RECT {
                left: box_rc.right + scale_dpi(8, s.dpi),
                top: rc.top,
                right: rc.right,
                bottom: rc.bottom,
            };
            let old_font = SelectObject(hdc, s.font);
            let _ = SetBkMode(hdc, TRANSPARENT_BK);
            let _ = SetTextColor(hdc, p.text_primary);
            let _ = DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            let _ = SelectObject(hdc, old_font);
        }
    }

    fn draw_radio_item(dis: &DRAWITEMSTRUCT, s: &UiState, checked: bool) {
        let hdc = dis.hdc;
        let rc = dis.rc_item;
        let p = s.palette;
        let sz = scale_dpi(16, s.dpi);
        let top = rc.top + ((rc.bottom - rc.top - sz) / 2).max(0);
        let left = rc.left;

        // SAFETY: Valid `DRAWITEMSTRUCT` HDC with all GDI objects restored/deleted.
        unsafe {
            let _ = FillRect(hdc, &rc, s.br_card);
            let outer_fill = if checked { p.accent } else { p.input_bg };
            let outer_border = if checked { p.accent } else { p.checkbox_border };
            let brush = CreateSolidBrush(outer_fill);
            let pen = CreatePen(PS_SOLID, 1, outer_border);
            let old_b = SelectObject(hdc, brush);
            let old_p = SelectObject(hdc, pen);
            let _ = Ellipse(hdc, left, top, left + sz, top + sz);
            let _ = SelectObject(hdc, old_b);
            let _ = SelectObject(hdc, old_p);
            if brush != 0 {
                let _ = DeleteObject(brush);
            }
            if pen != 0 {
                let _ = DeleteObject(pen);
            }

            if checked {
                let inset = scale_dpi(5, s.dpi);
                let dot_b = CreateSolidBrush(p.accent_text);
                let null_p = GetStockObject(NULL_PEN);
                let ob = SelectObject(hdc, dot_b);
                let op = SelectObject(hdc, null_p);
                let _ = Ellipse(
                    hdc,
                    left + inset,
                    top + inset,
                    left + sz - inset,
                    top + sz - inset,
                );
                let _ = SelectObject(hdc, ob);
                let _ = SelectObject(hdc, op);
                if dot_b != 0 {
                    let _ = DeleteObject(dot_b);
                }
            }

            let text = get_text(dis.hwnd_item);
            let wide = to_wide_null(&text);
            let mut text_rc = RECT {
                left: left + sz + scale_dpi(8, s.dpi),
                top: rc.top,
                right: rc.right,
                bottom: rc.bottom,
            };
            let old_font = SelectObject(hdc, s.font);
            let _ = SetBkMode(hdc, TRANSPARENT_BK);
            let _ = SetTextColor(hdc, p.text_primary);
            let _ = DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
            let _ = SelectObject(hdc, old_font);
        }
    }

    fn draw_tab_item(dis: &DRAWITEMSTRUCT, s: &UiState, active: bool) {
        let hdc = dis.hdc;
        let rc = dis.rc_item;
        let p = s.palette;

        // SAFETY: Valid `DRAWITEMSTRUCT` HDC with GDI objects restored/deleted.
        unsafe {
            let bg_br = if active { s.br_card } else { s.br_window };
            let _ = FillRect(hdc, &rc, bg_br);

            if active {
                let bar_h = scale_dpi(3, s.dpi).max(2);
                let bar_rc = RECT {
                    left: rc.left + scale_dpi(12, s.dpi),
                    top: rc.top,
                    right: rc.right - scale_dpi(12, s.dpi),
                    bottom: rc.top + bar_h,
                };
                let acc_br = CreateSolidBrush(p.accent);
                let _ = FillRect(hdc, &bar_rc, acc_br);
                if acc_br != 0 {
                    let _ = DeleteObject(acc_br);
                }
            }

            let text = get_text(dis.hwnd_item);
            let wide = to_wide_null(&text);
            let mut text_rc = rc;
            let old_font = SelectObject(hdc, if active { s.font_bold } else { s.font });
            let _ = SetBkMode(hdc, TRANSPARENT_BK);
            let _ = SetTextColor(hdc, if active { p.text_primary } else { p.text_secondary });
            let _ = DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            let _ = SelectObject(hdc, old_font);
        }
    }

    fn draw_button_item(
        dis: &DRAWITEMSTRUCT,
        s: &UiState,
        fill: u32,
        border: u32,
        text_color: u32,
        bold: bool,
        backdrop_br: HBRUSH,
    ) {
        let hdc = dis.hdc;
        let rc = dis.rc_item;
        // SAFETY: Valid `DRAWITEMSTRUCT` HDC with GDI objects restored/deleted.
        unsafe {
            let _ = FillRect(hdc, &rc, backdrop_br);
            draw_round_box(hdc, &rc, fill, border, 1, scale_dpi(10, s.dpi));

            let text = get_text(dis.hwnd_item);
            let wide = to_wide_null(&text);
            let mut text_rc = rc;
            let old_font = SelectObject(hdc, if bold { s.font_bold } else { s.font });
            let _ = SetBkMode(hdc, TRANSPARENT_BK);
            let _ = SetTextColor(hdc, text_color);
            let _ = DrawTextW(
                hdc,
                wide.as_ptr(),
                -1,
                &mut text_rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            let _ = SelectObject(hdc, old_font);
        }
    }

    fn handle_draw_item(dis: &DRAWITEMSTRUCT) {
        let Some(s) = snapshot_state() else {
            return;
        };
        let p = s.palette;
        let id = dis.ctl_id as usize;
        let pressed = (dis.item_state & ODS_SELECTED) != 0;

        match id {
            IDC_TAB_BASIC => draw_tab_item(dis, &s, s.active_tab == TAB_BASIC),
            IDC_TAB_HOTKEY => draw_tab_item(dis, &s, s.active_tab == TAB_HOTKEY),
            IDC_TAB_SYSTEM => draw_tab_item(dis, &s, s.active_tab == TAB_SYSTEM),
            IDC_BTN_CLOSE => draw_button_item(
                dis,
                &s,
                if pressed { p.accent_pressed } else { p.accent },
                if pressed { p.accent_pressed } else { p.accent },
                p.accent_text,
                true,
                s.br_window,
            ),
            IDC_BTN_EXIT => draw_button_item(
                dis,
                &s,
                if pressed { p.danger_pressed_bg } else { p.danger_bg },
                p.danger_border,
                p.danger_text,
                true,
                s.br_window,
            ),
            IDC_BTN_SAVE | IDC_BTN_RESET_DEFAULT => draw_button_item(
                dis,
                &s,
                if pressed { p.btn_pressed_bg } else { p.btn_bg },
                p.btn_border,
                p.text_primary,
                id == IDC_BTN_SAVE,
                s.br_window,
            ),
            IDC_BTN_OPEN_MACROS | IDC_BTN_RELOAD_MACROS | IDC_BTN_OPEN_CONFIG
            | IDC_BTN_ADD_EXCLUDE | IDC_BTN_DEL_EXCLUDE => draw_button_item(
                dis,
                &s,
                if pressed { p.btn_pressed_bg } else { p.btn_bg },
                p.btn_border,
                p.text_primary,
                false,
                s.br_card,
            ),
            IDC_RADIO_TONE_NEW => draw_radio_item(dis, &s, s.tone_new),
            IDC_RADIO_TONE_OLD => draw_radio_item(dis, &s, !s.tone_new),
            IDC_RADIO_KEY_CTRL_SHIFT => draw_radio_item(dis, &s, s.key_ctrl_shift),
            IDC_RADIO_KEY_ALT_Z => draw_radio_item(dis, &s, !s.key_ctrl_shift),
            IDC_CHK_SPELLCHECK => draw_checkbox_item(dis, &s, s.chk_spellcheck),
            IDC_CHK_ENGLISH_RESTORE => draw_checkbox_item(dis, &s, s.chk_english_restore),
            IDC_CHK_AUTOSUGGEST_FIX => draw_checkbox_item(dis, &s, s.chk_autosuggest_fix),
            IDC_CHK_QUICK_CONSONANTS => draw_checkbox_item(dis, &s, s.chk_quick_consonants),
            IDC_CHK_ESC_RESTORE => draw_checkbox_item(dis, &s, s.chk_esc_restore),
            IDC_CHK_SMART_SWITCH => draw_checkbox_item(dis, &s, s.chk_smart_switch),
            IDC_CHK_MACRO_ENABLED => draw_checkbox_item(dis, &s, s.chk_macro_enabled),
            IDC_CHK_MACRO_ENGLISH => draw_checkbox_item(dis, &s, s.chk_macro_english),
            IDC_CHK_AUTOSTART => draw_checkbox_item(dis, &s, s.chk_autostart),
            IDC_CHK_GAME_FRIENDLY => draw_checkbox_item(dis, &s, s.chk_game_friendly),
            IDC_CHK_FLOAT_BADGE => draw_checkbox_item(dis, &s, s.chk_float_badge),
            _ => {}
        }
    }

    fn paint_window(hwnd: HWND) {
        let Some(s) = snapshot_state() else {
            return;
        };
        let p = s.palette;
        let dpi = s.dpi;

        // SAFETY: Valid `BeginPaint` / `EndPaint` scope with all GDI objects cleaned up.
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if hdc != 0 {
                let mut client = RECT::default();
                let _ = GetClientRect(hwnd, &mut client);
                let _ = FillRect(hdc, &client, s.br_window);

                let rad = scale_dpi(12, dpi);
                let hdr_rc = RECT {
                    left: scale_dpi(16, dpi),
                    top: scale_dpi(14, dpi),
                    right: scale_dpi(412, dpi),
                    bottom: scale_dpi(110, dpi),
                };
                draw_round_box(hdc, &hdr_rc, p.card_bg, p.card_border, 1, rad);

                let body_rc = RECT {
                    left: scale_dpi(16, dpi),
                    top: scale_dpi(154, dpi),
                    right: scale_dpi(524, dpi),
                    bottom: scale_dpi(434, dpi),
                };
                draw_round_box(hdc, &body_rc, p.card_bg, p.card_border, 1, rad);

                let div_pen = CreatePen(PS_SOLID, 1, p.divider);
                let old_pen = SelectObject(hdc, div_pen);
                let x_l = scale_dpi(32, dpi);
                let x_r = scale_dpi(508, dpi);
                match s.active_tab {
                    TAB_BASIC => {
                        let y = scale_dpi(282, dpi);
                        let _ = MoveToEx(hdc, x_l, y, core::ptr::null_mut());
                        let _ = LineTo(hdc, x_r, y);
                    }
                    TAB_HOTKEY => {
                        let y1 = scale_dpi(236, dpi);
                        let y2 = scale_dpi(368, dpi);
                        let _ = MoveToEx(hdc, x_l, y1, core::ptr::null_mut());
                        let _ = LineTo(hdc, x_r, y1);
                        let _ = MoveToEx(hdc, x_l, y2, core::ptr::null_mut());
                        let _ = LineTo(hdc, x_r, y2);
                    }
                    TAB_SYSTEM => {
                        let y = scale_dpi(266, dpi);
                        let _ = MoveToEx(hdc, x_l, y, core::ptr::null_mut());
                        let _ = LineTo(hdc, x_r, y);
                    }
                    _ => {}
                }
                let _ = SelectObject(hdc, old_pen);
                if div_pen != 0 {
                    let _ = DeleteObject(div_pen);
                }
            }
            let _ = EndPaint(hwnd, &ps);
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
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint_window(hwnd);
                0
            }
            WM_DRAWITEM => {
                if l_param != 0 {
                    // SAFETY: Win32 passes a valid `DRAWITEMSTRUCT*` for `WM_DRAWITEM`.
                    let dis = unsafe { &*(l_param as *const DRAWITEMSTRUCT) };
                    handle_draw_item(dis);
                }
                1
            }
            WM_CTLCOLORSTATIC => {
                let hdc = w_param as HDC;
                let ctrl = l_param as HWND;
                if let Some(s) = snapshot_state() {
                    let p = s.palette;
                    let is_link = ctrl == s.link_github || ctrl == s.link_website;
                    let is_footer = is_link || ctrl == s.lbl_by_fadex || ctrl == s.lbl_status;
                    let is_secondary = ctrl == s.lbl_by_fadex
                        || ctrl == s.lbl_status
                        || ctrl == s.lbl_macro_count
                        || ctrl == s.lbl_tab1_esc_desc
                        || ctrl == s.lbl_tab1_f9_desc
                        || ctrl == s.lbl_tab1_tray_desc;
                    // SAFETY: Configures colors for static label HDC and returns window-owned brush.
                    unsafe {
                        let _ = SetBkMode(hdc, TRANSPARENT_BK);
                        let color = if is_link {
                            p.link_text
                        } else if is_secondary {
                            p.text_secondary
                        } else {
                            p.text_primary
                        };
                        let _ = SetTextColor(hdc, color);
                    }
                    return if is_footer { s.br_window } else { s.br_card };
                }
                unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
                let hdc = w_param as HDC;
                if let Some(s) = snapshot_state() {
                    // SAFETY: Configures colors for edit/listbox HDC and returns window-owned brush.
                    unsafe {
                        let _ = SetTextColor(hdc, s.palette.text_primary);
                        let _ = SetBkColor(hdc, s.palette.input_bg);
                    }
                    return s.br_input;
                }
                unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
            }
            WM_CTLCOLORBTN | WM_CTLCOLORDLG => {
                if let Some(s) = snapshot_state() {
                    return s.br_card;
                }
                unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
            }
            WM_SETCURSOR => {
                let target = w_param as HWND;
                if let Some(s) = snapshot_state()
                    && (target == s.link_github || target == s.link_website)
                {
                    // SAFETY: Standard system hand cursor over clickable links.
                    unsafe {
                        let hand = LoadCursorW(0, IDC_HAND as *const u16);
                        if hand != 0 {
                            let _ = SetCursor(hand);
                            return 1;
                        }
                    }
                }
                unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
            }
            WM_SETTINGCHANGE => {
                if let Some(s) = snapshot_state()
                    && s.theme_mode == ThemeMode::Auto
                {
                    apply_theme_resources(hwnd, ThemeMode::Auto);
                }
                0
            }
            WM_COMMAND => {
                let id = w_param & 0xFFFF;
                let notify = (w_param >> 16) & 0xFFFF;
                handle_command(hwnd, id, notify);
                0
            }
            WM_CLOSE => {
                // Hide window back to tray instead of exiting the application.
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
