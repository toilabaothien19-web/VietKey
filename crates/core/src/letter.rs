//! Vietnamese character representation and precomposed Unicode lookup tables.

/// Diacritic mark on a Vietnamese vowel (excluding tone).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VowelMark {
    #[default]
    None,
    /// Circumflex (`^`): â, ê, ô
    Circumflex,
    /// Breve (`˘`): ă
    Breve,
    /// Horn (`+`): ơ, ư
    Horn,
}

/// Vietnamese tonal diacritic (thanh điệu).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Thanh ngang (no mark)
    #[default]
    None,
    /// Thanh sắc (acute): á
    Acute,
    /// Thanh huyền (grave): à
    Grave,
    /// Thanh hỏi (hook above): ả
    Hook,
    /// Thanh ngã (tilde): ã
    Tilde,
    /// Thanh nặng (dot below): ạ
    Dot,
}

impl Tone {
    #[inline]
    pub const fn index(self) -> usize {
        match self {
            Tone::None => 0,
            Tone::Acute => 1,
            Tone::Grave => 2,
            Tone::Hook => 3,
            Tone::Tilde => 4,
            Tone::Dot => 5,
        }
    }

    #[inline]
    pub const fn is_some(self) -> bool {
        !matches!(self, Tone::None)
    }
}

/// A single character slot inside the IME's active word buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Letter {
    /// Lowercase base character (ASCII letter or other char).
    pub base: char,
    /// Original casing of this character slot.
    pub is_upper: bool,
    /// Vowel modifier (`^`, `˘`, `+`).
    pub mark: VowelMark,
    /// Tone mark (`sắc`, `huyền`, `hỏi`, `ngã`, `nặng`).
    pub tone: Tone,
    /// Whether `'d'` has been stroked into `'đ'`.
    pub is_stroke_d: bool,
    /// Whether `'ư'` was inserted via Telex standalone `'w'` shorthand
    /// (so pressing `'w'` again reverts `'ư'` -> `'w'` rather than `'uw'`).
    pub from_w_shorthand: bool,
}

impl Default for Letter {
    #[inline]
    fn default() -> Self {
        Self::new('\0')
    }
}

impl Letter {
    /// Creates a plain [`Letter`] from an input character, preserving case.
    #[inline]
    pub fn new(ch: char) -> Self {
        let is_upper = ch.is_ascii_uppercase();
        let base = if is_upper {
            ch.to_ascii_lowercase()
        } else {
            ch
        };
        Self {
            base,
            is_upper,
            mark: VowelMark::None,
            tone: Tone::None,
            is_stroke_d: false,
            from_w_shorthand: false,
        }
    }

    /// Creates a `'ư'` letter produced by Telex standalone `'w'` shorthand.
    #[inline]
    pub fn from_telex_w(is_upper: bool) -> Self {
        Self {
            base: 'u',
            is_upper,
            mark: VowelMark::Horn,
            tone: Tone::None,
            is_stroke_d: false,
            from_w_shorthand: true,
        }
    }

    /// Returns `true` if `self.base` is one of the 6 Vietnamese vowel letters (`a, e, i, o, u, y`).
    #[inline]
    pub const fn is_vowel(&self) -> bool {
        is_vowel_char(self.base)
    }

    /// Returns `true` if this letter has any Vietnamese mark, tone, or `đ` stroke.
    #[inline]
    pub const fn is_modified(&self) -> bool {
        !matches!(self.mark, VowelMark::None)
            || !matches!(self.tone, Tone::None)
            || self.is_stroke_d
            || self.from_w_shorthand
    }

    /// Renders this letter as a precomposed Unicode character.
    #[inline]
    pub const fn to_char(&self) -> char {
        if self.base == 'd' && self.is_stroke_d {
            return if self.is_upper { 'Đ' } else { 'đ' };
        }

        let tone_idx = self.tone.index();

        let table: Option<&[char; 6]> = match (self.base, self.mark, self.is_upper) {
            ('a', VowelMark::None, false) => Some(&['a', 'á', 'à', 'ả', 'ã', 'ạ']),
            ('a', VowelMark::None, true) => Some(&['A', 'Á', 'À', 'Ả', 'Ã', 'Ạ']),
            ('a', VowelMark::Breve, false) => Some(&['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
            ('a', VowelMark::Breve, true) => Some(&['Ă', 'Ắ', 'Ằ', 'Ẳ', 'Ẵ', 'Ặ']),
            ('a', VowelMark::Circumflex, false) => Some(&['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
            ('a', VowelMark::Circumflex, true) => Some(&['Â', 'Ấ', 'Ầ', 'Ẩ', 'Ẫ', 'Ậ']),

            ('e', VowelMark::None, false) => Some(&['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
            ('e', VowelMark::None, true) => Some(&['E', 'É', 'È', 'Ẻ', 'Ẽ', 'Ẹ']),
            ('e', VowelMark::Circumflex, false) => Some(&['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
            ('e', VowelMark::Circumflex, true) => Some(&['Ê', 'Ế', 'Ề', 'Ể', 'Ễ', 'Ệ']),

            ('i', VowelMark::None, false) => Some(&['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
            ('i', VowelMark::None, true) => Some(&['I', 'Í', 'Ì', 'Ỉ', 'Ĩ', 'Ị']),

            ('o', VowelMark::None, false) => Some(&['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
            ('o', VowelMark::None, true) => Some(&['O', 'Ó', 'Ò', 'Ỏ', 'Õ', 'Ọ']),
            ('o', VowelMark::Circumflex, false) => Some(&['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
            ('o', VowelMark::Circumflex, true) => Some(&['Ô', 'Ố', 'Ồ', 'Ổ', 'Ỗ', 'Ộ']),
            ('o', VowelMark::Horn, false) => Some(&['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
            ('o', VowelMark::Horn, true) => Some(&['Ơ', 'Ớ', 'Ờ', 'Ở', 'Ỡ', 'Ợ']),

            ('u', VowelMark::None, false) => Some(&['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
            ('u', VowelMark::None, true) => Some(&['U', 'Ú', 'Ù', 'Ủ', 'Ũ', 'Ụ']),
            ('u', VowelMark::Horn, false) => Some(&['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
            ('u', VowelMark::Horn, true) => Some(&['Ư', 'Ứ', 'Ừ', 'Ử', 'Ữ', 'Ự']),

            ('y', VowelMark::None, false) => Some(&['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
            ('y', VowelMark::None, true) => Some(&['Y', 'Ý', 'Ỳ', 'Ỷ', 'Ỹ', 'Ỵ']),

            _ => None,
        };

        match table {
            Some(row) => row[tone_idx],
            None => {
                if self.is_upper && self.base.is_ascii_lowercase() {
                    self.base.to_ascii_uppercase()
                } else {
                    self.base
                }
            }
        }
    }
}

/// Returns `true` if `ch` (lowercase) is a Vietnamese vowel base letter.
#[inline]
pub const fn is_vowel_char(ch: char) -> bool {
    matches!(ch, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}
