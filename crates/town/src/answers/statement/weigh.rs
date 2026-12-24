//! A statement weighed through the door a typed question takes: the same line put as the yes-or-no question goes to the
//! resident's whole dispatch (`reply::dry_answer`: the self model, the goods, the town's facts, the people), on a copy of the
//! talk and with nothing done. What the answer says is then compared with what was stated, by the things both are about.
use lingua::mcl::{Concept, Ent, Message, Modality, Node, NodeId, Role, Tense};
use lingua::speech_plan::{Reading, SpeechPlan, Utterance};
use lingua::acts::Act;
use lingua::mcl::Act as MAct;

use super::{event, know, negative, Reaction, Told};
use crate::basis::Basis;
use know::context::Context;

/// What a clause is about, by what it names: the resident, the visitor, a kind of thing, a name, a world id.
#[derive(PartialEq, Eq, Clone, Debug)]
enum Key {
    Resident,
    Visitor,
    Kind(Concept),
    Name(String),
    Id(u8, u32),
}

/// The things the event of `m` is about; `told` is true for the visitor's words, where "you" is the resident.
fn matter(m: &Message, told: bool) -> Vec<Key> {
    let Some((roles, _)) = event(m) else { return Vec::new() };
    let mut out = Vec::new();
    let add = |id: NodeId, out: &mut Vec<Key>| {
        let mut at = Some(id);
        while let Some(id) = at.take() {
            match m.nodes.get(usize::from(id.0)) {
                Some(Node::En(e)) => match e {
                    Ent::Speaker => out.push(if told { Key::Visitor } else { Key::Resident }),
                    Ent::Addressee => out.push(if told { Key::Resident } else { Key::Visitor }),
                    Ent::Desc { concept, of, .. } => {
                        out.push(Key::Kind(*concept));
                        at = *of;
                    }
                    Ent::Kind(c) => out.push(Key::Kind(*c)),
                    Ent::Name(k) => out.extend(m.names.get(usize::from(*k)).cloned().map(Key::Name)),
                    Ent::Person(n) => out.push(Key::Id(0, *n)),
                    Ent::Place(n) => out.push(Key::Id(1, *n)),
                    Ent::Thing(n) => out.push(Key::Id(2, *n)),
                    Ent::Canon(n) => out.push(Key::Id(3, *n)),
                    Ent::Entry(n) => out.push(Key::Id(4, *n)),
                    Ent::Record(n) => out.push(Key::Id(5, u32::from(*n))),
                    Ent::Unknown | Ent::Asked => {}
                },
                _ => {}
            }
        }
    };
    for (role, id) in roles {
        if !matches!(role, Role::Time | Role::Until) {
            add(*id, &mut out);
        }
    }
    out
}

/// Whether the answer is about all that the statement is about.
fn same_matter(told: &Message, said: &Message) -> bool {
    let theirs = matter(told, true);
    let ours = matter(said, false);
    // What is stated about one of the two who talk is answered by an answer that need not say them again ("The cup costs 2 coins.").
    let things = |k: &&Key| !matches!(k, Key::Resident | Key::Visitor);
    let mut about = theirs.iter().filter(things).peekable();
    about.peek().is_some() && about.all(|k| ours.contains(k))
}

/// Whether the line describes a thing it names: more than the number marker of a plural.
pub(super) fn describes(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { qualities, .. }) if qualities.iter().any(|q| lingua::mcl::legend::name_of(*q) != "Plural")))
}

/// Whether the line says one has a thing that is no goods ("You have a nice place."): no stock answers it.
fn has_no_goods(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return false };
    lingua::concepts::from_mcl(*concept) == Some(lingua::concepts::Concept::Have)
        && roles.iter().filter(|(r, _)| *r == Role::Theme).any(|(_, id)| matches!(m.nodes.get(usize::from(id.0)),
            Some(Node::En(Ent::Desc { concept, .. })) if lingua::concepts::from_mcl(*concept).is_some_and(|c| crate::answers::fallback::GENERIC.contains(&c))))
}

