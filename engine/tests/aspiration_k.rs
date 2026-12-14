//! A half ख typed as k, the h left out before another consonant (issue 127): lekna is लेख्न,
//! mukya is मुख्य. Real क words stay first (roknu is रोक्नु), and the Roman letters stay a choice.
use neptype_engine::{core, dictionary::Dictionaries, resume};

fn choices(context: &[&str], roman: &str, mode: u8) -> Vec<String> {
    let session = core::Session { context: context.iter().map(|w| w.to_string()).collect(), roman: roman.into(), mode, ..Default::default() };
    let all = session.candidates();
    assert_eq!(session.marked(), all[0], "{roman}");
    all
}

/// Each typed word offers its wanted spelling before the Roman letters, which stay last.
fn offered(words: &[(&str, &str)]) {
    for (typed, wanted) in words {
        for mode in [0, 2] {
            let all = choices(&[], typed, mode);
            let at = all.iter().position(|c| c == wanted);
            assert!(at.is_some(), "{typed} should offer {wanted} in mode {mode}: {all:?}");
            assert_eq!(all.last().map(String::as_str), Some(*typed), "{typed} keeps its Roman letters last in mode {mode}: {all:?}");
        }
    }
}

/// Each typed word has its wanted spelling first, alone and in the keyboard.
fn first(words: &[(&str, &str)]) {
    for (typed, wanted) in words {
        assert_eq!(core::candidates(typed)[0], *wanted, "{typed}: {:?}", core::candidates(typed));
        for mode in [0, 2] {
            assert_eq!(choices(&[], typed, mode)[0], *wanted, "{typed} in mode {mode}");
        }
    }
}

const WRITE: [(&str, &str); 7] = [
    ("lekna", "लेख्न"),
    ("leknu", "लेख्नु"),
    ("lekne", "लेख्ने"),
    ("lekcha", "लेख्छ"),
    ("lekdai", "लेख्दै"),
    ("lekyo", "लेख्यो"),
    ("leknuparcha", "लेख्नुपर्छ"),
];
const KEEP: [(&str, &str); 6] = [
    ("rakna", "राख्न"),
    ("raknu", "राख्नु"),
    ("rakne", "राख्ने"),
    ("rakdaina", "राख्दैन"),
    ("rakyo", "राख्यो"),
    ("raknuhos", "राख्नुहोस्"),
];
const SEE: [(&str, &str); 6] = [
    ("dekna", "देख्न"),
    ("deknu", "देख्नु"),
    ("dekne", "देख्ने"),
    ("dekcha", "देख्छ"),
    ("dekdaina", "देख्दैन"),
    ("dekyo", "देख्यो"),
];

#[test]
fn the_verbs_of_the_issue_have_the_half_kha_first() {
    first(&WRITE);
    first(&KEEP);
    first(&SEE);
    first(&[("mukya", "मुख्य")]);
}

#[test]
fn rare_full_kh_verb_forms_keep_the_verb_first() {
    first(&[
        ("rakhnubhayo", "राख्नुभयो"),
        ("rakhdinu", "राख्दिनु"),
        ("rakhidinu", "राखिदिनु"),
        ("chakhdai", "चाख्दै"),
        ("chakhcha", "चाख्छ"),
        ("pokhcha", "पोख्छ"),
        ("jokhcha", "जोख्छ"),
    ]);
}

#[test]
fn every_word_of_the_issue_offers_the_half_kha() {
    offered(&WRITE);
    offered(&KEEP);
    offered(&SEE);
    offered(&[
        ("rakcha", "राख्छ"),
        ("dukna", "दुख्न"),
        ("dukcha", "दुख्छ"),
        ("dukyo", "दुख्यो"),
        ("poknu", "पोख्नु"),
        ("pokyo", "पोख्यो"),
        ("chaknu", "चाख्नु"),
        ("chakyo", "चाख्यो"),
        ("joknu", "जोख्नु"),
        ("mukya", "मुख्य"),
        ("mukyamantri", "मुख्यमन्त्री"),
        ("mukyalaya", "मुख्यालय"),
        ("sankya", "संख्या"),
        ("jansankya", "जनसंख्या"),
        ("asankya", "असंख्य"),
        ("byakya", "व्याख्या"),
        ("vyakya", "व्याख्या"),
        ("prakyat", "प्रख्यात"),
        ("bikyat", "विख्यात"),
        ("kyal", "ख्याल"),
        ("kyati", "ख्याति"),
        ("aktiyar", "अख्तियार"),
        ("bakra", "बाख्रा"),
    ]);
}

#[test]
fn other_forms_of_the_verbs_follow() {
    first(&[
        ("lekchu", "लेख्छु"),
        ("lekchan", "लेख्छन्"),
        ("lekda", "लेख्दा"),
        ("leknuhuncha", "लेख्नुहुन्छ"),
        ("rakchu", "राख्छु"),
        ("rakchan", "राख्छन्"),
        ("rakda", "राख्दा"),
        ("raknuhuncha", "राख्नुहुन्छ"),
        ("dekchu", "देख्छु"),
        ("dekchan", "देख्छन्"),
        ("dekda", "देख्दा"),
    ]);
}

