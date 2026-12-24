//! Vietnamese syllable structural decomposition (`Onset + Vowels + Coda`),
//! including special handling for `qu` and `gi`.

use crate::letter::{Letter, VowelMark};

/// Decomposed indices of a Vietnamese syllable inside a `&[Letter]` slice:
/// - Onset: `0..onset_end`
/// - Vowel nucleus: `onset_end..vowel_end`
/// - Coda: `vowel_end..letters.len()`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyllableParts {
    pub onset_end: usize,
    pub vowel_end: usize,
    /// `true` if a vowel appears after a coda consonant (multi-syllabic word like `buffer` or `code`).
    pub has_vowel_after_coda: bool,
}

impl SyllableParts {
    /// Decomposes `letters` into onset, vowel nucleus, and coda.
    pub fn parse(letters: &[Letter]) -> Self {
        let len = letters.len();
        if len == 0 {
            return Self {
                onset_end: 0,
                vowel_end: 0,
                has_vowel_after_coda: false,
            };
        }

        // 1. Scan initial consonants, respecting `qu` and `gi`.
        let mut onset_end = 0;

        if len >= 2
            && letters[0].base == 'q'
            && letters[1].base == 'u'
            && letters[1].mark == VowelMark::None
        {
            // `qu` is always an onset digraph in Vietnamese (`quả`, `quý`, `quên`, `quơ`).
            onset_end = 2;
        } else if len >= 3
            && letters[0].base == 'g'
            && letters[1].base == 'i'
            && letters[1].mark == VowelMark::None
            && letters[2].is_vowel()
        {
            // `gi` followed by another vowel is an onset digraph (`già`, `gió`, `giết`, `giữ`, `giường`).
            // When NOT followed by a vowel (`gì`, `gìn`), `g` is onset and `i` is the vowel nucleus.
            onset_end = 2;
        } else {
            while onset_end < len && !letters[onset_end].is_vowel() {
                onset_end += 1;
            }
        }

        // 2. Scan vowel nucleus.
        let mut vowel_end = onset_end;
        while vowel_end < len && letters[vowel_end].is_vowel() {
            vowel_end += 1;
        }

        // 3. Scan coda and detect if any vowel re-appears after coda.
        let mut has_vowel_after_coda = false;
        let mut i = vowel_end;
        while i < len {
            if letters[i].is_vowel() {
                has_vowel_after_coda = true;
                break;
            }
            i += 1;
        }

        Self {
            onset_end,
            vowel_end,
            has_vowel_after_coda,
        }
    }

    #[inline]
    pub const fn vowel_count(&self) -> usize {
        self.vowel_end - self.onset_end
    }

    #[inline]
    pub const fn has_coda(&self, total_len: usize) -> bool {
        self.vowel_end < total_len
    }

    /// Returns `true` if the syllable onset is `qu`.
    #[inline]
    pub fn is_qu_onset(&self, letters: &[Letter]) -> bool {
        self.onset_end == 2
            && letters.len() >= 2
            && letters[0].base == 'q'
            && letters[1].base == 'u'
    }

    /// Returns `true` if the syllable onset is `h` or `th` (relevant for `huơ` / `thuở`).
    #[inline]
    pub fn is_h_or_th_onset(&self, letters: &[Letter]) -> bool {
        (self.onset_end == 1 && letters.first().is_some_and(|l| l.base == 'h'))
            || (self.onset_end == 2
                && letters.len() >= 2
                && letters[0].base == 't'
                && letters[1].base == 'h')
    }
}
