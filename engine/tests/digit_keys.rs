use neptype_engine::{core::Session, dispatch};
use serde_json::json;

const ASCII: &str = "0123456789";
const NEPALI: &str = "०१२३४५६७८९";

#[test]
fn digit_layout_uses_mode_field_preference_and_composition() {
    for mode in [0, 1, 2] {
        let mut session = Session { mode, ..Session::default() };
        assert_eq!(session.digit_keys("", false, false), ASCII);
        assert_eq!(session.digit_keys("", true, true), ASCII);
        let expected = if mode == 1 { ASCII } else { NEPALI };
        assert_eq!(session.digit_keys("", true, false), expected);
        for roman in [".", ":", "+", "-", "(717)"] {
            session.roman = roman.into();
            assert_eq!(session.digit_keys("३.", true, false), expected);
        }
        for roman in ["ram", "covid", "ram123@", "`123"] {
            session.roman = roman.into();
            assert_eq!(session.digit_keys("", true, false), ASCII);
        }
        session.roman.clear();
        assert_eq!(session.digit_keys("email123@", true, false), ASCII);
        assert_eq!(session.digit_keys("`a value ", true, false), ASCII);
        assert_eq!(session.digit_keys("`a value` ", true, false), expected);
    }
    let mut code = Session { code_before_token: true, ..Session::default() };
    assert_eq!(code.digit_keys("", true, false), ASCII);
    code.append("`");
    assert_eq!(code.digit_keys("`previous `", true, false), NEPALI);
}

// Replay digit taps and the Android append-or-commit path against the same
// sessions that the keyboard uses. This does not emulate an InputConnection.
fn replay(input: &str, enabled: bool, mode: u8, literal_field: bool) -> String {
    let mut session = Session { mode, ..Session::default() };
    let mut committed = String::new();
    for key in input.chars() {
        let mut value = key;
        if key.is_ascii_digit() {
            let before = format!("{committed}{}", session.roman);
            let layout = dispatch(&json!({
                "op": "digitKeys", "state": session, "before": before,
                "enabled": enabled, "literalField": literal_field,
            })).unwrap();
            value = layout.as_str().unwrap().chars().nth((key as u8 - b'0') as usize).unwrap();
        }
        if literal_field || !session.append(&value.to_string()) {
            if let Some(word) = session.commit(value == ' ', value == ' ') {
                committed.push_str(&word);
            }
            committed.push(value);
        }
    }
    committed.push_str(&session.commit(false, false).unwrap_or_default());
    committed
}

#[test]
fn digit_taps_keep_literal_text_and_localize_numeric_sequences() {
    for mode in [0, 2] {
        for text in ["ram123@example.com", "covid19", "`ram1 ghar`", "`3.5 and 42`"] {
            assert_eq!(replay(text, true, mode, false), text);
            assert_eq!(replay(text, false, mode, false), text);
        }
        for (typed, localized) in [
            ("3.5", "३.५"), ("10:30", "१०:३०"),
            ("+1 (717) 555-0100", "+१ (७१७) ५५५-०१००"),
            ("3 baje", "३ बजे"), ("`42` 7", "`42` ७"),
        ] {
            assert_eq!(replay(typed, true, mode, false), localized, "{typed}");
        }
        assert_eq!(replay("3 baje", false, mode, false), "3 बजे");
    }
    let text = "ram123@example.com 3.5 10:30 +1 (717) 555-0100";
    assert_eq!(replay(text, true, 1, false), text);
    assert_eq!(replay(text, true, 0, true), text);
    assert_eq!(replay(text, true, 2, true), text);
}
