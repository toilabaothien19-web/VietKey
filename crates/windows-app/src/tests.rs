use vietkey_core::{InputMethod, ToneStyle};

use crate::app_detect::{ActiveAppInfo, AppCache, extract_exe_basename};
use crate::config::{AppConfig, ToggleHotkey};
use crate::evkey_fixes::{SendStrategy, detect_send_strategy};
use crate::hook::{HotkeyTracker, is_commit_vk, is_reset_vk, vk_to_char};
use crate::sender::{KeyEvent, ZERO_WIDTH_SPACE, build_input_plan};
use crate::tray::{ICON_SIZE, render_badge_icon_bgra};
use crate::win32::{
    VK_BACK, VK_DELETE, VK_ESCAPE, VK_HOME, VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT,
    VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB,
    to_wide_null, write_wide_fixed,
};

#[test]
fn config_ini_round_trip_preserves_all_fields() {
    let mut cfg = AppConfig::default();
    cfg.core.enabled = false;
    cfg.core.input_method = InputMethod::Vni;
    cfg.core.tone_style = ToneStyle::Old;
    cfg.core.spell_check = false;
    cfg.core.auto_restore_english = false;
    cfg.core.free_tone = false;
    cfg.core.telex_w_as_u_horn = false;
    cfg.fix_browser_autosuggest = false;
    cfg.toggle_hotkey = ToggleHotkey::AltZ;
    cfg.excluded_apps = vec!["code.exe".to_string(), "game.exe".to_string()];

    let ini = cfg.to_ini_string();
    let parsed = AppConfig::from_ini_str(&ini);
    assert_eq!(parsed, cfg);
}

#[test]
fn config_ini_ignores_comments_and_keeps_defaults_for_missing_keys() {
    let parsed = AppConfig::from_ini_str(
        "# comment line\n\
         ; semicolon comment\n\
         [section]\n\
         invalid_line_without_eq\n\
         tone_style = old\n",
    );
    assert_eq!(parsed.core.tone_style, ToneStyle::Old);
    assert_eq!(parsed.core.input_method, InputMethod::Telex);
    assert!(parsed.core.enabled);
    assert!(parsed.fix_browser_autosuggest);
}

#[test]
fn config_exclude_list_is_case_insensitive_and_toggleable() {
    let mut cfg = AppConfig::default();
    assert!(cfg.is_app_excluded("VALORANT.EXE"));
    assert!(cfg.is_app_excluded(r"C:\Games\Valorant\VALORANT.exe"));
    assert!(!cfg.is_app_excluded("notepad.exe"));

    assert!(cfg.toggle_excluded_app(r"C:\Program Files\App\Code.EXE"));
    assert!(cfg.is_app_excluded("code.exe"));
    assert!(!cfg.toggle_excluded_app("CODE.exe"));
    assert!(!cfg.is_app_excluded("code.exe"));
    assert!(!cfg.toggle_excluded_app("   "));
}

#[test]
fn app_detect_extract_exe_basename_handles_windows_and_posix_paths() {
    assert_eq!(
        extract_exe_basename(r"C:\Program Files\Google\Chrome\Application\Chrome.exe"),
        "chrome.exe"
    );
    assert_eq!(extract_exe_basename("/usr/bin/Firefox"), "firefox");
    assert_eq!(extract_exe_basename("  MsEdge.EXE  "), "msedge.exe");
    assert_eq!(extract_exe_basename(""), "");
}

