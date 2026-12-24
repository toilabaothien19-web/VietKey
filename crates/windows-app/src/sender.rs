//! Batched Unicode `SendInput` sender tagged with a unique `dwExtraInfo` marker.

use crate::evkey_fixes::SendStrategy;
use crate::win32::VK_BACK;

/// Unique signature stamped on every synthetic keystroke emitted by VietKey-RS
/// (`"VKRS"` in ASCII hex) so the keyboard hook never re-processes its own output.
pub const VIETKEY_EXTRA_INFO: usize = 0x564B_5253;

/// Zero-Width Space used to cleanly clear inline autocomplete selection in browsers & Excel.
pub const ZERO_WIDTH_SPACE: u16 = 0x200B;

/// Cross-platform representation of a single synthetic keyboard event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    VirtualKey { vk: u16, key_up: bool },
    Unicode { utf16: u16, key_up: bool },
}

/// Builds the minimal sequence of key-down / key-up events to replace `backspaces`
/// preceding characters with `text` using the chosen [`SendStrategy`].
pub fn build_input_plan(backspaces: u8, text: &str, strategy: SendStrategy) -> Vec<KeyEvent> {
    let mut events = Vec::with_capacity((backspaces as usize + text.len() + 2) * 2);

    let effective_backspaces = if strategy == SendStrategy::AutoSuggestFix && backspaces > 0 {
        events.push(KeyEvent::Unicode {
            utf16: ZERO_WIDTH_SPACE,
            key_up: false,
        });
        events.push(KeyEvent::Unicode {
            utf16: ZERO_WIDTH_SPACE,
            key_up: true,
        });
        backspaces.saturating_add(1)
    } else {
        backspaces
    };

    for _ in 0..effective_backspaces {
        events.push(KeyEvent::VirtualKey {
            vk: VK_BACK as u16,
            key_up: false,
        });
        events.push(KeyEvent::VirtualKey {
            vk: VK_BACK as u16,
            key_up: true,
        });
    }

    let mut utf16_buf = [0u16; 2];
    for ch in text.chars() {
        for &unit in ch.encode_utf16(&mut utf16_buf).iter() {
            events.push(KeyEvent::Unicode {
                utf16: unit,
                key_up: false,
            });
            events.push(KeyEvent::Unicode {
                utf16: unit,
                key_up: true,
            });
        }
    }

    events
}

/// Dispatches the entire replacement atomically via a single Win32 `SendInput` call.
#[cfg(windows)]
pub fn send_replacement(backspaces: u8, text: &str, strategy: SendStrategy) -> u32 {
    use crate::win32::os::{INPUT, SendInput};

    let plan = build_input_plan(backspaces, text, strategy);
    if plan.is_empty() {
        return 0;
    }

    let mut inputs = Vec::with_capacity(plan.len());
    for event in plan {
        let input = match event {
            KeyEvent::VirtualKey { vk, key_up } => {
                INPUT::keyboard_vk(vk, key_up, VIETKEY_EXTRA_INFO)
            }
            KeyEvent::Unicode { utf16, key_up } => {
                INPUT::keyboard_unicode(utf16, key_up, VIETKEY_EXTRA_INFO)
            }
        };
        inputs.push(input);
    }

    // SAFETY: `inputs` is a contiguous initialized array of ABI-verified `INPUT` structs.
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            core::mem::size_of::<INPUT>() as i32,
        )
    }
}
