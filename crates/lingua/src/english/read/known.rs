//! Whether the language knows the words of a span: a word the lexicon, the general table or the world's files write is one a
//! listener has heard, whether or not the reader holds a meaning for it. A resident asks what a word is only when it does not.

use super::respell::is_form;
use crate::english::lexicon::{self as lex, Hit};

/// Whether every word of `text` is a word the language writes.
pub(crate) fn knows_words(text: &str) -> bool {
    let mut words = text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).peekable();
    words.peek().is_some() && words.all(|w| knows(&w.to_lowercase()))
}

fn knows(low: &str) -> bool {
    let table = crate::english::general::after(Hit::default(), low);
    is_form(low) || table.noun.is_some() || table.verb.is_some() || lex::quality_word(low).is_some()
}

#[cfg(test)]
mod tests {
    use super::knows_words;

    #[test]
    fn a_written_word_is_known_and_a_made_one_is_not() {
        assert!(["father", "cheese", "hunter", "love this town"].iter().all(|w| knows_words(w)));
        assert!(["zorbleberry", "Pawel", "a zorb", ""].iter().all(|w| !knows_words(w)));
    }
}
