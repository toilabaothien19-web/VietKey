//! Core Vietnamese IME state machine (`ImeEngine`).
//!
//! Designed for ultra-low latency (`< 0.5ms`, typically `< 1µs`), zero heap allocations
//! in the keystroke hot path, and zero panics.

use crate::inline_str::InlineString;
use crate::letter::{Letter, Tone, VowelMark};
use crate::spellcheck;
use crate::syllable::SyllableParts;
use crate::telex::{TelexAction, classify_telex_key};
use crate::tone::{self, ToneStyle};
use crate::vni::{VniAction, classify_vni_key};

/// Maximum characters tracked within a single word buffer.
pub const MAX_WORD_LEN: usize = 64;

const UNDO_CIRCUMFLEX_A: u32 = 1 << 0;
const UNDO_CIRCUMFLEX_E: u32 = 1 << 1;
const UNDO_CIRCUMFLEX_O: u32 = 1 << 2;
const UNDO_STROKE_D: u32 = 1 << 3;
const UNDO_HORN_BREVE: u32 = 1 << 4;
const UNDO_TONE_ACUTE: u32 = 1 << 5;
const UNDO_TONE_GRAVE: u32 = 1 << 6;
const UNDO_TONE_HOOK: u32 = 1 << 7;
const UNDO_TONE_TILDE: u32 = 1 << 8;
const UNDO_TONE_DOT: u32 = 1 << 9;

/// Supported Vietnamese input methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InputMethod {
    #[default]
    Telex,
    Vni,
    /// Accepts both Telex and VNI rules simultaneously without conflicts.
    TelexVni,
}

/// Engine runtime configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// Master Vietnamese/English toggle (`true` = V, `false` = E).
    pub enabled: bool,
    /// Input method (`Telex`, `Vni`, or `TelexVni`).
    pub input_method: InputMethod,
    /// Tone placement style (`New`: `hoà, tuý`, `Old`: `hòa, túy`).
    pub tone_style: ToneStyle,
    /// Enable Vietnamese phonological spellcheck & auto-restore on invalid words.
    pub spell_check: bool,
    /// Enable automatic restoration of ambiguous Telex-colliding English words
    /// (e.g. `rust`, `test`, `list`, `host`) on word commit.
    pub auto_restore_english: bool,
    /// Allow free mark/tone placement anywhere in a word (e.g. `viete` -> `viêt`, `dand` -> `đan`).
    pub free_tone: bool,
    /// In Telex, allow standalone `w` -> `ư` (e.g. `w` -> `ư`, `nhw` -> `như`).
    pub telex_w_as_u_horn: bool,
    /// Enable UniKey/EVKey quick consonants:
    /// initials (`f` -> `ph`, `j` -> `gi`, `w` -> `qu`) and
    /// finals (`g` -> `ng`, `h` -> `nh`, `k` -> `ch`).
    pub quick_consonants: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            input_method: InputMethod::Telex,
            tone_style: ToneStyle::New,
            spell_check: true,
            auto_restore_english: true,
            free_tone: true,
            telex_w_as_u_horn: true,
            quick_consonants: false,
        }
    }
}

/// Action emitted by [`ImeEngine`] after processing a keystroke.
///
/// Intentionally stored inline without `Box` to guarantee zero heap allocations
/// in the low-level keyboard hook hot path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum KeyAction {
    /// Let the OS / host application handle the keystroke natively (zero `SendInput` overhead).
    PassThrough,
    /// Suppress the original keystroke, delete `backspaces` preceding characters,
    /// and inject `text` as Unicode.
    Replace {
        backspaces: u8,
        text: InlineString,
    },
}

/// Pure Rust, stack-allocated Vietnamese IME state machine.
#[derive(Debug, Clone)]
pub struct ImeEngine {
    config: Config,
    letters: [Letter; MAX_WORD_LEN],
    len: usize,
    raw: [char; MAX_WORD_LEN],
    raw_len: usize,
    raw_mode: bool,
    just_undid: bool,
    undone_mask: u32,
}

impl ImeEngine {
    /// Creates a new [`ImeEngine`] with the given configuration.
    pub fn new(config: Config) -> Self {
        Self {
            config,
            letters: [Letter::default(); MAX_WORD_LEN],
            len: 0,
            raw: ['\0'; MAX_WORD_LEN],
            raw_len: 0,
            raw_mode: false,
            just_undid: false,
            undone_mask: 0,
        }
    }

    /// Returns a copy of the current [`Config`].
    #[inline]
    pub const fn config(&self) -> Config {
        self.config
    }

    /// Updates engine configuration and resets any in-flight word buffer.
    pub fn set_config(&mut self, config: Config) {
        self.config = config;
        self.reset();
    }

    /// Resets the current word buffer (call on focus change, mouse click, cursor move, etc.).
    pub fn reset(&mut self) {
        self.len = 0;
        self.raw_len = 0;
        self.raw_mode = false;
        self.just_undid = false;
        self.undone_mask = 0;
    }

