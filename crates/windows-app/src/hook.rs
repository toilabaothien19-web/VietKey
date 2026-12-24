//! Low-level keyboard hook (`WH_KEYBOARD_LL`), VK translation, and hotkey tracking.
//!
//! Strictly zero-panic inside the hook callback (no `.unwrap()`, `.expect()`, or `panic!()`).

use std::sync::{Mutex, OnceLock};
use vietkey_core::{ImeEngine, MacroTable, MAX_WORD_LEN, is_macro_trigger_char};

use crate::app_detect::AppCache;
use crate::config::{AppConfig, ToggleHotkey};
use crate::win32::{
    VK_CAPITAL, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_INSERT,
    VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT, VK_MENU, VK_NEXT, VK_OEM_1, VK_OEM_2, VK_OEM_3,
    VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD,
    VK_OEM_PLUS, VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RETURN, VK_SHIFT,
    VK_SPACE, VK_TAB, VK_UP,
};

/// Tracks held keys to detect OS key-repeat (e.g. holding `W/A/S/D` in games).
#[derive(Debug, Clone, Copy)]
pub struct GameFriendlyTracker {
    held: [bool; 256],
}

impl Default for GameFriendlyTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl GameFriendlyTracker {
    pub const fn new() -> Self {
        Self { held: [false; 256] }
    }

    /// Processes a raw key event. Returns `true` if this `is_down` event is a repeated
    /// key-hold (should bypass Vietnamese transforms and reset the word buffer).
    pub fn on_key(&mut self, vk: u32, is_down: bool) -> bool {
        let idx = vk as usize;
        if idx >= 256 {
            return false;
        }
        if is_down {
            if self.held[idx] {
                return true;
            }
            self.held[idx] = true;
            false
        } else {
            self.held[idx] = false;
            false
        }
    }
}

/// Shared runtime state synchronized between the keyboard hook, tray menu, and Settings UI.
pub struct SharedState {
    pub engine: ImeEngine,
    pub config: AppConfig,
    pub macros: MacroTable,
    pub english_macro_buf: String,
    pub game_tracker: GameFriendlyTracker,
    pub app_cache: AppCache,
    pub hotkey: HotkeyTracker,
    pub last_non_excluded_app: String,
    pub tray_hwnd: usize,
}

impl SharedState {
    pub fn new(config: AppConfig, macros: MacroTable) -> Self {
        let engine = ImeEngine::new(config.core);
        Self {
            engine,
            config,
            macros,
            english_macro_buf: String::with_capacity(MAX_WORD_LEN),
            game_tracker: GameFriendlyTracker::new(),
            app_cache: AppCache::new(),
            hotkey: HotkeyTracker::new(),
            last_non_excluded_app: String::new(),
            tray_hwnd: 0,
        }
    }

