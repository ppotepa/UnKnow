//! The degree of a quality (docs/lingua.md 22.25): "older", "the oldest", "more expensive". The quality is the concept of the adjective,
//! the degree is the form of the word or "more" and "most" before it, and it stands on the quality as a quality of its own: `Better`
//! for the comparative and `Best` for the superlative ("oldest": `D Old q:Best`). A concept the legend has for a quality in a degree
//! ("best", "nearest") is that concept.

use super::ent;
use crate::english::graph::classes::{has, Word};
use crate::english::morph::{self, AForm};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Concept, Ent};

/// The degree a word before an adjective says.
fn said_by(word: &str) -> Option<AForm> {
    match word {
        "more" => Some(AForm::Comparative),
        "most" => Some(AForm::Superlative),
        _ => None,
    }
}

/// The quality at the head of the words, in its degree, and how many words say it; none when they say no quality.
pub(super) fn graded_quality(words: &[Word]) -> Option<(Concept, AForm, usize)> {
    let (first, rest) = words.split_first()?;
    if let Some(degree) = said_by(&first.text) {
        let (quality, None) = ent::quality_of(&rest.first()?.text, Class::Quality)? else { return None };
        return Some((quality, degree, 2));
    }
    let (quality, degree) = ent::quality_of(&first.text, Class::Quality)?;
    Some((quality, degree.unwrap_or(of_concept(quality)), 1))
}

/// The degree of a concept that is itself a quality in one ("Better", "Nearest").
fn of_concept(quality: Concept) -> AForm {
    match legend::name_of(quality) {
        "Better" => AForm::Comparative,
        "Best" | "Nearest" => AForm::Superlative,
        _ => AForm::Plain,
    }
}

/// The quality in the degree as a concept, and the mark of the degree where the legend has no concept for both in one.
pub(super) fn marked(quality: Concept, degree: AForm) -> Option<(Concept, Option<Concept>)> {
    if degree == AForm::Plain || of_concept(quality) == degree {
        return Some((quality, None));
    }
    let form = morph::adj_form(&legend::name_of(quality).to_lowercase(), degree).unwrap_or_default();
    if let Some(whole) = legend::concept(&ent::capital(&form)).filter(|c| of_concept(*c) == degree) {
        return Some((whole, None));
    }
    let mark = legend::concept(if degree == AForm::Comparative { "Better" } else { "Best" })?;
    Some((quality, Some(mark)))
}

/// The entity a predicate that is a quality stands for ("old", "older", "more expensive", "the oldest"), with its degree. An
/// article stands only before a degree: "the old" is no predicate.
pub(super) fn predicate(words: &[Word]) -> Option<(Ent, AForm)> {
    let (article, said) = match words.split_first()? {
        (the, rest) if the.text == "the" => (true, rest),
        _ => (false, words),
    };
    // "this cold", "warm enough": how far it goes has no place in the message
    let said = match said {
        [far, rest @ ..] if matches!(far.text.as_str(), "this" | "that") && !rest.is_empty() => rest,
        [rest @ .., far] if far.text == "enough" && !rest.is_empty() => rest,
        _ => said,
    };
    let (quality, degree, taken) = graded_quality(said)?;
    if taken != said.len() || article && degree == AForm::Plain {
        return None;
    }
    let (concept, mark) = marked(quality, degree)?;
    Some((Ent::Desc { concept, count: None, qualities: mark.into_iter().collect(), of: None, given: false }, degree))
}

/// The qualities of the adjectives before a noun ("big old", "most expensive"). A degree is said of one quality alone, for the mark
/// of it does not say of which.
pub(super) fn before_noun(mut words: &[Word]) -> Option<Vec<Concept>> {
    let (mut out, mut marks) = (Vec::new(), 0);
    while !words.is_empty() {
        // "with your own eyes": whose they are is said already
        if words[0].text == "own" {
            words = &words[1..];
            continue;
        }
        let Some((quality, degree, taken)) = graded_quality(words) else {
            // "your first meal": a quality with no name in the message, which a loose reading leaves out
            if !super::loose::loose() || !out.is_empty() || !has(&words[0], "ADJ") {
                return None;
            }
            super::loose::leave(&words[..1]);
            words = &words[1..];
            continue;
        };
        let (concept, mark) = marked(quality, degree)?;
        out.push(concept);
        marks += mark.iter().count();
        out.extend(mark);
        words = &words[taken..];
    }
    (marks == 0 || out.len() == 2).then_some(out)
}
