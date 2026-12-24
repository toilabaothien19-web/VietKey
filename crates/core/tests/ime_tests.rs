use std::time::Instant;
use vietkey_core::{Config, ImeEngine, InputMethod, KeyAction, ToneStyle};

fn telex(input: &str) -> String {
    let mut engine = ImeEngine::new(Config::default());
    engine.process_str_and_commit(input)
}

fn telex_live(input: &str) -> String {
    let mut engine = ImeEngine::new(Config::default());
    engine.process_str(input)
}

fn telex_old(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        tone_style: ToneStyle::Old,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

fn telex_no_free_tone(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        free_tone: false,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

fn vni(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        input_method: InputMethod::Vni,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

fn vni_old(input: &str) -> String {
    let mut engine = ImeEngine::new(Config {
        input_method: InputMethod::Vni,
        tone_style: ToneStyle::Old,
        ..Config::default()
    });
    engine.process_str_and_commit(input)
}

// ============================================================================
// 1. Basic Telex Vowels, Consonants, and Tones
// ============================================================================

#[test]
fn test_01_telex_basic_tones_on_single_vowels() {
    assert_eq!(telex("as af ar ax aj"), "á à ả ã ạ");
    assert_eq!(telex("es ef er ex ej"), "é è ẻ ẽ ẹ");
    assert_eq!(telex("is if ir ix ij"), "í ì ỉ ĩ ị");
    assert_eq!(telex("os of or ox oj"), "ó ò ỏ õ ọ");
    assert_eq!(telex("us uf ur ux uj"), "ú ù ủ ũ ụ");
    assert_eq!(telex("ys yf yr yx yj"), "ý ỳ ỷ ỹ ỵ");
}

#[test]
fn test_02_telex_diacritic_marks() {
    assert_eq!(telex("aa ee oo dd"), "â ê ô đ");
    assert_eq!(telex("awn ow uw"), "ăn ơ ư");
    assert_eq!(telex("trawngs caanf beens coongs"), "trắng cần bến cống");
}

#[test]
fn test_03_telex_tone_replacement_and_z_removal() {
    assert_eq!(telex("asf"), "à");
    assert_eq!(telex("asfrxj"), "ạ");
    assert_eq!(telex("asz"), "a");
    assert_eq!(telex("vieetjz"), "viêt");
    assert_eq!(telex("z"), "z");
}

#[test]
fn test_04_telex_standalone_w_shorthand() {
    assert_eq!(telex("w"), "ư");
    assert_eq!(telex("nhw"), "như");
    assert_eq!(telex("tw"), "tư");
    assert_eq!(telex("thw"), "thư");
    assert_eq!(telex("trwf"), "trừ");
    assert_eq!(telex("ngw"), "ngư");
    assert_eq!(telex("ddw"), "đư");
}

// ============================================================================
// 2. Complex Vowel Clusters: ươ, uơ, uô, iê, yê, uyê, oă, uâ, ưu, ưa, oao, oeo
// ============================================================================

#[test]
fn test_05_telex_uo_horn_all_typing_orders() {
    assert_eq!(telex("nuowcs"), "nước");
    assert_eq!(telex("nuocws"), "nước");
    assert_eq!(telex("nuwowcs"), "nước");
    assert_eq!(telex("nuwocs"), "nước");
    assert_eq!(telex("dduowcj"), "được");
    assert_eq!(telex("dduocwj"), "được");
    assert_eq!(telex("duocdwj"), "được");
}

#[test]
fn test_06_telex_uo_horn_triphthongs_and_words() {
    assert_eq!(telex("nguowif"), "người");
    assert_eq!(telex("nguoiwf"), "người");
    assert_eq!(telex("buowir"), "bưởi");
    assert_eq!(telex("muowif"), "mười");
    assert_eq!(telex("cuowif"), "cười");
    assert_eq!(telex("tuowi"), "tươi");
    assert_eq!(telex("ruowuj"), "rượu");
    assert_eq!(telex("huowu"), "hươu");
}

#[test]
fn test_07_telex_huo_thuo_quo_open_vs_closed() {
    assert_eq!(telex("huow"), "huơ");
    assert_eq!(telex("quow"), "quơ");
    assert_eq!(telex("thuowr"), "thuở");
    // Adding coda/glide promotes `huơ`/`thuơ` -> `hươ`/`thươ`
    assert_eq!(telex("huowng"), "hương");
    assert_eq!(telex("thuowng"), "thương");
    assert_eq!(telex("thuongw"), "thương");
    assert_eq!(telex("huowu"), "hươu");
}

#[test]
fn test_08_telex_uo_circumflex_words() {
    assert_eq!(telex("muoons"), "muốn");
    assert_eq!(telex("muonos"), "muốn");
    assert_eq!(telex("buoonf"), "buồn");
    assert_eq!(telex("cuoocj"), "cuộc");
    assert_eq!(telex("thuoocs"), "thuốc");
    assert_eq!(telex("buooir"), "buổi");
    assert_eq!(telex("cuoois"), "cuối");
    assert_eq!(telex("muoois"), "muối");
}

#[test]
fn test_09_telex_ie_ye_uye_clusters() {
    assert_eq!(telex("tieengs"), "tiếng");
    assert_eq!(telex("tienges"), "tiếng");
    assert_eq!(telex("vieetj"), "việt");
    assert_eq!(telex("vietej"), "việt");
    assert_eq!(telex("nghieen"), "nghiên");
    assert_eq!(telex("hieeur"), "hiểu");
    assert_eq!(telex("yeeu"), "yêu");
    assert_eq!(telex("yeens"), "yến");
    assert_eq!(telex("nguyeenx"), "nguyễn");
    assert_eq!(telex("chuyeenr"), "chuyển");
    assert_eq!(telex("khuyeen"), "khuyên");
    assert_eq!(telex("tuyeenj"), "tuyện");
}

#[test]
fn test_10_telex_oa_breve_ua_horn_uu_horn() {
    assert_eq!(telex("hoawcj"), "hoặc");
    assert_eq!(telex("xoawn"), "xoăn");
    assert_eq!(telex("ngoawjt"), "ngoặt");
    assert_eq!(telex("muaw"), "mưa");
    assert_eq!(telex("cuawr"), "cửa");
    assert_eq!(telex("suawx"), "sữa");
    assert_eq!(telex("luawj"), "lựa");
    assert_eq!(telex("luuw"), "lưu");
    assert_eq!(telex("cuuws"), "cứu");
    assert_eq!(telex("huuw"), "hưu");
}

#[test]
fn test_11_telex_triphthongs_oao_oeo_oai_oay_uya_uay() {
    assert_eq!(telex("ngoaos"), "ngoáo");
    assert_eq!(telex("ngoeoj"), "ngoẹo");
    assert_eq!(telex("khoeof"), "khoèo");
    assert_eq!(telex("ngoaif"), "ngoài");
    assert_eq!(telex("xoays"), "xoáy");
    assert_eq!(telex("khuya"), "khuya");
    assert_eq!(telex("khuyar"), "khuỷa");
    assert_eq!(telex("khuaays"), "khuấy");
}

// ============================================================================
// 3. Special Onsets: `gi` and `qu`
// ============================================================================

#[test]
fn test_12_telex_gi_standalone_vs_onset() {
    assert_eq!(telex("gif"), "gì");
    assert_eq!(telex("ginf"), "gìn");
    assert_eq!(telex("gir"), "gỉ");
    assert_eq!(telex("giaf"), "già");
    assert_eq!(telex("gias"), "giá");
    assert_eq!(telex("giaos"), "giáo");
    assert_eq!(telex("giair"), "giải");
    assert_eq!(telex("gieets"), "giết");
    assert_eq!(telex("gieengs"), "giếng");
    assert_eq!(telex("giuwx"), "giữ");
    assert_eq!(telex("giwx"), "giữ");
    assert_eq!(telex("giups"), "giúp");
    assert_eq!(telex("giuowngf"), "giường");
    assert_eq!(telex("giowf"), "giờ");
    assert_eq!(telex("gios"), "gió");
    assert_eq!(telex("gioir"), "giỏi");
    assert_eq!(telex("giaays"), "giấy");
    assert_eq!(telex("giauf"), "giàu");
    assert_eq!(telex("giaaus"), "giấu");
}

#[test]
fn test_13_telex_gi_dynamic_tone_shift() {
    // Typing `gif` -> `gì`, then `a` shifts tone onto `a` -> `già`
    assert_eq!(telex("gifa"), "già");
    assert_eq!(telex_old("gifa"), "già");
    assert_eq!(telex("gisa"), "giá");
}

#[test]
fn test_14_telex_qu_onset_rules() {
    assert_eq!(telex("quas"), "quá");
    assert_eq!(telex("quar"), "quả");
    assert_eq!(telex("quangr"), "quảng");
    assert_eq!(telex("quawn"), "quăn");
    assert_eq!(telex("quawngs"), "quắng");
    assert_eq!(telex("quaanf"), "quần");
    assert_eq!(telex("queen"), "quên");
    assert_eq!(telex("ques"), "qué");
    assert_eq!(telex("quys"), "quý");
    assert_eq!(telex("quyr"), "quỷ");
    assert_eq!(telex("quyeenf"), "quyền");
    assert_eq!(telex("quyeets"), "quyết");
    assert_eq!(telex("quoocs"), "quốc");
    assert_eq!(telex("quow"), "quơ");
    assert_eq!(telex("quais"), "quái");
    assert_eq!(telex("quaayr"), "quẩy");
    assert_eq!(telex("quis"), "quí");
}

#[test]
fn test_15_qu_and_gi_identical_in_old_and_new_tone_styles() {
    // `quý` and `già` MUST NOT become `qúy` or `gìa` in Old style!
    assert_eq!(telex("quys"), "quý");
    assert_eq!(telex_old("quys"), "quý");
    assert_eq!(telex("quyr"), "quỷ");
    assert_eq!(telex_old("quyr"), "quỷ");
    assert_eq!(telex("giaf"), "già");
    assert_eq!(telex_old("giaf"), "già");
    assert_eq!(telex("quas"), "quá");
    assert_eq!(telex_old("quas"), "quá");
}

// ============================================================================
// 4. Tone Style: Modern (New) vs Traditional (Old)
// ============================================================================

#[test]
fn test_16_tone_style_new_oa_oe_uy() {
    assert_eq!(telex("hoaf"), "hoà");
    assert_eq!(telex("toaf"), "toà");
    assert_eq!(telex("khoer"), "khoẻ");
    assert_eq!(telex("loef"), "loè");
    assert_eq!(telex("tuys"), "tuý");
    assert_eq!(telex("thuyr"), "thuỷ");
    assert_eq!(telex("luyx"), "luỹ");
    assert_eq!(telex("tuyj"), "tuỵ");
}

#[test]
fn test_17_tone_style_old_oa_oe_uy() {
    assert_eq!(telex_old("hoaf"), "hòa");
    assert_eq!(telex_old("toaf"), "tòa");
    assert_eq!(telex_old("khoer"), "khỏe");
    assert_eq!(telex_old("loef"), "lòe");
    assert_eq!(telex_old("tuys"), "túy");
    assert_eq!(telex_old("thuyr"), "thủy");
    assert_eq!(telex_old("luyx"), "lũy");
    assert_eq!(telex_old("tuyj"), "tụy");
}

#[test]
fn test_18_tone_style_closed_oa_oe_uy_identical_in_both() {
    assert_eq!(telex("hoanf"), "hoàn");
    assert_eq!(telex_old("hoanf"), "hoàn");
    assert_eq!(telex("khoets"), "khoét");
    assert_eq!(telex_old("khoets"), "khoét");
    assert_eq!(telex("tuyts"), "tuýt");
    assert_eq!(telex_old("tuyts"), "tuýt");
    assert_eq!(telex("huynhf"), "huỳnh");
    assert_eq!(telex_old("huynhf"), "huỳnh");
}

#[test]
fn test_19_tone_style_old_dynamic_shift_on_append_and_backspace() {
    // Old style: `hoaf` -> `hòa`, appending `n` shifts tone to `hoàn`,
    // backspacing `n` shifts tone back to `hòa`!
    assert_eq!(telex_old("hoafn"), "hoàn");
    assert_eq!(telex_old("hoafn\x08"), "hòa");
    assert_eq!(telex("hoafn\x08"), "hoà");
    assert_eq!(telex_old("tuyst"), "tuýt");
    assert_eq!(telex_old("tuyst\x08"), "túy");
    assert_eq!(telex_old("ngoafi"), "ngoài");
}

#[test]
fn test_20_tone_style_other_open_diphthongs_always_first_vowel() {
    for style in [ToneStyle::New, ToneStyle::Old] {
        let mut engine = ImeEngine::new(Config {
            tone_style: style,
            ..Config::default()
        });
        assert_eq!(
            engine.process_str_and_commit("mais baof saus mays keos mias chiuj nois muas nuis"),
            "mái bào sáu máy kéo mía chịu nói múa núi"
        );
    }
}

// ============================================================================
// 5. VNI Input Method Tests
// ============================================================================

#[test]
fn test_21_vni_basic_tones_and_marks() {
    assert_eq!(vni("a1 a2 a3 a4 a5"), "á à ả ã ạ");
    assert_eq!(vni("a6 e6 o6 d9"), "â ê ô đ");
    assert_eq!(vni("a8n o7 u7"), "ăn ơ ư");
    assert_eq!(vni("vie6t5 nam"), "việt nam");
}

#[test]
fn test_22_vni_complex_clusters() {
    assert_eq!(vni("d9u7o7c5"), "được");
    assert_eq!(vni("d9uo7c5"), "được");
    assert_eq!(vni("d9uoc75"), "được");
    assert_eq!(vni("nguo7i2"), "người");
    assert_eq!(vni("nuoc71"), "nước");
    assert_eq!(vni("thuo73"), "thuở");
    assert_eq!(vni("thuo7ng"), "thương");
    assert_eq!(vni("nguye6n4"), "nguyễn");
    assert_eq!(vni("quye6n2"), "quyền");
    assert_eq!(vni("tra8ng1"), "trắng");
    assert_eq!(vni("cu7a3 su7a4"), "cửa sữa");
}

#[test]
fn test_23_vni_old_vs_new_tone_style() {
    assert_eq!(vni("hoa2"), "hoà");
    assert_eq!(vni_old("hoa2"), "hòa");
    assert_eq!(vni("hoa2n"), "hoàn");
    assert_eq!(vni_old("hoa2n"), "hoàn");
    assert_eq!(vni("tuy1"), "tuý");
    assert_eq!(vni_old("tuy1"), "túy");
    assert_eq!(vni("quy1"), "quý");
    assert_eq!(vni_old("quy1"), "quý");
    assert_eq!(vni("qua8n"), "quăn");
}

#[test]
fn test_24_vni_remove_mark_zero() {
    assert_eq!(vni("a10"), "a");
    assert_eq!(vni("a610"), "â");
    assert_eq!(vni("a6100"), "a");
    assert_eq!(vni("d90"), "d");
    assert_eq!(vni("0"), "0");
}

#[test]
fn test_25_vni_double_key_undo_and_digits() {
    assert_eq!(vni("a11"), "a1");
    assert_eq!(vni("a66"), "a6");
    assert_eq!(vni("o77"), "o7");
    assert_eq!(vni("u77"), "u7");
    assert_eq!(vni("uo77"), "uo7");
    assert_eq!(vni("a88"), "a8");
    assert_eq!(vni("d99"), "d9");
    assert_eq!(vni("2026"), "2026");
    assert_eq!(vni("v2 h2o"), "v2 h2o");
}

// ============================================================================
// 6. Double-Key Undo (Hoàn nguyên phím khi gõ đúp) in Telex
// ============================================================================

#[test]
fn test_26_telex_double_key_undo_circumflex_and_d() {
    assert_eq!(telex("aaa"), "aa");
    assert_eq!(telex("eee"), "ee");
    assert_eq!(telex("ooo"), "oo");
    assert_eq!(telex("ddd"), "dd");
    assert_eq!(telex("baaa"), "baa");
    assert_eq!(telex("beee"), "bee");
    assert_eq!(telex("booo"), "boo");
}

#[test]
fn test_27_telex_double_key_undo_horn_breve_and_w() {
    assert_eq!(telex("aww"), "aw");
    assert_eq!(telex("oww"), "ow");
    assert_eq!(telex("uww"), "uw");
    assert_eq!(telex("uoww"), "uow");
    assert_eq!(telex("ww"), "w");
    assert_eq!(telex("www"), "ww");
}

#[test]
fn test_28_telex_double_key_undo_tones() {
    assert_eq!(telex("ass"), "as");
    assert_eq!(telex("aff"), "af");
    assert_eq!(telex("arr"), "ar");
    assert_eq!(telex("axx"), "ax");
    assert_eq!(telex("ajj"), "aj");
    assert_eq!(telex("asss"), "ass");
    assert_eq!(telex("tass"), "tas");
}

#[test]
fn test_29_telex_undo_in_word_and_xoong() {
    assert_eq!(telex("xooong"), "xoong");
    assert_eq!(telex("caana"), "cana");
    assert_eq!(telex("tieenge"), "tienge");
    assert_eq!(telex("dandd"), "dand");
}

#[test]
fn test_30_telex_undo_then_space_preserves_undo() {
    assert_eq!(telex("aaa eee ooo ddd "), "aa ee oo dd ");
    assert_eq!(telex("ass aff arr axx ajj "), "as af ar ax aj ");
    assert_eq!(telex("aww oww uww uoww ww "), "aw ow uw uow w ");
}

// ============================================================================
// 7. Free-Tone Mode vs Strict Adjacency Mode
// ============================================================================

#[test]
fn test_31_free_tone_enabled_examples() {
    assert_eq!(telex("tosan"), "toán");
    assert_eq!(telex("tiseen"), "tiến");
    assert_eq!(telex("nusowc"), "nước");
    assert_eq!(telex("musoon"), "muốn");
    assert_eq!(telex("dand"), "đan");
    assert_eq!(telex("dieend"), "điên");
    assert_eq!(telex("diende"), "điên");
}

#[test]
fn test_32_free_tone_disabled() {
    assert_eq!(telex_no_free_tone("viete"), "viete");
    assert_eq!(telex_no_free_tone("dand"), "dand");
    assert_eq!(telex_no_free_tone("duocw"), "duocw");
    // Adjacent marks still work when free_tone is false
    assert_eq!(telex_no_free_tone("vieetj"), "việt");
    assert_eq!(telex_no_free_tone("ddan"), "đan");
    assert_eq!(telex_no_free_tone("dduowcj"), "được");
}

// ============================================================================
// 8. Case Preservation
// ============================================================================

#[test]
fn test_33_case_preservation_vietnamese() {
    assert_eq!(telex("Vieetj Nam"), "Việt Nam");
    assert_eq!(telex("VIEETJ NAM"), "VIỆT NAM");
    assert_eq!(telex("Dduowcj"), "Được");
    assert_eq!(telex("DDUOWCJ"), "ĐƯỢC");
    assert_eq!(telex("Nguowif"), "Người");
    assert_eq!(telex("THUOWNG"), "THƯƠNG");
    assert_eq!(telex("HOAF"), "HOÀ");
    assert_eq!(telex_old("HOAF"), "HÒA");
    assert_eq!(telex("W"), "Ư");
}

#[test]
fn test_34_case_preservation_english_restore() {
    assert_eq!(telex("Window"), "Window");
    assert_eq!(telex("WINDOW"), "WINDOW");
    assert_eq!(telex("Rust "), "Rust ");
    assert_eq!(telex("RUST "), "RUST ");
    assert_eq!(telex("Async"), "Async");
    assert_eq!(telex("ASYNC"), "ASYNC");
    assert_eq!(telex("Firefox"), "Firefox");
    assert_eq!(telex("Buffer"), "Buffer");
    assert_eq!(telex("Workflow"), "Workflow");
}

// ============================================================================
// 9. English Auto-Restore & Spellcheck (AGENTS.md Core Cases + Common Words)
// ============================================================================

#[test]
fn test_35_agents_md_required_english_words_rust() {
    assert_eq!(telex("rust"), "rust");
    assert_eq!(telex("rust "), "rust ");
    assert_eq!(telex("rust."), "rust.");
    assert_eq!(telex("rust_core"), "rust_core");
    assert_eq!(telex("rustaceans"), "rustaceans");
    // Vietnamese `rút` still works via `ruts`!
    assert_eq!(telex("ruts"), "rút");
    assert_eq!(telex("ruts "), "rút ");
}

#[test]
fn test_36_agents_md_required_english_words_async() {
    assert_eq!(telex_live("async"), "async");
    assert_eq!(telex("async "), "async ");
    assert_eq!(telex("await "), "await ");
}

#[test]
fn test_37_agents_md_required_english_words_window() {
    assert_eq!(telex_live("window"), "window");
    assert_eq!(telex("window "), "window ");
    assert_eq!(telex("windows"), "windows");
}

#[test]
fn test_38_agents_md_required_english_words_buffer() {
    assert_eq!(telex_live("buffer"), "buffer");
    assert_eq!(telex("buffer "), "buffer ");
    assert_eq!(telex("buffered"), "buffered");
}

#[test]
fn test_39_agents_md_required_english_words_firefox() {
    assert_eq!(telex_live("firefox"), "firefox");
    assert_eq!(telex("firefox "), "firefox ");
}

#[test]
fn test_40_agents_md_required_english_words_workflow() {
    assert_eq!(telex_live("workflow"), "workflow");
    assert_eq!(telex("workflow "), "workflow ");
}

#[test]
fn test_41_english_w_words() {
    let words = [
        "world", "word", "work", "works", "write", "wrong", "wrap", "web", "west", "week",
        "wait", "warn", "watch", "width", "what", "when", "where", "which", "while", "who",
        "why", "with", "would", "water", "power", "lower", "shadow", "follow", "flower",
        "shower", "answer", "switch", "swift", "swap", "twitter", "twice", "two", "raw",
        "law", "saw", "browser", "software", "workflow", "window",
    ];
    for w in words {
        assert_eq!(telex(w), w, "English word `{w}` was corrupted");
    }
}

#[test]
fn test_42_english_double_letter_words() {
    let words = [
        "buffer", "offer", "office", "coffee", "suffix", "error", "array", "current", "carry",
        "sorry", "worry", "arrow", "add", "odd", "reddit", "middle", "wedding", "hidden",
        "sudden", "daddy", "google", "book", "good", "cool", "tool", "pool", "root", "boot",
        "loop", "bool", "need", "seed", "deep", "keep", "meet", "seek", "class", "press",
        "process", "success", "access", "address", "session", "install", "pull", "null",
    ];
    for w in words {
        assert_eq!(telex(w), w, "Double-letter English word `{w}` was corrupted");
    }
}

#[test]
fn test_43_english_st_and_stop_coda_words() {
    let words = [
        "rust", "test", "list", "best", "host", "cost", "most", "lost", "last", "rest", "must",
        "post", "past", "cast", "dust", "nest", "vest", "pest", "gust", "vast", "fast", "just",
        "west", "east", "left", "soft", "gift", "next", "text", "part", "port", "sort", "start",
        "struct", "script", "object", "select", "insert", "update", "delete", "create",
        "target", "format", "result", "commit", "export", "import", "socket", "packet",
        "reset", "ghost",
    ];
    for w in words {
        assert_eq!(telex(w), w, "English word `{w}` was corrupted");
    }
    // Verify Vietnamese `-ts` counterparts remain unaffected!
    assert_eq!(telex("ruts tets lits bets hots cots mots lots lats rets muts reets"),
               "rút tét lít bét hót cót mót lót lát rét mút rết");
}

#[test]
fn test_44_english_programming_keywords_and_identifiers() {
    let words = [
        "use", "case", "base", "else", "true", "false", "code", "mode", "node", "note", "name",
        "same", "time", "line", "file", "type", "byte", "size", "void", "char", "impl", "enum",
        "self", "move", "copy", "drop", "send", "sync", "lock", "read", "load", "save", "open",
        "exit", "help", "info", "logs", "args", "path", "user", "users", "home", "data",
        "item", "prev", "head", "tail", "right", "print", "input", "click", "close", "focus",
        "hover", "store", "style", "super", "table", "theme", "title", "token", "touch",
        "trace", "track", "trait", "tuple", "types", "union", "valid", "yield", "zones",
        "github", "docker", "python", "chrome", "server", "driver", "thread", "folder",
        "upload", "config", "module", "design", "screen", "stream", "prefix", "syntax",
        "editor", "cursor", "render", "before", "review", "vector", "string", "status",
        "system", "feature", "version", "function", "default", "request", "require", "return",
        "public", "static", "main", "point", "auto", "build", "using", "basic", "music",
        "toxic", "logic", "magic",
    ];
    // Note: `char` is identical in Telex to Vietnamese `chả`; exclude `char` from English-only assertion
    // and check all other programming keywords!
    for w in words {
        if w == "char" {
            continue;
        }
        assert_eq!(telex(w), w, "Programming keyword `{w}` was corrupted");
    }
}

#[test]
fn test_45_english_c_k_gh_spelling_rules() {
    assert_eq!(telex("city"), "city");
    assert_eq!(telex("cell"), "cell");
    assert_eq!(telex("cent"), "cent");
    assert_eq!(telex("cyber"), "cyber");
    assert_eq!(telex("ghost"), "ghost");
    assert_eq!(telex("kafka"), "kafka");
    assert_eq!(telex("kotlin"), "kotlin");
    assert_eq!(telex("karma"), "karma");
    // Valid Vietnamese `k` / `gh` / `ngh` / `c` still work
    assert_eq!(telex("keenh"), "kênh");
    assert_eq!(telex("kieems"), "kiếm");
    assert_eq!(telex("kyx"), "kỹ");
    assert_eq!(telex("ghees"), "ghế");
    assert_eq!(telex("ngheef"), "nghề");
    assert_eq!(telex("nghir"), "nghỉ");
}

#[test]
fn test_46_spellcheck_can_be_disabled() {
    let mut engine = ImeEngine::new(Config {
        spell_check: false,
        auto_restore_english: false,
        free_tone: false,
        ..Config::default()
    });
    // With spellcheck, English restore, and free_tone off, raw Telex rules apply without restoration
    assert_eq!(engine.process_str_and_commit("window"), "ưindow");
    assert_eq!(engine.process_str_and_commit("rust"), "rút");
}

// ============================================================================
// 10. Mixed Vietnamese + English Realistic Sentences
// ============================================================================

#[test]
fn test_47_mixed_vietnamese_english_sentence_1() {
    assert_eq!(
        telex("Tooi ddang code Rust treen Windows bawngf Firefox vaf GitHub."),
        "Tôi đang code Rust trên Windows bằng Firefox và GitHub."
    );
}

#[test]
fn test_48_mixed_vietnamese_english_sentence_2() {
    assert_eq!(
        telex("Booj gox tieengs Vieetj hoox trowj async workflow vaf buffer sieeu nhej!"),
        "Bộ gõ tiếng Việt hỗ trợ async workflow và buffer siêu nhẹ!"
    );
}

#[test]
fn test_49_mixed_vietnamese_english_sentence_3() {
    assert_eq!(
        telex("Nguowif dungf cos theer test list config trong file Cargo.toml."),
        "Người dùng có thể test list config trong file Cargo.toml."
    );
}

#[test]
fn test_50_vietnamese_pangram_and_literary_phrases() {
    assert_eq!(
        telex("Trawm nawm trong coix nguowif ta, chuwx taif chuwx meenhj kheos laf ghets nhau."),
        "Trăm năm trong cõi người ta, chữ tài chữ mệnh khéo là ghét nhau."
    );
    assert_eq!(
        telex("Dduowngf ddi khos khoong khos vif nganw soong cachs nuis, maf khos vif longf nguowif ngaij nuis ee soong."),
        "Đường đi khó không khó vì ngăn sông cách núi, mà khó vì lòng người ngại núi ê sông."
    );
}

// ============================================================================
// 11. Backspace, Reset, Toggle (V/E), and KeyAction Protocol Verification
// ============================================================================

#[test]
fn test_51_backspace_and_edit_mid_word() {
    assert_eq!(telex("vieetj\x08c"), "việc");
    assert_eq!(telex("dduowcj\x08\x08\x08\x08\x08vieetj"), "việt");
    assert_eq!(telex("giaf\x08"), "gi");
    assert_eq!(telex("window\x08\x08\x08\x08\x08\x08vieetj"), "việt");
}

#[test]
fn test_52_toggle_disabled_english_mode() {
    let mut engine = ImeEngine::new(Config {
        enabled: false,
        ..Config::default()
    });
    assert_eq!(engine.process_key('v'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('i'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('e'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('e'), KeyAction::PassThrough);
    assert_eq!(engine.process_str("vieetj nam"), "vieetj nam");
}

#[test]
fn test_53_key_action_minimal_diff_and_passthrough() {
    let mut engine = ImeEngine::new(Config::default());
    // Plain typing produces PassThrough (zero SendInput calls)
    assert_eq!(engine.process_key('h'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('o'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('a'), KeyAction::PassThrough);
    // In New style, `hoa` + `f` -> `hoà` only backspaces 1 char (`a`) and sends `"à"`!
    let act = engine.process_key('f');
    match act {
        KeyAction::Replace { backspaces, text } => {
            assert_eq!(backspaces, 1);
            assert_eq!(text.as_str(), "à");
        }
        other => panic!("expected Replace, got {other:?}"),
    }
    // Space after valid word passes through untouched
    assert_eq!(engine.process_key(' '), KeyAction::PassThrough);
}

#[test]
fn test_54_key_action_old_style_minimal_diff() {
    let mut engine = ImeEngine::new(Config {
        tone_style: ToneStyle::Old,
        ..Config::default()
    });
    assert_eq!(engine.process_key('h'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('o'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('a'), KeyAction::PassThrough);
    // In Old style, `hoa` + `f` -> `hòa` backspaces 2 chars (`oa`) and sends `"òa"`
    let act = engine.process_key('f');
    match act {
        KeyAction::Replace { backspaces, text } => {
            assert_eq!(backspaces, 2);
            assert_eq!(text.as_str(), "òa");
        }
        other => panic!("expected Replace, got {other:?}"),
    }
}

#[test]
fn test_55_key_action_commit_restore_includes_delimiter() {
    let mut engine = ImeEngine::new(Config::default());
    assert_eq!(engine.process_key('r'), KeyAction::PassThrough);
    assert_eq!(engine.process_key('u'), KeyAction::PassThrough);
    assert!(matches!(engine.process_key('s'), KeyAction::Replace { .. }));
    assert_eq!(engine.process_key('t'), KeyAction::PassThrough);
    // Pressing space commits `rút` -> restores `rust ` with minimal diff (`út` -> `ust `)
    match engine.process_key(' ') {
        KeyAction::Replace { backspaces, text } => {
            assert_eq!(backspaces, 2);
            assert_eq!(text.as_str(), "ust ");
        }
        other => panic!("expected Replace on rust commit, got {other:?}"),
    }
}

#[test]
fn test_56_reset_mid_word() {
    let mut engine = ImeEngine::new(Config::default());
    engine.process_key('v');
    engine.process_key('i');
    engine.reset();
    assert_eq!(engine.current_word().as_str(), "");
    assert_eq!(engine.process_str_and_commit("dduowcj"), "được");
}

#[test]
fn test_57_zero_panic_on_long_and_adversarial_inputs() {
    let mut engine = ImeEngine::new(Config::default());
    // Very long token exceeding MAX_WORD_LEN (e.g. SHA-256 hash or URL)
    let long_token = "a".repeat(200);
    let _ = engine.process_str_and_commit(&long_token);
    // Backspaces on empty buffer
    for _ in 0..20 {
        assert_eq!(engine.process_backspace(), KeyAction::PassThrough);
    }
    // Non-ASCII, emojis, punctuation, control chars
    let weird = "🎉🚀\t\n\r!@#$%^&*()_+-=[]{}|;':\",./<>?日本語";
    assert_eq!(engine.process_str_and_commit(weird), weird);
}

#[test]
fn test_58_ultra_low_latency_budget_under_500us() {
    let mut engine = ImeEngine::new(Config::default());
    let sample = "Booj gox tieengs Vieetj hoox trowj async workflow vaf buffer sieeu nhej! ";
    let iterations = 1_000;
    let total_keys = sample.chars().count() * iterations;

    let start = Instant::now();
    for _ in 0..iterations {
        for ch in sample.chars() {
            let _ = engine.process_key(ch);
        }
    }
    let elapsed = start.elapsed();
    let avg_ns = elapsed.as_nanos() / (total_keys as u128);
    // Must stay far below the 0.5ms (500,000 ns) per-keystroke budget even in debug mode!
    assert!(
        avg_ns < 500_000,
        "average latency {avg_ns} ns/key exceeded 0.5ms budget"
    );
}

#[test]
fn test_59_standalone_vietnamese_symbols_and_abbreviations() {
    assert_eq!(telex("100.000dd"), "100.000đ");
    assert_eq!(telex("dd/c"), "đ/c");
    assert_eq!(telex("a, aw, aa, e, ee, o, oo, ow, u, uw"), "a, ă, â, e, ê, o, ô, ơ, u, ư");
}

#[test]
fn test_60_tricky_english_words_core_more_theme_there_wrong() {
    for w in ["core", "more", "bore", "pore", "theme", "there", "here", "wrong", "worm", "worn"] {
        assert_eq!(telex(w), w, "tricky English word `{w}` was corrupted");
    }
    // Vietnamese counterparts still work cleanly
    assert_eq!(telex("theem theer heer khoer loef"), "thêm thể hể khoẻ loè");
}

