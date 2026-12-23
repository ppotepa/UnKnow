//! What the tables of the package say over a recipe: a preposition of an `attach` line names the role of its phrase, and
//! a participle that is also an adjective is a state when nobody is said to do it.

use super::super::analyze::{generic_reading, Generic};
use super::super::families::Kind;
use super::classes::Word;
use grammar::Tree;
use crate::mcl::{self, Ent, Message, Node, Role};

/// The kind of what fills a role, as the older reader names the kind of a preposition's child.
fn kind_of(node: &Node) -> Option<Kind> {
    use mcl::legend::Class;
    match node {
        Node::En(Ent::Name(_) | Ent::Person(_) | Ent::Speaker | Ent::Addressee) => Some(Kind::Person),
        Node::En(Ent::Desc { concept, .. }) if mcl::legend::name_of(*concept) == "Coin" => Some(Kind::Money),
        Node::En(Ent::Desc { concept, .. }) => match mcl::legend::get(*concept)?.class {
            Class::Animal => Some(Kind::Animal),
            Class::Place => Some(Kind::Place),
            Class::Thing | Class::Material => Some(Kind::Goods),
            _ => None,
        },
        _ => None,
    }
}

/// The place of the root deed, taken by the role the table of families gives its preposition and kind, when the table
/// names another role that nothing holds yet.
pub(super) fn attached(m: Message, words: &[Word]) -> Message {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return m };
    let places: Vec<usize> = (0..roles.len()).filter(|i| roles[*i].0 == Role::Place).collect();
    let [at] = places[..] else { return m };
    let Some(kind) = m.nodes.get(usize::from(roles[at].1 .0)).and_then(kind_of) else { return m };
    let Some(prep) = words.iter().rev().find(|w| w.cls.iter().any(|c| c.class == "PREP")) else { return m };
    let table = super::super::attach::table();
    let Generic::Role(role) = generic_reading(table, table.view_of_concept(*concept), &prep.text, Some(kind)) else { return m };
    if role == Role::Place || roles.iter().any(|(r, _)| *r == role) {
        return m;
    }
    let mut out = m.clone();
    if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
        roles[at].0 = role;
    }
    let out = out.canonical();
    if out.validate().is_ok() { out } else { m }
}

/// "The shop is shut.": a passive construction whose participle the lexicon also has as an adjective, with no doer said.
/// The line says a state, so the passive is not its reading.
pub(super) fn states_rather_than_is_done(construction: &str, tree: &Tree, words: &[Word]) -> bool {
    construction.starts_with("passive")
        && !words.iter().any(|w| w.text == "by")
        && tree.kid(0, "L").and_then(|n| super::meaning::token_of(tree, n)).is_some_and(|t| words[t].cls.iter().any(|c| c.class == "ADJ"))
}

/// What the line says over the message a recipe or a clause gave: the attach lines of the package, and "best", which the
/// lemma reads as plain "good".
pub(super) fn tidied(m: Message, words: &[Word]) -> Message {
    let mut m = attached(m, words);
    let best = crate::english::Quality::Best.mcl();
    let good = crate::english::Quality::Good.mcl();
    if let (Some(best), Some(good), true) = (best, good, words.iter().any(|w| w.text == "best")) {
        for node in &mut m.nodes {
            if let Node::En(Ent::Desc { concept, qualities, .. }) = node {
                if *concept == good {
                    *concept = best;
                }
                for q in qualities.iter_mut().filter(|q| **q == good) {
                    *q = best;
                }
            }
        }
    }
    m
}