#[test]
fn real_ka_words_stay_first() {
    let words = [
        ("sikna", "सिक्न"),
        ("roknu", "रोक्नु"),
        ("boknu", "बोक्नु"),
        ("jhiknu", "झिक्नु"),
        ("luknu", "लुक्नु"),
        ("sakcha", "सक्छ"),
        ("pakyo", "पाक्यो"),
        ("thakyo", "थाक्यो"),
        ("sukyo", "सुक्यो"),
        ("vakya", "वाक्य"),
    ];
    first(&words);
    // No h-less misspelling such as सख्न or साख्न is offered for them.
    for (typed, _) in words.iter().chain(&[("sakna", ""), ("sakne", ""), ("pakna", "")]) {
        let all = core::candidates(typed);
        assert!(all.iter().all(|c| !c.contains('ख')), "{typed}: {all:?}");
        assert!(all.contains(&typed.to_string()), "{typed} keeps its Roman letters: {all:?}");
    }
    assert_eq!(core::candidates("sakna")[0], "सक्ने");
}

#[test]
fn a_more_common_ka_word_stays_first_and_the_kha_word_is_offered() {
    // रक्षा, the reviewed अक्तियार and बक्र keep their place; the ख spelling comes next.
    for (typed, kept, offer) in [("rakcha", "रक्षा", "राख्छ"), ("aktiyar", "अक्तियार", "अख्तियार"), ("bakra", "बक्र", "बाख्रा"), ("sakta", "शाक्त", "सख्त")] {
        let all = core::candidates(typed);
        assert_eq!(all[0], kept, "{typed}: {all:?}");
        assert!(all.iter().take(5).any(|c| c == offer), "{typed} should offer {offer}: {all:?}");
        for mode in [0, 2] {
            let all = choices(&[], typed, mode);
            assert_eq!(all[0], kept, "{typed} in mode {mode}: {all:?}");
            assert!(all.iter().take(5).any(|c| c == offer), "{typed} should offer {offer} in mode {mode}: {all:?}");
        }
    }
    assert_eq!(core::candidates("aktiyar")[1], "अख्तियार");
    assert_eq!(core::candidates("rakcha")[1], "राख्छ");
    assert!(core::candidates("takta").iter().take(5).any(|c| c == "तख्त"), "{:?}", core::candidates("takta"));
}

#[test]
fn other_k_words_are_left_alone() {
    // What these were before the change; none of them gets a ख spelling.
    for (typed, kept) in [
        ("kram", "kram"),
        ("kshetra", "क्षेत्र"),
        ("chakma", "चकमा"),
        ("chakra", "चक्र"),
        ("pakka", "पक्का"),
        ("dikka", "दिक्क"),
        ("labs", "ल्याब्ज"),
        ("vyakta", "व्यक्त"),
        ("kyambraaiko", "क्याम्ब्रेआईको"),
    ] {
        let all = core::candidates(typed);
        assert_eq!(all[0], kept, "{typed}: {all:?}");
        assert!(all.iter().all(|c| !c.contains('ख')), "{typed}: {all:?}");
    }
    // Typed with kh they are ख words already.
    assert_eq!(core::candidates("jokha")[0], "जोखा");
    assert_eq!(core::candidates("makkha")[0], "मक्ख");
}

#[test]
fn the_sentence_writes_the_half_kha() {
    assert_eq!(choices(&["ma"], "lekna", 0)[0], "लेख्न");
    assert_eq!(choices(&["usle"], "dekyo", 0)[0], "देख्यो");
    assert_eq!(core::context("ma lekna", 0).last().unwrap().preferred, "लेख्न");
    assert_eq!(core::context("usle dekyo", 0).last().unwrap().preferred, "देख्यो");
    assert_eq!(core::context("mero mukya kam", 2)[1].preferred, "मुख्य");
}

/// Common trusted words with a half क, typed the casual way, never get their ख twin first.
#[test]
fn common_ka_words_keep_the_ka() {
    let d = Dictionaries::shared();
    let mut changed = Vec::new();
    for line in neptype_engine::dictionary::TRUSTED.lines().filter(|l| !l.starts_with('#')) {
        let Some((word, count)) = line.split_once('\t') else { continue };
        let count: u32 = count.parse().unwrap_or(0);
        let chars: Vec<char> = word.chars().collect();
        let half_ka = chars.windows(3).position(|w| w[0] == 'क' && w[1] == '्' && ('क'..='ह').contains(&w[2]) && w[2] != 'ष');
        let Some(at) = half_ka.filter(|_| count >= 100) else { continue };
        let Some((roman, _)) = resume::spelling(word, "", "") else { continue };
        let mut twin = chars.clone();
        twin[at] = 'ख';
        let twin: String = twin.into_iter().collect();
        let first = core::candidates(&roman).into_iter().find(|c| core::native(c)).unwrap_or_default();
        if first == twin {
            changed.push(format!("{roman}: {word} ({count}) → {twin} ({})", d.frequency(&twin)));
        }
    }
    assert!(changed.is_empty(), "{changed:#?}");
}
