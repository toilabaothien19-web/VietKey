//! Vietnamese phonological spellchecker and English auto-restore detection.
//!
//! All checks operate directly on `&[Letter]` slices with zero heap allocation.

use crate::letter::{Letter, Tone, VowelMark};
use crate::syllable::SyllableParts;

/// Curated sorted list of high-frequency English words whose raw Telex keystrokes
/// happen to produce a phonologically valid Vietnamese syllable (e.g. `rust` -> `rút`,
/// whereas Vietnamese speakers normally type `ruts` -> `rút`).
///
/// Checked case-insensitively on word commit when `auto_restore_english` is enabled.
const AMBIGUOUS_ENGLISH_WORDS: &[&str] = &[
    "best", "bust", "cast", "cost", "dist", "dust", "gene", "gist", "gust", "here", "hist", "host",
    "jest", "last", "list", "lost", "lust", "meme", "mere", "mist", "most", "must", "nest", "past",
    "pest", "post", "reset", "rest", "rust", "test", "theme", "there", "vast", "vest", "war",
    "was", "zest",
];

/// Returns `true` if `raw` (ASCII letters) matches an ambiguous English word in
/// [`AMBIGUOUS_ENGLISH_WORDS`] (case-insensitive, zero heap allocation).
pub fn is_ambiguous_english_word(raw: &[char]) -> bool {
    if raw.len() < 3 || raw.len() > 8 {
        return false;
    }
    let mut lower = [0u8; 8];
    for (i, &ch) in raw.iter().enumerate() {
        if !ch.is_ascii_alphabetic() {
            return false;
        }
        lower[i] = ch.to_ascii_lowercase() as u8;
    }
    let Ok(word) = core::str::from_utf8(&lower[..raw.len()]) else {
        return false;
    };
    AMBIGUOUS_ENGLISH_WORDS.binary_search(&word).is_ok()
}

/// Validates whether `letters` is a valid **in-progress** Vietnamese syllable prefix.
///
/// Returns `false` only when no further Vietnamese keystrokes could turn `letters`
/// into a valid Vietnamese syllable (e.g. `window` -> `ưin`, `async` -> `áyn`,
/// `firefox` -> invalid onset `f`, `workflow` -> invalid coda `r`).
pub fn is_valid_partial(letters: &[Letter], parts: SyllableParts) -> bool {
    if letters.is_empty() {
        return true;
    }
    if parts.has_vowel_after_coda {
        return false;
    }

    let onset = &letters[..parts.onset_end];
    let vowels = &letters[parts.onset_end..parts.vowel_end];
    let coda = &letters[parts.vowel_end..];

    if !is_valid_onset(onset, vowels, false) {
        return false;
    }

    if vowels.is_empty() {
        // Consonants only so far; coda cannot exist without vowels.
        return coda.is_empty();
    }

    if !is_valid_vowels(onset, vowels, coda, false) {
        return false;
    }

    if !is_valid_coda(vowels, coda, false) {
        return false;
    }

    true
}

/// Validates whether `letters` is a **complete**, phonologically valid Vietnamese syllable
/// (called on word commit: Space, Enter, punctuation, etc.).
pub fn is_valid_complete(letters: &[Letter], parts: SyllableParts) -> bool {
    if letters.is_empty() {
        return true;
    }
    if parts.has_vowel_after_coda {
        return false;
    }

    let onset = &letters[..parts.onset_end];
    let vowels = &letters[parts.onset_end..parts.vowel_end];
    let coda = &letters[parts.vowel_end..];

    if vowels.is_empty() {
        // Allow standalone `đ` (e.g. currency symbol `100.000đ` or abbreviation `đ/c`).
        return letters.len() == 1 && letters[0].is_stroke_d;
    }

    if !is_valid_onset(onset, vowels, true) {
        return false;
    }

    if !is_valid_vowels(onset, vowels, coda, true) {
        return false;
    }

    if !is_valid_coda(vowels, coda, true) {
        return false;
    }

    true
}

