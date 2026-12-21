//! What a line left unsaid and the notation of meaning always says (docs/lingua.md 22.22, the oracle of lane W6-S8).
//!
//! A reading gives the clause's own words; the meaning has a time, an aspect and a certainty that the words only
//! imply: a clause with no tense in a statement is said now, in a promise it is to come; a state (a verb of the
//! class `Stative`, `Possession` or `Cognition` in the valency) is said as a state; the second clause of a
//! joined or timed pair is in the tense of the first, and what is wished for is to come; and a question is asked by someone who does not know the
//! answer. The same entity written twice for the speaker or the addressee is one node.

use crate::english::lexicon::{self, Form};
use crate::english::frames::{valency, VerbClass};
use crate::english::adapt::from_legend;
use crate::mcl::{legend, Act, Aspect, Attrs, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};

/// Whether a concept is a state of the one who has it: the valency of its verb says so.
fn is_state(c: Concept) -> bool {
    let Some(e) = from_legend(c).filter(|e| e.is_verb()) else { return false };
    valency(lexicon::verb_word(e, Form::Base)).is_some_and(|v| matches!(v.class, VerbClass::Stative | VerbClass::Possession | VerbClass::Cognition))
}

/// The tense a clause with none takes from the act it is said in.
fn tense_of_act(act: Act) -> Option<Tense> {
    match act {
        Act::Assert | Act::Report | Act::AskIf | Act::AskWh => Some(Tense::Now),
        Act::Promise | Act::Offer => Some(Tense::Future),
        _ => None,
    }
}

thread_local! {
    static IMPLIED: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

/// The switch of this thread (on by default, so the recipes and the older route through `speech::heard` give a question
/// the same canonical certainty `DontKnow` with `t:now a:state`; a test or lab that compares with the older reading turns it
/// off explicitly): with it on, a
/// heard line carries what it implies (this module), the reader keeps the past of a verb that asks for its subject
/// and an event that lacks a part it needs gets an unknown one in place of an empty `Nx`.
pub fn set_implied(on: bool) {
    IMPLIED.with(|f| f.set(on));
}

/// Whether [`set_implied`] is on.
pub fn implied() -> bool {
    IMPLIED.with(|f| f.get())
}

/// The message with what the line implies written out; the message itself when the switch is off or that would not be valid.
pub fn fill(m: Message) -> Message {
    if !implied() {
        return m;
    }
    let mut out = m.clone();
    if matches!(out.act, Act::AskIf | Act::AskWh) && out.certainty == Certainty::Sure {
        out.certainty = Certainty::DontKnow;
    }
    let default = tense_of_act(out.act);
    // the tense a joined or timed pair shares: that of its first clause that has one
    let shared: Vec<(usize, Tense)> = m
        .nodes
        .iter()
        .filter_map(|n| match n {
            Node::Op { op: Op::And | Op::Or | Op::Before | Op::After | Op::While | Op::Because | Op::Although | Op::Result, args } => Some(args),
            _ => None,
        })
        .flat_map(|args| {
            let tense = args.iter().find_map(|a| match m.nodes.get(a.0 as usize) {
                Some(Node::Ev { attrs, .. }) => attrs.tense.map(|t| t.0),
                _ => None,
            });
            args.iter().filter_map(move |a| tense.map(|t| (a.0 as usize, t)))
        })
        .chain(m.nodes.iter().filter_map(|n| match n {
            // what is wished for is still to come
            Node::Op { op: Op::Wants | Op::Wishes, args: a } if a.len() == 2 => Some((a[1].0 as usize, Tense::Future)),
            _ => None,
        }))
        .collect();
    for (i, node) in out.nodes.iter_mut().enumerate() {
        let Node::Ev { concept, attrs, .. } = node else { continue };
        if attrs.tense.is_some() || attrs.modality != Modality::None {
            continue;
        }
        let from_sibling = shared.iter().find(|(at, _)| *at == i).map(|(_, t)| *t);
        let Some(tense) = from_sibling.or(default) else { continue };
        let aspect = attrs.aspect.or((tense == Tense::Now && is_state(*concept)).then_some(Aspect::State));
        *attrs = Attrs { tense: Some((tense, None)), aspect, ..*attrs };
    }
    let out = one_node_for_the_talkers(out);
    if out.validate().is_ok() { out.canonical() } else { m }
}

/// The speaker, and the addressee, are each one node however many times the line names them; a node that nothing
/// refers to any longer is dropped.
fn one_node_for_the_talkers(m: Message) -> Message {
    let first_of = |e: &Ent| m.nodes.iter().position(|n| matches!(n, Node::En(x) if x == e));
    let keep = |i: usize| -> usize {
        match &m.nodes[i] {
            Node::En(e @ (Ent::Speaker | Ent::Addressee)) => first_of(e).unwrap_or(i),
            _ => i,
        }
    };
    let map: Vec<usize> = (0..m.nodes.len()).map(keep).collect();
    if map.iter().enumerate().all(|(i, k)| i == *k) {
        return m;
    }
    // the nodes that stay: each is its own representative (the root always stays)
    let kept: Vec<usize> = (0..m.nodes.len()).filter(|i| map[*i] == *i).collect();
    let to = |id: &NodeId| NodeId(kept.iter().position(|k| *k == map[id.0 as usize]).unwrap_or(0) as u8);
    let nodes = kept
        .iter()
        .map(|i| match &m.nodes[*i] {
            Node::Ev { concept, roles, attrs } => Node::Ev { concept: *concept, roles: roles.iter().map(|(r, id)| (*r, to(id))).collect(), attrs: *attrs },
            Node::Op { op, args } => Node::Op { op: *op, args: args.iter().map(to).collect() },
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => {
                Node::En(Ent::Desc { concept: *concept, count: *count, qualities: qualities.clone(), of: of.as_ref().map(to), given: *given })
            }
            other => other.clone(),
        })
        .collect();
    Message { nodes, ..m }
}

/// A wish written as the event `Want` whose topic is an event ("Do you want me to buy bread?") is the operator
/// `Wants` of the holder and the wished event, the form the readers give and the composer says. Any other message,
/// and a negated wish, stays as it is.
pub fn wish_as_operator(m: &Message) -> Message {
    let want = legend::concept("Want");
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return m.clone() };
    if Some(*concept) != want || attrs.negative || attrs.modality != Modality::None {
        return m.clone();
    }
    let part = |role| roles.iter().find(|(r, _)| *r == role).map(|(_, id)| *id);
    let (Some(holder), Some(wished)) = (part(Role::Agent), part(Role::Topic)) else { return m.clone() };
    if roles.len() != 2 || !matches!(m.nodes.get(wished.0 as usize), Some(Node::Ev { .. })) {
        return m.clone();
    }
    let mut out = m.clone();
    out.nodes[0] = Node::Op { op: Op::Wants, args: vec![holder, wished] };
    if out.validate().is_ok() { out.canonical() } else { m.clone() }
}
