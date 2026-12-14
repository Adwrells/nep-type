//! Nepali + EN keeps everyday English words, apps and brands in Roman letters, alone and next to
//! Nepali words, and lets the context decide only words that are also Nepali words (issue 112).
use neptype_engine::{core, dictionary};
use std::collections::HashMap;

fn render(source: &str, mode: u8) -> String {
    core::render(source, mode, &HashMap::new()).text
}

#[test]
fn everyday_english_words_stay_english() {
    for word in ["download", "bus", "cafe", "sale", "hospital", "see", "hosting", "excel", "football", "selfie", "hotspot", "smartphone", "java", "signup", "gamer"] {
        assert_eq!(render(word, 0), word);
        assert_eq!(render(&format!("mero {word}"), 0), format!("मेरो {word}"));
        assert_eq!(render(&format!("mero {word} ramro cha"), 0), format!("मेरो {word} राम्रो छ"));
    }
}

#[test]
fn apps_and_brands_stay_english() {
    for word in ["netflix", "github", "tiktok", "snapchat", "samsung", "uber", "openai", "canva"] {
        assert_eq!(render(word, 0), word);
        assert_eq!(render(&format!("mero {word} ramro cha"), 0), format!("मेरो {word} राम्रो छ"));
    }
    assert_eq!(render("mero Netflix", 0), "मेरो Netflix");
}

#[test]
fn the_nepali_spelling_is_still_offered() {
    for (word, nepali) in [("download", "डाउनलोड"), ("bus", "बस"), ("netflix", "नेटफ्लिक्स"), ("tiktok", "टिकटक")] {
        let choice = core::context(word, 0).remove(0);
        let offered = core::contextual_candidates(&choice, 0);
        assert_eq!(offered[0], word);
        assert!(offered[1..].iter().any(|c| c == nepali), "{word}: {offered:?}");
    }
}

#[test]
fn a_nepali_word_after_an_english_word_is_nepali() {
    assert_eq!(render("mero wifi chaldaina", 0), "मेरो wifi चल्दैन");
}

#[test]
fn words_of_both_languages_follow_the_context() {
    assert_eq!(render("mero man", 0), "मेरो मन");
    assert_eq!(render("tin din", 0), "तीन दिन");
    assert_eq!(render("garna sake", 0), "गर्न सके");
    assert_eq!(render("for the sake of it", 0), "for the sake of it");
}

#[test]
fn pet_is_the_stomach_unless_the_sentence_is_english() {
    assert_eq!(render("pet", 0), "पेट");
    assert_eq!(render("mero pet dukhyo", 0), "मेरो पेट दुख्यो");
    assert_eq!(render("my pet is sick", 0), "my pet is sick");
    assert_eq!(render("i have a pet", 0), "i have a pet");
    let choice = core::context("pet", 0).remove(0);
    assert!(core::contextual_candidates(&choice, 0).contains(&"pet".to_string()));
}

#[test]
fn names_and_places_are_still_nepali() {
    assert_eq!(render("paris ramro sahar ho", 0), "पेरिस राम्रो सहर हो");
    assert_eq!(render("dev", 0), "देव");
}

#[test]
fn all_nepali_mode_still_writes_english_words_in_nepali() {
    assert_eq!(render("download", 2), "डाउनलोड");
    assert_eq!(render("netflix", 2), "नेटफ्लिक्स");
}

#[test]
fn the_word_lists_are_sorted_and_do_not_overlap() {
    let words = |text: &'static str| text.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>();
    let (common, everyday, either) =
        (words(dictionary::ENGLISH_COMMON), words(dictionary::ENGLISH_EVERYDAY), words(dictionary::ENGLISH_OR_NEPALI));
    for list in [&everyday, &either] {
        assert!(list.windows(2).all(|w| w[0] < w[1]), "sorted, no repeats");
        assert!(list.iter().all(|w| w.len() > 2 && w.bytes().all(|b| b.is_ascii_lowercase())));
    }
    assert!(everyday.iter().all(|w| common.binary_search(w).is_err()));
    assert!(either.iter().all(|w| common.binary_search(w).is_ok()));
}