    /// Reloads `macros.txt` from disk into the active table.
    pub fn reload_macros(&mut self) {
        self.macros = AppConfig::load_macros();
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();

/// Initializes global hook state (safe to call once at startup).
#[allow(dead_code)]
pub fn init_state(config: AppConfig, macros: MacroTable) {
    let _ = STATE.set(Mutex::new(SharedState::new(config, macros)));
}

/// Returns a reference to the global shared state mutex once initialized.
#[allow(dead_code)]
pub fn global_state() -> Option<&'static Mutex<SharedState>> {
    STATE.get()
}

/// Updates an English-mode macro tracking buffer for one typed character.
/// Returns `Some((backspaces, replacement_with_delim))` when a macro triggers.
pub fn step_english_macro(
    buf: &mut String,
    ch: char,
    macros: &MacroTable,
) -> Option<(u8, String)> {
    if is_macro_trigger_char(ch) {
        let result = macros.expand(buf).map(|expanded| {
            let bs = buf.chars().count().min(u8::MAX as usize) as u8;
            let mut out = String::with_capacity(expanded.len() + 4);
            out.push_str(&expanded);
            out.push(ch);
            (bs, out)
        });
        buf.clear();
        return result;
    }

    if ch.is_ascii_alphanumeric() {
        if buf.len() < MAX_WORD_LEN {
            buf.push(ch);
        } else {
            buf.clear();
        }
    } else {
        buf.clear();
    }
    None
}

/// Converts a US-layout virtual-key code into a printable ASCII character.
pub fn vk_to_char(vk: u32, shift: bool, caps_lock: bool) -> Option<char> {
    if (0x41..=0x5A).contains(&vk) {
        let upper = shift ^ caps_lock;
        let ch = if upper { vk as u8 } else { (vk + 32) as u8 };
        return Some(ch as char);
    }

    if (0x30..=0x39).contains(&vk) {
        if shift {
            let sym = match vk {
                0x31 => '!',
                0x32 => '@',
                0x33 => '#',
                0x34 => '$',
                0x35 => '%',
                0x36 => '^',
                0x37 => '&',
                0x38 => '*',
                0x39 => '(',
                _ => ')',
            };
            return Some(sym);
        }
        return Some(vk as u8 as char);
    }

    let ch = match vk {
        VK_SPACE => ' ',
        VK_OEM_1 => if shift { ':' } else { ';' },
        VK_OEM_PLUS => if shift { '+' } else { '=' },
        VK_OEM_COMMA => if shift { '<' } else { ',' },
        VK_OEM_MINUS => if shift { '_' } else { '-' },
        VK_OEM_PERIOD => if shift { '>' } else { '.' },
        VK_OEM_2 => if shift { '?' } else { '/' },
        VK_OEM_3 => if shift { '~' } else { '`' },
        VK_OEM_4 => if shift { '{' } else { '[' },
        VK_OEM_5 => if shift { '|' } else { '\\' },
        VK_OEM_6 => if shift { '}' } else { ']' },
        VK_OEM_7 => if shift { '"' } else { '\'' },
        _ => return None,
    };
    Some(ch)
}

/// Returns `true` for navigation/editing keys that invalidate the active word buffer.
pub const fn is_reset_vk(vk: u32) -> bool {
    matches!(
        vk,
        VK_LEFT
            | VK_UP
            | VK_RIGHT
            | VK_DOWN
            | VK_HOME
            | VK_END
            | VK_PRIOR
            | VK_NEXT
            | VK_DELETE
            | VK_ESCAPE
            | VK_INSERT
    )
}

/// Returns `true` for keys that finalize/commit the active word buffer before passing through.
pub const fn is_commit_vk(vk: u32) -> bool {
    matches!(vk, VK_RETURN | VK_TAB)
}

/// Outcome of feeding a keyboard event to [`HotkeyTracker`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeyDecision {
    /// `true` when the V/E toggle hotkey fired on this event.
    pub toggled: bool,
    /// `true` when the keystroke itself should be swallowed (e.g. `Alt+Z`).
    pub suppress: bool,
}

/// Tracks chorded toggle hotkeys (`Ctrl+Shift` on clean release, or `Alt+Z` on key-down).
#[derive(Debug, Clone, Copy, Default)]
pub struct HotkeyTracker {
    ctrl_down: bool,
    shift_down: bool,
    alt_down: bool,
    chord_armed: bool,
    other_key_pressed: bool,
}

impl HotkeyTracker {
    pub const fn new() -> Self {
        Self {
            ctrl_down: false,
            shift_down: false,
            alt_down: false,
            chord_armed: false,
            other_key_pressed: false,
        }
    }

