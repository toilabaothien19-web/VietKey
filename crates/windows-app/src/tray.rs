//! System tray icon generator (minimalist hollow/solid SDF `V`/`E` + classic badge)
//! and Win32 tray menu with automatic Windows Taskbar Light/Dark theme detection.

#![allow(dead_code)]

use crate::config::IconStyle;
use crate::win32::WM_APP;

pub const ICON_SIZE: usize = 32;
pub const WM_APP_TRAY: u32 = WM_APP + 1;
pub const WM_APP_UPDATE_TRAY: u32 = WM_APP + 2;

pub const IDM_TOGGLE_ENABLED: usize = 1001;
pub const IDM_MODE_TELEX: usize = 1002;
pub const IDM_MODE_VNI: usize = 1003;
pub const IDM_MODE_TELEX_VNI: usize = 1014;
pub const IDM_TONE_NEW: usize = 1004;
pub const IDM_TONE_OLD: usize = 1005;
pub const IDM_TOGGLE_SPELLCHECK: usize = 1006;
pub const IDM_TOGGLE_ENGLISH_RESTORE: usize = 1007;
pub const IDM_TOGGLE_AUTOSUGGEST_FIX: usize = 1008;
pub const IDM_TOGGLE_EXCLUDE_LAST_APP: usize = 1009;
pub const IDM_TOGGLE_MACRO: usize = 1010;
pub const IDM_TOGGLE_MACRO_ENGLISH: usize = 1011;
pub const IDM_RELOAD_MACROS: usize = 1012;
pub const IDM_TOGGLE_AUTOSTART: usize = 1013;
pub const IDM_OPEN_SETTINGS: usize = 1020;
pub const IDM_CLIP_UPPER: usize = 1030;
pub const IDM_CLIP_LOWER: usize = 1031;
pub const IDM_CLIP_SENTENCE: usize = 1032;
pub const IDM_CLIP_STRIP: usize = 1033;
pub const IDM_CLIP_RECOVER: usize = 1034;
pub const IDM_EXIT: usize = 1099;

/// Bold balanced uppercase `'V'` polygon vertices in normalized `[0, 1]` space.
const V_VERTS: [(f32, f32); 7] = [
    (0.09, 0.12),
    (0.29, 0.12),
    (0.50, 0.62),
    (0.71, 0.12),
    (0.91, 0.12),
    (0.61, 0.88),
    (0.39, 0.88),
];

/// Bold balanced uppercase `'E'` polygon vertices in normalized `[0, 1]` space.
const E_VERTS: [(f32, f32); 12] = [
    (0.16, 0.10),
    (0.84, 0.10),
    (0.84, 0.29),
    (0.37, 0.29),
    (0.37, 0.41),
    (0.75, 0.41),
    (0.75, 0.59),
    (0.37, 0.59),
    (0.37, 0.71),
    (0.84, 0.71),
    (0.84, 0.90),
    (0.16, 0.90),
];

/// Builds the System Tray tooltip string (always well within Win32's 128 UTF-16 char limit).
pub fn format_tray_tooltip(
    enabled: bool,
    method: vietkey_core::InputMethod,
    tone_style: vietkey_core::ToneStyle,
) -> String {
    let mode_label = match method {
        vietkey_core::InputMethod::Telex => "Telex",
        vietkey_core::InputMethod::Vni => "VNI",
        vietkey_core::InputMethod::TelexVni => "Telex+VNI",
    };
    let tone_label = match tone_style {
        vietkey_core::ToneStyle::New => "Mới",
        vietkey_core::ToneStyle::Old => "Cũ",
    };
    if enabled {
        format!(
            "{} [V] - {mode_label} ({tone_label})",
            crate::settings_ui::APP_NAME
        )
    } else {
        format!(
            "{} [E] - Tiếng Anh ({mode_label})",
            crate::settings_ui::APP_NAME
        )
    }
}

