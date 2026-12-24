//! `vietkey-core`: Pure Rust, OS-independent Vietnamese IME core engine.
//!
//! Supports Telex and VNI input methods, Modern (`hoà`, `tuý`) and Traditional (`hòa`, `túy`)
//! tone placement rules, Vietnamese phonological spellchecking, double-key undo, and automatic
//! restoration of English words.

pub mod engine;
pub mod inline_str;
pub mod letter;
pub mod spellcheck;
pub mod syllable;
pub mod telex;
pub mod tone;
pub mod vni;

pub use engine::{Config, ImeEngine, InputMethod, KeyAction, MAX_WORD_LEN, apply_key_action};
pub use inline_str::InlineString;
pub use letter::{Letter, Tone, VowelMark};
pub use tone::ToneStyle;
