//! Vietnamese text conversion utilities:
//! - Reverse-typing recovery (`"tooi ddi hocj"` -> `"tôi đi học"`)
//! - Diacritic removal (NFC precomposed + NFD combining marks, including `đ/Đ`)
//! - Unicode Vietnamese case conversion (`to_uppercase`, `to_lowercase`, `to_sentence_case`)

use crate::engine::{Config, ImeEngine, InputMethod};
use crate::tone::ToneStyle;

/// Converts text that was accidentally typed with Vietnamese IME turned off
/// (e.g. `"tooi ddi hocj"`) back into proper Vietnamese (`"tôi đi học"`).
pub fn convert_raw_to_vietnamese(
    input: &str,
    method: InputMethod,
    tone_style: ToneStyle,
) -> String {
    let mut engine = ImeEngine::new(Config {
        enabled: true,
        input_method: method,
        tone_style,
        spell_check: true,
        auto_restore_english: true,
        free_tone: true,
        telex_w_as_u_horn: true,
        quick_consonants: false,
    });
    engine.process_str_and_commit(input)
}

/// Removes all Vietnamese diacritical marks (including `đ`/`Đ` -> `d`/`D` and
/// combining Unicode marks in `U+0300..=U+036F`), preserving original casing.
pub fn remove_diacritics(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        // Skip combining diacritical marks (e.g. NFD decomposed Vietnamese).
        if ('\u{0300}'..='\u{036F}').contains(&ch) {
            continue;
        }
        out.push(strip_vietnamese_char(ch));
    }
    out
}

/// Converts Vietnamese text to full Unicode UPPERCASE (including `đ` -> `Đ`, `ư` -> `Ư`).
pub fn to_uppercase(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        for up in ch.to_uppercase() {
            out.push(up);
        }
    }
    out
}

/// Converts Vietnamese text to full Unicode lowercase (including `Đ` -> `đ`, `Ư` -> `ư`).
pub fn to_lowercase(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        for lo in ch.to_lowercase() {
            out.push(lo);
        }
    }
    out
}

/// Converts text to sentence case: lowercases everything, then uppercases the first
/// alphabetic character at the start of text and after `.`, `!`, `?`, or `\n`.
pub fn to_sentence_case(input: &str) -> String {
    let lower = to_lowercase(input);
    let mut out = String::with_capacity(lower.len());
    let mut cap_next = true;

    for ch in lower.chars() {
        if cap_next && ch.is_alphabetic() {
            for up in ch.to_uppercase() {
                out.push(up);
            }
            cap_next = false;
        } else {
            out.push(ch);
            if matches!(ch, '.' | '!' | '?' | '\n') {
                cap_next = true;
            }
        }
    }
    out
}

const fn strip_vietnamese_char(ch: char) -> char {
    match ch {
        'à' | 'á' | 'ả' | 'ã' | 'ạ' | 'ă' | 'ằ' | 'ắ' | 'ẳ' | 'ẵ' | 'ặ' | 'â' | 'ầ' | 'ấ'
        | 'ẩ' | 'ẫ' | 'ậ' => 'a',
        'À' | 'Á' | 'Ả' | 'Ã' | 'Ạ' | 'Ă' | 'Ằ' | 'Ắ' | 'Ẳ' | 'Ẵ' | 'Ặ' | 'Â' | 'Ầ' | 'Ấ'
        | 'Ẩ' | 'Ẫ' | 'Ậ' => 'A',

        'đ' => 'd',
        'Đ' => 'D',

        'è' | 'é' | 'ẻ' | 'ẽ' | 'ẹ' | 'ê' | 'ề' | 'ế' | 'ể' | 'ễ' | 'ệ' => 'e',
        'È' | 'É' | 'Ẻ' | 'Ẽ' | 'Ẹ' | 'Ê' | 'Ề' | 'Ế' | 'Ể' | 'Ễ' | 'Ệ' => 'E',

        'ì' | 'í' | 'ỉ' | 'ĩ' | 'ị' => 'i',
        'Ì' | 'Í' | 'Ỉ' | 'Ĩ' | 'Ị' => 'I',

        'ò' | 'ó' | 'ỏ' | 'õ' | 'ọ' | 'ô' | 'ồ' | 'ố' | 'ổ' | 'ỗ' | 'ộ' | 'ơ' | 'ờ' | 'ớ'
        | 'ở' | 'ỡ' | 'ợ' => 'o',
        'Ò' | 'Ó' | 'Ỏ' | 'Õ' | 'Ọ' | 'Ô' | 'Ồ' | 'Ố' | 'Ổ' | 'Ỗ' | 'Ộ' | 'Ơ' | 'Ờ' | 'Ớ'
        | 'Ở' | 'Ỡ' | 'Ợ' => 'O',

        'ù' | 'ú' | 'ủ' | 'ũ' | 'ụ' | 'ư' | 'ừ' | 'ứ' | 'ử' | 'ữ' | 'ự' => 'u',
        'Ù' | 'Ú' | 'Ủ' | 'Ũ' | 'Ụ' | 'Ư' | 'Ừ' | 'Ứ' | 'Ử' | 'Ữ' | 'Ự' => 'U',

        'ỳ' | 'ý' | 'ỷ' | 'ỹ' | 'ỵ' => 'y',
        'Ỳ' | 'Ý' | 'Ỷ' | 'Ỹ' | 'Ỵ' => 'Y',

        other => other,
    }
}