/// Renders a crisp 32x32 BGRA icon using the default minimalist hollow style
/// (transparent background, pure white outlined `'V'` or `'E'`).
pub fn render_badge_icon_bgra(letter: char) -> [u8; ICON_SIZE * ICON_SIZE * 4] {
    let vec = render_icon_bgra(letter, IconStyle::Hollow, false, ICON_SIZE);
    let mut out = [0u8; ICON_SIZE * ICON_SIZE * 4];
    let n = out.len().min(vec.len());
    out[..n].copy_from_slice(&vec[..n]);
    out
}

/// Renders an anti-aliased `size x size` BGRA icon (premultiplied alpha) using 4x4 supersampling
/// over exact polygon SDF geometry so both `16x16` and `32x32` look razor-sharp.
pub fn render_icon_bgra(
    letter: char,
    style: IconStyle,
    light_taskbar: bool,
    size: usize,
) -> Vec<u8> {
    let mut buf = vec![0u8; size * size * 4];
    if size == 0 {
        return buf;
    }

    let is_v = letter.eq_ignore_ascii_case(&'V');
    let use_badge = style == IconStyle::ClassicBadge;
    let use_hollow = style == IconStyle::Hollow;
    let use_dark_text = !use_badge && light_taskbar;

    // Foreground color (B, G, R)
    let (fg_b, fg_g, fg_r) = if use_dark_text {
        (17u8, 17u8, 17u8) // #111111 for light Taskbar
    } else {
        (255u8, 255u8, 255u8) // #FFFFFF pure white for dark Taskbar / classic badge
    };

    // Classic badge background color (B, G, R): Red #D92D20 (V), Blue #2563EB (E).
    let (bg_b, bg_g, bg_r) = if is_v { (32u8, 45u8, 217u8) } else { (235u8, 99u8, 37u8) };

    let verts: &[(f32, f32)] = if is_v { &V_VERTS } else { &E_VERTS };
    let stroke_width = (1.55 / size as f32).clamp(0.048, 0.068);

    const SAMPLES: usize = 4;
    let inv_size = 1.0 / size as f32;
    let inv_samples = 1.0 / (SAMPLES * SAMPLES) as f32;

    for y in 0..size {
        for x in 0..size {
            let mut fg_cov = 0.0f32;
            let mut bg_cov = 0.0f32;

            for sy in 0..SAMPLES {
                for sx in 0..SAMPLES {
                    let u = (x as f32 + (sx as f32 + 0.5) / SAMPLES as f32) * inv_size;
                    let v = (y as f32 + (sy as f32 + 0.5) / SAMPLES as f32) * inv_size;

                    let (gu, gv) = if use_badge {
                        // Slightly inset glyph when framed inside the rounded square badge.
                        ((u - 0.5) / 0.72 + 0.5, (v - 0.5) / 0.72 + 0.5)
                    } else {
                        (u, v)
                    };
                    let sd = polygon_sdf(gu, gv, verts);
                    let inside_glyph = if use_hollow {
                        sd <= 0.0 && sd >= -stroke_width
                    } else {
                        sd <= 0.0
                    };

                    if inside_glyph {
                        fg_cov += 1.0;
                    }
                    if use_badge && is_point_in_rounded_square(u, v) {
                        bg_cov += 1.0;
                    }
                }
            }

            fg_cov *= inv_samples;
            bg_cov *= inv_samples;

            let idx = (y * size + x) * 4;
            if use_badge {
                if bg_cov > 0.0 {
                    let out_a = bg_cov.clamp(0.0, 1.0);
                    let t = (fg_cov / bg_cov).clamp(0.0, 1.0);
                    let r = bg_r as f32 * (1.0 - t) + fg_r as f32 * t;
                    let g = bg_g as f32 * (1.0 - t) + fg_g as f32 * t;
                    let b = bg_b as f32 * (1.0 - t) + fg_b as f32 * t;
                    // Premultiply RGB by alpha for clean Win32 CreateIconIndirect blending.
                    buf[idx] = (b * out_a).round() as u8;
                    buf[idx + 1] = (g * out_a).round() as u8;
                    buf[idx + 2] = (r * out_a).round() as u8;
                    buf[idx + 3] = (out_a * 255.0).round() as u8;
                }
            } else if fg_cov > 0.0 {
                let out_a = fg_cov.clamp(0.0, 1.0);
                // Transparent background (alpha = 0 outside glyph), premultiplied glyph color.
                buf[idx] = (fg_b as f32 * out_a).round() as u8;
                buf[idx + 1] = (fg_g as f32 * out_a).round() as u8;
                buf[idx + 2] = (fg_r as f32 * out_a).round() as u8;
                buf[idx + 3] = (out_a * 255.0).round() as u8;
            }
        }
    }

    buf
}

