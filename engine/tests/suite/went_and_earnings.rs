//! Past forms of जानु typed with one a (gayin, gaisakyo) are "went", not गाउनु "sang", and
//! a final "ai" is the noun in -ाइ when that is the common word (kamai is कमाइ, not कमै).
use neptype_engine::{core, dispatch};
use serde_json::json;

fn render(source: &str, mode: u8) -> String {
    dispatch(&json!({"op":"render","source":source,"mode":mode})).unwrap()["text"].as_str().unwrap().to_string()
}

fn check(words: &[(&str, &str)]) {
    for (roman, nepali) in words {
        for mode in [0, 2] {
            assert_eq!(render(roman, mode), *nepali, "{roman} in mode {mode}");
        }
        assert_eq!(core::candidates(roman)[0], *nepali, "{roman}");
    }
}

#[test]
fn went_is_not_sang() {
    check(&[
        ("gayin", "गइन्"),
        ("gayinan", "गइनन्"),
        ("gainan", "गइनन्"),
        ("gaina", "गइनँ"),
        ("gayina", "गइनँ"),
        ("gaisakyo", "गइसक्यो"),
        ("gayisakyo", "गइसक्यो"),
        ("gaisake", "गइसके"),
        ("gaisakin", "गइसकिन्"),
        ("gaisakechha", "गइसकेछ"),
        ("gaisakenan", "गइसकेनन्"),
        ("gairakheko", "गइराखेको"),
        ("gairahanchhu", "गइरहन्छु"),
    ]);
}

#[test]
fn sang_and_the_english_word_stay() {
    check(&[("gaaisakyo", "गाइसक्यो"), ("gaairaheko", "गाइरहेको"), ("gayan", "गायन"), ("gaidiyo", "गाइदियो")]);
    assert_eq!(render("gain", 2), "गइन्");
    assert_eq!(render("gain", 0), "gain");
    assert_eq!(render("weight gain", 0), "weight gain");
    for (roman, other) in [("gaisakyo", "गाइसक्यो"), ("gayin", "गायिन"), ("gaina", "गायन"), ("kamai", "कमै")] {
        let options = core::candidates(roman);
        assert!(options.iter().take(5).any(|c| c == other), "{roman}: {options:?}");
        assert!(options.iter().any(|c| c == roman), "{roman}: {options:?}");
    }
}

#[test]
fn other_past_forms_with_the_glide_typed_out() {
    check(&[("liyin", "लिइन्"), ("diyinan", "दिइनन्"), ("khayinan", "खाइनँ"), ("bhayinan", "भइनँ")]);
}

#[test]
fn a_final_ai_is_the_common_noun() {
    check(&[("kamai", "कमाइ"), ("kamayi", "कमाइ"), ("kamaiko", "कमाइको")]);
    check(&[("sabai", "सबै"), ("katai", "कतै"), ("banai", "बनाई"), ("malai", "मलाई"), ("padhai", "पढाइ")]);
}
