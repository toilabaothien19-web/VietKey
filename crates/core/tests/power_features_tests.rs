use vietkey_core::{
    Config, ImeEngine, InputMethod, KeyAction, MacroTable, ToneStyle, convert_raw_to_vietnamese,
    escape_macro_value, remove_diacritics, to_lowercase, to_sentence_case, to_uppercase,
    unescape_macro_value,
};

fn telex_vni(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        input_method: InputMethod::TelexVni,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

fn quick(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        quick_consonants: true,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

// ============================================================================
// 1. Telex + VNI Simultaneous Mode
// ============================================================================

#[test]
fn telex_vni_accepts_both_methods_simultaneously() {
    assert_eq!(telex_vni("vieetj nam"), "việt nam");
    assert_eq!(telex_vni("vie6t5 nam"), "việt nam");
    // Mix Telex and VNI in the exact same word!
    assert_eq!(telex_vni("vie6tj"), "việt");
    assert_eq!(telex_vni("vieet5"), "việt");
    assert_eq!(telex_vni("d9uowcj"), "được");
    assert_eq!(telex_vni("ddu7o7c5"), "được");
    assert_eq!(telex_vni("2026 rust "), "2026 rust ");
    assert_eq!(telex_vni("code123 v2"), "code123 v2");
}

// ============================================================================
// 2. Quick Consonants (f->ph, j->gi, w->qu, g->ng, h->nh, k->ch)
// ============================================================================

#[test]
fn quick_initial_consonants_expand_and_preserve_case() {
    assert_eq!(quick("fa"), "pha");
    assert_eq!(quick("Fa"), "Pha");
    assert_eq!(quick("fowr"), "phở");
    assert_eq!(quick("ja"), "gia");
    assert_eq!(quick("Jos"), "Gió");
    assert_eq!(quick("wa"), "qua");
    assert_eq!(quick("Quar"), "Quả");
    assert_eq!(quick("War"), "Quả");
    assert_eq!(quick("wy"), "quy");
    assert_eq!(quick("wys"), "quý");
    // Double key falls back cleanly via spellcheck
    assert_eq!(quick("ff"), "ff");
    assert_eq!(quick("jj"), "jj");
    assert_eq!(quick("ww"), "ww");
}

#[test]
fn quick_final_consonants_expand_when_phonologically_valid() {
    assert_eq!(quick("ag"), "ang");
    assert_eq!(quick("ags"), "áng");
    assert_eq!(quick("asg"), "áng");
    assert_eq!(quick("oog"), "ông");
    assert_eq!(quick("uowg"), "ương");
    assert_eq!(quick("ah"), "anh");
    assert_eq!(quick("ahs"), "ánh");
    assert_eq!(quick("ash"), "ánh");
    assert_eq!(quick("ih"), "inh");
    // Live expansion for stop codas (`ch`) produces `ach`/`ich`/`êch`; commit requires `sắc`/`nặng`!
    {
        let mut live = ImeEngine::new(Config {
            quick_consonants: true,
            ..Config::default()
        });
        assert_eq!(live.process_str("ak"), "ach");
        live.reset();
        assert_eq!(live.process_str("ik"), "ich");
        live.reset();
        assert_eq!(live.process_str("eek"), "êch");
    }
    assert_eq!(quick("aks"), "ách");
    assert_eq!(quick("akj"), "ạch");
    assert_eq!(quick("iks"), "ích");
    assert_eq!(quick("eeks"), "ếch");
    // Combined initial + final quick consonants!
    assert_eq!(quick("fah"), "phanh");
    assert_eq!(quick("jahs"), "giánh");
    assert_eq!(quick("wag"), "quang");
    assert_eq!(quick("wagr"), "quảng");
    // Invalid vowel + palatal coda does not expand `h`/`k`
    assert_eq!(quick("oh"), "oh");
    assert_eq!(quick("ok"), "ok");
    // English words still recover cleanly
    assert_eq!(quick("firefox"), "firefox");
}

// ============================================================================
// 3. Esc Restore Raw Keystrokes
// ============================================================================

#[test]
fn restore_raw_reverts_modified_word_and_locks_raw_mode() {
    let mut engine = ImeEngine::new(Config::default());
    let mut screen = engine.process_str("vieetj");
    assert_eq!(screen, "việt");
    assert!(engine.has_active_modified_word());

    match engine.restore_raw() {
        KeyAction::Replace { backspaces, text } => {
            for _ in 0..backspaces {
                screen.pop();
            }
            screen.push_str(text.as_str());
        }
        other => panic!("expected Replace from restore_raw, got {other:?}"),
    }
    assert_eq!(screen, "vieetj");
    assert!(!engine.has_active_modified_word());

    // Subsequent keys inside the same word stay raw until delimiter.
    let act = engine.process_key('s');
    assert_eq!(act, KeyAction::PassThrough);
    assert_eq!(engine.restore_raw(), KeyAction::PassThrough);

    // After space, Vietnamese mode resumes cleanly.
    assert_eq!(engine.process_key(' '), KeyAction::PassThrough);
    assert_eq!(engine.process_str_and_commit("nam"), "nam");
}

#[test]
fn restore_raw_passes_through_when_unmodified_or_empty() {
    let mut engine = ImeEngine::new(Config::default());
    assert_eq!(engine.restore_raw(), KeyAction::PassThrough);
    let _ = engine.process_str("abc");
    assert!(!engine.has_active_modified_word());
    assert_eq!(engine.restore_raw(), KeyAction::PassThrough);
}

#[test]
fn restore_raw_works_with_quick_consonants() {
    let mut engine = ImeEngine::new(Config {
        quick_consonants: true,
        ..Config::default()
    });
    let mut screen = engine.process_str("fah");
    assert_eq!(screen, "phanh");
    if let KeyAction::Replace { backspaces, text } = engine.restore_raw() {
        for _ in 0..backspaces {
            screen.pop();
        }
        screen.push_str(text.as_str());
    }
    assert_eq!(screen, "fah");
}

// ============================================================================
// 4. Text Converter & Reverse-Type Recovery
// ============================================================================

#[test]
fn converter_recovers_raw_vietnamese_telex_and_vni() {
    assert_eq!(
        convert_raw_to_vietnamese("tooi ddi hocj", InputMethod::Telex, ToneStyle::New),
        "tôi đi học"
    );
    assert_eq!(
        convert_raw_to_vietnamese("to6i d9i ho5c", InputMethod::Vni, ToneStyle::New),
        "tôi đi học"
    );
    assert_eq!(
        convert_raw_to_vietnamese("hoaf bisfnh", InputMethod::Telex, ToneStyle::Old),
        "hòa bình"
    );
    assert_eq!(
        convert_raw_to_vietnamese("Vieetj Nam 2026!", InputMethod::Telex, ToneStyle::New),
        "Việt Nam 2026!"
    );
}

#[test]
fn converter_removes_diacritics_nfc_and_nfd() {
    assert_eq!(
        remove_diacritics("Tiếng Việt Đẹp — Ă Â Ê Ô Ơ Ư đ ă â ê ô ơ ư"),
        "Tieng Viet Dep — A A E O O U d a a e o o u"
    );
    // NFD decomposed `"Tiếng"` (`e` + circumflex + acute)
    assert_eq!(remove_diacritics("Tie\u{0302}\u{0301}ng"), "Tieng");
}

#[test]
fn converter_case_transformations_handle_vietnamese_unicode() {
    let sample = "đường đi học. trời hôm nay đẹp quá! có phải không?\nviệt nam";
    assert_eq!(
        to_uppercase("đặng việt ưỡn"),
        "ĐẶNG VIỆT ƯỠN"
    );
    assert_eq!(
        to_lowercase("ĐẶNG VIỆT ƯỠN"),
        "đặng việt ưỡn"
    );
    assert_eq!(
        to_sentence_case(sample),
        "Đường đi học. Trời hôm nay đẹp quá! Có phải không?\nViệt nam"
    );
}

// ============================================================================
// 5. Multiline Macro Escapes (\n vs \\n)
// ============================================================================

#[test]
fn macro_unescape_and_escape_multiline_and_literal_backslash_n() {
    assert_eq!(unescape_macro_value(r"dòng 1\ndòng 2"), "dòng 1\ndòng 2");
    assert_eq!(unescape_macro_value(r"in chữ \\n thật"), r"in chữ \n thật");
    assert_eq!(unescape_macro_value(r"a\tb\\c"), "a\tb\\c");
    assert_eq!(escape_macro_value("a\nb\\c\td"), r"a\nb\\c\td");

    let table = MacroTable::from_str_content(
        "sig=Trân trọng,\\nNguyễn Văn A\\nVietKey-RS\n\
         lit=dùng \\\\n để xuống dòng\n",
    );
    assert_eq!(
        table.expand("sig").as_deref(),
        Some("Trân trọng,\nNguyễn Văn A\nVietKey-RS")
    );
    assert_eq!(
        table.expand("lit").as_deref(),
        Some(r"dùng \n để xuống dòng")
    );

    let reparsed = MacroTable::from_str_content(&table.to_file_string());
    assert_eq!(reparsed, table);
}
