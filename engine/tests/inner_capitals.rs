//! A capital T, D or N inside a known Nepali word is how some people type ट, ठ, ड, ढ and ण
//! (roTi is रोटी); names and code with a capital inside stay as typed.
use neptype_engine::{core, dispatch};
use serde_json::json;

fn render(source: &str, mode: u8) -> String {
    dispatch(&json!({"op":"render","source":source,"mode":mode})).unwrap()["text"].as_str().unwrap().to_string()
}

fn typed(word: &str, mode: u8) -> Vec<String> {
    let session = dispatch(&json!({"op":"session","mode":mode,"actions":[{"op":"append","text":word}]})).unwrap();
    session["candidates"].as_array().unwrap().iter().map(|c| c.as_str().unwrap().to_string()).collect()
}

#[test]
fn a_capital_inside_a_nepali_word_is_that_word() {
    for (roman, nepali) in [
        ("roTi", "रोटी"),
        ("baTo", "बाटो"),
        ("moTo", "मोटो"),
        ("gaDi", "गाडी"),
        ("paDhnu", "पढ्नु"),
        ("koTha", "कोठा"),
        ("miTho", "मिठो"),
        ("saDak", "सडक"),
        ("baToma", "बाटोमा"),
        ("gaDiko", "गाडीको"),
        ("kaThmanDu", "काठमाडौं"),
    ] {
        for mode in [0, 2] {
            assert_eq!(render(roman, mode), nepali, "{roman} in mode {mode}");
            assert_eq!(render(roman, mode), render(&roman.to_lowercase(), mode), "{roman} in mode {mode}");
            let choices = typed(roman, mode);
            assert_eq!(choices[0], nepali, "{roman} typed in mode {mode}");
            assert!(choices.iter().any(|c| c == roman), "{roman} stays a choice in mode {mode}");
        }
        assert_eq!(render(roman, 1), roman, "{roman} in English mode");
    }
    assert_eq!(render("mero gaDi ramro chha", 0), "मेरो गाडी राम्रो छ");
}

#[test]
fn names_and_code_with_a_capital_inside_stay_as_typed() {
    for word in [
        "iPhone", "iPad", "iTunes", "iTouch", "eSewa", "eBay", "eTicket", "macOS", "inDesign",
        "getData", "setTimeout", "userName", "dataType", "isNew", "onTap", "toDo", "myTeam",
    ] {
        for mode in [0, 2] {
            assert_eq!(render(word, mode), word, "{word} in mode {mode}");
            assert_eq!(typed(word, mode), [word], "{word} typed in mode {mode}");
        }
        assert!(core::tokens(word)[0].literal, "{word}");
    }
    for word in ["YouTube", "WhatsApp", "McDonald"] {
        assert_eq!(render(word, 0), word);
    }
    for text in ["`roTi`", "https://example.com/roTi", "roTi@example.com"] {
        assert_eq!(render(text, 2), text);
    }
}