/// Exact 2D signed distance to a closed polygon (`< 0` inside, `> 0` outside).
/// Zero heap allocations and safe against division by zero.
fn polygon_sdf(px: f32, py: f32, verts: &[(f32, f32)]) -> f32 {
    if verts.is_empty() {
        return f32::INFINITY;
    }
    let mut min_dist_sq = f32::INFINITY;
    let mut inside = false;
    let mut j = verts.len() - 1;

    for (i, &(ax, ay)) in verts.iter().enumerate() {
        let (bx, by) = verts[j];
        let ex = bx - ax;
        let ey = by - ay;
        let wx = px - ax;
        let wy = py - ay;
        let e_len_sq = ex * ex + ey * ey;
        let t = if e_len_sq <= f32::EPSILON {
            0.0
        } else {
            ((wx * ex + wy * ey) / e_len_sq).clamp(0.0, 1.0)
        };
        let dx = wx - ex * t;
        let dy = wy - ey * t;
        let d_sq = dx * dx + dy * dy;
        if d_sq < min_dist_sq {
            min_dist_sq = d_sq;
        }
        // Strict inequality guarantees `by != ay` when dividing.
        if (ay > py) != (by > py) {
            let x_cross = ax + (py - ay) * ex / ey;
            if px < x_cross {
                inside = !inside;
            }
        }
        j = i;
    }

    let dist = min_dist_sq.sqrt();
    if inside { -dist } else { dist }
}

fn is_point_in_rounded_square(u: f32, v: f32) -> bool {
    let half = 0.44f32;
    let radius = 0.18f32;
    let px = (u - 0.5).abs() - (half - radius);
    let py = (v - 0.5).abs() - (half - radius);
    let outside = (px.max(0.0).powi(2) + py.max(0.0).powi(2)).sqrt();
    let inside = px.max(py).min(0.0);
    outside + inside <= radius
}

#[cfg(windows)]
fn read_personalize_dword(value_name: &str) -> bool {
    use crate::win32::os::{DWORD, HKEY, RegCloseKey, RegOpenKeyExW, RegQueryValueExW};
    use crate::win32::{ERROR_SUCCESS, HKEY_CURRENT_USER, KEY_QUERY_VALUE, REG_DWORD, to_wide_null};

    let subkey = to_wide_null(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    let value_w = to_wide_null(value_name);

    // SAFETY: Valid NUL-terminated UTF-16 slices and properly closed registry handle.
    unsafe {
        let mut hkey: HKEY = 0;
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_QUERY_VALUE,
            &mut hkey,
        ) != ERROR_SUCCESS
            || hkey == 0
        {
            return false;
        }
        let mut val_type: DWORD = 0;
        let mut data: DWORD = 0;
        let mut size = core::mem::size_of::<DWORD>() as DWORD;
        let qrc = RegQueryValueExW(
            hkey,
            value_w.as_ptr(),
            core::ptr::null_mut(),
            &mut val_type,
            (&mut data as *mut DWORD) as *mut u8,
            &mut size,
        );
        let _ = RegCloseKey(hkey);
        qrc == ERROR_SUCCESS && val_type == REG_DWORD && data == 1
    }
}

