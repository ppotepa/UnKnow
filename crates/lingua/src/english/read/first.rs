//! The graph first (docs/lingua.md 22.22, round R3). With the switch on, the chart reader's validated reading of a line is
//! taken before any older reader (canonical classes, `stock_line`, peel, respelled, learned, ...): a reading of the chart, or
//! of the recipes of the dialogue grammar, that is clean and of confidence 50 or more. The older readers run only when
//! the graph gives nothing, and each use is a counted fallback, named in the trace (`reader_of` gives `fallback:peel`, and
//! [`graph_fallbacks`] counts the uses by reader). With the switch off (the default) nothing here changes the order. W8-S17 left it off: the shadow (`gates/w8s17-shadow4`) still holds readings worse than the older ones (a promise or an acceptance read as a plain statement, "Yes." as an assertion), and 139 tests of `lingua` read the older order.

use super::*;
use std::cell::{Cell, RefCell};

thread_local! {
    static FIRST: Cell<bool> = const { Cell::new(false) };
    static FALLBACKS: RefCell<Vec<(&'static str, u32)>> = const { RefCell::new(Vec::new()) };
}

/// The switch of this thread: with it on the graph reads first and the older readers are counted fallbacks.
pub fn set_graph_first(on: bool) {
    FIRST.with(|f| f.set(on));
}

/// Whether the graph reads first (it does not, by default).
pub fn graph_first() -> bool {
    FIRST.with(|f| f.get())
}

/// The counted fallbacks of this thread: each older reader that read a line the graph did not, with its count, in the
/// order they first happened.
pub fn graph_fallbacks() -> Vec<(&'static str, u32)> {
    FALLBACKS.with(|f| f.borrow().clone())
}

/// Forgets the counted fallbacks of this thread.
pub fn reset_graph_fallbacks() {
    FALLBACKS.with(|f| f.borrow_mut().clear());
}

fn count(reader: &'static str) {
    FALLBACKS.with(|f| {
        let mut f = f.borrow_mut();
        match f.iter_mut().find(|(r, _)| *r == reader) {
            Some((_, n)) => *n += 1,
            None => f.push((reader, 1)),
        }
    });
}

/// The trace name of an older reader that served as a fallback, and the reader's own name for the count.
fn fallback(name: &'static str) -> Option<(&'static str, &'static str)> {
    Some(match name {
        "recall" => ("recall", "fallback:recall"),
        "reference" => ("reference", "fallback:reference"),
        "lead" => ("lead", "fallback:lead"),
        "class" => ("class", "fallback:class"),
        "stock" => ("stock", "fallback:stock"),
        "peel" => ("peel", "fallback:peel"),
        "respelled" => ("respelled", "fallback:respelled"),
        "learned" => ("learned", "fallback:learned"),
        "about" => ("about", "fallback:about"),
        "worldread" => ("worldread", "fallback:worldread"),
        "plain" => ("plain", "fallback:plain"),
        _ => return None,
    })
}

/// The readers of a line in their order, and which of them read it: the older order, or with the graph first the chart
/// (and the dialogue recipes) before it.
pub(super) fn read_line(text: &str, cx: &LanguageContext) -> (Analysis, &'static str) {
    if !graph_first() {
        return super::reading::read_older(text, cx);
    }
    // A name the listener knows is written as it is held, as the older order does, so the graph reads the same line.
    let fixed = with_names_written(text, cx);
    let line = fixed.as_deref().unwrap_or(text);
    let validated = |a: &Analysis| clean(a) && a.readings.first().is_some_and(|r| r.confidence >= 50);
    if let Some(mut a) = super::graph::read_with_gaps(line, cx, &[]).filter(validated) {
        a.seq = super::sequence::read(line, &a, cx);
        return (a, "graph");
    }
    if let Some(mut a) = super::graph::bind::dialogue_read::read(line, cx).filter(validated) {
        a.seq = super::sequence::read(line, &a, cx);
        return (a, "dialogue");
    }
    let (a, name) = super::reading::read_older(line, cx);
    // a reading that is no older reader's (the chart's own, a fallback counted deeper) keeps its name; a line no reader
    // read ("plain" with no reading) is no use of one
    match fallback(name) {
        Some((reader, traced)) if name != "plain" || !a.readings.is_empty() => {
            count(reader);
            (a, traced)
        }
        _ => (a, name),
    }
}

#[cfg(test)]
#[path = "first_tests.rs"]
mod tests;