    /// Renders the current active word buffer into an [`InlineString`].
    pub fn current_word(&self) -> InlineString {
        let mut out = InlineString::new();
        for letter in &self.letters[..self.len] {
            out.push(letter.to_char());
        }
        out
    }

    /// Returns the raw keystrokes recorded for the current active word buffer.
    pub fn raw_word(&self) -> InlineString {
        let mut out = InlineString::new();
        for &ch in &self.raw[..self.raw_len] {
            out.push(ch);
        }
        out
    }

    /// Returns `true` if the active word buffer currently differs from its raw ASCII keystrokes.
    pub fn has_active_modified_word(&self) -> bool {
        self.config.enabled && self.len > 0 && !self.raw_mode && self.is_modified_vs_raw()
    }

    /// Reverts the active modified word back to its exact raw ASCII keystrokes and locks
    /// further transformations until the word ends (typically bound to `Esc`).
    pub fn restore_raw(&mut self) -> KeyAction {
        if !self.config.enabled || self.len == 0 || self.raw_mode || !self.is_modified_vs_raw() {
            return KeyAction::PassThrough;
        }
        let mut prev = ['\0'; MAX_WORD_LEN];
        let prev_len = self.snapshot(&mut prev);
        let mut next = ['\0'; MAX_WORD_LEN];
        let next_len = self.raw_len;
        next[..next_len].copy_from_slice(&self.raw[..next_len]);
        self.restore_to_raw();
        self.compute_diff_raw(&prev[..prev_len], &next[..next_len])
    }

    /// Processes a single character keystroke and returns the minimal [`KeyAction`] diff.
    pub fn process_key(&mut self, ch: char) -> KeyAction {
        if !self.config.enabled {
            self.reset();
            return KeyAction::PassThrough;
        }

        let is_word_char = match self.config.input_method {
            InputMethod::Telex => ch.is_ascii_alphabetic(),
            InputMethod::Vni | InputMethod::TelexVni => ch.is_ascii_alphanumeric(),
        };

        if !is_word_char {
            return self.commit_with_delimiter(Some(ch));
        }

        // In VNI / Telex+VNI, standalone digits when the word buffer is empty pass straight through.
        if matches!(
            self.config.input_method,
            InputMethod::Vni | InputMethod::TelexVni
        ) && self.len == 0
            && ch.is_ascii_digit()
        {
            return KeyAction::PassThrough;
        }

        // Guard against excessively long tokens (URLs, hashes, identifiers).
        if self.len >= MAX_WORD_LEN || self.raw_len >= MAX_WORD_LEN {
            self.reset();
            return KeyAction::PassThrough;
        }

        let mut prev = ['\0'; MAX_WORD_LEN];
        let prev_len = self.snapshot(&mut prev);

        // Always record raw keystroke.
        self.raw[self.raw_len] = ch;
        self.raw_len += 1;

        if self.raw_mode {
            self.letters[self.len] = Letter::new(ch);
            self.len += 1;
            return KeyAction::PassThrough;
        }

        self.just_undid = false;

        // Double-tapping a quick initial consonant (`ff`, `jj`, `ww`) reverts cleanly to raw letters.
        if self.config.quick_consonants
            && self.raw_len == 2
            && self.raw[0].eq_ignore_ascii_case(&ch)
            && matches!(ch.to_ascii_lowercase(), 'f' | 'j' | 'w')
        {
            self.restore_to_raw();
            return self.compute_diff(&prev[..prev_len], Some(ch));
        }

        // Quick initial consonants (`f` -> `ph`, `j` -> `gi`, `w` -> `qu`) and finals (`g`/`h`/`k`).
        let handled_quick = if self.config.quick_consonants && ch.is_ascii_alphabetic() {
            if self.len == 0 {
                self.try_quick_initial_consonant(ch)
            } else {
                self.try_quick_final_consonant(ch)
            }
        } else {
            false
        };

        if !handled_quick {
            match self.config.input_method {
                InputMethod::Telex => self.handle_telex_char(ch),
                InputMethod::Vni => self.handle_vni_char(ch),
                InputMethod::TelexVni => {
                    if ch.is_ascii_digit() {
                        self.handle_vni_char(ch);
                    } else {
                        self.handle_telex_char(ch);
                    }
                }
            }
        }

        // Live phonological spellcheck: restore immediately if structurally impossible.
        if self.config.spell_check && !self.raw_mode && !self.just_undid {
            let parts = SyllableParts::parse(&self.letters[..self.len]);
            if !spellcheck::is_valid_partial(&self.letters[..self.len], parts) {
                self.restore_to_raw();
            }
        }

        self.compute_diff(&prev[..prev_len], Some(ch))
    }