    /// Processes a raw key transition and reports whether `hotkey` fired.
    pub fn on_key(&mut self, vk: u32, is_down: bool, hotkey: ToggleHotkey) -> HotkeyDecision {
        let is_ctrl = matches!(vk, VK_CONTROL | VK_LCONTROL | VK_RCONTROL);
        let is_shift = matches!(vk, VK_SHIFT | VK_LSHIFT | VK_RSHIFT);
        let is_alt = matches!(vk, VK_MENU | VK_LMENU | VK_RMENU);

        if is_ctrl {
            self.ctrl_down = is_down;
        } else if is_shift {
            self.shift_down = is_down;
        } else if is_alt {
            self.alt_down = is_down;
        }

        match hotkey {
            ToggleHotkey::CtrlShift => {
                if is_ctrl || is_shift {
                    if is_down {
                        if self.ctrl_down && self.shift_down && !self.other_key_pressed {
                            self.chord_armed = true;
                        }
                    } else if self.chord_armed && !self.other_key_pressed {
                        self.chord_armed = false;
                        return HotkeyDecision {
                            toggled: true,
                            suppress: false,
                        };
                    } else if !self.ctrl_down && !self.shift_down {
                        self.chord_armed = false;
                        self.other_key_pressed = false;
                    }
                    if !self.ctrl_down && !self.shift_down {
                        self.other_key_pressed = false;
                    }
                } else if is_down {
                    // Any non-modifier key (e.g. Ctrl+Shift+C, Ctrl+Shift+P) cancels the chord.
                    if self.ctrl_down || self.shift_down || self.chord_armed {
                        self.other_key_pressed = true;
                        self.chord_armed = false;
                    }
                }
                HotkeyDecision {
                    toggled: false,
                    suppress: false,
                }
            }
            ToggleHotkey::AltZ => {
                let is_z = vk == b'Z' as u32;
                if is_down && is_z && self.alt_down && !self.ctrl_down && !self.shift_down {
                    return HotkeyDecision {
                        toggled: true,
                        suppress: true,
                    };
                }
                HotkeyDecision {
                    toggled: false,
                    suppress: false,
                }
            }
        }
    }
}

#[allow(dead_code)]
pub const fn is_caps_vk(vk: u32) -> bool {
    vk == VK_CAPITAL
}

// -----------------------------------------------------------------------------
// Windows WH_KEYBOARD_LL Integration (zero-panic)
// -----------------------------------------------------------------------------

#[cfg(windows)]
pub fn install_hook() -> Result<crate::win32::os::HHOOK, u32> {
    use crate::win32::WH_KEYBOARD_LL;
    use crate::win32::os::{GetLastError, GetModuleHandleW, SetWindowsHookExW};

    // SAFETY: Module handle belongs to the current process, and `low_level_keyboard_proc`
    // has the exact `HOOKPROC` ABI signature and never panics.
    unsafe {
        let hmod = GetModuleHandleW(core::ptr::null());
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), hmod, 0);
        if hook == 0 {
            Err(GetLastError())
        } else {
            Ok(hook)
        }
    }
}

#[cfg(windows)]
pub fn uninstall_hook(hook: crate::win32::os::HHOOK) {
    if hook != 0 {
        // SAFETY: `hook` is a valid non-null handle returned by `SetWindowsHookExW`.
        unsafe {
            let _ = crate::win32::os::UnhookWindowsHookEx(hook);
        }
    }
}

