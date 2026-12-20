//! The reading limit (docs/lingua.md 22.19): a line with more content words than `MAX_WORDS` is not read in part.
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

// One limit for every path (L01): the start of a long line that is valid by itself must not be read alone once the whole
// is refused, on the turn path, the direct path and the plain reading.

use super::turns::read_turn;
use crate::english::port::English;
use crate::mcl::Context;
use crate::plan::{Gap, LanguagePort};

/// Lines whose first part is valid by itself and whose total is the given number of content words. The filler is
/// `WORDS`, so the count is exact.
fn long_lines(total: usize) -> Vec<(&'static str, String)> {
    let fill = |used: usize| WORDS.iter().cycle().take(total - used).copied().collect::<Vec<_>>().join(" ");
    vec![
        ("question", format!("Do you have bread? {}.", fill(4))),
        ("quote", format!("He said \"Do you have bread?\" {}.", fill(6))),
        ("condition", format!("If you have bread, I will take two. {}.", fill(8))),
        ("two sentences", format!("Do you have bread? Do you have water? {}.", fill(8))),
    ]
}

/// On the old code the turn path read "Do you have bread?" of the first line and gave a turn although the analysis of the
/// same text was refused.
#[test]
fn the_valid_start_of_a_twenty_five_word_line_does_not_make_a_turn_alone() {
    let cx = cx();
    for (name, line) in long_lines(25) {
        let span = over_limit(&line).unwrap_or_else(|| panic!("{name}: the line is over the limit: {line:?}"));
        assert_eq!(span.1, line.len(), "{name}");
        let (read, analysis) = read_turn(&line, &cx);
        // the whole is refused, with the range the analysis gives, and nothing of it is a turn
        assert!(read.turns.is_empty(), "{name}: {:?}", read.turns);
        assert_eq!(read.gaps, vec![Gap::Unsupported(span.0..span.1)], "{name}");
        assert!(read.truncated && !read.declined, "{name}: {read:?}");
        assert_eq!(analysis.unsupported, Some(span), "{name}");
        assert!(analysis.readings.is_empty(), "{name}");
        // the other ports agree
        let english = English::without_settings();
        let direct = english.read_direct(&line, &Context::default());
        assert!(direct.candidates.is_empty(), "{name}: {direct:?}");
        assert!(direct.gaps.iter().all(|g| matches!(g, Gap::Unsupported(r) if (r.start, r.end) == span)), "{name}: {direct:?}");
    }
}

/// Up to the limit the line is still read part by part, as before.
#[test]
fn a_line_of_twenty_four_words_with_a_valid_start_is_still_read_in_parts() {
    let cx = cx();
    for (name, line) in long_lines(24).into_iter().filter(|(name, _)| matches!(*name, "question" | "two sentences")) {
        assert_eq!(over_limit(&line), None, "{name}");
        let (read, _) = read_turn(&line, &cx);
        assert!(!read.turns.is_empty(), "{name}: {read:?}");
    }
}

// The cost and the label of the gate (L02): the words are counted as tokens, with no lexical classes, and the lab names no
// reader for a line that no reader reads.

use super::graph::classes::{classify, has};
use super::read::reader_of;

/// The count the gate made before it counted tokens: the words of `classify` that are not the end of the line.
fn by_classes(text: &str) -> Option<(usize, usize)> {
    let words = classify(text);
    let past = words.iter().filter(|w| !has(w, "END")).nth(super::graph::MAX_WORDS)?;
    Some((past.span.0, text.len()))
}

#[test]
fn counting_tokens_gives_the_span_the_classes_gave() {
    let many = |n: usize, tail: &str| format!("{} {tail}", WORDS.iter().cycle().take(n).copied().collect::<Vec<_>>().join(" "));
    let samples = [
        line_of(&WORDS),
        line_of(&WORDS[..24]),
        many(22, "I'm here. I can't go, it's 7 o'clock!"),
        many(23, "I'm here."),
        many(24, "don't"),
        many(20, "Café żółć 12 3.5 e-mail, you'll go? Yes! :) fine"),
        many(30, "\u{1F600} done"),
        "Alta, Nora Hill and Sam Brook went to Old Mill Road. ".repeat(4),
        String::new(),
    ];
    for text in &samples {
        assert_eq!(over_limit(text), by_classes(text), "{text:?}");
    }
}

#[test]
fn a_contraction_counts_as_its_words_and_the_span_is_the_contraction() {
    // twenty-two words and "I'm" make twenty-four tokens; one more word is the twenty-fifth
    let head = WORDS.iter().cycle().take(22).copied().collect::<Vec<_>>().join(" ");
    assert_eq!(over_limit(&format!("{head} I'm.")), None);
    let text = format!("{head} I'm here.");
    let span = over_limit(&text).expect("twenty-five tokens");
    assert_eq!(span.0, head.len() + 1 + "I'm".len() + 1, "the twenty-fifth token is the word after the contraction");
    // a contraction on the edge: the second word of "I'm" is the twenty-fifth token and the span starts at the contraction
    let head = WORDS.iter().cycle().take(23).copied().collect::<Vec<_>>().join(" ");
    let text = format!("{head} I'm.");
    assert_eq!(over_limit(&text), Some((head.len() + 1, text.len())));
}

#[test]
fn multibyte_words_are_counted_once_and_the_span_is_on_a_boundary() {
    let words: Vec<&str> = ["żółć", "café", "naïve", "日本語", "Ünal"].iter().cycle().take(25).copied().collect();
    let text = line_of(&words);
    let span = over_limit(&text).expect("twenty-five words");
    assert!(text.is_char_boundary(span.0));
    assert!(text[span.0..].starts_with(words[24]), "{:?}", &text[span.0..]);
    assert_eq!(over_limit(&line_of(&words[..24])), None);
}

#[test]
fn the_lab_names_no_reader_for_a_line_over_the_limit() {
    let cx = cx();
    let over = line_of(&WORDS);
    assert_eq!(reader_of(&over, &cx), "limit");
    // the label matches the real analysis: no reading, the span unsupported
    let a = Engine.analyze(&over, &cx);
    assert!(a.readings.is_empty() && a.unsupported.is_some());
    // a line within the limit keeps the name of the reader that reads it
    assert_ne!(reader_of(&line_of(&WORDS[..24]), &cx), "limit");
}