    /// Processes a Backspace keystroke, updating internal state and dynamically
    /// repositioning tone marks if needed (e.g. `hoàn` -> `hòa` in Old style).
    pub fn process_backspace(&mut self) -> KeyAction {
        if !self.config.enabled || self.len == 0 {
            self.reset();
            return KeyAction::PassThrough;
        }

        let mut prev = ['\0'; MAX_WORD_LEN];
        let prev_len = self.snapshot(&mut prev);

        self.len -= 1;
        if self.len == 0 {
            self.reset();
            return KeyAction::PassThrough;
        }

        if self.raw_mode {
            if self.raw_len > 0 {
                self.raw_len -= 1;
            }
        } else {
            // Sync raw buffer to match shortened visible syllable if raw exceeds it.
            if self.raw_len > self.len {
                self.raw_len -= 1;
            }
            self.just_undid = false;
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        }

        let mut next = ['\0'; MAX_WORD_LEN];
        let next_len = self.snapshot(&mut next);

        // If the only change was removing the final character, let OS Backspace handle it natively.
        if next_len + 1 == prev_len && next[..next_len] == prev[..next_len] {
            return KeyAction::PassThrough;
        }

        self.compute_diff_raw(&prev[..prev_len], &next[..next_len])
    }

    /// Finalizes the active word without appending a delimiter (e.g. on Enter or end of input).
    /// Runs complete-syllable spellcheck and ambiguous-English restoration if enabled.
    pub fn commit(&mut self) -> KeyAction {
        self.commit_with_delimiter(None)
    }

    /// Convenience helper: feeds an entire string through `process_key` (treating `'\x08'`
    /// as Backspace) and returns the resulting composed text as seen by a host editor.
    ///
    /// Note: allocates a `String` for convenience in tests/CLI; not used in the OS hook hot path.
    pub fn process_str(&mut self, input: &str) -> String {
        let mut screen = String::with_capacity(input.len() * 2);
        for ch in input.chars() {
            let action = if ch == '\x08' {
                self.process_backspace()
            } else {
                self.process_key(ch)
            };
            apply_key_action(&mut screen, ch, action);
        }
        screen
    }

    /// Convenience helper like [`Self::process_str`], followed by [`Self::commit`].
    pub fn process_str_and_commit(&mut self, input: &str) -> String {
        let mut screen = self.process_str(input);
        let action = self.commit();
        if let KeyAction::Replace { backspaces, text } = action {
            for _ in 0..backspaces {
                screen.pop();
            }
            screen.push_str(text.as_str());
        }
        screen
    }

    fn commit_with_delimiter(&mut self, delimiter: Option<char>) -> KeyAction {
        if self.len == 0 {
            self.reset();
            return KeyAction::PassThrough;
        }

        let should_restore = !self.raw_mode && !self.just_undid && self.is_modified_vs_raw() && {
            let parts = SyllableParts::parse(&self.letters[..self.len]);
            let invalid_vn =
                self.config.spell_check && !spellcheck::is_valid_complete(&self.letters[..self.len], parts);
            let ambiguous_en = self.config.auto_restore_english
                && matches!(
                    self.config.input_method,
                    InputMethod::Telex | InputMethod::TelexVni
                )
                && !(self.config.quick_consonants
                    && self.raw_len > 0
                    && matches!(self.raw[0], 'w' | 'W'))
                && spellcheck::is_ambiguous_english_word(&self.raw[..self.raw_len]);
            invalid_vn || ambiguous_en
        };

        if !should_restore {
            self.reset();
            return KeyAction::PassThrough;
        }

        let mut prev = ['\0'; MAX_WORD_LEN];
        let prev_len = self.snapshot(&mut prev);

        let mut next = ['\0'; MAX_WORD_LEN + 1];
        let mut next_len = self.raw_len;
        next[..next_len].copy_from_slice(&self.raw[..self.raw_len]);
        if let Some(delim) = delimiter
            && next_len < next.len()
        {
            next[next_len] = delim;
            next_len += 1;
        }

        self.reset();
        self.compute_diff_raw(&prev[..prev_len], &next[..next_len])
    }

    // -------------------------------------------------------------------------
    // Telex Handling
    // -------------------------------------------------------------------------

    fn handle_telex_char(&mut self, ch: char) {
        let lower = ch.to_ascii_lowercase();
        match classify_telex_key(lower) {
            TelexAction::Tone(tone) => self.handle_tone_key(ch, tone),
            TelexAction::RemoveTone => self.handle_telex_remove_tone(ch),
            TelexAction::Circumflex(target) => self.handle_telex_circumflex(ch, target),
            TelexAction::StrokeD => self.handle_stroke_d(ch),
            TelexAction::HornOrBreve => self.handle_telex_w(ch),
            TelexAction::Plain => self.append_plain_letter(ch),
        }
    }

    fn handle_telex_remove_tone(&mut self, ch: char) {
        let cur = tone::current_tone(&self.letters[..self.len]);
        if cur.is_some() {
            let _ = tone::apply_tone(&mut self.letters[..self.len], Tone::None, self.config.tone_style);
            self.just_undid = true;
        } else {
            self.append_plain_letter(ch);
        }
    }

