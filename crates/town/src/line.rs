//! A line the town said itself, read through its own message (6L5, 3S5): `lingua::say::Say`
//! makes the line's MCL message and the older `Content` from one description, so a site that asks
//! what the town said reads the message; the content answers only when the plan has no message
//! (an adapter made it) or the message has a shape these helpers do not read the same way
//! (an infinitive, a held modality, an operator over clauses, a name clause, a thing counted by its
//! description). Plans read from a heard line are not own lines: they keep reading the content.

use lingua::concepts::Concept;
use lingua::say::Arg;
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{Attrs, Concept as MclConcept, Ent, Message, Modality, Node, NodeId, Op, Role};

/// The message of a plan that carries one of its own.
pub fn message(p: &SpeechPlan) -> Option<&Message> {
    p.utt.content.as_ref()?.frame.as_ref()?.message.as_deref()
}

/// The event the line says, plainly: the root event, or the effect of a "because", with no modality;
/// none for any other shape, and for a name clause ("my name is Ilka" is a `Have` in MCL).
fn plain(m: &Message) -> Option<(MclConcept, &[(Role, NodeId)], &Attrs)> {
    let mut at = m.nodes.first()?;
    if let Node::Op { op: Op::Because, args } = at {
        at = m.nodes.get(usize::from(args.first()?.0))?;
    }
    let Node::Ev { concept, roles, attrs } = at else { return None };
    if attrs.modality != Modality::None {
        return None;
    }
    let name = Concept::Name.mcl();
    let names = roles.iter().any(|(_, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Name(_))) => true,
        Some(Node::En(Ent::Desc { concept, .. })) => *concept == name,
        _ => false,
    });
    if *concept == Concept::Have.mcl() && names {
        return None;
    }
    Some((*concept, roles, attrs))
}

/// The node of a role of the plain event.
fn role_node<'a>(m: &'a Message, roles: &[(Role, NodeId)], role: Role) -> Option<&'a Node> {
    roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

/// Whether the event the line says is one of these concepts.
pub fn has_pred(p: &SpeechPlan, any: &[Concept]) -> bool {
    match message(p).and_then(plain) {
        Some((concept, _, _)) => any.iter().any(|c| c.mcl() == concept),
        None => p.utt.content.as_ref().is_some_and(|c| any.contains(&c.pred)),
    }
}

/// Whether the line says no.
pub fn negated(p: &SpeechPlan) -> bool {
    match message(p).and_then(plain) {
        Some((_, _, attrs)) => attrs.negative,
        None => p.utt.content.as_ref().is_some_and(|c| c.neg),
    }
}

/// How many the line counts, one when it says no number: a plain number of the amount role; a thing
/// counted by its description is read from the content.
pub fn qty_or_one(p: &SpeechPlan) -> u32 {
    if let Some((_, roles, _)) = message(p).and_then(plain) {
        let m = message(p).expect("a message");
        match role_node(m, roles, Role::Amount) {
            Some(Node::Nu { n, coins: false }) => return *n,
            None if !matches!(role_node(m, roles, Role::Theme), Some(Node::En(Ent::Desc { count: Some(_), .. }))) => return 1,
            _ => {}
        }
    }
    p.utt.content.as_ref().and_then(|c| c.qty).unwrap_or(1)
}

/// The concept of the thing the line speaks of (the theme or the topic of the event: not for `Be` and
/// `Cost`, which put the thing in the quality), when the content says a thing there.
pub fn thing_concept(p: &SpeechPlan) -> Option<Concept> {
    if let (Some(m), Some((concept, roles, _))) = (message(p), message(p).and_then(plain)) {
        let held_apart = concept == Concept::Be.mcl() || concept == Concept::Cost.mcl();
        let node = role_node(m, roles, Role::Theme).or_else(|| role_node(m, roles, Role::Topic));
        match node {
            Some(Node::En(Ent::Desc { concept, count: None, .. })) if !held_apart => {
                if let Some(e) = lingua::concepts::from_mcl(*concept) {
                    return Some(e);
                }
            }
            None if !held_apart && roles.iter().all(|(r, _)| !matches!(r, Role::Quality)) => return None,
            _ => {}
        }
    }
    match p.utt.content.as_ref()?.thing {
        Arg::Thing { concept, .. } => Some(concept),
        _ => None,
    }
}

/// Whether the thing the line speaks of is of this concept.
pub fn thing_is(p: &SpeechPlan, c: Concept) -> bool {
    thing_concept(p) == Some(c)
}

/// Whether the line puts the addressee in the agent's place ("Do you want ...?").
pub fn agent_is_addressee(p: &SpeechPlan) -> bool {
    if let Some((concept, roles, _)) = message(p).and_then(plain) {
        let m = message(p).expect("a message");
        let be = concept == Concept::Be.mcl() || concept == Concept::Cost.mcl();
        if !be {
            return matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Addressee)));
        }
    }
    p.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Addressee)
}

/// Whether the line carries its own message, or says no clause.
pub fn is_native(p: &SpeechPlan) -> bool {
    p.utt.content.is_none() || message(p).is_some()
}
