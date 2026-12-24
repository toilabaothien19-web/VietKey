//! Application configuration with zero-dependency INI persistence.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use vietkey_core::{Config, InputMethod, ToneStyle};

use crate::app_detect::extract_exe_basename;

/// Hotkey combination used to toggle between Vietnamese (`V`) and English (`E`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleHotkey {
    #[default]
    CtrlShift,
    AltZ,
}

impl ToggleHotkey {
    pub const fn as_str(self) -> &'static str {
        match self {
            ToggleHotkey::CtrlShift => "ctrl_shift",
            ToggleHotkey::AltZ => "alt_z",
        }
    }

    pub fn from_ini(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "alt_z" | "altz" | "alt+z" => ToggleHotkey::AltZ,
            _ => ToggleHotkey::CtrlShift,
        }
    }
}

/// Float badge visibility mode for fullscreen / always-on indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloatBadgeMode {
    #[default]
    Off,
    FullscreenOnly,
    AlwaysOn,
}

impl FloatBadgeMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            FloatBadgeMode::Off => "off",
            FloatBadgeMode::FullscreenOnly => "fullscreen",
            FloatBadgeMode::AlwaysOn => "always",
        }
    }

    pub fn from_ini(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "fullscreen" | "fullscreen_only" | "true" | "1" => FloatBadgeMode::FullscreenOnly,
            "always" | "always_on" => FloatBadgeMode::AlwaysOn,
            _ => FloatBadgeMode::Off,
        }
    }
}

/// System tray & float badge icon visual style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IconStyle {
    /// Hollow/outlined minimalist glyph on transparent background (auto dark/light by Taskbar).
    #[default]
    Hollow,
    /// Solid filled minimalist glyph on transparent background (auto dark/light by Taskbar).
    Solid,
    /// Classic colored rounded badge (red `V` / blue `E`) with white letter.
    ClassicBadge,
}

impl IconStyle {
    pub const fn as_str(self) -> &'static str {
        match self {
            IconStyle::Hollow => "hollow",
            IconStyle::Solid => "solid",
            IconStyle::ClassicBadge => "classic",
        }
    }

    pub fn from_ini(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "solid" | "white" | "light" | "light_text" => IconStyle::Solid,
            "classic" | "badge" | "colored" => IconStyle::ClassicBadge,
            _ => IconStyle::Hollow,
        }
    }
}

/// Settings window color theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    Auto,
}

impl ThemeMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
            ThemeMode::Auto => "auto",
        }
    }

    pub fn from_ini(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "light" => ThemeMode::Light,
            "auto" | "system" => ThemeMode::Auto,
            _ => ThemeMode::Dark,
        }
    }
}

/// Persistent runtime configuration for `windows-app`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub core: Config,
    /// Enable U+200B workaround for Chromium/Firefox/Excel autocomplete.
    pub fix_browser_autosuggest: bool,
    /// Enable macro / text expansion from `macros.txt`.
    pub macro_enabled: bool,
    /// Allow macro expansion even when IME is in English (`E`) mode.
    pub macro_in_english: bool,
    /// Remember V/E state per application executable name.
    pub smart_switch: bool,
    /// Bypass Telex transforms when a key is held down (key-repeat, e.g. WASD movement).
    pub game_friendly_telex: bool,
    /// Pressing `Esc` restores the active modified word back to raw ASCII keystrokes.
    pub esc_restore_raw: bool,
    /// Floating V/E badge overlay mode.
    pub float_badge: FloatBadgeMode,
    /// Tray / badge icon visual style.
    pub icon_style: IconStyle,
    /// Settings window color theme.
    pub ui_theme: ThemeMode,
    /// Global shortcut for toggling V/E.
    pub toggle_hotkey: ToggleHotkey,
    /// Lowercase `.exe` basenames where Vietnamese processing is bypassed.
    pub excluded_apps: Vec<String>,
    /// Per-app remembered Vietnamese enabled state (`exe_name -> enabled`).
    pub smart_switch_map: BTreeMap<String, bool>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            core: Config::default(),
            fix_browser_autosuggest: true,
            macro_enabled: true,
            macro_in_english: false,
            smart_switch: true,
            game_friendly_telex: true,
            esc_restore_raw: true,
            float_badge: FloatBadgeMode::FullscreenOnly,
            icon_style: IconStyle::Hollow,
            ui_theme: ThemeMode::Dark,
            toggle_hotkey: ToggleHotkey::CtrlShift,
            excluded_apps: vec![
                "valorant.exe".to_string(),
                "valorant-win64-shipping.exe".to_string(),
                "cs2.exe".to_string(),
                "windowsterminal.exe".to_string(),
            ],
            smart_switch_map: BTreeMap::new(),
        }
    }
}