    fn handle_telex_circumflex(&mut self, ch: char, target: char) {
        let undo_bit = match target {
            'a' => UNDO_CIRCUMFLEX_A,
            'e' => UNDO_CIRCUMFLEX_E,
            'o' => UNDO_CIRCUMFLEX_O,
            _ => 0,
        };

        if self.undone_mask & undo_bit != 0 {
            self.append_plain_letter(ch);
            return;
        }

        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 {
            self.append_plain_letter(ch);
            return;
        }

        // Protect valid Vietnamese triphthongs `oao` (`ngoáo`) and `oeo` (`ngoẹo`, `khoèo`):
        // when there is no coda yet and vowels end with `oa` or `oe`, typing `o` appends `o`
        // instead of turning the earlier `o` into `ô`.
        if target == 'o' && !parts.has_coda(self.len) && parts.vowel_count() == 2 {
            let v0 = self.letters[parts.onset_end];
            let v1 = self.letters[parts.onset_end + 1];
            if v0.base == 'o'
                && v0.mark == VowelMark::None
                && matches!(v1.base, 'a' | 'e')
                && v1.mark == VowelMark::None
            {
                self.append_plain_letter(ch);
                return;
            }
        }

        // Prevent invalid `oâ` when typing `oa` + `a` without a coda.
        if target == 'a' && !parts.has_coda(self.len) && parts.vowel_count() == 2 {
            let v0 = self.letters[parts.onset_end];
            let v1 = self.letters[parts.onset_end + 1];
            if v0.base == 'o' && v1.base == 'a' && v1.mark == VowelMark::None {
                self.append_plain_letter(ch);
                return;
            }
        }

        // Find matching vowel inside the nucleus.
        let mut found_idx = None;
        for idx in (parts.onset_end..parts.vowel_end).rev() {
            if self.letters[idx].base == target {
                found_idx = Some(idx);
                break;
            }
        }

        let Some(idx) = found_idx else {
            self.append_plain_letter(ch);
            return;
        };

        // When free_tone is disabled, Telex `aa`/`ee`/`oo` only applies to an adjacent vowel.
        if !self.config.free_tone && idx + 1 != self.len {
            self.append_plain_letter(ch);
            return;
        }

        if self.letters[idx].mark == VowelMark::Circumflex {
            // Double-key undo (`aaa` -> `aa`, `eee` -> `ee`, `ooo` -> `oo`, `cana` -> `cana`).
            self.letters[idx].mark = VowelMark::None;
            self.append_plain_letter(ch);
            self.undone_mask |= undo_bit;
            self.just_undid = true;
            self.sync_raw_to_letters();
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        } else {
            self.letters[idx].mark = VowelMark::Circumflex;
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        }
    }

    fn handle_telex_w(&mut self, ch: char) {
        if self.undone_mask & UNDO_HORN_BREVE != 0 {
            self.append_plain_letter(ch);
            return;
        }

        let is_upper = ch.is_ascii_uppercase();

        // Special case: `gi` + `w` -> `giư` (for `giữ` = `giwx`).
        if self.config.telex_w_as_u_horn
            && self.len == 2
            && self.letters[0].base == 'g'
            && self.letters[1].base == 'i'
            && self.letters[1].mark == VowelMark::None
        {
            self.letters[self.len] = Letter::from_telex_w(is_upper);
            self.len += 1;
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
            return;
        }

        let parts = SyllableParts::parse(&self.letters[..self.len]);

        // Case 1: No vowel yet -> Telex standalone `w` -> `ư` (e.g. `w` -> `ư`, `nhw` -> `như`).
        if parts.vowel_count() == 0 {
            if self.config.telex_w_as_u_horn && self.can_onset_take_w_shorthand(parts) {
                self.letters[self.len] = Letter::from_telex_w(is_upper);
                self.len += 1;
            } else {
                self.append_plain_letter(ch);
            }
            return;
        }

        // When free_tone is disabled, `w` cannot reach across a coda.
        if !self.config.free_tone && parts.has_coda(self.len) {
            self.append_plain_letter(ch);
            return;
        }

        // Case 2: Check if `w` undoes an existing Horn / Breve (including shorthand `w` -> `ư`).
        if self.try_undo_horn_or_breve(ch, parts, true, true) {
            return;
        }

        // Case 3: Apply Horn / Breve to the vowel nucleus.
        if self.try_apply_horn_or_breve(parts, true, true) {
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        } else {
            self.append_plain_letter(ch);
        }
    }