fn is_valid_onset(onset: &[Letter], vowels: &[Letter], complete: bool) -> bool {
    let valid_shape = match onset.len() {
        0 => true,
        1 => {
            let b = onset[0].base;
            if onset[0].is_stroke_d {
                b == 'd'
            } else {
                matches!(
                    b,
                    'b' | 'c'
                        | 'd'
                        | 'g'
                        | 'h'
                        | 'k'
                        | 'l'
                        | 'm'
                        | 'n'
                        | 'p'
                        | 'q'
                        | 'r'
                        | 's'
                        | 't'
                        | 'v'
                        | 'x'
                )
            }
        }
        2 => {
            if onset[0].is_stroke_d || onset[1].is_stroke_d {
                false
            } else {
                matches!(
                    (onset[0].base, onset[1].base),
                    ('c', 'h')
                        | ('g', 'h')
                        | ('g', 'i')
                        | ('k', 'h')
                        | ('n', 'g')
                        | ('n', 'h')
                        | ('p', 'h')
                        | ('q', 'u')
                        | ('t', 'h')
                        | ('t', 'r')
                )
            }
        }
        3 => {
            !onset[0].is_stroke_d
                && !onset[1].is_stroke_d
                && !onset[2].is_stroke_d
                && onset[0].base == 'n'
                && onset[1].base == 'g'
                && onset[2].base == 'h'
        }
        _ => false,
    };

    if !valid_shape {
        return false;
    }

    // Bare `q` is only valid mid-typing before `u` arrives.
    if onset.len() == 1 && onset[0].base == 'q' {
        return !complete && vowels.is_empty();
    }

    if let Some(first_v) = vowels.first() {
        let vb = first_v.base;
        match onset.len() {
            1 => match onset[0].base {
                // `c` only precedes `a, o, u` (never `e, i, y` -> `cell`, `city`, `cyber`).
                'c' if matches!(vb, 'e' | 'i' | 'y') => return false,
                // `k` only precedes `e, i, y` (never `a, o, u` -> `kafka`, `kotlin`, `karma`).
                'k' if matches!(vb, 'a' | 'o' | 'u') => return false,
                // `g` (without `h`) never precedes `e` (`gh` is used instead).
                'g' if vb == 'e' => return false,
                _ => {}
            },
            2 => match (onset[0].base, onset[1].base) {
                // `gh` only precedes `e, i` (catches `ghost`, `gho...`).
                ('g', 'h') if matches!(vb, 'a' | 'o' | 'u' | 'y') => return false,
                // `ng` (without `h`) never precedes `e, i, y` (`ngh` is used instead).
                ('n', 'g') if matches!(vb, 'e' | 'i' | 'y') => return false,
                // `gi` onset cannot be followed by another `i`.
                ('g', 'i') if vb == 'i' => return false,
                // `qu` onset cannot be followed by `u`.
                ('q', 'u') if vb == 'u' => return false,
                _ => {}
            },
            3 => {
                // `ngh` only precedes `e, i`.
                if matches!(vb, 'a' | 'o' | 'u' | 'y') {
                    return false;
                }
            }
            _ => {}
        }
    }

    true
}

fn is_valid_oe_onset(onset: &[Letter]) -> bool {
    match onset.len() {
        0 => true,
        1 => !onset[0].is_stroke_d && matches!(onset[0].base, 'h' | 'l' | 's' | 't' | 'x'),
        2 => matches!(
            (onset[0].base, onset[1].base),
            ('c', 'h') | ('k', 'h') | ('n', 'g') | ('n', 'h') | ('t', 'h')
        ),
        _ => false,
    }
}