#[test]
fn app_cache_only_requeries_when_hwnd_changes() {
    let mut cfg = AppConfig::default();
    let mut cache = AppCache::new();
    let mut calls = 0usize;

    let (changed, info, excluded) = cache.update_with(101, &cfg, || {
        calls += 1;
        ActiveAppInfo {
            exe_name: "chrome.exe".to_string(),
            window_class: "Chrome_WidgetWin_1".to_string(),
        }
    });
    assert!(changed);
    assert_eq!(info.exe_name, "chrome.exe");
    assert!(!excluded);
    assert_eq!(calls, 1);

    // Same HWND must hit cache without re-invoking closure.
    let (changed, _, excluded) = cache.update_with(101, &cfg, || {
        calls += 1;
        ActiveAppInfo::default()
    });
    assert!(!changed);
    assert!(!excluded);
    assert_eq!(calls, 1);

    // Refreshing excluded list updates cached status without changing HWND.
    cfg.toggle_excluded_app("chrome.exe");
    cache.refresh_excluded(&cfg);
    let (changed, _, excluded) = cache.update_with(101, &cfg, || {
        calls += 1;
        ActiveAppInfo::default()
    });
    assert!(!changed);
    assert!(excluded);
    assert_eq!(calls, 1);

    // Different HWND triggers a fresh query.
    let (changed, info, excluded) = cache.update_with(202, &cfg, || {
        calls += 1;
        ActiveAppInfo {
            exe_name: "notepad.exe".to_string(),
            window_class: "Notepad".to_string(),
        }
    });
    assert!(changed);
    assert_eq!(info.exe_name, "notepad.exe");
    assert!(!excluded);
    assert_eq!(calls, 2);
}

#[test]
fn evkey_fixes_detects_browsers_excel_and_keeps_terminals_standard() {
    for (exe, cls) in [
        ("chrome.exe", "Chrome_WidgetWin_1"),
        ("MSEDGE.EXE", "Chrome_WidgetWin_1"),
        ("brave.exe", "Other"),
        ("firefox.exe", "MozillaWindowClass"),
        ("excel.exe", "XLMAIN"),
        ("custom-browser.exe", "Chrome_WidgetWin_1"),
    ] {
        assert_eq!(
            detect_send_strategy(exe, cls, true),
            SendStrategy::AutoSuggestFix,
            "expected AutoSuggestFix for ({exe}, {cls})"
        );
        assert_eq!(
            detect_send_strategy(exe, cls, false),
            SendStrategy::Standard,
            "expected Standard when fix disabled for ({exe}, {cls})"
        );
    }

    for (exe, cls) in [
        ("windowsterminal.exe", "CASCADIA_HOSTING_WINDOW_CLASS"),
        ("cmd.exe", "ConsoleWindowClass"),
        ("pwsh.exe", "ConsoleWindowClass"),
        ("powershell.exe", "ConsoleWindowClass"),
        ("notepad.exe", "Notepad"),
        ("code.exe", "OtherWindowClass"),
    ] {
        assert_eq!(
            detect_send_strategy(exe, cls, true),
            SendStrategy::Standard,
            "expected Standard for ({exe}, {cls})"
        );
    }
}

#[test]
fn sender_build_input_plan_standard_vs_autosuggest_fix() {
    // Standard strategy: 2 backspaces (4 events) + "ệt" (4 events) = 8 events.
    let std_plan = build_input_plan(2, "ệt", SendStrategy::Standard);
    assert_eq!(std_plan.len(), 8);
    assert_eq!(
        std_plan[0],
        KeyEvent::VirtualKey {
            vk: VK_BACK as u16,
            key_up: false
        }
    );
    assert_eq!(
        std_plan[3],
        KeyEvent::VirtualKey {
            vk: VK_BACK as u16,
            key_up: true
        }
    );
    assert_eq!(
        std_plan[4],
        KeyEvent::Unicode {
            utf16: 'ệ' as u16,
            key_up: false
        }
    );

    // AutoSuggestFix with backspaces > 0: U+200B (2) + 3 backspaces (6) + "à" (2) = 10 events.
    let fix_plan = build_input_plan(2, "à", SendStrategy::AutoSuggestFix);
    assert_eq!(fix_plan.len(), 10);
    assert_eq!(
        fix_plan[0],
        KeyEvent::Unicode {
            utf16: ZERO_WIDTH_SPACE,
            key_up: false
        }
    );
    assert_eq!(
        fix_plan[1],
        KeyEvent::Unicode {
            utf16: ZERO_WIDTH_SPACE,
            key_up: true
        }
    );
    let back_downs = fix_plan
        .iter()
        .filter(|e| {
            matches!(
                e,
                KeyEvent::VirtualKey {
                    vk,
                    key_up: false
                } if *vk == VK_BACK as u16
            )
        })
        .count();
    assert_eq!(back_downs, 3);

    // AutoSuggestFix with backspaces == 0 skips U+200B.
    let zero_bs = build_input_plan(0, "ư", SendStrategy::AutoSuggestFix);
    assert_eq!(zero_bs.len(), 2);
    assert_eq!(
        zero_bs[0],
        KeyEvent::Unicode {
            utf16: 'ư' as u16,
            key_up: false
        }
    );
}

