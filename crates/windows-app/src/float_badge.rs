//! Topmost, click-through floating V/E badge overlay for fullscreen apps/games.

#![allow(dead_code)]

/// Returns `true` if a window rectangle covers the primary screen (within 2px tolerance).
#[inline]
pub const fn is_rect_fullscreen(
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    screen_w: i32,
    screen_h: i32,
) -> bool {
    screen_w > 0
        && screen_h > 0
        && left <= 2
        && top <= 2
        && right >= screen_w - 2
        && bottom >= screen_h - 2
}

#[cfg(windows)]
pub mod os {
    use core::sync::atomic::{AtomicIsize, Ordering};

    use super::is_rect_fullscreen;
    use crate::config::FloatBadgeMode;
    use crate::hook::global_state;
    use crate::settings_ui::scale_dpi;
    use crate::win32::os::*;
    use crate::win32::*;

    const BADGE_CLASS_NAME: &str = "VietKeyRSFloatBadge";
    const BADGE_TIMER_ID: usize = 1;
    const BADGE_SIZE_96: i32 = 28;
    const BADGE_MARGIN_96: i32 = 16;

    static BADGE_HWND: AtomicIsize = AtomicIsize::new(0);

    pub fn create_float_badge() -> HWND {
        let existing = BADGE_HWND.load(Ordering::Acquire);
        if existing != 0 {
            return existing;
        }

        let class_wide = to_wide_null(BADGE_CLASS_NAME);
        let title_wide = to_wide_null("VietKey by FadeX Badge");

        // SAFETY: Registers a lightweight layered, click-through, non-activating popup window.
        unsafe {
            let hinst = GetModuleHandleW(core::ptr::null());
            let wc = WNDCLASSEXW {
                cb_size: core::mem::size_of::<WNDCLASSEXW>() as UINT,
                style: 0,
                lpfn_wnd_proc: Some(badge_wnd_proc),
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: hinst,
                h_icon: 0,
                h_cursor: 0,
                hbr_background: 0,
                lpsz_menu_name: core::ptr::null(),
                lpsz_class_name: class_wide.as_ptr(),
                h_icon_sm: 0,
            };
            let _ = RegisterClassExW(&wc);

            let ex_style = WS_EX_TOPMOST
                | WS_EX_TOOLWINDOW
                | WS_EX_NOACTIVATE
                | WS_EX_LAYERED
                | WS_EX_TRANSPARENT;

            let hwnd = CreateWindowExW(
                ex_style,
                class_wide.as_ptr(),
                title_wide.as_ptr(),
                WS_POPUP,
                0,
                0,
                BADGE_SIZE_96,
                BADGE_SIZE_96,
                0,
                0,
                hinst,
                core::ptr::null_mut(),
            );
            if hwnd == 0 {
                return 0;
            }

            let _ = SetLayeredWindowAttributes(hwnd, 0, 225, LWA_ALPHA);
            let _ = SetTimer(hwnd, BADGE_TIMER_ID, 500, core::ptr::null());
            BADGE_HWND.store(hwnd, Ordering::Release);
            update_visibility(hwnd);
            hwnd
        }
    }

    pub fn destroy_float_badge() {
        let hwnd = BADGE_HWND.swap(0, Ordering::AcqRel);
        if hwnd != 0 {
            // SAFETY: Valid overlay window owned by this thread.
            unsafe {
                let _ = KillTimer(hwnd, BADGE_TIMER_ID);
                let _ = DestroyWindow(hwnd);
            }
        }
    }

    pub fn refresh_float_badge() {
        let hwnd = BADGE_HWND.load(Ordering::Acquire);
        if hwnd != 0 {
            update_visibility(hwnd);
            // SAFETY: Requests repaint to reflect current V/E state.
            unsafe {
                let _ = InvalidateRect(hwnd, core::ptr::null(), 1);
            }
        }
    }

