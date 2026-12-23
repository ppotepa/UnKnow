//! The words that count without being a number ("a couple of loaves", "a few", "half a dozen"): the constructions read the
//! number they stand for, so that every row with a counted thing takes them.

use std::borrow::Cow;

const COUNTS: &[(&str, &str)] = &[("half a dozen", "six"), ("a couple of", "two"), ("a few", "three")];

/// The line with each count phrase before a noun said as its number. "Quite a few" is many and is left as it is.
pub(super) fn counted(text: &str) -> Cow<'_, str> {
    let lower = text.to_ascii_lowercase();
    for &(phrase, number) in COUNTS {
        let Some(i) = lower.find(phrase) else { continue };
        let (before, after) = (&lower[..i], &lower[i + phrase.len()..]);
        let noun: String = after.trim_start().chars().take_while(|c| c.is_ascii_alphabetic()).collect();
        let bounded = before.chars().last().is_none_or(|c| !c.is_ascii_alphabetic()) && after.starts_with(' ');
        if bounded && !before.ends_with("quite ") && super::lex::lookup(&noun).noun.is_some() {
            return Cow::Owned(format!("{}{number}{}", &text[..i], &text[i + phrase.len()..]));
        }
    }
    Cow::Borrowed(text)
}