    fn can_onset_take_w_shorthand(&self, parts: SyllableParts) -> bool {
        if parts.has_coda(self.len) {
            return false;
        }
        let onset = &self.letters[..parts.onset_end];
        match onset.len() {
            0 => true,
            1 => {
                // Onsets that can validly precede `ư` in Vietnamese (excludes `k`, `q`, `f`, `j`, `w`, `z`).
                matches!(
                    onset[0].base,
                    'b' | 'c' | 'd' | 'g' | 'h' | 'l' | 'm' | 'n' | 'p' | 'r' | 's' | 't' | 'v' | 'x'
                )
            }
            2 => matches!(
                (onset[0].base, onset[1].base),
                ('c', 'h') | ('k', 'h') | ('n', 'g') | ('n', 'h') | ('p', 'h') | ('t', 'h') | ('t', 'r')
            ),
            _ => false,
        }
    }

    // -------------------------------------------------------------------------
    // VNI Handling
    // -------------------------------------------------------------------------

    fn handle_vni_char(&mut self, ch: char) {
        match classify_vni_key(ch) {
            VniAction::Tone(tone) => self.handle_tone_key(ch, tone),
            VniAction::Circumflex => self.handle_vni_circumflex(ch),
            VniAction::Horn => self.handle_vni_horn(ch),
            VniAction::Breve => self.handle_vni_breve(ch),
            VniAction::StrokeD => self.handle_stroke_d(ch),
            VniAction::RemoveMark => self.handle_vni_remove_mark(ch),
            VniAction::Plain => self.append_plain_letter(ch),
        }
    }

    fn handle_vni_circumflex(&mut self, ch: char) {
        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 || (!self.config.free_tone && parts.has_coda(self.len)) {
            self.append_plain_letter(ch);
            self.raw_mode = true;
            return;
        }

        // Find rightmost `a`, `e`, or `o` in vowel nucleus (in `u-a`, `i-e`, `y-e`, `u-y-e`, `u-e`, `u-o`,
        // the circumflex target is always the rightmost of `{a, e, o}`).
        let mut found = None;
        for idx in (parts.onset_end..parts.vowel_end).rev() {
            if matches!(self.letters[idx].base, 'a' | 'e' | 'o') {
                found = Some(idx);
                break;
            }
        }

        let Some(idx) = found else {
            self.append_plain_letter(ch);
            self.raw_mode = true;
            return;
        };

        let undo_bit = match self.letters[idx].base {
            'a' => UNDO_CIRCUMFLEX_A,
            'e' => UNDO_CIRCUMFLEX_E,
            'o' => UNDO_CIRCUMFLEX_O,
            _ => 0,
        };

        if self.undone_mask & undo_bit != 0 {
            self.append_plain_letter(ch);
            return;
        }

        if self.letters[idx].mark == VowelMark::Circumflex {
            self.letters[idx].mark = VowelMark::None;
            self.append_plain_letter(ch);
            self.undone_mask |= undo_bit;
            self.just_undid = true;
            self.sync_raw_to_letters();
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        } else {
            self.letters[idx].mark = VowelMark::Circumflex;
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        }
    }

    fn handle_vni_horn(&mut self, ch: char) {
        if self.undone_mask & UNDO_HORN_BREVE != 0 {
            self.append_plain_letter(ch);
            return;
        }

        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 || (!self.config.free_tone && parts.has_coda(self.len)) {
            self.append_plain_letter(ch);
            self.raw_mode = true;
            return;
        }

        if self.try_undo_horn_or_breve(ch, parts, true, false) {
            return;
        }

        if self.try_apply_horn_or_breve(parts, true, false) {
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        } else {
            self.append_plain_letter(ch);
            self.raw_mode = true;
        }
    }

    fn handle_vni_breve(&mut self, ch: char) {
        if self.undone_mask & UNDO_HORN_BREVE != 0 {
            self.append_plain_letter(ch);
            return;
        }

        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 || (!self.config.free_tone && parts.has_coda(self.len)) {
            self.append_plain_letter(ch);
            self.raw_mode = true;
            return;
        }

        if self.try_undo_horn_or_breve(ch, parts, false, true) {
            return;
        }

        if self.try_apply_horn_or_breve(parts, false, true) {
            tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        } else {
            self.append_plain_letter(ch);
            self.raw_mode = true;
        }
    }

    fn handle_vni_remove_mark(&mut self, ch: char) {
        // First remove tone if present; otherwise remove vowel mark or `đ` stroke.
        if tone::current_tone(&self.letters[..self.len]).is_some() {
            let _ = tone::apply_tone(&mut self.letters[..self.len], Tone::None, self.config.tone_style);
            self.just_undid = true;
            return;
        }
        let mut removed = false;
        for i in 0..self.len {
            if self.letters[i].mark != VowelMark::None {
                self.letters[i].mark = VowelMark::None;
                removed = true;
            }
            if self.letters[i].is_stroke_d {
                self.letters[i].is_stroke_d = false;
                removed = true;
            }
        }
        if removed {
            self.just_undid = true;
        } else {
            self.append_plain_letter(ch);
            self.raw_mode = true;
        }
    }

    // -------------------------------------------------------------------------
    // Shared Modifier Helpers (Tone, Stroke D, Horn/Breve, Plain Append)
    // -------------------------------------------------------------------------