#[test]
fn sender_handles_utf16_surrogate_pairs_safely() {
    let plan = build_input_plan(0, "😀", SendStrategy::Standard);
    // Emoji encodes to 2 UTF-16 code units -> 4 key events (down/up each).
    assert_eq!(plan.len(), 4);
}

#[test]
fn hook_vk_to_char_handles_case_digits_and_punctuation() {
    assert_eq!(vk_to_char(b'A' as u32, false, false), Some('a'));
    assert_eq!(vk_to_char(b'A' as u32, true, false), Some('A'));
    assert_eq!(vk_to_char(b'A' as u32, false, true), Some('A'));
    assert_eq!(vk_to_char(b'A' as u32, true, true), Some('a'));

    assert_eq!(vk_to_char(b'1' as u32, false, false), Some('1'));
    assert_eq!(vk_to_char(b'1' as u32, true, false), Some('!'));
    assert_eq!(vk_to_char(b'0' as u32, true, false), Some(')'));

    assert_eq!(vk_to_char(VK_SPACE, false, false), Some(' '));
    assert_eq!(vk_to_char(VK_OEM_COMMA, false, false), Some(','));
    assert_eq!(vk_to_char(VK_OEM_PERIOD, true, false), Some('>'));
    assert_eq!(vk_to_char(VK_OEM_MINUS, true, false), Some('_'));
    assert_eq!(vk_to_char(VK_LEFT, false, false), None);

    assert!(is_reset_vk(VK_LEFT));
    assert!(is_reset_vk(VK_RIGHT));
    assert!(is_reset_vk(VK_HOME));
    assert!(is_reset_vk(VK_DELETE));
    assert!(is_reset_vk(VK_ESCAPE));
    assert!(!is_reset_vk(VK_BACK));

    assert!(is_commit_vk(VK_RETURN));
    assert!(is_commit_vk(VK_TAB));
    assert!(!is_commit_vk(VK_SPACE));
}

