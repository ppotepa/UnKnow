//! Agreement between two slots of a construction (`agree` lines): checked on the tree of a parse.

use crate::{Capture, Grammar, Parse, Token, Tree};

/// Added to `Parse::penalty` once for each agreement the parse's tree breaks.
pub const AGREEMENT_PENALTY: u32 = 2;

/// The listed features carried by the leaves under the nodes a path reaches. A literal or an unknown word
/// carries none.
fn carried(tree: &Tree, path: &[String], feats: u64, tokens: &[Token]) -> u64 {
    let steps: Vec<&str> = path.iter().map(String::as_str).collect();
    let nodes = match tree.capture(0, &steps) {
        Capture::Missing => Vec::new(),
        Capture::One(n) => vec![n],
        Capture::Many(ns) => ns,
    };
    nodes
        .into_iter()
        .flat_map(|n| tree.leaves(n))
        .filter_map(|n| tree.nodes[n].leaf.as_ref())
        .filter_map(|leaf| tokens.get(leaf.token)?.lex.get(leaf.lex?))
        .fold(0, |mask, lex| mask | (lex.feats & feats))
}

/// The agreements of the parse's construction that its tree breaks, in the order written (their indices in
/// `Construction::agreements`). Two slots agree when their readings share one listed feature, or either
/// carries none of them.
pub fn broken(g: &Grammar, p: &Parse, tokens: &[Token]) -> Vec<usize> {
    let Some(c) = g.constructions.get(p.construction) else {
        return Vec::new();
    };
    c.agreements
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            let left = carried(&p.tree, &a.left, a.feats, tokens);
            let right = carried(&p.tree, &a.right, a.feats, tokens);
            left != 0 && right != 0 && left & right == 0
        })
        .map(|(i, _)| i)
        .collect()
}
