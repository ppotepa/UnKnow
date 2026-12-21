//! Agreement between two slots of a construction (`agree` lines): checked on the tree of a parse.

use crate::{Grammar, Parse, Token, Tree};

/// Added to `Parse::penalty` once for each agreement the parse's tree breaks.
pub const AGREEMENT_PENALTY: u32 = 2;

/// The listed features carried by the leaves a side reaches. A node that is not a leaf, a literal and an unknown
/// word carry none.
fn carried(tree: &Tree, nodes: Vec<usize>, feats: u64, tokens: &[Token]) -> u64 {
    nodes
        .into_iter()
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
            let left = carried(&p.tree, a.left_nodes(&p.tree), a.feats, tokens);
            let right = carried(&p.tree, a.right_nodes(&p.tree), a.feats, tokens);
            left != 0 && right != 0 && left & right == 0
        })
        .map(|(i, _)| i)
        .collect()
}
