//! What a recipe must name of a tree: every word is bound, required, ignored, a word of the pattern, or one that changes
//! nothing of what is meant.

use super::{found, sole_token, steps, Recipe};
use crate::english::graph::classes::Word;
use grammar::Tree;

/// The word of a literal of the pattern (a leaf that stands for no class and is no unknown word, such as the "the" of
/// `"the" N:h`), when node `n` is one.
pub(super) fn literal_of<'a>(tree: &Tree, n: usize, words: &'a [Word]) -> Option<&'a str> {
    let node = tree.nodes.get(n)?;
    let leaf = node.leaf.as_ref().filter(|l| l.lex.is_none() && !l.unknown)?;
    (node.label.is_none()).then(|| words[leaf.token].text.as_str())
}

/// A word that changes nothing of what is asked ("Who else buys hides?", "Have you lived here long?"): no recipe keeps it.
fn light(tree: &Tree, n: usize, words: &[Word]) -> bool {
    matches!(tree.nodes[n].sym.as_str(), "ADV" | "ADJ") && sole_token(tree, n).is_some_and(|t| light_word(&words[t].text))
}

/// The adverbs of degree and stance the legend has no place for: every reader of a clause drops them.
pub(in crate::english::graph) const LIGHT: [&str; 6] = ["just", "still", "also", "already", "honestly", "too"];

pub(super) fn light_word(word: &str) -> bool {
    matches!(word, "else" | "long" | "exactly" | "really")
}

/// The kids of the nodes the recipe walks through that it does not name, each with the node it is under. Named is what stands in a
/// bind, a require or an ignore, and (under the root only) a leaf that is no item of its own (the words of the pattern, the end
/// of the line).
pub(super) fn unnamed(r: &Recipe, tree: &Tree, words: &[Word]) -> Vec<(usize, usize)> {
    let (mut closed, mut named) = (vec![0usize], Vec::new());
    for path in r.paths() {
        for k in 1..=path.len() {
            let nodes = found(tree.capture(0, &steps(&path[..k])));
            if k < path.len() {
                closed.extend(nodes.iter().copied());
            }
            named.extend(nodes);
        }
    }
    closed.iter().flat_map(|&n| tree.nodes[n].kids.iter().map(move |&k| (n, k))).filter(|&(n, k)| {
        let label = tree.nodes[k].label.as_deref();
        let by_symbol = label.is_none() && r.ignore.iter().any(|i| *i == tree.nodes[k].sym);
        let is_named = named.contains(&k) || label.is_some_and(|l| r.ignore.iter().any(|i| i == l)) || by_symbol
            || (n == 0 && label.is_none() && tree.nodes[k].leaf.is_some() && matches!(tree.nodes[k].sym.as_str(), "END" | "PLEASE"))
            || literal_of(tree, k, words).is_some() || light(tree, k, words);
        !is_named
    })
    .collect()
}
