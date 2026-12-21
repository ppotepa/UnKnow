//! The shapes read first (docs/lingua.md 22.22): a construction of the package that says `first yes` reads a line it covers whole
//! before any older reader does. A narrow shape of a plain sentence ("How do I get to the mill?", "Do you dream?") is data, and the
//! older readers, which read a line by its words, may give the same words another and clean reading; the shape is the
//! author's word on what the line is. A line no such shape covers is read as it was.

use grammar::Grammar;

use super::classes::classify;
use super::{budget, content_words, enabled, meaning, tokens, with_grammar, Analysis, LanguageContext, MAX_WORDS};

/// Whether a construction of the grammar is read first.
pub(super) fn is_first(g: &Grammar, construction: usize) -> bool {
    g.constructions()[construction].fields.iter().any(|(k, v)| k == "first" && v == "yes")
}

/// The reading of a line by a construction that is read first, or none: the line is no such shape, or the chart is off.
pub fn read_first(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    if !enabled() || !super::super::frame::enabled() {
        return None;
    }
    let words = classify(text);
    if content_words(&words) > MAX_WORDS {
        return None;
    }
    with_grammar(|g| {
        if !(0..g.constructions().len()).any(|c| is_first(g, c)) {
            return None;
        }
        // a look at the shapes, not a reading of the turn: it spends none of the turn's account
        let found = super::search::diagnostic(|| g.parse_alternatives_within(&tokens(g, &words), &budget()));
        for p in found.parses.iter().filter(|p| is_first(g, p.construction)) {
            match meaning::of(g, p, &words, text, cx) {
                Ok(meaning::Meaning::Reading(r, m)) => {
                    if super::super::attach::declared_unsaid(&m, text, 0).is_some() {
                        continue;
                    }
                    return Some(Analysis::from_reading(r));
                }
                Ok(meaning::Meaning::Line(line)) => {
                    if let Some(a) = super::super::read::analyze_canonical(text, &line, cx) {
                        return Some(a);
                    }
                }
                Ok(meaning::Meaning::Nothing) | Err(_) => {}
            }
        }
        None
    })
    .flatten()
}

#[cfg(test)]
#[path = "shape_tests.rs"]
mod tests;