#[test]
fn hotkey_tracker_ctrl_shift_clean_release_only() {
    let mut tracker = HotkeyTracker::new();

    // Clean Ctrl+Shift press & release -> toggles on release, does not suppress.
    assert!(!tracker.on_key(VK_LCONTROL, true, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LSHIFT, true, ToggleHotkey::CtrlShift).toggled);
    let d = tracker.on_key(VK_LSHIFT, false, ToggleHotkey::CtrlShift);
    assert!(d.toggled);
    assert!(!d.suppress);
    assert!(!tracker.on_key(VK_LCONTROL, false, ToggleHotkey::CtrlShift).toggled);

    // Ctrl+Shift+C must NOT toggle V/E!
    assert!(!tracker.on_key(VK_LCONTROL, true, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LSHIFT, true, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(b'C' as u32, true, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(b'C' as u32, false, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LSHIFT, false, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LCONTROL, false, ToggleHotkey::CtrlShift).toggled);

    // Next clean Ctrl+Shift after cancelling works normally.
    assert!(!tracker.on_key(VK_LCONTROL, true, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LSHIFT, true, ToggleHotkey::CtrlShift).toggled);
    assert!(tracker.on_key(VK_LCONTROL, false, ToggleHotkey::CtrlShift).toggled);
    assert!(!tracker.on_key(VK_LSHIFT, false, ToggleHotkey::CtrlShift).toggled);
}

#[test]
fn hotkey_tracker_alt_z_suppresses_and_ignores_ctrl_alt_z() {
    let mut tracker = HotkeyTracker::new();

    assert!(!tracker.on_key(VK_LMENU, true, ToggleHotkey::AltZ).toggled);
    let d = tracker.on_key(b'Z' as u32, true, ToggleHotkey::AltZ);
    assert!(d.toggled);
    assert!(d.suppress);
    assert!(!tracker.on_key(b'Z' as u32, false, ToggleHotkey::AltZ).toggled);

    // Ctrl+Alt+Z must NOT trigger Alt+Z toggle.
    assert!(!tracker.on_key(VK_LCONTROL, true, ToggleHotkey::AltZ).toggled);
    assert!(!tracker.on_key(b'Z' as u32, true, ToggleHotkey::AltZ).toggled);
    assert!(!tracker.on_key(VK_LCONTROL, false, ToggleHotkey::AltZ).toggled);
    assert!(!tracker.on_key(VK_LMENU, false, ToggleHotkey::AltZ).toggled);
}

#[test]
fn tray_icon_renderer_produces_hollow_solid_and_classic_icons() {
    use crate::config::IconStyle;
    use crate::tray::render_icon_bgra;

    // Default render_badge_icon_bgra: hollow/outlined transparent white V/E (32x32).
    let v_icon = render_badge_icon_bgra('V');
    let e_icon = render_badge_icon_bgra('E');
    assert_eq!(v_icon.len(), ICON_SIZE * ICON_SIZE * 4);
    assert_eq!(e_icon.len(), ICON_SIZE * ICON_SIZE * 4);
    assert_ne!(v_icon, e_icon);

    // Corner pixel (0, 0) must be completely transparent (alpha = 0).
    assert_eq!(v_icon[3], 0);
    assert_eq!(e_icon[3], 0);

    // Hollow interior of 'V' around (16, 23) must stay transparent (alpha = 0).
    let interior_idx = (23 * ICON_SIZE + 16) * 4;
    assert_eq!(v_icon[interior_idx + 3], 0, "hollow V interior should be transparent");

    // Dark taskbar hollow icon must contain opaque pure white (#FFFFFF) outline pixels.
    assert!(
        v_icon
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] == 255 && p[0] == 255 && p[1] == 255 && p[2] == 255)
    );
    assert!(
        e_icon
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] == 255 && p[0] == 255 && p[1] == 255 && p[2] == 255)
    );

    // Hollow style on light taskbar renders dark (#111111) outline pixels.
    let v_light = render_icon_bgra('V', IconStyle::Hollow, true, ICON_SIZE);
    assert_eq!(v_light[3], 0);
    assert_eq!(v_light[interior_idx + 3], 0);
    assert!(
        v_light
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] == 255 && p[0] < 30 && p[1] < 30 && p[2] < 30)
    );

    // Solid style fills interior of 'V' around (16, 23) with opaque white.
    let v_solid = render_icon_bgra('V', IconStyle::Solid, false, ICON_SIZE);
    assert_eq!(v_solid[3], 0);
    assert!(v_solid[interior_idx + 3] > 200, "solid V interior should be opaque");

    // 16x16 hollow icon renders cleanly with transparent corners and visible outline pixels.
    let v_16 = render_icon_bgra('V', IconStyle::Hollow, false, 16);
    assert_eq!(v_16.len(), 16 * 16 * 4);
    assert_eq!(v_16[3], 0);
    assert!(v_16.as_chunks::<4>().0.iter().any(|p| p[3] > 180));

    // ClassicBadge renders opaque red (V) and blue (E) backgrounds.
    let v_classic = render_icon_bgra('V', IconStyle::ClassicBadge, false, ICON_SIZE);
    let e_classic = render_icon_bgra('E', IconStyle::ClassicBadge, false, ICON_SIZE);
    let bg_idx = (16 * ICON_SIZE + 4) * 4;
    assert_eq!(v_classic[bg_idx + 3], 255);
    assert!(v_classic[bg_idx + 2] > v_classic[bg_idx], "V classic badge should be reddish");
    assert_eq!(e_classic[bg_idx + 3], 255);
    assert!(e_classic[bg_idx] > e_classic[bg_idx + 2], "E classic badge should be bluish");
}

