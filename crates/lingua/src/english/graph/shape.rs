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

/// Whether the name before the clause is of one who talks here: that one is spoken to, and the readers of any line know it.
pub(super) fn spoken_to(p: &grammar::Parse, words: &[super::classes::Word], cx: &LanguageContext) -> bool {
    super::bind::named_first(&p.tree, words).is_some_and(|name| super::super::read::talks(name, cx))
}

/// The reading of a line whose one clause stands for it, by the readers of any line and with what the talk so far says; the words
/// beside the clause that say something of their own are left out.
pub(super) fn one_clause(g: &Grammar, p: &grammar::Parse, words: &[super::classes::Word], text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let line = super::bind::one_clause(&g.constructions()[p.construction], &p.tree, words)?;
    let mut a = super::super::read::analyze_canonical(text, &line, cx)?;
    a.unsupported = super::bind::left_out(&p.tree, words);
    Some(a)
}

/// Whether a construction reads one clause beside a piece that only a pause sets apart (the `part` recipes of bind_edge.rs, but
/// for a word that leads on). Without a pause in the line its binder refuses it, so the line is not searched for it.
fn needs_pause(g: &Grammar, construction: usize) -> bool {
    let c = &g.constructions()[construction];
    c.semantics.iter().any(|l| l.starts_with("meaning ") && l.split_whitespace().any(|w| w == "part"))
        && !c.seq.split_whitespace().any(|s| s.starts_with("Lead") || s.starts_with("Whether"))
}

/// Whether the line pauses at a word: more than a space stands before it.
fn paused(words: &[super::classes::Word]) -> bool {
    words.windows(2).any(|w| w[1].span.0 > w[0].span.1 + 1)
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
        let paused = paused(&words);
        // a look at the shapes, not a reading of the turn: it spends none of the turn's account
        let found = super::search::diagnostic(|| super::noted::look_noted(g, &words, paused, |c| is_first(g, c) && (paused || !needs_pause(g, c))));
        for p in found.parses.iter().filter(|p| !spoken_to(p, &words, cx)) {
            if let Some(a) = one_clause(g, p, &words, text, cx) {
                return Some(a);
            }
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
