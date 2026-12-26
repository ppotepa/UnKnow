//! The last reading of a clause: with one or two of its side phrases left out. A listener who catches "I will come back
//! tomorrow" of "I will come back tomorrow with the money" has understood the speaker, though not all of it. Only a line no
//! reader read whole is read so ([`loosely`]), and never without a phrase that turns what is meant (the feature `limits` of
//! `classes.ron`: "without", "only").

use std::cell::Cell;

use super::valency::PLACING;
use crate::english::graph::classes::{has, Word};
use grammar::Tree;

/// How deep the inner clause being read stands (bind_told.rs), for what keeps a reading.
pub(in crate::english) use super::told::depth as clause_depth;

const TIMING: [&str; 6] = word_list!(EDGE_PREPS_TIME);

thread_local! {
    static LOOSE: Cell<bool> = const { Cell::new(false) };
}

/// Reads with side phrases left out where a clause has no place for them.
pub(in crate::english) fn loosely<T>(read: impl FnOnce() -> T) -> T {
    let before = LOOSE.with(|c| c.replace(true));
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
/// about, so there only a word of manner or time and a place go.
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
        "ADJ" | "Pp" if !asks => true,
        "Pp" => said.first().is_some_and(|w| PLACING.contains(&w.text.as_str()) || TIMING.contains(&w.text.as_str())),
        // "Did you see it yourself?"
        "Np" => matches!(said, [w] if w.cls.iter().any(|c| c.feats.contains(&"self"))),
        _ => false,
    }
}
