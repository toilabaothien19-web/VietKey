//! Low-level keyboard hook (`WH_KEYBOARD_LL`), VK translation, and hotkey tracking.
//!
//! Strictly zero-panic inside the hook callback (no `.unwrap()`, `.expect()`, or `panic!()`).

use std::sync::{Mutex, OnceLock};
use vietkey_core::ImeEngine;

use crate::app_detect::AppCache;
use crate::config::{AppConfig, ToggleHotkey};
use crate::win32::{
    VK_CAPITAL, VK_CONTROL, VK_DELETE, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_INSERT,
    VK_LCONTROL, VK_LEFT, VK_LMENU, VK_LSHIFT, VK_MENU, VK_NEXT, VK_OEM_1, VK_OEM_2, VK_OEM_3,
    VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD,
    VK_OEM_PLUS, VK_PRIOR, VK_RCONTROL, VK_RIGHT, VK_RMENU, VK_RSHIFT, VK_RETURN, VK_SHIFT,
    VK_SPACE, VK_TAB, VK_UP,
};

/// Shared runtime state synchronized between the keyboard hook and the tray UI.
pub struct SharedState {
    pub engine: ImeEngine,
    pub config: AppConfig,
    pub app_cache: AppCache,
    pub hotkey: HotkeyTracker,
    pub last_non_excluded_app: String,
    pub tray_hwnd: usize,
}

impl SharedState {
    pub fn new(config: AppConfig) -> Self {
        let engine = ImeEngine::new(config.core);
        Self {
            engine,
            config,
            app_cache: AppCache::new(),
            hotkey: HotkeyTracker::new(),
            last_non_excluded_app: String::new(),
            tray_hwnd: 0,
        }
    }
}

static STATE: OnceLock<Mutex<SharedState>> = OnceLock::new();

/// Initializes global hook state (safe to call once at startup).
#[allow(dead_code)]
pub fn init_state(config: AppConfig) {
    let _ = STATE.set(Mutex::new(SharedState::new(config)));
}

/// Returns a reference to the global shared state mutex once initialized.
#[allow(dead_code)]
pub fn global_state() -> Option<&'static Mutex<SharedState>> {
    STATE.get()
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

    // 1. Toggle hotkey processing runs even when IME is currently in English mode.
    let toggle_hotkey = state.config.toggle_hotkey;
    let decision = state.hotkey.on_key(kb.vk_code, is_down, toggle_hotkey);
    if decision.toggled {
        state.config.core.enabled = !state.config.core.enabled;
        let core_cfg = state.config.core;
        state.engine.set_config(core_cfg);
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

    if !is_down || !state.config.core.enabled {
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

    // 3. Foreground window detection & Exclude Apps check (cached by HWND).
    let (hwnd, fresh_info) = query_foreground_window();
    let SharedState {
        engine,
        config,
        app_cache,
        last_non_excluded_app,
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
        if !app_info.exe_name.is_empty() && !is_excluded {
            *last_non_excluded_app = app_info.exe_name.clone();
        }
    }

    if is_excluded {
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 4. Bypass shortcuts when Ctrl, Alt, or Win is held.
    let key_down = |vk: u32| -> bool {
        // SAFETY: `GetAsyncKeyState` is safe to read inside `WH_KEYBOARD_LL`.
        unsafe { (GetAsyncKeyState(vk as i32) as u16) & 0x8000 != 0 }
    };
    if key_down(VK_CONTROL) || key_down(VK_MENU) || key_down(VK_LWIN) || key_down(VK_RWIN) {
        engine.reset();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    // 5. Navigation, commit, and backspace handling.
    if is_reset_vk(kb.vk_code) {
        engine.reset();
        return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
    }

    let action = if kb.vk_code == VK_BACK {
        engine.process_backspace()
    } else if is_commit_vk(kb.vk_code) {
        engine.commit()
    } else {
        let shift = key_down(VK_SHIFT);
        // SAFETY: `GetKeyState` safely reads the Caps Lock toggle bit (low bit).
        let caps_lock = unsafe { (GetKeyState(VK_CAPITAL as i32) & 0x0001) != 0 };
        let Some(ch) = vk_to_char(kb.vk_code, shift, caps_lock) else {
            engine.reset();
            return unsafe { CallNextHookEx(0, n_code, w_param, l_param) };
        };
        engine.process_key(ch)
    };

    match action {
        KeyAction::PassThrough => unsafe { CallNextHookEx(0, n_code, w_param, l_param) },
        KeyAction::Replace { backspaces, text } => {
            let _ = send_replacement(backspaces, text.as_str(), strategy);
            // If Enter/Tab triggered a commit restore, re-emit or let caller finish by passing
            // through after releasing lock? For commit on Enter/Tab, we already replaced the
            // word; also emit the Enter/Tab keystroke itself so the user doesn't press it twice.
            if is_commit_vk(kb.vk_code) {
                let vk = kb.vk_code as u16;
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
            }
            1
        }
    }
}