impl AppConfig {
    /// Serializes this configuration into a clean UTF-8 INI string.
    pub fn to_ini_string(&self) -> String {
        let input_method = match self.core.input_method {
            InputMethod::Telex => "telex",
            InputMethod::Vni => "vni",
            InputMethod::TelexVni => "telex_vni",
        };
        let tone_style = match self.core.tone_style {
            ToneStyle::New => "new",
            ToneStyle::Old => "old",
        };
        let excluded = self.excluded_apps.join(",");
        let smart_map = self
            .smart_switch_map
            .iter()
            .map(|(k, v)| format!("{k}:{}", if *v { "1" } else { "0" }))
            .collect::<Vec<_>>()
            .join(",");

        format!(
            "# VietKey configuration\n\
             enabled={}\n\
             input_method={}\n\
             tone_style={}\n\
             spell_check={}\n\
             auto_restore_english={}\n\
             free_tone={}\n\
             telex_w_as_u_horn={}\n\
             quick_consonants={}\n\
             fix_browser_autosuggest={}\n\
             macro_enabled={}\n\
             macro_in_english={}\n\
             smart_switch={}\n\
             game_friendly_telex={}\n\
             esc_restore_raw={}\n\
             float_badge={}\n\
             icon_style={}\n\
             ui_theme={}\n\
             toggle_hotkey={}\n\
             excluded_apps={}\n\
             smart_switch_map={}\n",
            self.core.enabled,
            input_method,
            tone_style,
            self.core.spell_check,
            self.core.auto_restore_english,
            self.core.free_tone,
            self.core.telex_w_as_u_horn,
            self.core.quick_consonants,
            self.fix_browser_autosuggest,
            self.macro_enabled,
            self.macro_in_english,
            self.smart_switch,
            self.game_friendly_telex,
            self.esc_restore_raw,
            self.float_badge.as_str(),
            self.icon_style.as_str(),
            self.ui_theme.as_str(),
            self.toggle_hotkey.as_str(),
            excluded,
            smart_map,
        )
    }

