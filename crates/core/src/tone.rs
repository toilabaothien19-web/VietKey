//! Vietnamese tone placement rules supporting both Modern/New style (`hoà`, `tuý`, `khoẻ`)
//! and Traditional/Old style (`hòa`, `túy`, `khỏe`).

use crate::letter::{Letter, Tone, VowelMark};
use crate::syllable::SyllableParts;

/// Tone mark placement convention for open `oa`, `oe`, `uy` syllables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToneStyle {
    /// Kiểu mới (Modern): `hoà`, `khoẻ`, `tuý`, `thuỷ`.
    #[default]
    New,
    /// Kiểu cũ (Traditional): `hòa`, `khỏe`, `túy`, `thủy`.
    Old,
}

/// Determines the exact vowel index within `letters` that should carry the tone mark.
/// Returns `None` if there is no vowel in the nucleus.
pub fn find_tone_target(
    letters: &[Letter],
    parts: SyllableParts,
    style: ToneStyle,
) -> Option<usize> {
    let vowels = &letters[parts.onset_end..parts.vowel_end];
    let vlen = vowels.len();
    if vlen == 0 {
        return None;
    }
    if vlen == 1 {
        return Some(parts.onset_end);
    }

    let has_coda = parts.has_coda(letters.len());

    if vlen == 2 {
        let m0 = vowels[0].mark != VowelMark::None;
        let m1 = vowels[1].mark != VowelMark::None;

        // If both are marked (`ươ`), or only the second is marked (`iê, yê, uê, uô, uơ, uâ, oă`),
        // tone always lands on the second vowel.
        if m1 {
            return Some(parts.onset_end + 1);
        }
        // If only the first is marked (`ây, âu, ơi, ôi, ưi, ưa, ưu, êu`), tone lands on the first.
        if m0 {
            return Some(parts.onset_end);
        }

        // Neither vowel has a diacritic mark:
        if has_coda {
            // Closed syllable (`hoàn`, `khoét`, `tuýt`, or mid-typing `tién`->`tiến`, `muón`->`muốn`):
            // tone goes on the second vowel.
            return Some(parts.onset_end + 1);
        }

        // Open syllable with 2 plain vowels:
        // Only `oa`, `oe`, `uy` differ between New (`hoà`, `khoẻ`, `tuý`) and Old (`hòa`, `khỏe`, `túy`).
        let is_oa_oe_uy = matches!(
            (vowels[0].base, vowels[1].base),
            ('o', 'a') | ('o', 'e') | ('u', 'y')
        );
        if is_oa_oe_uy {
            return match style {
                ToneStyle::New => Some(parts.onset_end + 1),
                ToneStyle::Old => Some(parts.onset_end),
            };
        }

        // All other open 2-vowel diphthongs (`ai, ao, au, ay, eo, ia, iu, oi, ua, ui`)
        // always place the tone on the first vowel in both styles.
        return Some(parts.onset_end);
    }

    // 3+ vowels:
    // Special case: `uyê` (`nguyễn`, `chuyển`, `tuyến`, `huyện`) -> tone on `ê` (index 2).
    if vowels[2].mark != VowelMark::None {
        return Some(parts.onset_end + 2);
    }
    // All other 3-vowel triphthongs (`iêu, yêu, uôi, ươi, ươu, oai, oay, oao, oeo, uai, uay, uây, uya`)
    // place the tone on the middle vowel (index 1).
    Some(parts.onset_end + 1)
}

/// Finds any tone currently present anywhere in `letters`.
pub fn current_tone(letters: &[Letter]) -> Tone {
    for l in letters {
        if l.tone.is_some() {
            return l.tone;
        }
    }
    Tone::None
}

/// Clears all tone marks in `letters` and places `tone` at the canonical target position.
/// Returns `true` if a target vowel existed and `tone` was placed (or cleared when `Tone::None`).
pub fn apply_tone(letters: &mut [Letter], tone: Tone, style: ToneStyle) -> bool {
    for l in letters.iter_mut() {
        l.tone = Tone::None;
    }
    if !tone.is_some() {
        return true;
    }
    let parts = SyllableParts::parse(letters);
    if let Some(target) = find_tone_target(letters, parts, style) {
        letters[target].tone = tone;
        true
    } else {
        false
    }
}

/// Re-computes and relocates any existing tone in `letters` after vowels/marks/coda changed.
pub fn reposition_tone(letters: &mut [Letter], style: ToneStyle) {
    let tone = current_tone(letters);
    if tone.is_some() {
        let _ = apply_tone(letters, tone, style);
    }
}
