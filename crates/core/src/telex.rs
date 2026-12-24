//! Telex input method key classification.

use crate::letter::Tone;

/// Semantic action triggered by a Telex keystroke.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TelexAction {
    /// Tone key (`s`, `f`, `r`, `x`, `j`).
    Tone(Tone),
    /// Remove tone (`z`).
    RemoveTone,
    /// Circumflex on matching vowel (`a` -> `â`, `e` -> `ê`, `o` -> `ô`).
    Circumflex(char),
    /// Stroke on initial `d` (`d` -> `đ`).
    StrokeD,
    /// Horn/Breve modifier (`w`: `a` -> `ă`, `o` -> `ơ`, `u` -> `ư`, `uo` -> `ươ`, or standalone `ư`).
    HornOrBreve,
    /// Regular letter / non-modifier character.
    Plain,
}

/// Maps a lowercase ASCII character to its potential [`TelexAction`].
#[inline]
pub const fn classify_telex_key(lower: char) -> TelexAction {
    match lower {
        's' => TelexAction::Tone(Tone::Acute),
        'f' => TelexAction::Tone(Tone::Grave),
        'r' => TelexAction::Tone(Tone::Hook),
        'x' => TelexAction::Tone(Tone::Tilde),
        'j' => TelexAction::Tone(Tone::Dot),
        'z' => TelexAction::RemoveTone,
        'a' => TelexAction::Circumflex('a'),
        'e' => TelexAction::Circumflex('e'),
        'o' => TelexAction::Circumflex('o'),
        'd' => TelexAction::StrokeD,
        'w' => TelexAction::HornOrBreve,
        _ => TelexAction::Plain,
    }
}
