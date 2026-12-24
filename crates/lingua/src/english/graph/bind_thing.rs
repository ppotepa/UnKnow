//! What a captured group of a clause stands for: the thing of a noun group, and the day so many days ago.

use super::{ent, group, money};
use crate::english::graph::classes::{marked, named_with_article, Word};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Node, NodeId};

/// The nodes a noun group stands for, the last the thing itself. A sum of coins is an amount. A group with "no"
/// denies the clause, which its row must say.
pub(super) fn thing(said: &[Word], names: &mut Vec<String>, at: usize) -> Option<Vec<Node>> {
    // "every day" is a habit, no day
    if said.first().is_some_and(|w| matches!(w.text.as_str(), "no" | "every" | "each")) {
        return None;
    }
    if let Some(sum) = money::coins(said) {
        return Some(vec![sum]);
    }
    // "Do you have one?", "Will you take five?": so many of what was spoken of, or so many coins, which the talk so far says
    if money::count(said).is_some() {
        return None;
    }
    // "we" are the speaker and those with them, as the older clause reader has it
    if matches!(said, [w] if marked(w, "PRON", "speaker") && !marked(w, "PRON", "own")) {
        return Some(vec![Node::En(Ent::Speaker)]);
    }
    // "the Brantham house": the house of the family
    if named_with_article(said) && !said[2].cap {
        let owner = money::name(&said[1..2], names)?;
        let of = Some(NodeId(u8::try_from(at).ok()?));
        return Some(vec![Node::En(owner), Node::En(Ent::Desc { concept: group::noun(&said[2].text)?.0, count: None, qualities: Vec::new(), of, given: true })]);
    }
    if let Some((mut held, _)) = ent::entity(said, names) {
        // "this morning" is the one of today
        if let (Ent::Desc { concept, count, .. }, Some("this")) = (&mut held, said.first().map(|w| w.text.as_str())) {
            if legend::get(*concept).is_some_and(|e| e.class == Class::Time) {
                *count = Some(1);
            }
        }
        return Some(vec![Node::En(held)]);
    }
    match said {
        [only] if ent::points_back(only) => Some(vec![Node::En(Ent::Unknown)]),
        _ => group::owned(said, names, at).map(|(nodes, _)| nodes),
    }
}

/// "two days ago", "a week ago": so many days before today.
pub(super) fn days_ago(said: &[Word]) -> Option<Ent> {
    let [number, unit, _] = said else { return None };
    let days = match legend::name_of(group::noun(&unit.text)?.0) {
        "Day" => 1,
        "Week" => 7,
        _ => return None,
    };
    let many = match money::count(std::slice::from_ref(number)) {
        Some(Node::Nu { n, .. }) => u16::try_from(n).ok()?,
        // "a week ago": the rule lets no other article stand there
        _ => 1,
    };
    Some(Ent::Desc { concept: legend::concept("Earlier")?, count: Some(many.checked_mul(days)?), qualities: Vec::new(), of: None, given: true })
}
