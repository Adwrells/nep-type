//! Going back into a finished word: the Roman spelling to continue from, and where in it
//! the caret is.

/// Consonants, with the Roman letters people usually type for them.
const CONSONANTS: &[(char, &str)] = &[
    ('क', "k"), ('ख', "kh"), ('ग', "g"), ('घ', "gh"), ('ङ', "ng"), ('च', "ch"), ('छ', "chh"), ('ज', "j"),
    ('झ', "jh"), ('ञ', "n"), ('ट', "t"), ('ठ', "th"), ('ड', "d"), ('ढ', "dh"), ('ण', "n"), ('त', "t"),
    ('थ', "th"), ('द', "d"), ('ध', "dh"), ('न', "n"), ('प', "p"), ('फ', "ph"), ('ब', "b"), ('भ', "bh"),
    ('म', "m"), ('य', "y"), ('र', "r"), ('ल', "l"), ('व', "w"), ('श', "sh"), ('ष', "sh"), ('स', "s"), ('ह', "h"),
];
const VOWELS: &[(char, &str)] = &[
    ('अ', "a"), ('आ', "aa"), ('इ', "i"), ('ई', "i"), ('उ', "u"), ('ऊ', "u"), ('ऋ', "ri"), ('ए', "e"),
    ('ऐ', "ai"), ('ओ', "o"), ('औ', "au"),
];
const SIGNS: &[(char, &str)] = &[
    ('ा', "a"), ('ि', "i"), ('ी', "i"), ('ु', "u"), ('ू', "u"), ('ृ', "ri"), ('े', "e"), ('ै', "ai"),
    ('ो', "o"), ('ौ', "au"),
];

fn letters(table: &[(char, &'static str)], c: char) -> Option<&'static str> {
    table.iter().find(|(d, _)| *d == c).map(|(_, r)| *r)
}

/// A casual Roman spelling of a Nepali word, and how much of it comes before the character
/// at `caret`. The vowel inside a consonant is written except at the end of the word.
fn romanize(word: &str, caret: usize) -> (String, usize) {
    let chars: Vec<char> = word.chars().collect();
    let mut out = String::new();
    let mut at = 0;
    for (i, c) in chars.iter().enumerate() {
        if i == caret {
            at = out.len();
        }
        if let Some(r) = letters(CONSONANTS, *c) {
            out += r;
            if chars.get(i + 1).is_some_and(|n| letters(SIGNS, *n).is_none() && !"्\u{200c}\u{200d}".contains(*n)) {
                out.push('a');
            }
        } else if let Some(r) = letters(VOWELS, *c).or_else(|| letters(SIGNS, *c)) {
            out += r;
        } else if "ंँ".contains(*c) {
            out.push('n');
        }
    }
    if caret >= chars.len() {
        at = out.len();
    }
    (out, at)
}

fn distance(a: &[u8], b: &[u8]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let next = (row[j] + 1).min(row[j + 1] + 1).min(corner + usize::from(x != y));
            corner = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// The Roman letters for `before` + `after`, and how many of them follow the caret.
/// `typed` is the Roman the person typed for this word, when the keyboard knows it.
/// None when the two parts are not one Roman or one Nepali word.
pub fn spelling(before: &str, after: &str, typed: &str) -> Option<(String, usize)> {
    let word = format!("{before}{after}");
    let roman = |s: &str| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphabetic());
    if roman(&word) {
        return Some((word, after.len()));
    }
    let known = |c: char| ('\u{900}'..='\u{963}').contains(&c) || ('\u{970}'..='\u{97f}').contains(&c);
    if word.chars().count() > 40 || !word.chars().all(|c| known(c) || "\u{200c}\u{200d}".contains(c)) {
        return None;
    }
    let (guess, at) = romanize(&word, before.chars().count());
    if !roman(typed) {
        return roman(&guess).then(|| (guess.clone(), guess.len() - at));
    }
    // The typed spelling differs from the guess (maile, mailey), so put the caret where the
    // two sides match best. The ends of the word always stay the ends.
    let (head, tail) = guess.as_bytes().split_at(at);
    let split = if after.is_empty() {
        typed.len()
    } else if before.is_empty() {
        0
    } else {
        (0..=typed.len())
            .min_by_key(|i| {
                let (a, b) = typed.as_bytes().split_at(*i);
                (distance(head, a) + distance(tail, b), i.abs_diff(at))
            })
            .unwrap_or(typed.len())
    };
    Some((typed.to_string(), typed.len() - split))
}

/// The word the caret touches in a line of text.
#[derive(Debug, PartialEq, serde::Serialize)]
pub struct Touched {
    pub before: String,
    pub after: String,
    /// False inside an email, a link, a path, an identifier or inline code: letters typed
    /// there must go in exactly as typed.
    pub editable: bool,
}

/// The Roman or Nepali word around the caret, or None between words and in mixed-script
/// words. `before` and `after` are the text on the two sides of the caret.
pub fn touched(before: &str, after: &str) -> Option<Touched> {
    let nepali = |c: char| ('\u{900}'..='\u{963}').contains(&c) || ('\u{970}'..='\u{97f}').contains(&c) || "\u{200c}\u{200d}".contains(c);
    let part = |c: char| c.is_ascii_alphabetic() || nepali(c);
    let left = before.trim_end_matches(part);
    let right = after.trim_start_matches(part);
    let (head, tail) = (&before[left.len()..], &after[..after.len() - right.len()]);
    let word = format!("{head}{tail}");
    let roman = word.bytes().all(|b| b.is_ascii_alphabetic());
    if word.is_empty() || word.chars().count() > 40 || (!roman && !word.chars().all(nepali)) {
        return None;
    }
    // What is written against the word on each side, up to the nearest space.
    let left_side = left.rsplit(char::is_whitespace).next().unwrap_or("");
    let right_side = right.split(char::is_whitespace).next().unwrap_or("");
    let joined = |c: char| !roman && (c == '-' || nepali(c));
    let code = before.matches('`').count() % 2 == 1;
    let editable = !code
        && left_side.chars().all(|c| "([{\"'“‘—–".contains(c) || joined(c))
        && right_side.chars().all(|c| ")]}\"'”’.,!?;:।॥…—–".contains(c) || joined(c));
    Some(Touched { before: head.into(), after: tail.into(), editable })
}