    /// Parses an INI string into [`AppConfig`], preserving defaults for missing or invalid keys.
    pub fn from_ini_str(content: &str) -> Self {
        let mut cfg = Self::default();
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty()
                || line.starts_with('#')
                || line.starts_with(';')
                || line.starts_with('[')
            {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim().to_ascii_lowercase();
            let val = raw_val.trim();

            match key.as_str() {
                "enabled" => cfg.core.enabled = parse_bool(val, cfg.core.enabled),
                "input_method" => {
                    cfg.core.input_method = match val.to_ascii_lowercase().as_str() {
                        "vni" => InputMethod::Vni,
                        "telex_vni" | "telexvni" | "telex+vni" => InputMethod::TelexVni,
                        _ => InputMethod::Telex,
                    };
                }
                "tone_style" => {
                    cfg.core.tone_style = match val.to_ascii_lowercase().as_str() {
                        "old" => ToneStyle::Old,
                        _ => ToneStyle::New,
                    };
                }
                "spell_check" => cfg.core.spell_check = parse_bool(val, cfg.core.spell_check),
                "auto_restore_english" => {
                    cfg.core.auto_restore_english = parse_bool(val, cfg.core.auto_restore_english);
                }
                "free_tone" => cfg.core.free_tone = parse_bool(val, cfg.core.free_tone),
                "telex_w_as_u_horn" => {
                    cfg.core.telex_w_as_u_horn = parse_bool(val, cfg.core.telex_w_as_u_horn);
                }
                "quick_consonants" => {
                    cfg.core.quick_consonants = parse_bool(val, cfg.core.quick_consonants);
                }
                "fix_browser_autosuggest" => {
                    cfg.fix_browser_autosuggest = parse_bool(val, cfg.fix_browser_autosuggest);
                }
                "macro_enabled" => cfg.macro_enabled = parse_bool(val, cfg.macro_enabled),
                "macro_in_english" => cfg.macro_in_english = parse_bool(val, cfg.macro_in_english),
                "smart_switch" => cfg.smart_switch = parse_bool(val, cfg.smart_switch),
                "game_friendly_telex" => {
                    cfg.game_friendly_telex = parse_bool(val, cfg.game_friendly_telex);
                }
                "esc_restore_raw" => cfg.esc_restore_raw = parse_bool(val, cfg.esc_restore_raw),
                "float_badge" => cfg.float_badge = FloatBadgeMode::from_ini(val),
                "icon_style" => cfg.icon_style = IconStyle::from_ini(val),
                "ui_theme" => cfg.ui_theme = ThemeMode::from_ini(val),
                "toggle_hotkey" => cfg.toggle_hotkey = ToggleHotkey::from_ini(val),
                "excluded_apps" => {
                    cfg.excluded_apps = val
                        .split(',')
                        .map(extract_exe_basename)
                        .filter(|s| !s.is_empty())
                        .collect();
                }
                "smart_switch_map" => {
                    cfg.smart_switch_map.clear();
                    for entry in val.split(',') {
                        if let Some((app, flag)) = entry.split_once(':') {
                            let clean = extract_exe_basename(app);
                            if !clean.is_empty() {
                                cfg.smart_switch_map
                                    .insert(clean, parse_bool(flag, true));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    /// Looks up the remembered V/E state for `exe_name` when Smart Switch is enabled.
    pub fn remembered_mode(&self, exe_name: &str) -> Option<bool> {
        let key = extract_exe_basename(exe_name);
        if key.is_empty() {
            return None;
        }
        self.smart_switch_map.get(&key).copied()
    }

    /// Records the user's preferred V/E state for `exe_name` (up to 128 apps).
    pub fn remember_mode(&mut self, exe_name: &str, enabled: bool) {
        let key = extract_exe_basename(exe_name);
        if key.is_empty() {
            return;
        }
        if !self.smart_switch_map.contains_key(&key) && self.smart_switch_map.len() >= 128 {
            return;
        }
        self.smart_switch_map.insert(key, enabled);
    }

    /// Returns `true` if `exe_name` (basename or full path) matches the exclude list (case-insensitive).
    pub fn is_app_excluded(&self, exe_name: &str) -> bool {
        let needle = extract_exe_basename(exe_name);
        if needle.is_empty() {
            return false;
        }
        self.excluded_apps
            .iter()
            .any(|item| extract_exe_basename(item) == needle)
    }

    /// Toggles `exe_name` in the exclude list.
    /// Returns `true` if the app is now excluded, `false` if it was removed (or empty).
    pub fn toggle_excluded_app(&mut self, exe_name: &str) -> bool {
        let needle = extract_exe_basename(exe_name);
        if needle.is_empty() {
            return false;
        }
        if let Some(pos) = self
            .excluded_apps
            .iter()
            .position(|item| extract_exe_basename(item) == needle)
        {
            self.excluded_apps.remove(pos);
            false
        } else {
            self.excluded_apps.push(needle);
            true
        }
    }

    /// Returns the base VietKey-RS data directory (`%APPDATA%\VietKey-RS` on Windows).
    pub fn data_dir() -> PathBuf {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("VietKey-RS");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("vietkey-rs");
        }
        std::env::temp_dir().join("vietkey-rs")
    }

    /// Returns the configuration file path (`%APPDATA%\VietKey-RS\config.ini` on Windows).
    pub fn config_path() -> PathBuf {
        Self::data_dir().join("config.ini")
    }

    /// Returns the macro table file path (`%APPDATA%\VietKey-RS\macros.txt` on Windows).
    pub fn macros_path() -> PathBuf {
        Self::data_dir().join("macros.txt")
    }

    /// Ensures `macros.txt` exists (creating the starter template if absent) and returns its path.
    pub fn ensure_macros_file() -> PathBuf {
        let path = Self::macros_path();
        if !path.exists() {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&path, vietkey_core::DEFAULT_MACROS_FILE);
        }
        path
    }

    /// Loads `macros.txt` from disk, returning an empty table on any error.
    pub fn load_macros() -> vietkey_core::MacroTable {
        let path = Self::macros_path();
        match fs::read_to_string(path) {
            Ok(content) => vietkey_core::MacroTable::from_str_content(&content),
            Err(_) => vietkey_core::MacroTable::new(),
        }
    }

    /// Loads config from disk, falling back to [`AppConfig::default`] on any error.
    pub fn load() -> Self {
        let path = Self::config_path();
        match fs::read_to_string(path) {
            Ok(content) => Self::from_ini_str(&content),
            Err(_) => Self::default(),
        }
    }

    /// Persists config to disk. Returns `false` if writing failed (never panics).
    pub fn save(&self) -> bool {
        let path = Self::config_path();
        if let Some(parent) = path.parent()
            && fs::create_dir_all(parent).is_err()
        {
            return false;
        }
        fs::write(path, self.to_ini_string()).is_ok()
    }
}

fn parse_bool(value: &str, fallback: bool) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => fallback,
    }
}
