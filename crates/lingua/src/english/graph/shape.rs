//! The shapes read first (docs/lingua.md 22.22): a construction of the package that says `first yes` reads a line it covers whole
//! before any older reader does. A narrow shape of a plain sentence ("How do I get to the mill?", "Do you dream?") is data, and the
//! older readers, which read a line by its words, may give the same words another and clean reading; the shape is the
//! author's word on what the line is. A line no such shape covers is read as it was.

use grammar::Grammar;

use super::classes::classify;
use super::{content_words, enabled, meaning, with_grammar, Analysis, LanguageContext, MAX_WORDS};

/// Whether a construction of the grammar is read first.
pub(super) fn is_first(g: &Grammar, construction: usize) -> bool {
    g.constructions()[construction].fields.iter().any(|(k, v)| k == "first" && v == "yes")
}

/// The span in the line of the word a construction `reports`: the label its row names, when the parse has one there.
fn reported(g: &Grammar, p: &grammar::Parse, words: &[super::classes::Word]) -> Option<(usize, usize)> {
    let (_, label) = g.constructions()[p.construction].fields.iter().find(|(k, _)| k == "reports")?;
    let path = super::bind::path_of(label).ok()?;
    let grammar::Capture::One(n) = p.tree.capture(0, &super::bind::steps(&path)) else { return None };
    let node = &p.tree.nodes[n];
    Some((words.get(node.from)?.span.0, words.get(node.to.checked_sub(1)?)?.span.1))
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
        let found = super::search::diagnostic(|| super::noted::look_noted(g, &words, |c| is_first(g, c)));
        for p in &found.parses {
            match meaning::of(g, p, &words, text, cx) {
                Ok(meaning::Meaning::Reading(mut r, m)) => {
                    super::priced::fill(&mut r, cx);
                    if super::super::attach::declared_unsaid(&m, text, 0).is_some() {
                        continue;
                    }
                    let mut a = Analysis::from_reading(r);
                    // A word of the lexicon the hearer has no concept for is reported as a word known by its class only: the act stays, the word is asked about.
                    a.class_only.extend(reported(g, p, &words));
                    a.unsupported = super::bind::left_out(&p.tree, &words);
                    return Some(a);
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
