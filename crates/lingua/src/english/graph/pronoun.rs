//! The pronoun a construction could not give a thing for.

use super::classes::Word;
use crate::english::{Arg, Concept, Content, Det};
use crate::mcl::{legend, Ent, Message, Node, Role};

/// The pronoun of a line whose thing the talk does not give: the message has it as unknown, and the content says which word it
/// was, as the older reader does, so that it is asked for or filled from the talk. Only a line with one such word says which.
pub(super) fn point_back(c: &mut Content, words: &[Word], asks: bool) {
    // "I have his axe.": whose it is, by the one word of the line that says it
    let mut holders = words.iter().filter_map(|w| match w.text.as_str() {
        "his" => Some(0),
        "her" | "hers" => Some(1),
        "their" | "theirs" => Some(3),
        _ => None,
    });
    if let (Arg::Unknown, Some(k), None) = (&c.owner, holders.next(), holders.next()) {
        c.owner = Arg::Third(k);
    }
    let open = |x: &Arg| matches!(x, Arg::Unknown | Arg::None);
    // "Who works there?", "Can we go there?": the place spoken of, which is no place of its own in the message. "There is" is no
    // place at all.
    let there = words.iter().enumerate().any(|(i, w)| w.text == "there" && i > 0 && !words.get(i + 1).is_some_and(|n| matches!(n.text.as_str(), "is" | "are" | "was" | "were")));
    if there && open(&c.place) && !words.iter().any(|w| matches!(w.text.as_str(), "is" | "are" | "was" | "were" | "hello" | "hi" | "hey")) {
        c.place = Arg::Thing { concept: Concept::Place, det: Det::The, referent: None };
    }
    // "How far is it?": the place the distance is to
    let has = |x: &str| words.iter().any(|w| w.text == x);
    let far = has("far") || has("long") && has("take");
    if far && has("how") && c.pred == Concept::Be && c.quality.is_none() && open(&c.place) && (has("it") || has("that")) {
        (c.agent, c.thing) = (Arg::Thing { concept: Concept::Distance, det: Det::The, referent: None }, Arg::Asked);
        c.place = Arg::Third(2);
        return;
    }
    let third = |w: &Word| match w.text.as_str() {
        "him" | "he" => Some(0),
        "she" | "her" => Some(1),
        "it" => Some(2),
        "them" => Some(3),
        _ => None,
    };
    let mut said = words.iter().filter_map(third);
    let (Some(k), None) = (said.next(), said.next()) else { return };
    let has = |said: &[&str]| words.iter().any(|w| said.contains(&w.text.as_str()));
    // "How much is it?": the thing the question is of is the one spoken of
    if asks && has(&["it"]) && !has(&["thing"]) && c.thing == (Arg::Thing { concept: Concept::Thing, det: Det::The, referent: None }) {
        c.thing = Arg::Third(2);
        return;
    }
    let slots = if has(&["he", "she"]) && c.agent == Arg::Unknown {
        vec![&mut c.agent]
    } else if has(&["it"]) {
        vec![&mut c.agent, &mut c.thing, &mut c.patient]
    } else {
        vec![&mut c.thing, &mut c.patient]
    };
    let mut open: Vec<_> = slots.into_iter().filter(|a| **a == Arg::Unknown).collect();
    let [one] = open.as_mut_slice() else { return };
    **one = Arg::Third(k);
    // "him" and "her" are persons, and a person an event is done to is its patient ("Where can I find him?")
    if has(&["him", "her"]) && c.thing == Arg::Third(k) && c.patient == Arg::None {
        c.patient = std::mem::replace(&mut c.thing, Arg::None);
    }
}

/// "The smith lost his hammer.": what is "his", "her" or "their" after the verb is the doer's own, when the line names a doer
/// and the talk gives no one else.
pub(super) fn own_holder(m: &mut Message, after: &[String]) {
    if !after.iter().any(|w| matches!(w.to_lowercase().as_str(), "his" | "her" | "their")) {
        return;
    }
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return };
    let Some(doer) = roles.iter().find(|(r, _)| *r == Role::Agent).and_then(|(_, id)| m.nodes.get(usize::from(id.0))).cloned() else { return };
    let person = match &doer {
        Node::En(Ent::Name(_) | Ent::Person(_)) => true,
        Node::En(Ent::Desc { concept, .. }) => legend::get(*concept).is_some_and(|e| matches!(e.class, legend::Class::Person | legend::Class::Trade)),
        _ => false,
    };
    let held = m.nodes.iter().find_map(|n| match n {
        Node::En(Ent::Desc { of: Some(id), .. }) if m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown)) => Some(usize::from(id.0)),
        _ => None,
    });
    if let (true, Some(i)) = (person, held) {
        m.nodes[i] = doer;
    }
}
