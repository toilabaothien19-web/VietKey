//! EVKey-style compatibility fixes for browser address bars and Excel auto-suggest.

use crate::app_detect::extract_exe_basename;

/// Replacement delivery strategy for `SendInput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SendStrategy {
    /// Direct `backspaces` x `VK_BACK` + Unicode text.
    #[default]
    Standard,
    /// EVKey-style fix: prepend `U+200B` (Zero-Width Space) to break inline autocomplete
    /// selection before deleting `backspaces + 1` characters and inserting Unicode text.
    AutoSuggestFix,
}

const TERMINAL_APPS: &[&str] = &[
    "windowsterminal.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "conhost.exe",
    "wezterm-gui.exe",
    "alacritty.exe",
    "mintty.exe",
];

const AUTOSUGGEST_APPS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
    "firefox.exe",
    "zen.exe",
    "coccoc.exe",
    "browser.exe",
    "excel.exe",
];

const AUTOSUGGEST_CLASSES: &[&str] = &["Chrome_WidgetWin_1", "MozillaWindowClass", "XLMAIN"];

/// Chooses the optimal [`SendStrategy`] for the active window.
pub fn detect_send_strategy(exe_name: &str, window_class: &str, fix_enabled: bool) -> SendStrategy {
    if !fix_enabled {
        return SendStrategy::Standard;
    }

    let exe = extract_exe_basename(exe_name);
    if TERMINAL_APPS.contains(&exe.as_str()) {
        return SendStrategy::Standard;
    }

    if AUTOSUGGEST_APPS.contains(&exe.as_str()) {
        return SendStrategy::AutoSuggestFix;
    }

    let cls = window_class.trim();
    if AUTOSUGGEST_CLASSES.contains(&cls) {
        return SendStrategy::AutoSuggestFix;
    }

    SendStrategy::Standard
}