/// Detects whether Windows Taskbar uses a light theme (`SystemUsesLightTheme == 1`).
#[cfg(windows)]
pub fn is_system_light_theme() -> bool {
    read_personalize_dword("SystemUsesLightTheme")
}

#[cfg(not(windows))]
pub fn is_system_light_theme() -> bool {
    false
}

/// Detects whether Windows apps use a light theme (`AppsUseLightTheme == 1`).
#[cfg(windows)]
pub fn is_apps_light_theme() -> bool {
    read_personalize_dword("AppsUseLightTheme")
}

#[cfg(not(windows))]
pub fn is_apps_light_theme() -> bool {
    false
}

// -----------------------------------------------------------------------------
// Win32 System Tray Implementation
// -----------------------------------------------------------------------------

#[cfg(windows)]
pub mod os {
    use core::ffi::c_void;
    use std::sync::{Mutex, OnceLock};
    use vietkey_core::{InputMethod, ToneStyle};

    use super::*;
    use crate::config::IconStyle;
    use crate::hook::global_state;
    use crate::win32::os::*;
    use crate::win32::*;

    const TRAY_ICON_ID: u32 = 1;
    const TRAY_CLASS_NAME: &str = "VietKeyRSTrayWindow";

    struct TrayIcons {
        icon_v: HICON,
        icon_e: HICON,
        style: IconStyle,
        light_taskbar: bool,
    }

    static TRAY_STATE: OnceLock<Mutex<TrayIcons>> = OnceLock::new();

    /// Creates the hidden tray owner window, registers the tray icon, and stores `hwnd`.
    pub fn create_tray() -> Result<HWND, u32> {
        let class_wide = to_wide_null(TRAY_CLASS_NAME);
        let title_wide = to_wide_null(crate::settings_ui::APP_NAME);

        // SAFETY: All pointers remain valid for the duration of the Win32 calls.
        unsafe {
            let hinst = GetModuleHandleW(core::ptr::null());
            let wc = WNDCLASSEXW {
                cb_size: core::mem::size_of::<WNDCLASSEXW>() as UINT,
                style: 0,
                lpfn_wnd_proc: Some(tray_wnd_proc),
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

            let hwnd = CreateWindowExW(
                0,
                class_wide.as_ptr(),
                title_wide.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                0,
                hinst,
                core::ptr::null_mut(),
            );
            if hwnd == 0 {
                return Err(GetLastError());
            }

            let init_style = global_state()
                .and_then(|m| m.lock().ok())
                .map(|s| s.config.icon_style)
                .unwrap_or_default();
            let light_taskbar = is_system_light_theme();
            let icon_v = create_hicon_from_bgra(
                &render_icon_bgra('V', init_style, light_taskbar, ICON_SIZE),
                ICON_SIZE,
            );
            let icon_e = create_hicon_from_bgra(
                &render_icon_bgra('E', init_style, light_taskbar, ICON_SIZE),
                ICON_SIZE,
            );
            let _ = TRAY_STATE.set(Mutex::new(TrayIcons {
                icon_v,
                icon_e,
                style: init_style,
                light_taskbar,
            }));

            if let Some(mutex) = global_state()
                && let Ok(mut state) = mutex.lock()
            {
                state.tray_hwnd = hwnd as usize;
            }

            add_or_update_tray_icon(hwnd, true);
            Ok(hwnd)
        }
    }

    pub fn destroy_tray(hwnd: HWND) {
        if hwnd != 0 {
            let mut nid = NOTIFYICONDATAW {
                h_wnd: hwnd,
                u_id: TRAY_ICON_ID,
                ..Default::default()
            };
            nid.cb_size = core::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
            // SAFETY: Valid `NOTIFYICONDATAW` referencing our tray window.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
                let _ = DestroyWindow(hwnd);
            }
        }
        crate::float_badge::os::destroy_float_badge();
        crate::settings_ui::os::destroy_settings_window();
        if let Some(mutex) = TRAY_STATE.get()
            && let Ok(mut icons) = mutex.lock()
        {
            // SAFETY: Icons were created via `CreateIconIndirect` and destroyed at most once.
            unsafe {
                if icons.icon_v != 0 {
                    let _ = DestroyIcon(icons.icon_v);
                    icons.icon_v = 0;
                }
                if icons.icon_e != 0 {
                    let _ = DestroyIcon(icons.icon_e);
                    icons.icon_e = 0;
                }
            }
        }
    }