    fn handle_tone_key(&mut self, ch: char, tone: Tone) {
        let undo_bit = match tone {
            Tone::Acute => UNDO_TONE_ACUTE,
            Tone::Grave => UNDO_TONE_GRAVE,
            Tone::Hook => UNDO_TONE_HOOK,
            Tone::Tilde => UNDO_TONE_TILDE,
            Tone::Dot => UNDO_TONE_DOT,
            Tone::None => 0,
        };

        if self.undone_mask & undo_bit != 0 {
            self.append_plain_letter(ch);
            self.just_undid = true;
            self.sync_raw_to_letters();
            return;
        }

        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 {
            self.append_plain_letter(ch);
            if ch.is_ascii_digit() {
                self.raw_mode = true;
            }
            return;
        }

        let existing = tone::current_tone(&self.letters[..self.len]);
        if existing == tone {
            // Double-key undo (`ass` -> `as`, `a11` -> `a1`, `buffer` -> `buf` -> restored to `buffer` on `e`).
            let _ = tone::apply_tone(&mut self.letters[..self.len], Tone::None, self.config.tone_style);
            self.append_plain_letter(ch);
            self.undone_mask |= undo_bit;
            self.just_undid = true;
            // For VNI digits, sync raw so `a11` stays `a1`; for Telex keep raw (`buff`) so `buffer` restores both `f`s.
            if ch.is_ascii_digit() {
                self.sync_raw_to_letters();
            }
        } else {
            let _ = tone::apply_tone(&mut self.letters[..self.len], tone, self.config.tone_style);
        }
    }

    fn handle_stroke_d(&mut self, ch: char) {
        if self.undone_mask & UNDO_STROKE_D != 0 {
            self.append_plain_letter(ch);
            return;
        }

        // `đ` only ever occurs as the initial consonant at index 0.
        if self.len == 0 || self.letters[0].base != 'd' {
            self.append_plain_letter(ch);
            if ch.is_ascii_digit() {
                self.raw_mode = true;
            }
            return;
        }

        if !self.config.free_tone && self.len > 1 {
            self.append_plain_letter(ch);
            return;
        }

        if self.letters[0].is_stroke_d {
            // Double-key undo (`ddd` -> `dd`, `d99` -> `d9`).
            self.letters[0].is_stroke_d = false;
            self.append_plain_letter(ch);
            self.undone_mask |= UNDO_STROKE_D;
            self.just_undid = true;
            if ch.is_ascii_digit() {
                self.sync_raw_to_letters();
            }
        } else {
            self.letters[0].is_stroke_d = true;
        }
    }

    /// Expands quick initial consonants when starting a syllable:
    /// `f` -> `ph`, `j` -> `gi`, `w` -> `qu` (preserving uppercase on the first letter).
    fn try_quick_initial_consonant(&mut self, ch: char) -> bool {
        if self.len != 0 || self.len + 2 > MAX_WORD_LEN {
            return false;
        }
        let is_upper = ch.is_ascii_uppercase();
        let pair = match ch.to_ascii_lowercase() {
            'f' => ('p', 'h'),
            'j' => ('g', 'i'),
            'w' => ('q', 'u'),
            _ => return false,
        };
        let first = if is_upper {
            pair.0.to_ascii_uppercase()
        } else {
            pair.0
        };
        self.letters[0] = Letter::new(first);
        self.letters[1] = Letter::new(pair.1);
        self.len = 2;
        true
    }

    /// Expands quick final consonants immediately after a vowel nucleus (when no coda exists yet):
    /// `g` -> `ng`, `h` -> `nh`, `k` -> `ch` (only if phonologically valid for the preceding vowel).
    fn try_quick_final_consonant(&mut self, ch: char) -> bool {
        if self.len + 2 > MAX_WORD_LEN {
            return false;
        }
        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.vowel_count() == 0 || parts.vowel_end != self.len {
            return false;
        }
        let Some(last_v) = self.letters.get(parts.vowel_end - 1) else {
            return false;
        };
        let lower = ch.to_ascii_lowercase();
        let pair = match lower {
            'g' => {
                // `ng` does not follow bare `i` or `y` in Vietnamese.
                if matches!(last_v.base, 'i' | 'y') {
                    return false;
                }
                ('n', 'g')
            }
            'h' | 'k' => {
                // Palatal codas (`nh`, `ch`) only follow `a` (plain), `e`, `ê`, `i`, `y`.
                let ok = matches!(
                    (last_v.base, last_v.mark),
                    ('a', VowelMark::None)
                        | ('e', VowelMark::None | VowelMark::Circumflex)
                        | ('i', VowelMark::None)
                        | ('y', VowelMark::None)
                );
                if !ok {
                    return false;
                }
                if lower == 'h' {
                    ('n', 'h')
                } else {
                    ('c', 'h')
                }
            }
            _ => return false,
        };

        let is_upper = ch.is_ascii_uppercase();
        let c0 = if is_upper {
            pair.0.to_ascii_uppercase()
        } else {
            pair.0
        };
        let c1 = if is_upper {
            pair.1.to_ascii_uppercase()
        } else {
            pair.1
        };
        self.letters[self.len] = Letter::new(c0);
        self.letters[self.len + 1] = Letter::new(c1);
        self.len += 2;
        tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
        true
    }

