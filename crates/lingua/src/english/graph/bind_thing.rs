//! What a captured group of a clause stands for: the thing of a noun group, and the day so many days ago.

use super::{ent, group, money};
use crate::english::entry;
use crate::english::graph::classes::{has, is_site, marked, Word};
use crate::english::morph::Cat;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Node, NodeId};

const AMOUNTS: [&str; 3] = word_list!(GROUP_AMOUNTS);
const CLOSERS: [&str; 1] = word_list!(GROUP_CLOSERS);
const ONE_OF: [&str; 1] = word_list!(GROUP_ONE_OF);
const RECIPROCAL: [&str; 1] = word_list!(GROUP_RECIPROCAL);
pub(super) const OTHERS: [&str; 1] = word_list!(GROUP_OTHERS);
const CAUSE_OF: [&str; 1] = word_list!(ADJUNCT_CAUSE);
const FROM: [&str; 1] = word_list!(ADJUNCT_FROM);
const NEAR: [&str; 3] = word_list!(ADJUNCT_NEAR);
pub(super) const COMPANY: [&str; 1] = word_list!(ADJUNCT_COMPANY);
const MANNER: [&str; 2] = word_list!(ADJUNCT_MANNER);

/// The nodes a noun group stands for, the last the thing itself. A sum of coins is an amount. A group with "no"
/// denies the clause, which its row must say.
pub(super) fn thing(said: &[Word], names: &mut Vec<String>, at: usize) -> Option<Vec<Node>> {
    // "Are people good to each other?": one another, whom the talk says
    if opens(said, &RECIPROCAL) == Some(said.len()) {
        return Some(vec![Node::En(Ent::Unknown)]);
    }
    // "one of the wheels": one of its kind
    if let Some([the, rest @ ..]) = opens(said, &ONE_OF).and_then(|n| said.get(n..)) {
        if has(the, "DET") {
            let (concept, _) = group::noun(&rest.last()?.text)?;
            return Some(vec![Node::En(Ent::Desc { concept, count: Some(1), qualities: Vec::new(), of: None, given: false })]);
        }
    }
    let said = amount_dropped(said);
    // "every day" is a habit, no day
    if said.first().is_some_and(|w| matches!(w.text.as_str(), "no" | "every" | "each")) {
        return None;
    }
    // "the Drayley house garden": a thing of the place called so
    if let Some((last, site)) = said.split_last().filter(|(last, site)| has(last, "N") && !has(last, "SITEHEAD") && is_site(site)) {
        let mut nodes = thing(site, names, at)?;
        let of = NodeId(u8::try_from(at + nodes.len() - 1).ok()?);
        return match group::described(std::slice::from_ref(last))?.0 {
            Ent::Desc { concept, qualities, .. } => {
                nodes.push(Node::En(Ent::Desc { concept, count: None, qualities, of: Some(of), given: true }));
                Some(nodes)
            }
            held => Some(vec![Node::En(held)]),
        };
    }
    // "from here": a place the talk knows
    if matches!(said, [w] if has(w, "THERE")) {
        return Some(vec![Node::En(Ent::Unknown)]);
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

/// The group without the words that only say how much of it ("a lot of things", "many people", "much flour"), for which the
/// message has no place, and without a closing "else" ("anything else").
pub(super) fn amount_dropped(said: &[Word]) -> &[Word] {
    let lead = opens(said, &AMOUNTS).or_else(|| said.first().filter(|w| has(w, "QUANT")).map(|_| 1));
    let said = match lead {
        Some(n) if n < said.len() => said.get(n..).unwrap_or(said),
        _ => said,
    };
    match said {
        [head @ .., last] if CLOSERS.contains(&last.text.as_str()) && !head.is_empty() => head,
        _ => said,
    }
}

/// The preposition of "out of the inn": from within, or the two words of a verb of its own ("run out of bread", valency::ways).
pub(super) const OUT_OF: &str = "out of";

/// The preposition a phrase opens with, and how many words it takes: one of more than one word is the one it says ("next to" is "near").
pub(super) fn preposition(said: &[Word]) -> Option<(&str, usize)> {
    let whole = [(&CAUSE_OF[..], "because of"), (&FROM[..], OUT_OF), (&NEAR[..], "near")];
    whole.into_iter().find_map(|(list, says)| Some((says, opens(said, list)?))).or_else(|| Some((said.first()?.text.as_str(), 1)))
}

/// How many words of the group the first wording of the list that opens it takes.
pub(super) fn opens(said: &[Word], list: &[&str]) -> Option<usize> {
    list.iter().find_map(|wording| {
        let n = wording.split(' ').count();
        (said.len() >= n && wording.split(' ').zip(said).all(|(a, b)| a == b.text)).then_some(n)
    })
}

/// "with care", "with pleasure", "with joy": a bare word for how a deed is done, which names no tool.
pub(super) fn how_done(said: &[Word]) -> bool {
    let [w] = said else { return false };
    let felt = |c| legend::get(c).is_some_and(|e| e.class == Class::Feeling);
    MANNER.contains(&w.text.as_str()) || entry::entries_for(&w.text).filter(|e| e.cat == Cat::Noun).filter_map(|e| e.concept).any(felt)
}

/// "by hand", "by boat": a bare noun after "by" says the way a deed is done; a person, a time or a place is none.
pub(super) fn way_done(said: &[Word]) -> bool {
    let [by, way] = said else { return false };
    by.text == "by" && has(way, "N") && !way.cap && group::noun(&way.text).and_then(|(c, _)| legend::get(c)).is_none_or(|e| !matches!(e.class, Class::Person | Class::Trade | Class::Animal | Class::Time | Class::Place))
}

/// "last week", "last night": a time gone by that a noun of time and "last" name together.
pub(super) fn days_named(said: &[Word]) -> Option<Ent> {
    let [which, unit] = said else { return None };
    if which.text != "last" {
        return None;
    }
    let concept = match legend::name_of(group::noun(&unit.text)?.0) {
        // the night of yesterday
        "Night" | "Evening" | "Morning" => "Yesterday",
        "Week" | "Month" | "Year" | "Winter" | "Spring" | "Summer" | "Autumn" => "Earlier",
        _ => return None,
    };
    Some(Ent::Desc { concept: legend::concept(concept)?, count: None, qualities: Vec::new(), of: None, given: false })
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
