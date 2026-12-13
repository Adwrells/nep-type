//! The हामी (-औँ) and तिमी (-औ) forms of a verb are often typed the same way. Both are
//! offered next to each other, and the subject of the sentence picks one.
use neptype_engine::core;
use std::collections::HashMap;

fn render(source: &str, mode: u8) -> String {
    core::render(source, mode, &HashMap::new()).text
}

/// The suggestions start with `expected`, the Roman letters stay a choice, and the word
/// typed alone is written as the first suggestion.
fn starts_with(typed: &str, expected: &[&str]) {
    let list = core::candidates(typed);
    assert_eq!(list[..expected.len().min(list.len())], *expected, "{typed}: {list:?}");
    assert!(list.contains(&typed.to_string()), "{typed} keeps its Roman letters");
    assert_eq!(list.iter().collect::<std::collections::HashSet<_>>().len(), list.len(), "{typed}: {list:?}");
    for mode in [0, 2] {
        assert_eq!(render(typed, mode), expected[0], "{typed} in mode {mode}");
    }
    assert_eq!(render(typed, 1), typed);
}

#[test]
fn past_verbs_typed_eu_give_we_then_you() {
    for (typed, expected) in [
        ("gareu", ["गर्\u{200d}यौँ", "गर्\u{200d}यौ", "गरेउ"]),
        ("garyeu", ["गर्\u{200d}यौँ", "गर्\u{200d}यौ", "गर्येउ"]),
        ("bhayeu", ["भयौँ", "भयौ", "भयेउ"]),
        ("thiyeu", ["थियौँ", "थियौ", "थियेउ"]),
        ("gayeu", ["गयौँ", "गयौ", "गयेउ"]),
        ("gaeu", ["गयौँ", "गयौ", "गएउ"]),
        ("khayeu", ["खायौँ", "खायौ", "खायेउ"]),
        ("aayeu", ["आयौँ", "आयौ", "आयेउ"]),
        ("baseu", ["बस्यौँ", "बस्यौ", "बसेउ"]),
        ("bhaneu", ["भन्यौँ", "भन्यौ", "भनेउ"]),
        ("dekheu", ["देख्यौँ", "देख्यौ", "देखेउ"]),
        ("bujheu", ["बुझ्यौँ", "बुझ्यौ", "बुझेउ"]),
        ("birseu", ["बिर्स्यौँ", "बिर्स्यौ", "बिर्सेउ"]),
        ("dieu", ["दियौँ", "दियौ", "दिएउ"]),
        ("hideu", ["हिँड्यौँ", "हिँड्यौ", "हिडेउ"]),
        ("garthyeu", ["गर्थ्यौँ", "गर्थ्यौ", "गर्थ्येउ"]),
        ("khaisakeu", ["खाइसक्यौँ", "खाइसक्यौ", "खाइसकेउ"]),
    ] {
        starts_with(typed, &expected);
    }
    assert!(core::candidates("bhayeu").contains(&"भएउ".to_string()));
}

#[test]
fn past_verbs_typed_yau_give_you_then_we() {
    for (typed, expected) in [
        ("bhayau", ["भयौ", "भयौँ", "भयो"]),
        ("gayau", ["गयौ", "गयौँ", "गयो"]),
        ("garyau", ["गर्\u{200d}यौ", "गर्\u{200d}यौँ", "गर्\u{200d}यो"]),
        ("pugyau", ["पुग्यौ", "पुग्यौँ", "पुग्यो"]),
        ("hunthyau", ["हुन्थ्यौ", "हुन्थ्यौँ", "हुन्थ्यो"]),
    ] {
        starts_with(typed, &expected);
    }
    for (typed, you, we, third) in [("thiyau", "थियौ", "थियौँ", "थियो"), ("khayau", "खायौ", "खायौँ", "खायो"), ("liyau", "लियौ", "लियौँ", "लियो")] {
        starts_with(typed, &[you, we]);
        assert!(core::candidates(typed)[..5].contains(&third.to_string()), "{typed}");
    }
}