fn is_valid_vowels(onset: &[Letter], vowels: &[Letter], coda: &[Letter], complete: bool) -> bool {
    let has_coda = !coda.is_empty();

    match vowels.len() {
        1 => {
            let v0 = vowels[0];
            if complete {
                // `ă` and `â` with an onset always require a coda (catches `raw`, `law`, `saw`),
                // while standalone letter `ă` / `â` (no onset) is allowed.
                if matches!(v0.mark, VowelMark::Breve | VowelMark::Circumflex)
                    && v0.base == 'a'
                    && !onset.is_empty()
                    && !has_coda
                {
                    return false;
                }
            }
            true
        }
        2 => {
            let (b0, m0) = (vowels[0].base, vowels[0].mark);
            let (b1, m1) = (vowels[1].base, vowels[1].mark);

            match ((b0, m0), (b1, m1)) {
                // Diphthongs that NEVER take a coda:
                (('a', VowelMark::None), ('i', VowelMark::None))
                | (('a', VowelMark::None), ('o', VowelMark::None))
                | (('a', VowelMark::None | VowelMark::Circumflex), ('u', VowelMark::None))
                | (('a', VowelMark::None | VowelMark::Circumflex), ('y', VowelMark::None))
                | (('e', VowelMark::None), ('o', VowelMark::None))
                | (('e', VowelMark::Circumflex), ('u', VowelMark::None))
                | (('i', VowelMark::None), ('a', VowelMark::None))
                | (('i', VowelMark::None), ('u', VowelMark::None))
                | (
                    ('o', VowelMark::None | VowelMark::Circumflex | VowelMark::Horn),
                    ('i', VowelMark::None),
                )
                | (('u', VowelMark::Horn), ('a', VowelMark::None))
                | (('u', VowelMark::None | VowelMark::Horn), ('i', VowelMark::None))
                | (('u', VowelMark::Horn), ('u', VowelMark::None)) => !has_coda,

                // `eu` and `uu` (unmarked): valid only as typing prefixes of `êu` and `ưu` (no coda).
                (('e', VowelMark::None), ('u', VowelMark::None))
                | (('u', VowelMark::None), ('u', VowelMark::None)) => !complete && !has_coda,

                // `oe`: only valid with specific Vietnamese onsets (`"", h, kh, l, nh, ng, t, th, ch, x, s`);
                // rejects English `core`, `more`, `bore`, `pore`, `gore`, `dore`, `vore`.
                (('o', VowelMark::None), ('e', VowelMark::None)) => {
                    is_valid_oe_onset(onset)
                }

                // `oa`, `uy`, `uê`: valid both open and with coda.
                (('o', VowelMark::None), ('a', VowelMark::None))
                | (('u', VowelMark::None), ('y', VowelMark::None))
                | (('u', VowelMark::None), ('e', VowelMark::Circumflex)) => true,

                // `ue` (unmarked): valid mid-typing as prefix of `uê` (`huế`, `thuế`), invalid at commit (`use`).
                (('u', VowelMark::None), ('e', VowelMark::None)) => !complete,

                // `ua` (plain): valid open (`mua, của`), or mid-typing with `n`/`t` as prefix of `uân`/`uât`.
                (('u', VowelMark::None), ('a', VowelMark::None)) => {
                    if !has_coda {
                        true
                    } else if complete {
                        false
                    } else {
                        coda.len() == 1 && matches!(coda[0].base, 'n' | 't')
                    }
                }

                // `oă`, `uâ`, `iê`, `yê`, `uô`, `ươ`: MUST have coda (or 3rd vowel) when complete.
                (('o', VowelMark::None), ('a', VowelMark::Breve))
                | (('u', VowelMark::None), ('a', VowelMark::Circumflex))
                | (('i', VowelMark::None), ('e', VowelMark::Circumflex))
                | (('y', VowelMark::None), ('e', VowelMark::Circumflex))
                | (('u', VowelMark::None), ('o', VowelMark::Circumflex))
                | (('u', VowelMark::Horn), ('o', VowelMark::Horn)) => !complete || has_coda,

                // `uơ` (`huơ`, `quơ`, `thuở`): open syllable only (`uơ` + coda upgrades to `ươ`).
                (('u', VowelMark::None), ('o', VowelMark::Horn)) => !has_coda,

                // `ie`, `ye`, `uo`, `ưo` (missing mark): valid only mid-typing as prefixes of `iê`, `yê`, `uô`, `ươ`.
                (('i', VowelMark::None), ('e', VowelMark::None))
                | (('y', VowelMark::None), ('e', VowelMark::None))
                | (('u', VowelMark::None | VowelMark::Horn), ('o', VowelMark::None)) => !complete,

                _ => false,
            }
        }
        3 => {
            let (b0, m0) = (vowels[0].base, vowels[0].mark);
            let (b1, m1) = (vowels[1].base, vowels[1].mark);
            let (b2, m2) = (vowels[2].base, vowels[2].mark);

            match ((b0, m0), (b1, m1), (b2, m2)) {
                // `uyê` (`nguyễn, chuyển, tuyến, huyện`): MUST have coda when complete.
                (('u', VowelMark::None), ('y', VowelMark::None), ('e', VowelMark::Circumflex)) => {
                    !complete || has_coda
                }
                // `uye` (prefix of `uyê`): valid mid-typing only.
                (('u', VowelMark::None), ('y', VowelMark::None), ('e', VowelMark::None)) => {
                    !complete
                }

                // Complete triphthongs that NEVER take a coda:
                (('i', VowelMark::None), ('e', VowelMark::Circumflex), ('u', VowelMark::None))
                | (('y', VowelMark::None), ('e', VowelMark::Circumflex), ('u', VowelMark::None))
                | (('o', VowelMark::None), ('a', VowelMark::None), ('i', VowelMark::None))
                | (('o', VowelMark::None), ('a', VowelMark::None), ('y', VowelMark::None))
                | (('o', VowelMark::None), ('a', VowelMark::None), ('o', VowelMark::None))
                | (('o', VowelMark::None), ('e', VowelMark::None), ('o', VowelMark::None))
                | (('u', VowelMark::None), ('a', VowelMark::None), ('i', VowelMark::None))
                | (
                    ('u', VowelMark::None),
                    ('a', VowelMark::None | VowelMark::Circumflex),
                    ('y', VowelMark::None),
                )
                | (('u', VowelMark::None), ('o', VowelMark::Circumflex), ('i', VowelMark::None))
                | (('u', VowelMark::Horn), ('o', VowelMark::Horn), ('i', VowelMark::None))
                | (('u', VowelMark::Horn), ('o', VowelMark::Horn), ('u', VowelMark::None))
                | (('u', VowelMark::None), ('y', VowelMark::None), ('a', VowelMark::None))
                | (('u', VowelMark::None), ('e', VowelMark::Circumflex), ('u', VowelMark::None)) => {
                    !has_coda
                }

                // Mid-typing unmarked prefixes of triphthongs (`ieu, yeu, uoi, uơi, ưoi, uou, uơu, ưou, ueu`):
                (('i', VowelMark::None), ('e', VowelMark::None), ('u', VowelMark::None))
                | (('y', VowelMark::None), ('e', VowelMark::None), ('u', VowelMark::None))
                | (
                    ('u', VowelMark::None | VowelMark::Horn),
                    ('o', VowelMark::None | VowelMark::Horn),
                    ('i', VowelMark::None),
                )
                | (
                    ('u', VowelMark::None | VowelMark::Horn),
                    ('o', VowelMark::None | VowelMark::Horn),
                    ('u', VowelMark::None),
                )
                | (('u', VowelMark::None), ('e', VowelMark::None), ('u', VowelMark::None)) => {
                    !complete && !has_coda
                }

                _ => false,
            }
        }
        _ => false,
    }
}

