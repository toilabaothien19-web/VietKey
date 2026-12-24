//! Zero-dependency Vietnamese macro / text expansion table (`macros.txt`).
//!
//! File format: one `shortcut=expansion` entry per line. Blank lines and `#` comments
//! are ignored. Matching is case-insensitive with smart casing preservation:
//! - `vn=Việt Nam` -> `vn` => `Việt Nam`, `Vn` => `Việt Nam`, `VN` => `VIỆT NAM`
//! - `ko=không`    -> `ko` => `không`,    `Ko` => `Không`,    `KO` => `KHÔNG`

use std::collections::BTreeMap;

/// Default starter template created when `macros.txt` does not exist yet.
pub const DEFAULT_MACROS_FILE: &str = "\
# VietKey-RS - Bảng gõ tắt (Macro)
# Mỗi dòng theo định dạng: tu_tat=noi_dung_day_du
# Dòng trống và dòng bắt đầu bằng # sẽ được bỏ qua.
#
# Ví dụ:
# vn=Việt Nam
# ko=không
# dc=được
# bt=bình thường
# eaddr=example@gmail.com
";

/// In-memory macro lookup table keyed by normalized lowercase shortcut.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MacroTable {
    entries: BTreeMap<String, String>,
}

impl MacroTable {
    /// Creates an empty [`MacroTable`].
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }

    /// Parses macro entries from UTF-8 text (`shortcut=expansion` per line).
    pub fn from_str_content(content: &str) -> Self {
        let mut table = Self::new();
        for raw_line in content.lines() {
            // Strip optional UTF-8 BOM on the very first line.
            let line = raw_line.trim_start_matches('\u{FEFF}').trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((raw_key, raw_val)) = line.split_once('=') else {
                continue;
            };
            let key = raw_key.trim().to_lowercase();
            let val = unescape_macro_value(raw_val.trim());
            if key.is_empty() || val.is_empty() {
                continue;
            }
            table.entries.insert(key, val);
        }
        table
    }

    /// Inserts or replaces a macro entry. Returns `false` if key or expansion is empty.
    pub fn insert(&mut self, shortcut: &str, expansion: &str) -> bool {
        let key = shortcut.trim().to_lowercase();
        let val = expansion.trim();
        if key.is_empty() || val.is_empty() {
            return false;
        }
        self.entries.insert(key, val.to_string());
        true
    }

    /// Returns the number of loaded macro entries.
    #[inline]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` if no macro entries are loaded.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Looks up `typed` (case-insensitive) and returns the expanded string with smart casing.
    pub fn expand(&self, typed: &str) -> Option<String> {
        let trimmed = typed.trim();
        if trimmed.is_empty() {
            return None;
        }
        let key = trimmed.to_lowercase();
        let base = self.entries.get(&key)?;
        Some(apply_smart_case(trimmed, base))
    }

    /// Looks up `raw` first (e.g. `vn`, `ko`, `dc`), then falls back to `composed`
    /// (e.g. `đc` in Vietnamese mode). Returns `Some(expanded)` on match.
    pub fn expand_pair(&self, raw: &str, composed: &str) -> Option<String> {
        if let Some(res) = self.expand(raw) {
            return Some(res);
        }
        if composed != raw {
            return self.expand(composed);
        }
        None
    }

    /// Serializes entries in deterministic sorted order, escaping newlines as `\n`.
    pub fn to_file_string(&self) -> String {
        let mut out = String::from("# VietKey-RS - Bảng gõ tắt (Macro)\n");
        for (k, v) in &self.entries {
            out.push_str(k);
            out.push('=');
            out.push_str(&escape_macro_value(v));
            out.push('\n');
        }
        out
    }
}

/// Unescapes `\n` into newline, `\t` into tab, and `\\` into a literal backslash
/// (so `\\n` produces the two literal characters `\n`).
pub fn unescape_macro_value(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Escapes backslashes, newlines, and tabs for single-line `macros.txt` storage.
pub fn escape_macro_value(val: &str) -> String {
    let mut out = String::with_capacity(val.len());
    for ch in val.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => {}
            other => out.push(other),
        }
    }
    out
}

/// Returns `true` if `ch` is a printable delimiter that triggers macro expansion.
#[inline]
pub const fn is_macro_trigger_char(ch: char) -> bool {
    matches!(ch, ' ' | '.' | ',' | '!' | '?' | ';' | ':')
}

/// Applies smart casing from the user's typed shortcut onto the macro expansion:
/// - All lowercase (`ko`, `vn`) -> keep expansion's original casing (`không`, `Việt Nam`).
/// - All uppercase with 2+ letters (`KO`, `VN`) -> uppercase entire expansion (`KHÔNG`, `VIỆT NAM`).
/// - First letter uppercase and remaining lowercase (`Ko`, `Vn`, `A`) -> capitalize first char (`Không`, `Việt Nam`).
/// - Mixed case -> keep expansion's original casing.
pub fn apply_smart_case(typed: &str, expansion: &str) -> String {
    let mut chars = typed.chars();
    let Some(first) = chars.next() else {
        return expansion.to_string();
    };

    let mut has_upper = first.is_uppercase();
    let mut has_lower = first.is_lowercase();
    let mut rest_has_upper = false;
    let mut rest_has_lower = false;
    let mut len = 1usize;

    for ch in chars {
        len += 1;
        if ch.is_uppercase() {
            has_upper = true;
            rest_has_upper = true;
        } else if ch.is_lowercase() {
            has_lower = true;
            rest_has_lower = true;
        }
    }

    // All uppercase with 2+ alphabetic characters -> UPPERCASE entire expansion.
    if has_upper && !has_lower && len >= 2 {
        return expansion.to_uppercase();
    }

    // Title case (`Ko`, `Vn`) or single uppercase letter (`A`) -> capitalize first char.
    if first.is_uppercase() && !rest_has_upper && (len == 1 || rest_has_lower) {
        let mut exp_chars = expansion.chars();
        let Some(exp_first) = exp_chars.next() else {
            return String::new();
        };
        let mut out = String::with_capacity(expansion.len() + 2);
        for up in exp_first.to_uppercase() {
            out.push(up);
        }
        out.push_str(exp_chars.as_str());
        return out;
    }

    // All lowercase or mixed case -> preserve expansion's defined casing.
    expansion.to_string()
}
