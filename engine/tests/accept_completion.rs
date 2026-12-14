//! Accepting a tapped word completion: the sentence goes on as after any chosen word (issue 120).
use neptype_engine::{completions::completions, core::Session, dispatch};
use serde_json::{json, Value};

fn session(mode: u8, before: &[&str], typed: &str) -> Session {
    let mut s = Session { mode, ..Default::default() };
    for word in before {
        assert!(s.append(word));
        s.commit(true, false);
    }
    assert!(s.append(typed));
    s
}
fn state(s: &Session) -> Value {
    serde_json::to_value(s).unwrap()
}
fn refused(mut s: Session, value: &str) {
    let before = state(&s);
    assert!(!s.complete(value), "{value} was accepted");
    assert_eq!(state(&s), before);
}

#[test]
fn the_sentence_goes_on_as_after_typing_the_whole_word() {
    for mode in [0, 2] {
        for (typed, whole, word) in [
            ("namas", "namaste", "नमस्ते"), ("bho", "bholi", "भोलि"), ("pari", "pariwar", "परिवार"),
        ] {
            // With no words before it, and with enough that the oldest one is dropped.
            for before in [&[][..], &["the"], &["mero", "ghar", "ma", "office"]] {
                let mut tapped = session(mode, before, typed);
                assert!(tapped.complete(word), "{typed}: {word}");
                let mut chosen = session(mode, before, whole);
                assert!(chosen.select(word), "{whole}: {word}");
                chosen.commit(true, false);
                assert_eq!(state(&tapped), state(&chosen), "{typed} in mode {mode} after {before:?}");
                for next in ["man", "ma", "office", "ko", "ho.", "the"] {
                    let (mut a, mut b) = (tapped.clone(), chosen.clone());
                    assert!(a.append(next) && b.append(next));
                    assert_eq!(a.candidates(), b.candidates(), "{next} after {word} in mode {mode}");
                }
            }
        }
    }
}

#[test]
fn unfinished_letters_do_not_stay_in_the_context() {
    let mut s = session(0, &[], "namas");
    assert!(s.complete("नमस्ते"));
    assert_eq!(s.context, ["namaste"]);
    assert!(s.sentence_has_nepali);
}

#[test]
fn only_a_word_on_offer_is_accepted() {
    refused(session(0, &["mero"], "namas"), "घर");
    refused(session(0, &["mero"], "namas"), "");
    // A spelling of the letters is chosen with `select`, not completed.
    let s = session(0, &[], "namas");
    let spelling = s.candidates()[0].clone();
    refused(s, &spelling);
    // Nothing typed yet.
    refused(Session::default(), "नमस्ते");
    // Letters with punctuation, and letters inside inline code.
    refused(session(0, &[], "namas."), "नमस्ते");
    let mut code = session(0, &[], "namas");
    code.code_before_token = true;
    refused(code, "नमस्ते");
}

#[test]
fn english_mode_accepts_nothing() {
    let mut s = session(0, &[], "namas");
    s.mode = 1;
    refused(s, "नमस्ते");
}

#[test]
fn a_word_being_edited_is_not_completed() {
    // The caret is inside a Roman word whose letters would offer a completion.
    let mut s = Session::default();
    assert!(s.resume("nam", "as", ""));
    assert!(completions(&s.roman, 0).iter().any(|w| w == "नमस्ते"));
    refused(s, "नमस्ते");
    // A finished Nepali word was taken up again, with the caret at its end.
    let mut s = Session::default();
    assert!(s.resume("नमस", "", "namas"));
    assert!(s.original.is_some() && s.tail == 0);
    assert!(completions(&s.roman, 0).iter().any(|w| w == "नमस्ते"));
    refused(s, "नमस्ते");
}

#[test]
fn the_session_protocol_has_the_action() {
    let run = |text: &str| {
        dispatch(&json!({"op": "session", "actions": [{"op": "append", "text": "namas"}, {"op": "complete", "text": text}]})).unwrap()
    };
    let reply = run("नमस्ते");
    assert_eq!(reply["trace"][1]["accepted"], true);
    assert_eq!(reply["state"]["context"], json!(["namaste"]));
    assert_eq!(reply["candidates"], json!([]));
    let reply = run("घर");
    assert_eq!(reply["trace"][1]["accepted"], false);
    assert_eq!(reply["state"]["roman"], "namas");
}
