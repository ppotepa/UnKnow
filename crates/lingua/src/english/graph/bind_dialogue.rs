//! The reading of a line by the recipes of the dialogue grammar (docs/lingua.md 22.22, round R3): the line is parsed by
//! the turns (`constructions/turns-*.ron`), the parses at the best cost give the message of their recipes
//! (`dialogue::meant`), and the message becomes a `Meaning::Reading` as a reading of the chart does, so that it reaches
//! the move of a turn like any graph reading. The `Form` of the dialogue is not touched: the town reads it as it did.

use super::super::classes::classify;
use super::super::meaning::{self, Meaning};
use crate::english::{dialogue, Analysis, LanguageContext};

/// The analysis of a line by the dialogue recipes, when the message switch is on ([`dialogue::set_message`]) and the best
/// parses all give one message that the listener knows. None when a best parse has no recipe, or two say different things:
/// the older readers go on.
pub(in crate::english) fn read(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    read_where(text, cx, |_| true)
}

/// The same for a line whose best parses are all by turns that say `first yes`: the author's word on what the line is, taken
/// before the older readers as a shape of the chart is (`shape.rs`).
pub(in crate::english) fn read_first(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let g = dialogue::grammar();
    if !(0..g.constructions().len()).any(|c| super::super::shape::is_first(g, c)) {
        return None;
    }
    read_where(text, cx, |c| super::super::shape::is_first(g, c))
}

fn read_where(text: &str, cx: &LanguageContext, takes: impl Fn(usize) -> bool) -> Option<Analysis> {
    if !dialogue::message_on() {
        return None;
    }
    let found = dialogue::meant(text);
    let best = found.first()?.0.parse.penalty;
    if !found.iter().take_while(|(c, _)| c.parse.penalty == best).all(|(c, _)| takes(c.parse.construction)) {
        return None;
    }
    let mut at_best = found.into_iter().take_while(|(c, _)| c.parse.penalty == best);
    let message = at_best.next()?.1?;
    if at_best.any(|(_, other)| other.as_ref() != Some(&message)) {
        return None;
    }
    match meaning::of_message(message, &classify(text), cx)? {
        Meaning::Reading(reading, _) => Some(Analysis::from_reading(reading)),
        _ => None,
    }
}