#[test]
fn config_icon_style_and_theme_round_trip_in_ini() {
    use crate::config::{IconStyle, ThemeMode};
    let mut cfg = AppConfig::default();
    assert_eq!(cfg.icon_style, IconStyle::Hollow);
    assert_eq!(cfg.ui_theme, ThemeMode::Dark);

    for style in [IconStyle::Hollow, IconStyle::Solid, IconStyle::ClassicBadge] {
        cfg.icon_style = style;
        let parsed = AppConfig::from_ini_str(&cfg.to_ini_string());
        assert_eq!(parsed.icon_style, style);
    }

    for theme in [ThemeMode::Dark, ThemeMode::Light, ThemeMode::Auto] {
        cfg.ui_theme = theme;
        let parsed = AppConfig::from_ini_str(&cfg.to_ini_string());
        assert_eq!(parsed.ui_theme, theme);
    }

    // Legacy INI compatibility
    assert_eq!(IconStyle::from_ini("auto"), IconStyle::Hollow);
    assert_eq!(IconStyle::from_ini("white"), IconStyle::Solid);
    assert_eq!(IconStyle::from_ini("classic"), IconStyle::ClassicBadge);
}

#[test]
fn win32_utf16_helpers_null_terminate_and_truncate_safely() {
    assert_eq!(to_wide_null("Vi"), vec!['V' as u16, 'i' as u16, 0]);
    let mut small = [0u16; 4];
    write_wide_fixed(&mut small, "VietKey-RS");
    assert_eq!(small, ['V' as u16, 'i' as u16, 'e' as u16, 0]);
}

#[test]
fn config_path_ends_with_config_ini() {
    let path = AppConfig::config_path();
    assert!(path.to_string_lossy().ends_with("config.ini"));
    let macros = AppConfig::macros_path();
    assert!(macros.to_string_lossy().ends_with("macros.txt"));
}

#[test]
fn config_macro_flags_round_trip_in_ini() {
    let mut cfg = AppConfig::default();
    assert!(cfg.macro_enabled);
    assert!(!cfg.macro_in_english);
    cfg.macro_enabled = false;
    cfg.macro_in_english = true;

    let parsed = AppConfig::from_ini_str(&cfg.to_ini_string());
    assert!(!parsed.macro_enabled);
    assert!(parsed.macro_in_english);
}

#[test]
fn english_macro_stepper_expands_on_delimiters_and_preserves_case() {
    let macros = vietkey_core::MacroTable::from_str_content("vn=Việt Nam\nko=không\n");
    let mut buf = String::new();

    assert_eq!(crate::hook::step_english_macro(&mut buf, 'K', &macros), None);
    assert_eq!(crate::hook::step_english_macro(&mut buf, 'o', &macros), None);
    let expanded = crate::hook::step_english_macro(&mut buf, ' ', &macros);
    assert_eq!(expanded, Some((2, "Không ".to_string())));
    assert!(buf.is_empty());

    assert_eq!(crate::hook::step_english_macro(&mut buf, 'V', &macros), None);
    assert_eq!(crate::hook::step_english_macro(&mut buf, 'N', &macros), None);
    assert_eq!(
        crate::hook::step_english_macro(&mut buf, ',', &macros),
        Some((2, "VIỆT NAM,".to_string()))
    );

    // Non-matching word clears cleanly on punctuation.
    assert_eq!(crate::hook::step_english_macro(&mut buf, 'h', &macros), None);
    assert_eq!(crate::hook::step_english_macro(&mut buf, 'i', &macros), None);
    assert_eq!(crate::hook::step_english_macro(&mut buf, '.', &macros), None);
    assert!(buf.is_empty());
}

