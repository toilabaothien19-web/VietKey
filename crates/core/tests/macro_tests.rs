use vietkey_core::{
    Config, DEFAULT_MACROS_FILE, ImeEngine, MacroTable, apply_smart_case, is_macro_trigger_char,
};

#[test]
fn macro_parser_ignores_comments_blank_lines_and_malformed_entries() {
    let input = "\u{FEFF}\
# Comment line
   # Indented comment

no_equals_sign
=empty_key
empty_val=
  vn  =  Việt Nam  
ko=không
url=https://example.com?a=1&b=2
";
    let table = MacroTable::from_str_content(input);
    assert_eq!(table.len(), 3);
    assert_eq!(table.expand("vn").as_deref(), Some("Việt Nam"));
    assert_eq!(table.expand("ko").as_deref(), Some("không"));
    assert_eq!(
        table.expand("url").as_deref(),
        Some("https://example.com?a=1&b=2")
    );
}

#[test]
fn macro_smart_case_handles_lower_title_upper_and_single_char() {
    let table = MacroTable::from_str_content(
        "vn=Việt Nam\nko=không\na=anh\ndc=được\n",
    );

    // vn=Việt Nam preserves expansion casing on lowercase and titlecase, uppercases on ALL CAPS
    assert_eq!(table.expand("vn").as_deref(), Some("Việt Nam"));
    assert_eq!(table.expand("Vn").as_deref(), Some("Việt Nam"));
    assert_eq!(table.expand("VN").as_deref(), Some("VIỆT NAM"));

    // ko=không
    assert_eq!(table.expand("ko").as_deref(), Some("không"));
    assert_eq!(table.expand("Ko").as_deref(), Some("Không"));
    assert_eq!(table.expand("KO").as_deref(), Some("KHÔNG"));

    // Single-letter shortcut capitalizes first char instead of shouting ANH
    assert_eq!(table.expand("a").as_deref(), Some("anh"));
    assert_eq!(table.expand("A").as_deref(), Some("Anh"));

    // Mixed case preserves defined casing
    assert_eq!(apply_smart_case("kO", "không"), "không");
}

#[test]
fn macro_expand_pair_supports_both_raw_and_vietnamese_composed_triggers() {
    let table = MacroTable::from_str_content("dc=được\nđc=được rồi\n");
    // Raw match wins when present
    assert_eq!(table.expand_pair("dc", "dc").as_deref(), Some("được"));
    // Composed Vietnamese match works when raw trigger isn't registered
    assert_eq!(table.expand_pair("ddc", "đc").as_deref(), Some("được rồi"));
    // Non-matching word returns None
    assert_eq!(table.expand_pair("abc", "abc"), None);
}

#[test]
fn macro_trigger_chars_match_spec() {
    for ch in [' ', '.', ',', '!', '?', ';', ':'] {
        assert!(is_macro_trigger_char(ch), "expected trigger for {ch:?}");
    }
    for ch in ['a', 'Z', '0', '-', '_', '\'', '"'] {
        assert!(!is_macro_trigger_char(ch), "unexpected trigger for {ch:?}");
    }
}

#[test]
fn macro_insert_serialize_and_default_template() {
    let mut table = MacroTable::new();
    assert!(table.is_empty());
    assert!(!table.insert("", "x"));
    assert!(!table.insert("x", "   "));
    assert!(table.insert("BT", "bình thường"));
    assert!(table.insert("vn", "Việt Nam"));
    assert_eq!(table.len(), 2);

    let serialized = table.to_file_string();
    let reparsed = MacroTable::from_str_content(&serialized);
    assert_eq!(reparsed, table);

    // Default template contains only comments/blanks so it starts cleanly with 0 active macros
    let template = MacroTable::from_str_content(DEFAULT_MACROS_FILE);
    assert!(template.is_empty());
}

#[test]
fn engine_raw_word_tracks_pre_transform_input() {
    let mut engine = ImeEngine::new(Config::default());
    let _ = engine.process_str("ddi");
    assert_eq!(engine.raw_word().as_str(), "ddi");
    assert_eq!(engine.current_word().as_str(), "đi");
    engine.reset();
    assert!(engine.raw_word().is_empty());
}