#[test]
fn other_tenses_offer_the_partner_next() {
    for (typed, first, second) in [
        ("garchhau", "गर्छौ", "गर्छौँ"),
        ("garchau", "गर्छौ", "गर्छौँ"),
        ("garxau", "गर्छौ", "गर्छौँ"),
        ("chhau", "छौ", "छौँ"),
        ("xau", "छौ", "छौँ"),
        ("aauchhau", "आउँछौ", "आउँछौँ"),
        ("gardaichhau", "गर्दैछौ", "गर्दैछौँ"),
        ("gardaixau", "गर्दैछौ", "गर्दैछौँ"),
        ("garnechhau", "गर्नेछौ", "गर्नेछौँ"),
        ("garthyau", "गर्थ्यौ", "गर्थ्यौँ"),
        ("jaanthyau", "जान्थ्यौ", "जान्थ्यौँ"),
        ("gardainathyau", "गर्दैनथ्यौ", "गर्दैनथ्यौँ"),
        ("garenau", "गरेनौ", "गरेनौँ"),
        ("khayenau", "खाएनौ", "खाएनौँ"),
        ("gayenau", "गएनौ", "गएनौँ"),
        ("gaenau", "गएनौ", "गएनौँ"),
        ("bhayenau", "भएनौ", "भएनौँ"),
        ("thiyenau", "थिएनौ", "थिएनौँ"),
        ("jaandainau", "जाँदैनौ", "जाँदैनौँ"),
        ("jadainau", "जाँदैनौ", "जाँदैनौँ"),
        ("chhainau", "छैनौ", "छैनौँ"),
        ("xainau", "छैनौ", "छैनौँ"),
        // This one already had the हामी form first.
        ("gardainau", "गर्दैनौँ", "गर्दैनौ"),
    ] {
        starts_with(typed, &[first, second]);
    }
}

#[test]
fn aula_offers_all_three_futures() {
    for (typed, expected) in [
        ("garaula", ["गराउँला", "गरौला", "गरौँला"]),
        ("basaula", ["बसाउँला", "बसौला", "बसौँला"]),
        ("dekhaula", ["देखाउँला", "देखौला", "देखौँला"]),
        ("bhanaula", ["भनौला", "भनौँला", "भनाउँला"]),
    ] {
        starts_with(typed, &expected);
    }
}

#[test]
fn theu_stays_first_and_offers_the_habitual_forms() {
    starts_with("theu", &["थेउ", "थ्यौँ", "थ्यौ"]);
    assert!(render("kehi chhin base theu", 2).ends_with(" बसे थेउ"));
}

#[test]
fn the_subject_picks_the_form() {
    for (source, expected) in [
        ("hami gayau", "हामी गयौँ"),
        ("timi gayau", "तिमी गयौ"),
        ("hami bhayau", "हामी भयौँ"),
        ("hami gareu", "हामी गर्\u{200d}यौँ"),
        ("timi gareu", "तिमी गर्\u{200d}यौ"),
        ("timile gareu", "तिमीले गर्\u{200d}यौ"),
        ("hami garchhau", "हामी गर्छौँ"),
        ("timi garchhau", "तिमी गर्छौ"),
        ("hami garthyau", "हामी गर्थ्यौँ"),
        ("hamile garenau", "हामीले गरेनौँ"),
        ("timile garenau", "तिमीले गरेनौ"),
        ("hami jaandainau", "हामी जाँदैनौँ"),
        ("timi gardainau", "तिमी गर्दैनौ"),
        ("hami chhainau", "हामी छैनौँ"),
        ("hami theu", "हामी थ्यौँ"),
        ("timi theu", "तिमी थ्यौ"),
        ("timi ra ma gareu", "तिमी र म गर्\u{200d}यौँ"),
    ] {
        for mode in [0, 2] {
            assert_eq!(render(source, mode), expected, "{source} in mode {mode}");
        }
    }
}