    fn try_undo_horn_or_breve(
        &mut self,
        ch: char,
        parts: SyllableParts,
        allow_horn: bool,
        allow_breve: bool,
    ) -> bool {
        let start = parts.onset_end;
        let end = parts.vowel_end;

        // Special case: `ưo` + `w` (`duwow`) should add horn to `o` (`ươ`), NOT undo `ư`!
        if allow_horn && end - start >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'u'
                && v0.mark == VowelMark::Horn
                && v1.base == 'o'
                && v1.mark == VowelMark::None
            {
                return false;
            }
        }

        // Special case: `ươ` + `w`/`7` -> undo BOTH horns and append literal key.
        if allow_horn && end - start >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'u'
                && v0.mark == VowelMark::Horn
                && v1.base == 'o'
                && v1.mark == VowelMark::Horn
            {
                self.letters[start].mark = VowelMark::None;
                self.letters[start + 1].mark = VowelMark::None;
                self.append_plain_letter(ch);
                self.undone_mask |= UNDO_HORN_BREVE;
                self.just_undid = true;
                self.sync_raw_to_letters();
                tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
                return true;
            }
        }

        // Check individual vowels for existing Horn / Breve.
        for idx in (start..end).rev() {
            let l = self.letters[idx];
            if allow_horn && l.mark == VowelMark::Horn {
                if l.from_w_shorthand && ch.eq_ignore_ascii_case(&'w') {
                    // Revert Telex standalone `w` -> `ư` back to literal `w` (`ww` -> `w`).
                    self.letters[idx] = Letter {
                        base: 'w',
                        is_upper: l.is_upper,
                        mark: VowelMark::None,
                        tone: Tone::None,
                        is_stroke_d: false,
                        from_w_shorthand: false,
                    };
                } else {
                    self.letters[idx].mark = VowelMark::None;
                    self.append_plain_letter(ch);
                }
                self.undone_mask |= UNDO_HORN_BREVE;
                self.just_undid = true;
                self.sync_raw_to_letters();
                tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
                return true;
            }
            if allow_breve && l.mark == VowelMark::Breve {
                self.letters[idx].mark = VowelMark::None;
                self.append_plain_letter(ch);
                self.undone_mask |= UNDO_HORN_BREVE;
                self.just_undid = true;
                self.sync_raw_to_letters();
                tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
                return true;
            }
        }

        false
    }

    fn try_apply_horn_or_breve(
        &mut self,
        parts: SyllableParts,
        allow_horn: bool,
        allow_breve: bool,
    ) -> bool {
        let start = parts.onset_end;
        let end = parts.vowel_end;
        let vlen = end - start;

        // 1. Compound `uo` -> `ươ` (or `huơ` / `thuơ` when open syllable).
        if allow_horn && vlen >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'u' && v1.base == 'o' {
                if v0.mark == VowelMark::Horn && v1.mark == VowelMark::None {
                    // `ưo` + `w`/`7` -> `ươ`
                    self.letters[start + 1].mark = VowelMark::Horn;
                    return true;
                }
                if v0.mark == VowelMark::None {
                    let has_following = (start + 2) < self.len;
                    if has_following || !parts.is_h_or_th_onset(&self.letters[..self.len]) {
                        self.letters[start].mark = VowelMark::Horn;
                        self.letters[start + 1].mark = VowelMark::Horn;
                    } else {
                        // `huơ` / `thuơ` (`thuở`): only `o` gets horn until a coda/glide arrives.
                        self.letters[start + 1].mark = VowelMark::Horn;
                    }
                    return true;
                }
            }
        }

        // 2. `oa` + `w`/`8` -> `oă` (`hoặc`, `xoăn`, `ngoặt`), NEVER `ơa`.
        if allow_breve && vlen >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'o' && v0.mark == VowelMark::None && v1.base == 'a' {
                self.letters[start + 1].mark = VowelMark::Breve;
                return true;
            }
        }

        // 3. `ua` + `w`/`7` -> `ưa` (`mưa`, `cửa`, `sữa`) — note `qu` is onset so `quaw` skips this!
        if allow_horn && vlen >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'u' && v1.base == 'a' && v1.mark == VowelMark::None {
                self.letters[start].mark = VowelMark::Horn;
                return true;
            }
        }

        // 4. `uu` + `w`/`7` -> `ưu` (`lưu`, `cứu`, `hưu`) — horn on FIRST `u` only.
        if allow_horn && vlen >= 2 {
            let v0 = self.letters[start];
            let v1 = self.letters[start + 1];
            if v0.base == 'u' && v1.base == 'u' {
                self.letters[start].mark = VowelMark::Horn;
                return true;
            }
        }

        // 5. General single-vowel search (rightmost matching vowel in nucleus).
        for idx in (start..end).rev() {
            match self.letters[idx].base {
                'o' | 'u' if allow_horn => {
                    self.letters[idx].mark = VowelMark::Horn;
                    return true;
                }
                'a' if allow_breve => {
                    self.letters[idx].mark = VowelMark::Breve;
                    return true;
                }
                _ => {}
            }
        }

        false
    }

    fn append_plain_letter(&mut self, ch: char) {
        if self.len >= MAX_WORD_LEN {
            return;
        }
        self.letters[self.len] = Letter::new(ch);
        self.len += 1;

        self.normalize_uo_horn();
        tone::reposition_tone(&mut self.letters[..self.len], self.config.tone_style);
    }

    /// Auto-promotes `uơ` (`huơ`, `thuơ`) or `ưo` (`duwoc`) to `ươ` once a valid coda or glide arrives.
    fn normalize_uo_horn(&mut self) {
        let parts = SyllableParts::parse(&self.letters[..self.len]);
        if parts.is_qu_onset(&self.letters[..self.len]) || parts.vowel_count() < 2 {
            return;
        }
        let v0 = parts.onset_end;
        let v1 = parts.onset_end + 1;
        if self.letters[v0].base != 'u' || self.letters[v1].base != 'o' {
            return;
        }

        let has_glide = parts.vowel_count() >= 3
            && matches!(self.letters[parts.onset_end + 2].base, 'i' | 'u');
        let has_valid_coda_start = parts.has_coda(self.len)
            && matches!(self.letters[parts.vowel_end].base, 'c' | 'm' | 'n' | 'p' | 't');

        if !has_glide && !has_valid_coda_start {
            return;
        }

        if self.letters[v0].mark == VowelMark::None && self.letters[v1].mark == VowelMark::Horn {
            self.letters[v0].mark = VowelMark::Horn;
        } else if self.letters[v0].mark == VowelMark::Horn
            && !self.letters[v0].from_w_shorthand
            && self.letters[v1].mark == VowelMark::None
        {
            self.letters[v1].mark = VowelMark::Horn;
        }
    }

    // -------------------------------------------------------------------------
    // Buffer / Diff Utilities
    // -------------------------------------------------------------------------

    fn snapshot(&self, out: &mut [char; MAX_WORD_LEN]) -> usize {
        for i in 0..self.len {
            out[i] = self.letters[i].to_char();
        }
        self.len
    }

    fn is_modified_vs_raw(&self) -> bool {
        if self.len != self.raw_len {
            return true;
        }
        for i in 0..self.len {
            if self.letters[i].to_char() != self.raw[i] {
                return true;
            }
        }
        false
    }

    fn restore_to_raw(&mut self) {
        self.raw_mode = true;
        self.len = self.raw_len;
        for i in 0..self.raw_len {
            self.letters[i] = Letter::new(self.raw[i]);
        }
    }

    fn sync_raw_to_letters(&mut self) {
        self.raw_len = self.len;
        for i in 0..self.len {
            self.raw[i] = self.letters[i].to_char();
        }
    }

    fn compute_diff(&self, prev: &[char], typed: Option<char>) -> KeyAction {
        let mut next = ['\0'; MAX_WORD_LEN];
        let next_len = self.snapshot(&mut next);
        let next_slice = &next[..next_len];

        // Fast pass-through check: nothing changed except `typed` was appended verbatim.
        if let Some(ch) = typed
            && next_slice.len() == prev.len() + 1
            && next_slice[..prev.len()] == *prev
            && next_slice[prev.len()] == ch
        {
            return KeyAction::PassThrough;
        }

        self.compute_diff_raw(prev, next_slice)
    }

    fn compute_diff_raw(&self, prev: &[char], next: &[char]) -> KeyAction {
        let mut lcp = 0;
        let min_len = prev.len().min(next.len());
        while lcp < min_len && prev[lcp] == next[lcp] {
            lcp += 1;
        }

        let backspaces = (prev.len() - lcp).min(u8::MAX as usize) as u8;
        let mut text = InlineString::new();
        for &ch in &next[lcp..] {
            text.push(ch);
        }

        KeyAction::Replace { backspaces, text }
    }
}

/// Applies a [`KeyAction`] to a simulated editor text buffer.
pub fn apply_key_action(screen: &mut String, typed: char, action: KeyAction) {
    match action {
        KeyAction::PassThrough => {
            if typed == '\x08' {
                screen.pop();
            } else {
                screen.push(typed);
            }
        }
        KeyAction::Replace { backspaces, text } => {
            for _ in 0..backspaces {
                screen.pop();
            }
            screen.push_str(text.as_str());
        }
    }
}