/// The statement put to the resident's whole dispatch as the yes-or-no question, on a copy and with nothing done.
pub(super) fn put_as_question(t: &Told, r: &Reading, ctx: &Context) -> Option<(SpeechPlan, Basis)> {
    let asked = Reading { utt: Utterance { act: Act::AskIf, ..r.utt.clone() }, ..r.clone() };
    // The line as analysed, with the question in the place of the statement.
    let mut heard = t.heard.clone();
    for part in heard.seq.messages.iter_mut().filter(|part| part.reading.as_ref() == Some(r)) {
        part.reading = Some(asked.clone());
    }
    for reading in heard.readings.iter_mut().chain(heard.sentences.iter_mut()).chain(heard.alternatives.iter_mut()).filter(|x| *x == r) {
        *reading = asked.clone();
    }
    crate::reply::dry_answer(t.me, &heard, &asked, t.whole, ctx, t.g, t.now, t.bias, t.tr)
}

/// The reaction the dispatch's answer to the statement's question form gives: a denial of what was stated is the reply (the
/// correction); an affirmation is "I know." for the town and the world, the answer itself for a remark about the listener;
/// anything else leaves the statement to the later reactions.
pub(super) fn through_dispatch(t: &Told, r: &Reading, stated: &Message, ctx: &Context) -> Option<Reaction> {
    let (_, attrs) = event(stated)?;
    let present = attrs.tense.is_none_or(|(tense, _)| tense == Tense::Now) && attrs.modality == Modality::None;
    let open = stated.nodes.iter().any(|n| matches!(n, Node::En(Ent::Unknown | Ent::Asked | Ent::Speaker)));
    if !present || open {
        return None;
    }
    // A remark that describes (a nice place) values; it is not a claim of the kind a question settles. The number marker
    // of a plural is no description.
    if describes(stated) || has_no_goods(stated) {
        return None;
    }
    let about_listener = stated.nodes.iter().any(|n| matches!(n, Node::En(Ent::Addressee)));
    if negative(stated) || r.utt.act != Act::Assert {
        return None;
    }
    let (plan, basis) = put_as_question(t, r, ctx)?;
    // A bare "yes" to the question form: the listener holds what was said of them as true.
    if about_listener && plan.utt.act == Act::Accept && plan.utt.content.is_none() {
        return Some(Reaction { plans: vec![super::know(t.reg)], basis, words: None });
    }
    if !matches!(plan.utt.act, Act::Assert | Act::Refuse) {
        return None;
    }
    // A refusal of the very thing stated ("I don't sell the cup." to "You sell cups.") denies it.
    let stated_concept = match stated.nodes.first() {
        Some(Node::Ev { concept, .. }) => Some(*concept),
        _ => None,
    };
    if plan.utt.act == Act::Refuse && plan.utt.content.as_ref().is_some_and(|c| Some(c.pred.mcl()) == stated_concept) {
        return Some(Reaction { plans: vec![plan], basis, words: None });
    }
    let (said, _) = crate::speech::default_tongue().said(&plan);
    // An answer that says the resident does not know affirms nothing of the line.
    if !matches!(said.act, MAct::Assert | MAct::Refuse) || said.certainty == lingua::mcl::Certainty::DontKnow || !same_matter(stated, &said) {
        return None;
    }
    match super::otherwise(stated, &said) {
        Some(true) => return Some(Reaction { plans: vec![plan], basis, words: None }),
        Some(false) => return None,
        None => {}
    }
    // A refusal of the thing stated ('I don't sell the cup.') denies it as a negated record does.
    let denies = negative(&said) || said.act == MAct::Refuse;
    // What agrees: the record said back where the answer is of the same kind of event ("I am a shopkeeper."), else "I know.".
    let same_kind = matches!((stated.nodes.first(), said.nodes.first()), (Some(Node::Ev { concept: a, .. }), Some(Node::Ev { concept: b, .. })) if a == b);
    let plans = if denies || (about_listener && same_kind) { vec![plan] } else { vec![know(t.reg)] };
    Some(Reaction { plans, basis, words: None })
}