fn is_valid_coda(vowels: &[Letter], coda: &[Letter], complete: bool) -> bool {
    if coda.is_empty() {
        return true;
    }

    // None of the coda letters can be stroked `đ`.
    for l in coda {
        if l.is_stroke_d {
            return false;
        }
    }

    let (is_stop, is_palatal, is_velar) = match coda.len() {
        1 => match coda[0].base {
            'c' => (true, false, true),
            'p' | 't' => (true, false, false),
            'm' | 'n' => (false, false, false),
            _ => return false,
        },
        2 => match (coda[0].base, coda[1].base) {
            ('c', 'h') => (true, true, false),
            ('n', 'h') => (false, true, false),
            ('n', 'g') => (false, false, true),
            _ => return false,
        },
        _ => return false,
    };

    // Extract tone from vowels.
    let mut tone = Tone::None;
    for v in vowels {
        if v.tone.is_some() {
            tone = v.tone;
            break;
        }
    }

    // Stop codas (`c, ch, p, t`) only allow Acute (`sắc`) or Dot (`nặng`).
    if is_stop {
        if matches!(tone, Tone::Grave | Tone::Hook | Tone::Tilde) {
            return false;
        }
        if complete && !matches!(tone, Tone::Acute | Tone::Dot) {
            return false;
        }
    }

    let Some(last_v) = vowels.last() else {
        return false;
    };

    // Palatal codas (`ch`, `nh`) only follow `a` (plain), `ê`, `i`, `y` (or plain `e` mid-typing).
    if is_palatal {
        let ok = match (last_v.base, last_v.mark) {
            ('a', VowelMark::None)
            | ('e', VowelMark::Circumflex)
            | ('i', VowelMark::None)
            | ('y', VowelMark::None) => true,
            ('e', VowelMark::None) => !complete,
            _ => false,
        };
        if !ok {
            return false;
        }
    }

    // Velar codas (`c`, `ng`) never follow bare `i` or `y` (use `ch`/`nh` instead).
    !(is_velar && complete && matches!(last_v.base, 'i' | 'y'))
}
