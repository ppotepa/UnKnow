//! Noun groups made of two (docs/lingua.md 22.24): what a mass is measured by ("a bowl of broth"), whose a thing is, said after it ("a
//! friend of yours"), what sets a thing apart from others of its kind ("the water from this well", "that man over there"), and "one"
//! in the place of a noun ("a small one").

use super::clause::Bound;
use super::{ent, group, things};
use crate::english::frames::VerbClass;
use crate::english::graph::classes::{has, marked, named_with_article, Word};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Node, NodeId, Role};

const ONES: [&str; 2] = ["one", "ones"];

/// The nodes of a group made of two, the last the thing itself, and its class; none for any other group. `at` is the number the first
/// node takes in the message.
pub(super) fn parted(said: &[Word], names: &mut Vec<String>, at: usize) -> Option<(Vec<Node>, Class)> {
    // "the Brantham house": the house of the family
    if named_with_article(said) && !said[2].cap {
        let owner = super::money::name(said.get(1..2)?, names)?;
        let concept = group::noun(&said[2].text)?.0;
        let of = Some(NodeId(u8::try_from(at).ok()?));
        return classed(vec![Node::En(owner), Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of, given: true })]);
    }
    if let Some(head) = pointed_at(said) {
        // "that over there": a thing one points to
        let nodes = match head {
            [only] if ent::points_back(only) => vec![Node::En(Ent::Unknown)],
            _ => things::thing(head, names, at)?,
        };
        return classed(nodes);
    }
    // "next to mine": the thing of one's own that the talk says
    if let Some(owner) = group::whose(said) {
        let of = Some(NodeId(u8::try_from(at).ok()?));
        return classed(vec![Node::En(owner), Node::En(Ent::Desc { concept: legend::concept("Thing")?, count: None, qualities: Vec::new(), of, given: true })]);
    }
    if let Some(one) = one_of_a_kind(said) {
        return Some((vec![Node::En(one)], Class::Thing));
    }
    let cut = said.iter().skip(1).position(|w| has(w, "PREP"))? + 1;
    let (head, rest) = (said.get(..cut)?, said.get(cut + 1..)?);
    let (measure, last) = (head.last().filter(|w| has(w, "MEASURE")), rest.last()?);
    if measure.is_some() && said[cut].text == "of" && !rest.first().is_some_and(|w| has(w, "DET") || has(w, "POSS")) {
        let mut nodes = things::thing(rest, names, at)?;
        let many = head.first().and_then(|w| match super::money::count(std::slice::from_ref(w)) {
            Some(Node::Nu { n, .. }) => u16::try_from(n).ok(),
            _ => None,
        });
        // "two bowls of broth" is so much broth
        if let (Some(Node::En(Ent::Desc { count, .. })), Some(n)) = (nodes.last_mut(), many) {
            *count = count.or(Some(n));
        }
        return classed(nodes);
    }
    let (thing, class) = group::described(head).or_else(|| ent::entity(head, names).and_then(|(ent, class)| Some((ent, class?))))?;
    let Ent::Desc { concept, count, qualities, of: None, given } = thing else { return None };
    if class == Class::Event {
        return None;
    }
    let mut nodes = match rest {
        [own] if marked(own, "PRON", "own") => vec![Node::En(group::whose(rest)?)],
        _ if last.text == "'s" => group::holder(rest.get(..rest.len() - 1)?, names, at)?,
        _ => things::thing(rest, names, at)?,
    };
    // a sum or a time is no place a thing is set apart by
    if !matches!(nodes.last()?, Node::En(held) if !matches!(held, Ent::Desc { concept, .. } if legend::get(*concept).is_some_and(|e| e.class == Class::Time))) {
        return None;
    }
    let of = NodeId(u8::try_from(at + nodes.len() - 1).ok()?);
    nodes.push(Node::En(Ent::Desc { concept, count, qualities, of: Some(of), given }));
    Some((nodes, class))
}

/// The way with one place: of two said one after the other ("in the room next to the kitchen") the second says which one the first is,
/// as "of" does. None for a way with no such two.
pub(super) fn one_place(way: &mut Bound, ents: &[Node]) -> Option<()> {
    of_whom(way, ents);
    let places: Vec<usize> = (0..way.roles.len()).filter(|&i| way.roles[i].0 == Role::Place).collect();
    let [first, second] = places[..] else { return None };
    let (whole, by) = (way.roles[first].1, way.roles[second].1);
    if !matches!(ents.get(usize::from(whole.0).checked_sub(1)?)?, Node::En(Ent::Desc { of: None, .. })) {
        return None;
    }
    way.at = Some((whole, by));
    way.roles.remove(second);
    Some(())
}

/// "Do not tell anyone in the town.": where one is who hears a thing said says which one it is, not where the thing is said.
fn of_whom(way: &mut Bound, ents: &[Node]) -> Option<()> {
    if way.class != Some(VerbClass::Communication) {
        return None;
    }
    let node = |id: NodeId| ents.get(usize::from(id.0).checked_sub(1)?);
    let who = way.roles.iter().find(|(r, _)| *r == Role::Recipient)?.1;
    let at = way.roles.iter().position(|(r, _)| *r == Role::Place)?;
    let place = way.roles[at].1;
    if !matches!(node(who)?, Node::En(Ent::Desc { of: None, .. })) || !matches!(node(place)?, Node::En(Ent::Desc { .. } | Ent::Name(_))) || place < who {
        return None;
    }
    way.at = Some((who, place));
    way.roles.remove(at);
    Some(())
}

fn classed(nodes: Vec<Node>) -> Option<(Vec<Node>, Class)> {
    let class = super::valency::class_of(nodes.last()?).unwrap_or(Class::Thing);
    Some((nodes, class))
}

/// The group without the words that point to where it stands: "that man" of "that man over there".
fn pointed_at(said: &[Word]) -> Option<&[Word]> {
    let (last, head) = said.split_last()?;
    if !has(last, "THERE") {
        return None;
    }
    let head = if head.last().is_some_and(|w| w.text == "over") { head.get(..head.len() - 1)? } else { head };
    (!head.is_empty()).then_some(head)
}

/// "Is the house the one with the red door?": "one" stands for the noun said before it in the clause, the nearest first.
pub(super) fn stand_for(said: &[Word], nodes: &mut [Node], mut before: impl Iterator<Item = NodeId>, ents: &[Node]) {
    let (Some(_), Some(Node::En(Ent::Desc { concept, .. }))) = (one_of_a_kind(said), nodes.last_mut()) else { return };
    let noun = |id: NodeId| match ents.get(usize::from(id.0).checked_sub(1)?)? {
        Node::En(Ent::Desc { concept, .. }) => legend::get(*concept).filter(|e| matches!(e.class, Class::Thing | Class::Place | Class::Animal)).map(|_| *concept),
        _ => None,
    };
    if let Some(same) = before.find_map(noun) {
        *concept = same;
    }
}

/// "a small one", "that one": a thing of a kind the talk says, with the qualities the line gives it.
fn one_of_a_kind(said: &[Word]) -> Option<Ent> {
    let (one, before) = said.split_last()?;
    let (det, middle) = before.split_first()?;
    if !ONES.contains(&one.text.as_str()) || !has(det, "DET") {
        return None;
    }
    let qualities = super::degree::before_noun(middle)?;
    Some(Ent::Desc { concept: legend::concept("Thing")?, count: None, qualities, of: None, given: ent::definite(&det.text) })
}
