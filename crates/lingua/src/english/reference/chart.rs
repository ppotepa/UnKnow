//! What the chart says of a short line by the constructions it matches: the typed slots of a parse, for the readers of this
//! folder that vouch for a lead-in or a request to mend the talk (`back.rs`, `repair.rs`). They decide by the construction
//! and its labelled slots, never by the position or the spelling of a word.

use super::super::graph::{self, classes::Word};

/// The parse of `line` as one of the constructions `accept`, handed to `pick` with the construction's name, its tree and the
/// words of the line; the first parse `pick` takes. None when the chart accepts the line as none of them, or the line is
/// longer than the chart reads.
pub(super) fn picked<R>(line: &str, accept: &[&str], pick: impl Fn(&str, &grammar::Tree, &[Word]) -> Option<R>) -> Option<R> {
    if graph::over_limit(line).is_some() {
        return None;
    }
    let words = graph::classes::classify(line);
    graph::with_grammar(|g| {
        let found = graph::alternatives_noted(g, &words, &graph::tokens(g, &words));
        first_of_complete(found.incomplete, found.parses.iter(), |p| {
            let name = g.constructions()[p.construction].name.as_str();
            accept.contains(&name).then_some(())?;
            pick(name, &p.tree, &words)
        })
    })
    .flatten()
}

/// The first answer of `take` over the candidates, but none when the enumeration was cut short: a cut or capped search
/// shows only some of the derivations, so a candidate it happens to list says nothing about the ones it did not reach.
fn first_of_complete<T, R>(incomplete: bool, candidates: impl Iterator<Item = T>, take: impl FnMut(T) -> Option<R>) -> Option<R> {
    if incomplete {
        return None;
    }
    candidates.map(take).find_map(|r| r)
}

#[cfg(test)]
mod tests {
    use super::first_of_complete;

    #[test]
    fn a_cut_enumeration_picks_nothing_even_when_a_candidate_fits() {
        let listed = [1, 2, 3];
        assert_eq!(first_of_complete(false, listed.iter(), |n| (*n == 2).then_some(*n)), Some(2));
        assert_eq!(first_of_complete(true, listed.iter(), |n| (*n == 2).then_some(*n)), None);
    }
}

/// The words, as written, under a labelled slot of the root of a parse.
pub(super) fn said_under(tree: &grammar::Tree, words: &[Word], label: &str) -> Option<Vec<String>> {
    let node = tree.kid(0, label)?;
    Some(tree.leaves(node).into_iter().filter_map(|i| tree.nodes[i].leaf.as_ref()).map(|l| words[l.token].orig.clone()).collect())
}