#[test]
fn words_that_only_look_like_these_verbs_are_left_alone() {
    // Imperatives, nouns and number words: the first choice stays, and no verb form is added.
    for (typed, first) in [
        ("hasideu", "हसिदेऊ"),
        ("pathaideu", "पठाइदेउ"),
        ("gardeu", "गर्देउ"),
        ("nagareu", "नगरेउ"),
        ("deu", "देउ"),
        ("chheu", "छेउ"),
        ("syau", "स्याउ"),
        ("lyau", "ल्याउ"),
        ("banau", "बनाउ"),
        ("nau", "नौ"),
        ("sau", "सौ"),
        ("khaula", "खाउँला"),
        ("milieu", "milieu"),
        ("adieu", "adieu"),
        ("lieu", "lieu"),
        ("leu", "leu"),
    ] {
        let list = core::candidates(typed);
        assert_eq!(list[0], first, "{typed}");
        // बनौँ (let us become) is a request, which verb_forms offers for banau.
        let persons = list.iter().filter(|w| *w != "बनौँ").any(|w| ["यौँ", "नौँ", "छौँ"].iter().any(|e| w.ends_with(e)));
        assert!(!persons, "{typed}: {list:?}");
    }
    assert_eq!(core::candidates("sayau")[0], "सयौँ");
}

#[test]
fn two_verbs_behind_one_spelling_are_both_offered() {
    // The verb whose past form is more common leads: मर्‍यो over मार्‍यो, हार्‍यो over हर्‍यो.
    for (typed, expected) in [
        ("mareu", ["मर्\u{200d}यौँ", "मार्\u{200d}यौँ", "मर्\u{200d}यौ", "मार्\u{200d}यौ", "मरेउ"]),
        ("maryau", ["मर्\u{200d}यौ", "मार्\u{200d}यौ", "मर्\u{200d}यौँ", "मार्\u{200d}यौँ", "मर्\u{200d}यो"]),
        ("hareu", ["हार्\u{200d}यौँ", "हर्\u{200d}यौँ", "हार्\u{200d}यौ", "हर्\u{200d}यौ", "हरेउ"]),
        ("haryau", ["हार्\u{200d}यौ", "हर्\u{200d}यौ", "हार्\u{200d}यौँ", "हर्\u{200d}यौँ", "हार्\u{200d}यो"]),
    ] {
        starts_with(typed, &expected);
    }
    // Typed aa is the long vowel, and गार्, जन् and बान् are not verbs people use.
    for (typed, not) in [("maareu", "मर्\u{200d}यौँ"), ("gareu", "गार्\u{200d}यौँ"), ("garyau", "गार्\u{200d}यौ"), ("janeu", "जन्यौँ"), ("baneu", "बान्यौँ")] {
        assert!(!core::candidates(typed).contains(&not.to_string()), "{typed} offers {not}");
    }
}

#[test]
fn a_third_person_subject_takes_yo() {
    for (typed, expected) in [
        ("u bhayau", "ऊ भयो"),
        ("u thiyau", "ऊ थियो"),
        ("u liyau", "ऊ लियो"),
        ("u pugyau", "ऊ पुग्यो"),
        ("u hunthyau", "ऊ हुन्थ्यो"),
        ("usle garyau", "उसले गर्\u{200d}यो"),
        ("uniharu thiyau", "उनीहरू थियो"),
        ("tyo bhayau", "त्यो भयो"),
        // त्यो is the object here, and तिमी is the subject in the next two.
        ("tyo garyau", "त्यो गर्\u{200d}यौ"),
        ("timile tyo garyau", "तिमीले त्यो गर्\u{200d}यौ"),
        ("timi ra u gayau", "तिमी र ऊ गयौ"),
        ("tapai gayau", "तपाईं गयौ"),
    ] {
        for mode in [0, 2] {
            assert_eq!(render(typed, mode), expected, "{typed} in mode {mode}");
        }
    }
}

#[test]
fn chainau_is_chhainau() {
    for typed in ["chainau", "chhainau", "xainau", "chenau", "chhenau"] {
        starts_with(typed, &["छैनौ", "छैनौँ"]);
    }
    assert_eq!(render("hami chainau", 0), "हामी छैनौँ");
    assert_eq!(render("timi chainau", 0), "तिमी छैनौ");
}