    fn update_visibility(hwnd: HWND) {
        let mode = match global_state() {
            Some(m) => match m.try_lock() {
                Ok(s) => s.config.float_badge,
                Err(_) => return,
            },
            None => FloatBadgeMode::Off,
        };

        let should_show = match mode {
            FloatBadgeMode::Off => false,
            FloatBadgeMode::AlwaysOn => true,
            FloatBadgeMode::FullscreenOnly => is_foreground_fullscreen(),
        };

        // SAFETY: Repositions/shows or hides the non-activating overlay cleanly.
        unsafe {
            if should_show {
                let dpi = {
                    let d = GetDpiForWindow(hwnd);
                    if d == 0 { 96 } else { d }
                };
                let size = scale_dpi(BADGE_SIZE_96, dpi);
                let margin = scale_dpi(BADGE_MARGIN_96, dpi);
                let screen_w = GetSystemMetrics(SM_CXSCREEN);
                let x = (screen_w - size - margin).max(0);
                let y = margin;
                let _ = SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    size,
                    size,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                let _ = InvalidateRect(hwnd, core::ptr::null(), 1);
            } else {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
    }

    fn is_foreground_fullscreen() -> bool {
        // SAFETY: Compares foreground window rect with primary display dimensions.
        unsafe {
            let fg = GetForegroundWindow();
            if fg == 0 || fg == BADGE_HWND.load(Ordering::Acquire) {
                return false;
            }
            let mut rc = RECT::default();
            if GetWindowRect(fg, &mut rc) == 0 {
                return false;
            }
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            is_rect_fullscreen(rc.left, rc.top, rc.right, rc.bottom, sw, sh)
        }
    }

    unsafe extern "system" fn badge_wnd_proc(
        hwnd: HWND,
        msg: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_TIMER => {
                update_visibility(hwnd);
                0
            }
            WM_PAINT => {
                let (enabled, icon_style) = match global_state() {
                    Some(m) => match m.try_lock() {
                        Ok(s) => (s.config.core.enabled, s.config.icon_style),
                        Err(_) => (true, crate::config::IconStyle::Auto),
                    },
                    None => (true, crate::config::IconStyle::Auto),
                };
                // Win32 COLORREF is 0x00BBGGRR.
                let (bg_color, fg_color): (DWORD, DWORD) = match icon_style {
                    crate::config::IconStyle::ClassicBadge => {
                        let bg = if enabled { 0x0020_2DD9 } else { 0x00EB_6325 };
                        (bg, 0x00FF_FFFF)
                    }
                    crate::config::IconStyle::LightText => (0x001E_1E1E, 0x00FF_FFFF),
                    crate::config::IconStyle::Auto => {
                        if crate::tray::is_system_light_theme() {
                            (0x00F2_F2F2, 0x0011_1111)
                        } else {
                            (0x001E_1E1E, 0x00FF_FFFF)
                        }
                    }
                };
                let glyph = if enabled { "V" } else { "E" };
                let glyph_w = to_wide_null(glyph);

                // SAFETY: Valid `BeginPaint` / `EndPaint` scope with all GDI objects restored/deleted.
                unsafe {
                    let mut ps = PAINTSTRUCT::default();
                    let hdc = BeginPaint(hwnd, &mut ps);
                    if hdc != 0 {
                        let mut rc = RECT::default();
                        let _ = GetWindowRect(hwnd, &mut rc);
                        let w = (rc.right - rc.left).max(1);
                        let h = (rc.bottom - rc.top).max(1);

                        let brush = CreateSolidBrush(bg_color);
                        let pen = CreatePen(PS_SOLID, 1, bg_color);
                        let old_brush = SelectObject(hdc, brush);
                        let old_pen = SelectObject(hdc, pen);
                        let _ = RoundRect(hdc, 0, 0, w, h, 8, 8);
                        let _ = SelectObject(hdc, old_brush);
                        let _ = SelectObject(hdc, old_pen);
                        if brush != 0 {
                            let _ = DeleteObject(brush);
                        }
                        if pen != 0 {
                            let _ = DeleteObject(pen);
                        }

                        let face = to_wide_null("Segoe UI");
                        let font = CreateFontW(
                            -((h * 64) / 100),
                            0,
                            0,
                            0,
                            FW_SEMIBOLD,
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
                        let old_font = if font != 0 {
                            SelectObject(hdc, font)
                        } else {
                            0
                        };

                        let _ = SetBkMode(hdc, TRANSPARENT_BK);
                        let _ = SetTextColor(hdc, fg_color);
                        let mut text_rc = RECT {
                            left: 0,
                            top: 0,
                            right: w,
                            bottom: h,
                        };
                        let _ = DrawTextW(
                            hdc,
                            glyph_w.as_ptr(),
                            1,
                            &mut text_rc,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
                        );
                        if font != 0 {
                            let _ = SelectObject(hdc, old_font);
                            let _ = DeleteObject(font);
                        }
                    }
                    let _ = EndPaint(hwnd, &ps);
                }
                0
            }
            WM_DESTROY => {
                BADGE_HWND.store(0, Ordering::Release);
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }
}
