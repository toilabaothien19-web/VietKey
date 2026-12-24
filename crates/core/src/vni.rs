//! VNI input method key classification.

use crate::letter::Tone;

/// Semantic action triggered by a VNI numeric keystroke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VniAction {
    /// Tone keys (`1`..=`5`).
    Tone(Tone),
    /// Circumflex (`6`: `a` -> `â`, `e` -> `ê`, `o` -> `ô`).
    Circumflex,
    /// Horn (`7`: `o` -> `ơ`, `u` -> `ư`, `uo` -> `ươ`).
    Horn,
    /// Breve (`8`: `a` -> `ă`).
    Breve,
    /// Stroke (`9`: `d` -> `đ`).
    StrokeD,
    /// Remove tone or diacritic mark (`0`).
    RemoveMark,
    /// Regular non-VNI character.
    Plain,
}

/// Maps a character to its potential [`VniAction`].
#[inline]
pub const fn classify_vni_key(ch: char) -> VniAction {
    match ch {
        '1' => VniAction::Tone(Tone::Acute),
        '2' => VniAction::Tone(Tone::Grave),
        '3' => VniAction::Tone(Tone::Hook),
        '4' => VniAction::Tone(Tone::Tilde),
        '5' => VniAction::Tone(Tone::Dot),
        '6' => VniAction::Circumflex,
        '7' => VniAction::Horn,
        '8' => VniAction::Breve,
        '9' => VniAction::StrokeD,
        '0' => VniAction::RemoveMark,
        _ => VniAction::Plain,
    }
}