#[test]
fn autostart_format_command_quotes_and_is_idempotent() {
    assert_eq!(
        crate::autostart::format_autostart_command(r"C:\Program Files\VietKey-RS\windows-app.exe"),
        r#""C:\Program Files\VietKey-RS\windows-app.exe""#
    );
    assert_eq!(
        crate::autostart::format_autostart_command(r#"  "C:\VietKey\app.exe"  "#),
        r#""C:\VietKey\app.exe""#
    );
    assert_eq!(crate::autostart::format_autostart_command("   "), "");
}

#[test]
fn settings_scale_dpi_behaves_correctly() {
    assert_eq!(crate::settings_ui::scale_dpi(100, 96), 100);
    assert_eq!(crate::settings_ui::scale_dpi(100, 120), 125);
    assert_eq!(crate::settings_ui::scale_dpi(100, 144), 150);
    assert_eq!(crate::settings_ui::scale_dpi(100, 192), 200);
    assert_eq!(crate::settings_ui::scale_dpi(100, 0), 100);
}

#[test]
fn config_phase_3_5_fields_and_smart_switch_map_round_trip() {
    let mut cfg = AppConfig::default();
    cfg.core.input_method = InputMethod::TelexVni;
    cfg.core.quick_consonants = true;
    cfg.smart_switch = true;
    cfg.game_friendly_telex = false;
    cfg.esc_restore_raw = false;
    cfg.float_badge = crate::config::FloatBadgeMode::AlwaysOn;
    cfg.remember_mode("Chrome.EXE", true);
    cfg.remember_mode("Code.exe", false);

    assert_eq!(cfg.remembered_mode("chrome.exe"), Some(true));
    assert_eq!(cfg.remembered_mode(r"C:\Apps\CODE.EXE"), Some(false));
    assert_eq!(cfg.remembered_mode("notepad.exe"), None);

    let parsed = AppConfig::from_ini_str(&cfg.to_ini_string());
    assert_eq!(parsed, cfg);
}

#[test]
fn game_friendly_tracker_detects_key_repeat_only_while_held() {
    let mut tracker = crate::hook::GameFriendlyTracker::new();
    let w = b'W' as u32;
    let a = b'A' as u32;

    // Initial key down is NOT a repeat.
    assert!(!tracker.on_key(w, true));
    // Repeated key down without key up IS a repeat.
    assert!(tracker.on_key(w, true));
    assert!(tracker.on_key(w, true));
    // Different key pressed meanwhile is NOT a repeat.
    assert!(!tracker.on_key(a, true));
    // Releasing W resets its held flag.
    assert!(!tracker.on_key(w, false));
    assert!(!tracker.on_key(w, true));
}

#[test]
fn clipboard_transform_text_covers_all_actions() {
    use crate::clipboard::{ClipboardAction, transform_text};
    assert_eq!(
        transform_text("đặng việt", ClipboardAction::Uppercase, InputMethod::Telex, ToneStyle::New),
        "ĐẶNG VIỆT"
    );
    assert_eq!(
        transform_text("ĐẶNG VIỆT", ClipboardAction::Lowercase, InputMethod::Telex, ToneStyle::New),
        "đặng việt"
    );
    assert_eq!(
        transform_text("chào bạn. khỏe không?", ClipboardAction::SentenceCase, InputMethod::Telex, ToneStyle::New),
        "Chào bạn. Khỏe không?"
    );
    assert_eq!(
        transform_text("Tiếng Việt", ClipboardAction::RemoveDiacritics, InputMethod::Telex, ToneStyle::New),
        "Tieng Viet"
    );
    assert_eq!(
        transform_text("tooi ddi hocj", ClipboardAction::RecoverVietnamese, InputMethod::Telex, ToneStyle::New),
        "tôi đi học"
    );
}

#[test]
fn conflict_detector_matches_case_insensitively_and_deduplicates() {
    let running = vec![
        "explorer.exe".to_string(),
        "UniKeyNT.exe".to_string(),
        "unikeynt.exe".to_string(),
        "EVKey64.EXE".to_string(),
        "chrome.exe".to_string(),
    ];
    assert_eq!(
        crate::conflict::find_conflicting_imes(&running),
        vec!["evkey64.exe".to_string(), "unikeynt.exe".to_string()]
    );
}

#[test]
fn float_badge_fullscreen_detection_allows_small_tolerance() {
    use crate::float_badge::is_rect_fullscreen;
    assert!(is_rect_fullscreen(0, 0, 1920, 1080, 1920, 1080));
    assert!(is_rect_fullscreen(1, 0, 1919, 1080, 1920, 1080));
    assert!(!is_rect_fullscreen(100, 100, 1280, 800, 1920, 1080));
    assert!(!is_rect_fullscreen(0, 0, 1920, 1040, 1920, 1080));
    assert!(!is_rect_fullscreen(0, 0, 0, 0, 0, 0));
}

#[test]
fn branding_constants_and_tray_tooltip_match_fadex() {
    assert_eq!(crate::settings_ui::APP_NAME, "VietKey");
    assert_eq!(crate::settings_ui::BRAND_NAME, "VietKey by FadeX");
    assert_eq!(
        crate::settings_ui::GITHUB_URL,
        "https://github.com/toilabaothien19-web/VietKey"
    );
    assert_eq!(crate::settings_ui::WEBSITE_URL, "https://fadex.vn");

    assert_eq!(
        crate::tray::format_tray_tooltip(true, InputMethod::Telex, ToneStyle::New),
        "VietKey [V] - Telex (Mới)"
    );
    assert_eq!(
        crate::tray::format_tray_tooltip(false, InputMethod::TelexVni, ToneStyle::Old),
        "VietKey [E] - Tiếng Anh (Telex+VNI)"
    );
}

#[test]
fn windows_resource_metadata_contains_fadex_branding() {
    assert_eq!(env!("CARGO_PKG_VERSION"), "1.1.0");

    let rc = include_str!("../assets/app.rc");
    assert!(rc.contains("VALUE \"CompanyName\",      \"FadeX\""));
    assert!(rc.contains("VALUE \"FileDescription\",  \"VietKey by FadeX\""));
    assert!(rc.contains("VALUE \"ProductName\",      \"VietKey\""));
    assert!(rc.contains("VALUE \"LegalCopyright\",   \"Copyright (C) 2026 FadeX (GPL-3.0)\""));

    let manifest = include_str!("../assets/app.manifest");
    assert!(manifest.contains("version=\"1.1.0.0\""));
    assert!(manifest.contains("<description>VietKey by FadeX</description>"));
}

#[test]
fn ui_contains_zero_evkey_references() {
    assert!(!include_str!("settings_ui.rs").contains("EVKey"));
    assert!(!include_str!("tray.rs").contains("EVKey"));
}

#[test]
fn theme_palette_dark_and_light_match_spec() {
    use crate::config::ThemeMode;
    use crate::settings_ui::{ThemePalette, palette_for, rgb};

    let dark = ThemePalette::dark();
    assert!(dark.is_dark);
    assert_eq!(dark.window_bg, rgb(0x1C, 0x1C, 0x1C));
    assert_eq!(dark.card_bg, rgb(0x26, 0x26, 0x26));
    assert_eq!(dark.card_border, rgb(0x38, 0x38, 0x38));
    assert_eq!(dark.accent, rgb(0x4C, 0xC2, 0xFF));
    assert_eq!(dark.text_primary, rgb(0xF3, 0xF3, 0xF3));
    assert_eq!(dark.text_secondary, rgb(0xA0, 0xA0, 0xA0));
    assert_eq!(dark.link_text, rgb(0x4C, 0xC2, 0xFF));

    let light = ThemePalette::light();
    assert!(!light.is_dark);

    assert_eq!(palette_for(ThemeMode::Dark, true), dark);
    assert_eq!(palette_for(ThemeMode::Light, false), light);
    assert_eq!(palette_for(ThemeMode::Auto, true), light);
    assert_eq!(palette_for(ThemeMode::Auto, false), dark);
}
