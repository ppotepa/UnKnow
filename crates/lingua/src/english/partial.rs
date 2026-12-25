//! What a listener catches of a line with no reading (docs/lingua.md): the words the lexicon holds, the qualities, the names, and
//! whom the line is about, from the classes of its words. No role is guessed and no message made.

use super::graph::classes::{classify, Word};
use super::{lexicon, LanguageContext};
use crate::plan::Partial;

/// Classes of the words that only hold a sentence together: the lexicon is not asked about them.
const GRAMMAR: [&str; 13] = ["DET", "PRON", "POSS", "PREP", "COP", "DO", "HAVE", "MOD", "WH", "NOT", "THERE", "PLEASE", "YES"];

/// The classes one of which, first in a line, makes it a question.
const OPENS_A_QUESTION: [&str; 5] = ["WH", "COP", "DO", "HAVE", "MOD"];

fn is_of(w: &Word, classes: &[&str]) -> bool {
    w.cls.iter().any(|c| classes.contains(&c.class))
}

fn speaks_of(w: &Word, whom: &str) -> bool {
    w.cls.iter().any(|c| c.feats.iter().any(|f| *f == whom))
}

/// What is caught of `text` by one who knows the words of `listener`; none when nothing is named in it.
pub(super) fn of(text: &str, listener: &LanguageContext) -> Option<Partial> {
    let mut words = classify(text);
    words.pop();
    let mut out = Partial {
        asks: text.trim_end().ends_with('?') || words.first().is_some_and(|w| is_of(w, &OPENS_A_QUESTION)),
        about_addressee: words.iter().any(|w| speaks_of(w, "addressee")),
        about_speaker: words.iter().any(|w| speaks_of(w, "speaker")),
        ..Partial::default()
    };
    // whether the word before was a name, so that a name of two words is kept whole
    let mut in_name = false;
    for w in &words {
        let span = w.span.0..w.span.1;
        if w.cap && super::frame::is_name(&w.orig) {
            match out.names.last_mut().filter(|_| in_name) {
                Some((name, at)) => {
                    name.push(' ');
                    name.push_str(&w.orig);
                    at.end = span.end;
                }
                None => out.names.push((w.orig.clone(), span)),
            }
            in_name = true;
            continue;
        }
        in_name = false;
        if is_of(w, &GRAMMAR) {
            continue;
        }
        if let Some(quality) = super::analyze::quality_of(&w.text) {
            out.qualities.push((quality, span));
            continue;
        }
        let hit = lexicon::lookup(&w.text);
        if let Some(concept) = hit.noun.map(|n| n.0).or(hit.verb.map(|v| v.0)) {
            if listener.knows.binary_search(&concept).is_ok() {
                out.concepts.push((concept, span));
            }
        }
    }
    (!out.concepts.is_empty() || !out.qualities.is_empty() || !out.names.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::concepts::Concept;
    use crate::marks::Quality;

    #[test]
    fn a_remark_that_no_row_reads_is_caught_in_part() {
        let part = of("You look young to be a carpenter.", &LanguageContext::everything()).expect("something is caught");
        assert!(part.about_addressee && !part.about_speaker && !part.asks);
        assert!(part.qualities.iter().any(|(q, _)| *q == Quality::Young), "{part:?}");
        assert!(part.concepts.iter().any(|(c, _)| matches!(c, Concept::Builder)), "{part:?}");
        assert!(part.names.is_empty(), "{part:?}");
    }

    #[test]
    fn nothing_named_is_nothing_caught() {
        assert_eq!(of("Would you, then, to it?", &LanguageContext::everything()), None);
    }
}
