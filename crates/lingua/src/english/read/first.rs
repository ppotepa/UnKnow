//! The graph first (docs/lingua.md 22.22, round R3). With the switch on, the chart reader's validated reading of a line is
//! taken before any older reader (canonical classes, `stock_line`, peel, respelled, learned, ...): a reading of the chart, or
//! of the recipes of the dialogue grammar, that is clean and of confidence 50 or more. The older readers run only when
//! the graph gives nothing, and each use is a counted fallback, named in the trace (`reader_of` gives `fallback:peel`, and
//! [`graph_fallbacks`] counts the uses by reader). With the switch off (the default) nothing here changes the order. W8-S17 left it off: the shadow (`gates/w8s17-shadow4`) still holds readings worse than the older ones (a promise or an acceptance read as a plain statement, "Yes." as an assertion), and 139 tests of `lingua` read the older order.

use super::*;
use std::cell::{Cell, RefCell};

thread_local! {
    static FIRST: Cell<bool> = const { Cell::new(true) };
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

/// Runs `compute` and takes back the fallbacks it counted, to be counted by whoever uses its result.
pub(super) fn counted_apart<T>(compute: impl FnOnce() -> T) -> (T, Vec<(&'static str, u32)>) {
    let before = FALLBACKS.with(|f| f.take());
    let out = compute();
    (out, FALLBACKS.with(|f| f.replace(before)))
}

/// Counts again what [`counted_apart`] took.
pub(super) fn count_again(counts: &[(&'static str, u32)]) {
    for &(reader, times) in counts {
        for _ in 0..times {
            count(reader);
        }
    }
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
        "topic" => ("topic", "fallback:topic"),
        "respelled" => ("respelled", "fallback:respelled"),
        "learned" => ("learned", "fallback:learned"),
        "about" => ("about", "fallback:about"),
        "worldread" => ("worldread", "fallback:worldread"),
        "plain" => ("plain", "fallback:plain"),
        _ => return None,
    })
}

/// The analysis of an older reader, with the first thing of the line it says nothing of marked as left out: its message is then a part
/// of the line, and no reading of it.
pub(super) fn told_whole(text: &str, mut a: Analysis) -> Analysis {
    if graph_first() && a.unsupported.is_none() {
        a.unsupported = super::super::graph::left_out(text, &a);
    }
    a
}

/// The readers of a line in their order, and which of them read it: with the graph first, the constructions read a line that no
/// record and no first row takes ([`constructions`], called from the older order), and a reader after them is a counted
/// fallback.
pub(super) fn read_line(text: &str, cx: &LanguageContext) -> (Analysis, &'static str) {
    let (a, name) = super::reading::read_older(text, cx);
    if !graph_first() {
        return (a, name);
    }
    let a = if fallback(name).is_some() { told_whole(text, a) } else { a };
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

/// The reading the constructions give a line, with the switch on: of one sentence that of the recipes of the dialogue grammar,
/// else the chart's; of more parts, that of each part ([`super::composed`]). Only one that keeps all of the line and has each
/// part in a role of its kind is taken. A bare phrase ("Bread.") is more than a recipe knows: the talk so far says the rest.
pub(super) fn constructions(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    if !graph_first() {
        return None;
    }
    if let Some(said) = super::lines::faceless(text) {
        let (mut a, name) = constructions(said, cx)?;
        super::lines::with_face(text, &mut a);
        return Some((a, name));
    }
    let text = &*super::counted::counted(text);
    let body = text.trim().trim_end_matches(['.', '!', '?']);
    if let Some(read) = super::composed::amended(text, cx).or_else(|| super::reported::reported(text, cx)).or_else(|| super::reported::promised(text, cx)).or_else(|| super::reported::condition(text, cx)).or_else(|| super::reported::what_if(text, cx)) {
        return Some(read);
    }
    if let Some(a) = super::pointed::why(body, cx) {
        return Some((a, "graph"));
    }
    if body.contains(['.', '!', '?']) {
        return super::composed::sentences(text, cx);
    }
    // how often a thing is done is a mark the older reader puts on the deed ("every day" makes it a habit)
    if body.len() < text.trim().len() && text.trim().ends_with('?') && super::super::peel::peel_enabled() && super::super::peel::peel(text, &super::names_in_reach(cx)).is_some_and(|p| p.has(Kind::Often)) {
        return None;
    }
    let whole = |a: &Analysis| {
        clean(a) && a.readings.len() == 1 && a.readings[0].confidence >= 50 && super::reading::tells_all(a) && super::reading::sound(a)
    };
    // a recipe of the dialogue names a turn of talk ("Is this your shop?"), which the general clauses know only as a clause
    let open = super::pointed::open(text, cx);
    let recipe = || super::graph::bind::dialogue_read::read(text, &open).filter(|a| whole(a) && !bare_phrase(a));
    let (mut a, name) = match if body.contains(',') { None } else { recipe() } {
        Some(a) => (a, "dialogue"),
        None => match super::graph::read_with_gaps(text, &open, &[]).filter(whole) {
            Some(a) => (a, "graph"),
            None => match super::joined::things(text, cx) {
                Some(a) => return Some((a, "parts")),
                None => return super::composed::parts(text, cx),
            },
        },
    };
    super::lines::finish(text, &mut a, cx);
    Some((a, name))
}

/// Whether the reading says only that there is a thing: a phrase that stands alone, whose sense the talk so far gives.
fn bare_phrase(a: &Analysis) -> bool {
    a.readings.iter().all(|r| r.utt.act == Act::Assert && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Exist))
}

#[cfg(test)]
#[path = "first_tests.rs"]
mod tests;
