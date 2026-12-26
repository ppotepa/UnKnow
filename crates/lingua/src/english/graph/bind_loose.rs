//! The last reading of a clause: with one or two of its side phrases left out. A listener who catches "I will come back
//! tomorrow" of "I will come back tomorrow with the money" has understood the speaker, though not all of it. Only a line no
//! reader read whole is read so ([`loosely`]), and never without a phrase that turns what is meant (the feature `limits` of
//! `classes.ron`: "without", "only").

use std::cell::{Cell, RefCell};

use super::valency::PLACING;
use crate::english::graph::classes::{has, Word};
use grammar::Tree;

/// How deep the inner clause being read stands (bind_told.rs), for what keeps a reading.
pub(in crate::english) use super::told::depth as clause_depth;

const TIMING: [&str; 6] = word_list!(EDGE_PREPS_TIME);

thread_local! {
    static LOOSE: Cell<bool> = const { Cell::new(false) };
    /// The words left out of the reading under way, as they are typed: the first and the last of the first phrase.
    static LEFT: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// The first and the last of the words a reading leaves out.
pub(in crate::english) type Left = Option<(String, String)>;

/// Notes the words as left out, the first said so alone. A word that only points the way ("go out", "stay away") leaves nothing out, nor
/// does whose the thing just named is ("the leader of the town"), which a thing with no place for an owner is kept without.
pub(super) fn leave(said: &[Word]) {
    let (Some(first), Some(last)) = (said.first(), said.last()) else { return };
    if !(said.len() == 1 && crate::english::frames::is_particle(&first.text) || first.text == "of") {
        note(Some((first.orig.clone(), last.orig.clone())));
    }
}

/// Notes what a part of the line leaves out for the whole of it.
pub(super) fn note(left: Left) {
    if let Some(ends) = left {
        LEFT.with(|c| {
            c.borrow_mut().get_or_insert(ends);
        });
    }
}

/// Reads with a note of its own of what is left out, and gives it beside what was read.
pub(in crate::english) fn noted<T>(read: impl FnOnce() -> T) -> (T, Left) {
    let before = LEFT.with(|c| c.borrow_mut().take());
    let out = read();
    (out, LEFT.with(|c| c.replace(before)))
}

/// Where in the line the words left out stand.
pub(in crate::english) fn place(text: &str, left: Left) -> Option<(usize, usize)> {
    let (first, last) = left?;
    let from = text.find(&first)?;
    Some((from, text[from..].find(&last).map_or(from + first.len(), |at| from + at + last.len())))
}

/// Reads with side phrases left out where a clause has no place for them.
pub(in crate::english) fn loosely<T>(read: impl FnOnce() -> T) -> T {
    under(true, read)
}

/// Reads with side phrases left out, or with none.
pub(super) fn under<T>(loose: bool, read: impl FnOnce() -> T) -> T {
    let before = LOOSE.with(|c| c.replace(loose));
    let out = read();
    LOOSE.with(|c| c.set(before));
    out
}

/// Whether the reading under way may leave something out.
pub(in crate::english) fn loose() -> bool {
    LOOSE.with(Cell::get)
}

/// The phrases of a clause without one of its side phrases, the last said first, then without two; none unless read loosely.
pub(super) fn fewer(phrases: &[usize], tree: &Tree, words: &[Word], asks: bool) -> Vec<Vec<usize>> {
    if !loose() {
        return Vec::new();
    }
    let side: Vec<usize> = (0..phrases.len()).rev().filter(|&i| beside(phrases[i], tree, words, asks)).collect();
    let one = side.iter().map(|&i| vec![i]);
    let two = side.iter().flat_map(|&i| side.iter().filter(move |&&j| j < i).map(move |&j| vec![i, j]));
    let without = |out: Vec<usize>| phrases.iter().enumerate().filter(|(k, _)| !out.contains(k)).map(|(_, p)| *p).collect();
    one.chain(two).map(without).collect()
}

/// Whether a phrase stands beside the deed: when, where, how much, with what. A question loses by a phrase left out what it asks
/// about, so there only a word of manner or time and a place go. What goes is told as left out ([`leave`]).
fn beside(at: usize, tree: &Tree, words: &[Word], asks: bool) -> bool {
    let node = match (tree.nodes[at].sym.as_str(), tree.nodes[at].kids.as_slice()) {
        ("Rest", [only]) => &tree.nodes[*only],
        _ => &tree.nodes[at],
    };
    let said = &words[node.from..node.to];
    if said.iter().any(|w| has(w, "NOT") || w.cls.iter().any(|c| c.feats.iter().any(|f| matches!(*f, "limits" | "none")))) {
        return false;
    }
    match node.sym.as_str() {
        "ADV" | "TIME" | "Ago" | "THERE" | "Extent" => true,
        "ADJ" => tree.nodes[at].sym != "Pred",
        "Pp" if !asks => tree.nodes[at].sym != "Pred",
        "Pp" => said.first().is_some_and(|w| PLACING.contains(&w.text.as_str()) || TIMING.contains(&w.text.as_str())),
        // "Did you see it yourself?"
        "Np" => matches!(said, [w] if w.cls.iter().any(|c| c.feats.contains(&"self"))),
        _ => false,
    }
}