#[cfg(windows)]
unsafe extern "system" fn low_level_keyboard_proc(
    n_code: i32,
    w_param: usize,
    l_param: isize,
) -> isize {
    use crate::app_detect::query_foreground_window;
    use crate::evkey_fixes::detect_send_strategy;
    use crate::sender::{VIETKEY_EXTRA_INFO, send_replacement};
    use crate::tray::WM_APP_UPDATE_TRAY;
    use crate::win32::os::{
        CallNextHookEx, GetAsyncKeyState, GetKeyState, KBDLLHOOKSTRUCT, PostMessageW,
    };
    use crate::win32::{
        LLKHF_INJECTED, VK_BACK, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT, WM_KEYDOWN,
        WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
    };
    use vietkey_core::KeyAction;

    // SAFETY: Passing through immediately when n_code < 0 or l_param == 0 obeys Win32 contract.
    if n_code < 0 || l_param == 0 {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // SAFETY: Win32 guarantees `l_param` points to a valid `KBDLLHOOKSTRUCT` when n_code >= 0.
    let kb = unsafe { &*(l_param as *const KBDLLHOOKSTRUCT) };

    // Ignore events synthesized by ourselves or any other software injector.
    if kb.dw_extra_info == VIETKEY_EXTRA_INFO || (kb.flags & LLKHF_INJECTED) != 0 {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    let msg = w_param as u32;
    let is_down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
    let is_up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
    if !is_down && !is_up {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    let Some(mutex) = global_state() else {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    };

    // Never block inside WH_KEYBOARD_LL: skip if contended or poisoned.
    let Ok(mut state) = mutex.try_lock() else {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    };

    // 1. Toggle hotkey & quick-recover shortcut (`Ctrl+Shift+F9`) run even in English mode.
    let key_down = |vk: u32| -> bool {
        // SAFETY: `GetAsyncKeyState` is safe to read inside `WH_KEYBOARD_LL`.
        unsafe { (GetAsyncKeyState(vk as i32) as u16) & 0x8000 != 0 }
    };

    let toggle_hotkey = state.config.toggle_hotkey;
    let decision = state.hotkey.on_key(kb.vk_code, is_down, toggle_hotkey);

    // Quick recover selected text (`Ctrl+Shift+F9`) on background thread (never blocks hook).
    if is_down && kb.vk_code == crate::win32::VK_F9 && key_down(VK_CONTROL) && key_down(VK_SHIFT) {
        let method = state.config.core.input_method;
        let tone_style = state.config.core.tone_style;
        state.engine.reset();
        state.english_macro_buf.clear();
        crate::clipboard::os::spawn_quick_recover_selection(method, tone_style);
        return 1;
    }

    // Track repeated key holds for Game-Friendly Telex.
    let is_key_repeat = state.game_tracker.on_key(kb.vk_code, is_down);

    if decision.toggled {
        state.config.core.enabled = !state.config.core.enabled;
        let core_cfg = state.config.core;
        if state.config.smart_switch && !state.last_non_excluded_app.is_empty() {
            let app = state.last_non_excluded_app.clone();
            state.config.remember_mode(&app, core_cfg.enabled);
        }
        state.engine.set_config(core_cfg);
        state.english_macro_buf.clear();
        if state.tray_hwnd != 0 {
            let hwnd = state.tray_hwnd as crate::win32::os::HWND;
            // SAFETY: Posting WM_APP_UPDATE_TRAY to our own hidden tray window is async & safe.
            unsafe {
                let _ = PostMessageW(hwnd, WM_APP_UPDATE_TRAY, 0, 0);
            }
        }
        if decision.suppress {
            return 1;
        }
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    if !is_down {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 2. Skip modifier key presses themselves.
    if matches!(
        kb.vk_code,
        VK_SHIFT
            | VK_CONTROL
            | VK_MENU
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
            | VK_CAPITAL
    ) {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 3. Foreground window detection, Exclude Apps & Smart Switch (cached by HWND).
    let (hwnd, fresh_info) = query_foreground_window();
    let SharedState {
        engine,
        config,
        macros,
        english_macro_buf,
        app_cache,
        last_non_excluded_app,
        tray_hwnd,
        ..
    } = &mut *state;
    let (hwnd_changed, app_info, is_excluded) =
        app_cache.update_with(hwnd, config, || fresh_info);
    let strategy = detect_send_strategy(
        &app_info.exe_name,
        &app_info.window_class,
        config.fix_browser_autosuggest,
    );

    if hwnd_changed {
        engine.reset();
        english_macro_buf.clear();
        if !app_info.exe_name.is_empty() && !is_excluded {
            *last_non_excluded_app = app_info.exe_name.clone();
            if config.smart_switch
                && let Some(remembered) = config.remembered_mode(&app_info.exe_name)
                && remembered != config.core.enabled
            {
                config.core.enabled = remembered;
                engine.set_config(config.core);
                if *tray_hwnd != 0 {
                    // SAFETY: Async notification to update tray icon & float badge.
                    unsafe {
                        let _ = PostMessageW(*tray_hwnd as crate::win32::os::HWND, WM_APP_UPDATE_TRAY, 0, 0);
                    }
                }
            }
        }
    }

    let vn_enabled = config.core.enabled;
    let macro_in_en = config.macro_enabled && config.macro_in_english;
    if !vn_enabled && !macro_in_en {
        english_macro_buf.clear();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    if is_excluded {
        english_macro_buf.clear();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 4. Bypass shortcuts when Ctrl, Alt, or Win is held.
    if key_down(VK_CONTROL) || key_down(VK_MENU) || key_down(VK_LWIN) || key_down(VK_RWIN) {
        engine.reset();
        english_macro_buf.clear();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 5. Game-Friendly Telex: bypass repeated held letter keys (e.g. WASD movement).
    if config.game_friendly_telex && is_key_repeat && kb.vk_code != VK_BACK {
        engine.reset();
        english_macro_buf.clear();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    let re_emit_vk = |vk_code: u32| {
        let vk = vk_code as u16;
        let inputs = [
            crate::win32::os::INPUT::keyboard_vk(vk, false, VIETKEY_EXTRA_INFO),
            crate::win32::os::INPUT::keyboard_vk(vk, true, VIETKEY_EXTRA_INFO),
        ];
        // SAFETY: Valid stack array of two `INPUT` structs.
        unsafe {
            let _ = crate::win32::os::SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                core::mem::size_of::<crate::win32::os::INPUT>() as i32,
            );
        }
    };

    // 6. English-mode macro-only path.
    if !config.core.enabled {
        if is_reset_vk(kb.vk_code) {
            english_macro_buf.clear();
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        }
        if kb.vk_code == VK_BACK {
            let _ = english_macro_buf.pop();
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        }
        if is_commit_vk(kb.vk_code) {
            let maybe = if kb.vk_code == crate::win32::VK_RETURN {
                macros.expand(english_macro_buf).map(|expanded| {
                    let bs = english_macro_buf.chars().count().min(u8::MAX as usize) as u8;
                    (bs, expanded)
                })
            } else {
                None
            };
            english_macro_buf.clear();
            if let Some((bs, expanded)) = maybe {
                let _ = send_replacement(bs, &expanded, strategy);
                re_emit_vk(kb.vk_code);
                return 1;
            }
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        }
        let shift = key_down(VK_SHIFT);
        // SAFETY: `GetKeyState` safely reads the Caps Lock toggle bit (low bit).
        let caps_lock = unsafe { (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0 };
        let Some(ch) = vk_to_char(kb.vk_code, shift, caps_lock) else {
            english_macro_buf.clear();
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        };
        if let Some((bs, out)) = step_english_macro(english_macro_buf, ch, macros) {
            let _ = send_replacement(bs, &out, strategy);
            return 1;
        }
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 7. Vietnamese mode: Esc raw restore, navigation, commit, macro expansion, and backspace.
    if kb.vk_code == crate::win32::VK_ESCAPE
        && config.esc_restore_raw
        && engine.has_active_modified_word()
    {
        if let KeyAction::Replace { backspaces, text } = engine.restore_raw() {
            let _ = send_replacement(backspaces, text.as_str(), strategy);
            return 1;
        }
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    if is_reset_vk(kb.vk_code) {
        engine.reset();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    let action = if kb.vk_code == VK_BACK {
        engine.process_backspace()
    } else if is_commit_vk(kb.vk_code) {
        if config.macro_enabled && kb.vk_code == crate::win32::VK_RETURN {
            let raw = engine.raw_word();
            let composed = engine.current_word();
            if !raw.is_empty()
                && let Some(expanded) = macros.expand_pair(raw.as_str(), composed.as_str())
            {
                let bs = composed.chars().count().min(u8::MAX as usize) as u8;
                engine.reset();
                let _ = send_replacement(bs, &expanded, strategy);
                re_emit_vk(kb.vk_code);
                return 1;
            }
        }
        engine.commit()
    } else {
        let shift = key_down(VK_SHIFT);
        // SAFETY: `GetKeyState` safely reads the Caps Lock toggle bit (low bit).
        let caps_lock = unsafe { (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0 };
        let Some(ch) = vk_to_char(kb.vk_code, shift, caps_lock) else {
            engine.reset();
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        };
        if config.macro_enabled && is_macro_trigger_char(ch) {
            let raw = engine.raw_word();
            let composed = engine.current_word();
            if !raw.is_empty()
                && let Some(expanded) = macros.expand_pair(raw.as_str(), composed.as_str())
            {
                let bs = composed.chars().count().min(u8::MAX as usize) as u8;
                engine.reset();
                let mut out = String::with_capacity(expanded.len() + 4);
                out.push_str(&expanded);
                out.push(ch);
                let _ = send_replacement(bs, &out, strategy);
                return 1;
            }
        }
        engine.process_key(ch)
    };

    match action {
        KeyAction::PassThrough => unsafe { CallNextHookEx(0, n_code, w_param, l_param) },
        KeyAction::Replace { backspaces, text } => {
            let _ = send_replacement(backspaces, text.as_str(), strategy);
            if is_commit_vk(kb.vk_code) {
                re_emit_vk(kb.vk_code);
            }
            1
        }
    }
}
