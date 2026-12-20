//! The reading limit (docs/lingua.md#readers-and-their-order): a line with more content words than `MAX_WORDS` is not read in part.
//! The public entry gives no reading and marks the words past the limit as unsupported; a line within the limit reads
//! as it did before the check.

use super::graph::over_limit;
use super::{Engine, LanguageContext, LanguageEngine};

/// Distinct ordinary words, twenty-five of them: the first twenty-four fill a line of the limit.
const WORDS: [&str; 25] = [
    "bread", "water", "wheat", "salt", "grain", "flour", "coin", "cart", "field", "well", "road", "river", "stone",
    "wool", "honey", "apple", "barrel", "rope", "nail", "candle", "bridge", "market", "harbour", "lantern", "orchard",
];

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// The words joined by single spaces, with a full stop at the end.
fn line_of(words: &[&str]) -> String {
    format!("{}.", words.join(" "))
}

/// The byte offset where the word after the first `n` words starts, in a line made by [`line_of`].
fn start_after(words: &[&str], n: usize) -> usize {
    words[..n].iter().map(|w| w.len() + 1).sum()
}

#[test]
fn a_line_of_twenty_five_content_words_has_no_reading() {
    let text = line_of(&WORDS);
    let span = (start_after(&WORDS, 24), text.len());
    assert_eq!(over_limit(&text), Some(span));
    assert!(text[span.0..].starts_with(WORDS[24]), "{:?}", &text[span.0..]);
    let a = Engine.analyze(&text, &cx());
    assert!(a.readings.is_empty(), "{:?}", a.readings);
    assert_eq!(a.unsupported, Some(span));
}

#[test]
fn a_line_of_twenty_four_content_words_reads_as_before() {
    let text = line_of(&WORDS[..24]);
    assert_eq!(over_limit(&text), None);
}

/// The guards count every word of a line but its end, function words included, so the check counts them too:
/// the limit is the same for the guards and for the public entry.
#[test]
fn function_words_count_as_the_guards_count_them() {
    let fill = ["the", "of", "a", "and", "to", "in", "is", "it"];
    let words: Vec<&str> = (0..25).map(|i| fill[i % fill.len()]).collect();
    let text = line_of(&words);
    assert_eq!(over_limit(&line_of(&words[..24])), None);
    assert_eq!(over_limit(&text), Some((start_after(&words, 24), text.len())));
}