    /// Shows a non-intrusive system tray balloon notification.
    pub fn show_balloon(hwnd: HWND, title: &str, message: &str, is_warning: bool) {
        if hwnd == 0 {
            return;
        }
        let mut nid = NOTIFYICONDATAW {
            h_wnd: hwnd,
            u_id: TRAY_ICON_ID,
            u_flags: NIF_INFO,
            dw_info_flags: if is_warning { NIIF_WARNING } else { NIIF_INFO },
            u_timeout_or_version: 5000,
            ..Default::default()
        };
        nid.cb_size = core::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
        write_wide_fixed(&mut nid.sz_info_title, title);
        write_wide_fixed(&mut nid.sz_info, message);
        // SAFETY: Valid `NOTIFYICONDATAW` referencing our tray window.
        unsafe {
            let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    pub(crate) fn create_hicon_from_bgra(pixels: &[u8], size: usize) -> HICON {
        let bmi = BITMAPINFO {
            bmi_header: BITMAPINFOHEADER {
                bi_size: core::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                bi_width: size as i32,
                // Negative height indicates top-down DIB.
                bi_height: -(size as i32),
                bi_planes: 1,
                bi_bit_count: 32,
                bi_compression: BI_RGB,
                bi_size_image: pixels.len() as DWORD,
                bi_x_pels_per_meter: 0,
                bi_y_pels_per_meter: 0,
                bi_clr_used: 0,
                bi_clr_important: 0,
            },
            bmi_colors: [RGBQUAD::default()],
        };

        // SAFETY: `CreateDIBSection` allocates a `size * size * 4` pixel buffer owned by `hbm_color`;
        // both temporary GDI bitmaps are deleted after `CreateIconIndirect` clones them.
        unsafe {
            let mut bits: *mut c_void = core::ptr::null_mut();
            let hbm_color = CreateDIBSection(0, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
            if hbm_color == 0 || bits.is_null() {
                if hbm_color != 0 {
                    let _ = DeleteObject(hbm_color);
                }
                return 0;
            }
            core::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u8, pixels.len());

            // 1-bpp AND mask (DWORD-aligned row stride per Win32 spec).
            let mask_stride = size.div_ceil(32) * 4;
            let mask = vec![0u8; mask_stride * size];
            let hbm_mask = CreateBitmap(
                size as i32,
                size as i32,
                1,
                1,
                mask.as_ptr() as *const c_void,
            );
            let info = ICONINFO {
                f_icon: 1,
                x_hotspot: 0,
                y_hotspot: 0,
                hbm_mask,
                hbm_color,
            };
            let hicon = CreateIconIndirect(&info);
            if hbm_mask != 0 {
                let _ = DeleteObject(hbm_mask);
            }
            let _ = DeleteObject(hbm_color);
            hicon
        }
    }

    fn add_or_update_tray_icon(hwnd: HWND, add: bool) {
        let (enabled, method, tone_style, icon_style) = match global_state() {
            Some(m) => match m.lock() {
                Ok(s) => (
                    s.config.core.enabled,
                    s.config.core.input_method,
                    s.config.core.tone_style,
                    s.config.icon_style,
                ),
                Err(_) => return,
            },
            None => return,
        };

        let light_taskbar = is_system_light_theme();
        let icon = match TRAY_STATE.get() {
            Some(m) => match m.lock() {
                Ok(mut icons) => {
                    if icons.style != icon_style || icons.light_taskbar != light_taskbar {
                        let new_v = create_hicon_from_bgra(
                            &render_icon_bgra('V', icon_style, light_taskbar, ICON_SIZE),
                            ICON_SIZE,
                        );
                        let new_e = create_hicon_from_bgra(
                            &render_icon_bgra('E', icon_style, light_taskbar, ICON_SIZE),
                            ICON_SIZE,
                        );
                        // SAFETY: Old icons are replaced and freed exactly once.
                        unsafe {
                            if icons.icon_v != 0 {
                                let _ = DestroyIcon(icons.icon_v);
                            }
                            if icons.icon_e != 0 {
                                let _ = DestroyIcon(icons.icon_e);
                            }
                        }
                        icons.icon_v = new_v;
                        icons.icon_e = new_e;
                        icons.style = icon_style;
                        icons.light_taskbar = light_taskbar;
                    }
                    if enabled {
                        icons.icon_v
                    } else {
                        icons.icon_e
                    }
                }
                Err(_) => return,
            },
            None => return,
        };

        let tip = format_tray_tooltip(enabled, method, tone_style);

        let mut nid = NOTIFYICONDATAW {
            h_wnd: hwnd,
            u_id: TRAY_ICON_ID,
            u_flags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            u_callback_message: WM_APP_TRAY,
            h_icon: icon,
            ..Default::default()
        };
        nid.cb_size = core::mem::size_of::<NOTIFYICONDATAW>() as DWORD;
        write_wide_fixed(&mut nid.sz_tip, &tip);

        // SAFETY: `nid` is properly sized and initialized for `Shell_NotifyIconW`.
        unsafe {
            let op = if add { NIM_ADD } else { NIM_MODIFY };
            let _ = Shell_NotifyIconW(op, &nid);
        }
        crate::float_badge::os::refresh_float_badge();
    }

    fn show_context_menu(hwnd: HWND) {
        let Some(mutex) = global_state() else {
            return;
        };
        let (cfg, last_app, macro_count) = match mutex.lock() {
            Ok(s) => (
                s.config.clone(),
                s.last_non_excluded_app.clone(),
                s.macros.len(),
            ),
            Err(_) => return,
        };
        let autostart_on = crate::autostart::is_autostart_enabled();

        // SAFETY: Menu handles are always destroyed before returning (submenus owned by parent).
        unsafe {
            let menu = CreatePopupMenu();
            if menu == 0 {
                return;
            }

            let add_item = |target: HMENU, flags: UINT, id: usize, label: &str| {
                let w = to_wide_null(label);
                let _ = AppendMenuW(target, flags, id, w.as_ptr());
            };
            let check = |on: bool| -> UINT {
                MF_STRING | if on { MF_CHECKED } else { MF_UNCHECKED }
            };

            add_item(menu, MF_STRING, IDM_OPEN_SETTINGS, "Cài đặt...");
            add_item(menu, check(cfg.core.enabled), IDM_TOGGLE_ENABLED, "Gõ Tiếng Việt (V)");
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());
            add_item(
                menu,
                check(cfg.core.input_method == InputMethod::Telex),
                IDM_MODE_TELEX,
                "Kiểu gõ Telex",
            );
            add_item(
                menu,
                check(cfg.core.input_method == InputMethod::Vni),
                IDM_MODE_VNI,
                "Kiểu gõ VNI",
            );
            add_item(
                menu,
                check(cfg.core.input_method == InputMethod::TelexVni),
                IDM_MODE_TELEX_VNI,
                "Kiểu gõ Telex + VNI",
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());
            add_item(
                menu,
                check(cfg.core.tone_style == ToneStyle::New),
                IDM_TONE_NEW,
                "Đặt dấu kiểu mới (hoà, tuý)",
            );
            add_item(
                menu,
                check(cfg.core.tone_style == ToneStyle::Old),
                IDM_TONE_OLD,
                "Đặt dấu kiểu cũ (hòa, túy)",
            );
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());

            // Clipboard converter submenu
            let clip_menu = CreatePopupMenu();
            if clip_menu != 0 {
                add_item(clip_menu, MF_STRING, IDM_CLIP_UPPER, "CHỮ HOA");
                add_item(clip_menu, MF_STRING, IDM_CLIP_LOWER, "chữ thường");
                add_item(clip_menu, MF_STRING, IDM_CLIP_SENTENCE, "Viết hoa đầu câu");
                add_item(clip_menu, MF_STRING, IDM_CLIP_STRIP, "Bỏ dấu tiếng Việt");
                let _ = AppendMenuW(clip_menu, MF_SEPARATOR, 0, core::ptr::null());
                add_item(
                    clip_menu,
                    MF_STRING,
                    IDM_CLIP_RECOVER,
                    "Cứu chữ quên bật dấu (Ctrl+Shift+F9)",
                );
                let sub_label = to_wide_null("Công cụ chuyển mã Clipboard");
                let _ = AppendMenuW(menu, MF_POPUP, clip_menu as usize, sub_label.as_ptr());
            }

            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());
            let macro_label = format!("Bật gõ tắt / Macro ({macro_count} mục)");
            add_item(menu, check(cfg.macro_enabled), IDM_TOGGLE_MACRO, &macro_label);
            add_item(
                menu,
                check(cfg.macro_in_english),
                IDM_TOGGLE_MACRO_ENGLISH,
                "Gõ tắt cả khi ở chế độ Tiếng Anh (E)",
            );
            add_item(menu, MF_STRING, IDM_RELOAD_MACROS, "Tải lại macros.txt");
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());
            add_item(
                menu,
                check(autostart_on),
                IDM_TOGGLE_AUTOSTART,
                "Khởi động cùng Windows",
            );
            if last_app.is_empty() {
                add_item(
                    menu,
                    MF_STRING | MF_GRAYED,
                    IDM_TOGGLE_EXCLUDE_LAST_APP,
                    "Loại trừ ứng dụng gần nhất",
                );
            } else {
                let excluded = cfg.is_app_excluded(&last_app);
                let label = format!("Loại trừ {last_app}");
                add_item(menu, check(excluded), IDM_TOGGLE_EXCLUDE_LAST_APP, &label);
            }
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, core::ptr::null());
            add_item(menu, MF_STRING, IDM_EXIT, "Thoát VietKey");

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let _ = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                core::ptr::null(),
            );
            let _ = DestroyMenu(menu);
        }
    }

    fn handle_clipboard_cmd(hwnd: HWND, action: crate::clipboard::ClipboardAction, label: &str) {
        let (method, tone_style) = match global_state() {
            Some(m) => match m.lock() {
                Ok(s) => (s.config.core.input_method, s.config.core.tone_style),
                Err(_) => return,
            },
            None => return,
        };
        if crate::clipboard::os::convert_clipboard(action, method, tone_style) {
            show_balloon(
                hwnd,
                crate::settings_ui::APP_NAME,
                &format!("Đã chuyển Clipboard: {label}"),
                false,
            );
        } else {
            show_balloon(
                hwnd,
                crate::settings_ui::APP_NAME,
                "Clipboard trống hoặc không chứa văn bản.",
                true,
            );
        }
    }

    fn handle_menu_command(hwnd: HWND, cmd: usize) {
        match cmd {
            IDM_EXIT => {
                // SAFETY: Triggers graceful shutdown of the message loop.
                unsafe {
                    PostQuitMessage(0);
                }
                return;
            }
            IDM_OPEN_SETTINGS => {
                crate::settings_ui::os::open_settings_window();
                return;
            }
            IDM_TOGGLE_AUTOSTART => {
                let currently_on = crate::autostart::is_autostart_enabled();
                let _ = crate::autostart::set_autostart(!currently_on);
                return;
            }
            IDM_CLIP_UPPER => {
                handle_clipboard_cmd(hwnd, crate::clipboard::ClipboardAction::Uppercase, "CHỮ HOA");
                return;
            }
            IDM_CLIP_LOWER => {
                handle_clipboard_cmd(hwnd, crate::clipboard::ClipboardAction::Lowercase, "chữ thường");
                return;
            }
            IDM_CLIP_SENTENCE => {
                handle_clipboard_cmd(
                    hwnd,
                    crate::clipboard::ClipboardAction::SentenceCase,
                    "Viết hoa đầu câu",
                );
                return;
            }
            IDM_CLIP_STRIP => {
                handle_clipboard_cmd(
                    hwnd,
                    crate::clipboard::ClipboardAction::RemoveDiacritics,
                    "Bỏ dấu tiếng Việt",
                );
                return;
            }
            IDM_CLIP_RECOVER => {
                handle_clipboard_cmd(
                    hwnd,
                    crate::clipboard::ClipboardAction::RecoverVietnamese,
                    "Cứu chữ quên bật dấu",
                );
                return;
            }
            _ => {}
        }

        if let Some(mutex) = global_state()
            && let Ok(mut state) = mutex.lock()
        {
            match cmd {
                IDM_TOGGLE_ENABLED => {
                    state.config.core.enabled = !state.config.core.enabled;
                    if state.config.smart_switch && !state.last_non_excluded_app.is_empty() {
                        let app = state.last_non_excluded_app.clone();
                        let on = state.config.core.enabled;
                        state.config.remember_mode(&app, on);
                    }
                }
                IDM_MODE_TELEX => state.config.core.input_method = InputMethod::Telex,
                IDM_MODE_VNI => state.config.core.input_method = InputMethod::Vni,
                IDM_MODE_TELEX_VNI => state.config.core.input_method = InputMethod::TelexVni,
                IDM_TONE_NEW => state.config.core.tone_style = ToneStyle::New,
                IDM_TONE_OLD => state.config.core.tone_style = ToneStyle::Old,
                IDM_TOGGLE_SPELLCHECK => {
                    state.config.core.spell_check = !state.config.core.spell_check;
                }
                IDM_TOGGLE_ENGLISH_RESTORE => {
                    state.config.core.auto_restore_english =
                        !state.config.core.auto_restore_english;
                }
                IDM_TOGGLE_AUTOSUGGEST_FIX => {
                    state.config.fix_browser_autosuggest = !state.config.fix_browser_autosuggest;
                }
                IDM_TOGGLE_MACRO => {
                    state.config.macro_enabled = !state.config.macro_enabled;
                }
                IDM_TOGGLE_MACRO_ENGLISH => {
                    state.config.macro_in_english = !state.config.macro_in_english;
                }
                IDM_RELOAD_MACROS => {
                    state.reload_macros();
                    return;
                }
                IDM_TOGGLE_EXCLUDE_LAST_APP => {
                    let app = state.last_non_excluded_app.clone();
                    if !app.is_empty() {
                        state.config.toggle_excluded_app(&app);
                        let cfg_clone = state.config.clone();
                        state.app_cache.refresh_excluded(&cfg_clone);
                    }
                }
                _ => return,
            }

            let core_cfg = state.config.core;
            state.engine.set_config(core_cfg);
            state.english_macro_buf.clear();
            let _ = state.config.save();
        }

        add_or_update_tray_icon(hwnd, false);
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: UINT,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        match msg {
            WM_APP_UPDATE_TRAY | WM_SETTINGCHANGE => {
                add_or_update_tray_icon(hwnd, false);
                0
            }
            WM_APP_TRAY => {
                let mouse_msg = (l_param & 0xFFFF) as UINT;
                if mouse_msg == WM_LBUTTONUP {
                    handle_menu_command(hwnd, IDM_TOGGLE_ENABLED);
                } else if mouse_msg == WM_LBUTTONDBLCLK {
                    crate::settings_ui::os::open_settings_window();
                } else if mouse_msg == WM_RBUTTONUP {
                    show_context_menu(hwnd);
                }
                0
            }
            WM_COMMAND => {
                handle_menu_command(hwnd, w_param & 0xFFFF);
                0
            }
            WM_DESTROY => {
                unsafe {
                    PostQuitMessage(0);
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }
}
