//! Unicode Clipboard conversion tools and `Ctrl+Shift+F9` reverse-type recovery.

use vietkey_core::{
    InputMethod, ToneStyle, convert_raw_to_vietnamese, remove_diacritics, to_lowercase,
    to_sentence_case, to_uppercase,
};

/// Supported text transformations over clipboard content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipboardAction {
    Uppercase,
    Lowercase,
    SentenceCase,
    RemoveDiacritics,
    RecoverVietnamese,
}

/// Applies a [`ClipboardAction`] to a UTF-8 string.
pub fn transform_text(
    input: &str,
    action: ClipboardAction,
    method: InputMethod,
    tone_style: ToneStyle,
) -> String {
    match action {
        ClipboardAction::Uppercase => to_uppercase(input),
        ClipboardAction::Lowercase => to_lowercase(input),
        ClipboardAction::SentenceCase => to_sentence_case(input),
        ClipboardAction::RemoveDiacritics => remove_diacritics(input),
        ClipboardAction::RecoverVietnamese => convert_raw_to_vietnamese(input, method, tone_style),
    }
}

#[cfg(windows)]
pub mod os {
    use vietkey_core::{InputMethod, ToneStyle};

    use super::{ClipboardAction, transform_text};
    use crate::sender::VIETKEY_EXTRA_INFO;
    use crate::win32::os::{
        CloseClipboard, EmptyClipboard, GetClipboardData, GlobalAlloc, GlobalFree, GlobalLock,
        GlobalUnlock, INPUT, OpenClipboard, SendInput, SetClipboardData, Sleep,
    };
    use crate::win32::{CF_UNICODETEXT, GMEM_MOVEABLE, VK_C, VK_CONTROL, VK_SHIFT, VK_V};

    /// Reads UTF-16 text from the Windows clipboard (`CF_UNICODETEXT`).
    pub fn read_unicode_text() -> Option<String> {
        // SAFETY: Always pairs `OpenClipboard` with `CloseClipboard`, and `GlobalLock` with `GlobalUnlock`.
        unsafe {
            if OpenClipboard(0) == 0 {
                return None;
            }
            let hdata = GetClipboardData(CF_UNICODETEXT);
            let result = if hdata != 0 {
                let ptr = GlobalLock(hdata) as *const u16;
                if !ptr.is_null() {
                    let mut len = 0usize;
                    while len < 1_048_576 && *ptr.add(len) != 0 {
                        len += 1;
                    }
                    let slice = core::slice::from_raw_parts(ptr, len);
                    let text = String::from_utf16_lossy(slice);
                    let _ = GlobalUnlock(hdata);
                    Some(text)
                } else {
                    None
                }
            } else {
                None
            };
            let _ = CloseClipboard();
            result
        }
    }

    /// Writes UTF-16 text to the Windows clipboard (`CF_UNICODETEXT`).
    pub fn write_unicode_text(text: &str) -> bool {
        let wide: Vec<u16> = text.encode_utf16().chain(core::iter::once(0)).collect();
        let bytes = wide.len() * core::mem::size_of::<u16>();

        // SAFETY: Allocates moveable global memory, copies NUL-terminated UTF-16, and transfers
        // ownership to Windows on successful `SetClipboardData` (frees on failure).
        unsafe {
            if OpenClipboard(0) == 0 {
                return false;
            }
            let _ = EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if hmem == 0 {
                let _ = CloseClipboard();
                return false;
            }
            let dst = GlobalLock(hmem) as *mut u16;
            if dst.is_null() {
                let _ = GlobalFree(hmem);
                let _ = CloseClipboard();
                return false;
            }
            core::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
            let _ = GlobalUnlock(hmem);

            let ok = SetClipboardData(CF_UNICODETEXT, hmem) != 0;
            if !ok {
                let _ = GlobalFree(hmem);
            }
            let _ = CloseClipboard();
            ok
        }
    }

    /// Converts the current clipboard text in place using `action`.
    pub fn convert_clipboard(
        action: ClipboardAction,
        method: InputMethod,
        tone_style: ToneStyle,
    ) -> bool {
        let Some(src) = read_unicode_text() else {
            return false;
        };
        if src.is_empty() {
            return false;
        }
        let converted = transform_text(&src, action, method, tone_style);
        write_unicode_text(&converted)
    }

    fn send_ctrl_key(key_vk: u16) {
        let inputs = [
            // Ensure Shift is up so Ctrl+Shift+C (DevTools) isn't triggered accidentally.
            INPUT::keyboard_vk(VK_SHIFT as u16, true, VIETKEY_EXTRA_INFO),
            INPUT::keyboard_vk(VK_CONTROL as u16, false, VIETKEY_EXTRA_INFO),
            INPUT::keyboard_vk(key_vk, false, VIETKEY_EXTRA_INFO),
            INPUT::keyboard_vk(key_vk, true, VIETKEY_EXTRA_INFO),
            INPUT::keyboard_vk(VK_CONTROL as u16, true, VIETKEY_EXTRA_INFO),
        ];
        // SAFETY: Valid contiguous stack array of `INPUT` structs.
        unsafe {
            let _ = SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                core::mem::size_of::<INPUT>() as i32,
            );
        }
    }

    /// Runs `Ctrl+C` -> recover Vietnamese -> `Ctrl+V` on a background thread so
    /// `WH_KEYBOARD_LL` never blocks.
    pub fn spawn_quick_recover_selection(method: InputMethod, tone_style: ToneStyle) {
        let _ = std::thread::spawn(move || {
            // SAFETY: Short sleeps allow modifier keys to settle before copying/pasting.
            unsafe {
                Sleep(60);
            }
            send_ctrl_key(VK_C as u16);
            unsafe {
                Sleep(80);
            }
            if convert_clipboard(ClipboardAction::RecoverVietnamese, method, tone_style) {
                unsafe {
                    Sleep(30);
                }
                send_ctrl_key(VK_V as u16);
            }
        });
    }
}
