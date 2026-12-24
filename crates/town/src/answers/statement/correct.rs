//! A statement that gives the one filler of a relation that holds one ("Alta is a baker.", "The mayor is Kana.") is put to the
//! query with that filler asked for. A record that fills the same relation with another filler of the same kind is the
//! correction, said as the record. The kinds are the legend's classes (a trade), the definiteness of the statement (the
//! mayor) and the world's names; no word or concept is named here.
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act as MAct, Certainty, Ent, Message, Node, NodeId};

use super::super::query::{self, Query};
use super::{event, Reaction, Told};

/// A trade said of someone ("a baker"): a description of the legend's class Trade that is not a given one.
fn is_trade(m: &Message, id: NodeId) -> bool {
    matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, given: false, .. })) if legend::get(*concept).is_some_and(|e| e.class == Class::Trade))
}

/// An office said as the one there is ("the mayor"): a given description of the class Trade or Person.
fn is_office(m: &Message, id: NodeId) -> bool {
    matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, given: true, .. })) if legend::get(*concept).is_some_and(|e| matches!(e.class, Class::Trade | Class::Person)))
}

/// The name of whoever a node says, as the world writes it.
fn who(t: &Told, m: &Message, id: NodeId) -> Option<String> {
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Name(k)) => m.names.get(usize::from(*k)).cloned(),
        Node::En(Ent::Person(p)) => t.g.sim.world().people.get(*p as usize).map(|x| x.name.clone()),
        _ => None,
    }
}

/// Whether two names are the same person's: the same given name.
fn same_given(a: &str, b: &str) -> bool {
    a.split(' ').next() == b.split(' ').next()
}

/// What a node holds, to tell one filler from another: a trade by its concept, a person by name.
enum Filler {
    Trade(lingua::mcl::Concept),
    Who(String),
}

fn filler(t: &Told, m: &Message, id: NodeId) -> Option<Filler> {
    match m.nodes.get(usize::from(id.0))? {
        Node::En(Ent::Desc { concept, .. }) if legend::get(*concept).is_some_and(|e| e.class == Class::Trade) => Some(Filler::Trade(*concept)),
        _ => who(t, m, id).map(Filler::Who),
    }
}

fn differs(a: &Filler, b: &Filler) -> bool {
    match (a, b) {
        (Filler::Trade(x), Filler::Trade(y)) => x != y,
        (Filler::Who(x), Filler::Who(y)) => !same_given(x, y),
        _ => false,
    }
}

/// The correction a record gives to a statement that fills a relation of one filler wrongly.
pub(super) fn correction(t: &Told, stated: &Message) -> Option<Reaction> {
    let (roles, attrs) = event(stated)?;
    let concept = match stated.nodes.first() {
        Some(Node::Ev { concept, .. }) => *concept,
        _ => return None,
    };
    if attrs.negative || attrs.tense.is_some_and(|(tense, _)| tense != lingua::mcl::Tense::Now) || attrs.modality != lingua::mcl::Modality::None {
        return None;
    }
    let q = Query { me: t.me, asker: t.asker, now: t.now, g: t.g, tr: t.tr };
    for (role, id) in roles {
        // The filler asked for: the trade of a named one, or the name of the one who holds a given office.
        let others = roles.iter().filter(|(_, o)| o != id).map(|(_, o)| *o);
        let asks = if is_trade(stated, *id) {
            others.clone().all(|o| matches!(stated.nodes.get(usize::from(o.0)), Some(Node::En(Ent::Name(_) | Ent::Person(_)))))
        } else {
            who(t, stated, *id).is_some() && others.clone().any(|o| is_office(stated, o))
        };
        if !asks {
            continue;
        }
        let mine = filler(t, stated, *id)?;
        let mut question = stated.clone();
        question.act = MAct::AskWh;
        question.certainty = Certainty::DontKnow;
        question.nodes[usize::from(id.0)] = Node::En(Ent::Asked);
        // A name the world gives to one person only stands for that person, as the query knows them.
        for node in &mut question.nodes {
            if let Node::En(Ent::Name(k)) = node {
                let said = stated.names.get(usize::from(*k)).cloned().unwrap_or_default();
                let mut same = t.g.sim.world().people.iter().filter(|p| same_given(&p.name, &said));
                if let (Some(only), None) = (same.next(), same.next()) {
                    *node = Node::En(Ent::Person(only.id.0));
                }
            }
        }
        if question.validate().is_err() {
            continue;
        }
        for found in query::ask(&q, &question) {
                let Some((roles2, _)) = event(&found.message) else { continue };
            let same_event = matches!(found.message.nodes.first(), Some(Node::Ev { concept: c, .. }) if *c == concept);
            let theirs = roles2.iter().find(|(r, _)| r == role).and_then(|(_, o)| filler(t, &found.message, *o));
            if same_event && theirs.is_some_and(|theirs| differs(&mine, &theirs)) {
                let plan = query::said_unasked(&q, &found, t.reg)?;
                return Some(Reaction { plans: vec![plan], basis: found.basis, words: None });
            }
        }
    }
    None
}
