//! `vietkey-core`: Pure Rust, OS-independent Vietnamese IME core engine.
//!
//! Supports Telex and VNI input methods, Modern (`hoà`, `tuý`) and Traditional (`hòa`, `túy`)
//! tone placement rules, Vietnamese phonological spellchecking, double-key undo, and automatic
//! restoration of English words.

pub mod converter;
pub mod engine;
pub mod inline_str;
pub mod letter;
pub mod macro_mgr;
pub mod spellcheck;
pub mod syllable;
pub mod telex;
pub mod tone;
pub mod vni;

pub use converter::{
    convert_raw_to_vietnamese, remove_diacritics, to_lowercase, to_sentence_case, to_uppercase,
};
pub use engine::{Config, ImeEngine, InputMethod, KeyAction, MAX_WORD_LEN, apply_key_action};
pub use inline_str::InlineString;
pub use letter::{Letter, Tone, VowelMark};
pub use macro_mgr::{
    DEFAULT_MACROS_FILE, MacroTable, apply_smart_case, escape_macro_value, is_macro_trigger_char,
    unescape_macro_value,
};
pub use tone::ToneStyle;
