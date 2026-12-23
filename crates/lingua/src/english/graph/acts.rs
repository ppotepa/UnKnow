//! The act of a clause by what it says: a favour asked, a deed promised, offered or put forward; and who a question or a name
//! is about.

use crate::mcl::{self, Message, Node};

/// The message with its event as the plain deed asked for: the modal of "Can I buy bread?" is carried by the request itself.
pub(super) fn without_modal(m: &Message) -> Message {
    let mut out = m.clone();
    if let Some(Node::Ev { attrs, .. }) = out.nodes.first_mut() {
        attrs.modality = mcl::Modality::None;
        attrs.tense = None;
    }
    out.canonical()
}

/// Whether an event is a favour for the speaker: the addressee does it, or the speaker does it and the addressee takes no
/// part in it ("Can I help you?" is an offer, not a request); a negated or an ongoing event asks for no favour.
pub(super) fn asks_a_favour(m: &Message) -> bool {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return false };
    if attrs.negative || attrs.aspect.is_some() || roles.len() < 2 {
        return false;
    }
    let at = |id: &mcl::NodeId| m.nodes.get(usize::from(id.0));
    let Some(agent) = roles.iter().find(|(r, _)| *r == mcl::Role::Agent).and_then(|(_, id)| at(id)) else { return false };
    match agent {
        Node::En(mcl::Ent::Addressee) => true,
        Node::En(mcl::Ent::Speaker) => !roles.iter().any(|(_, id)| matches!(at(id), Some(Node::En(mcl::Ent::Addressee)))),
        _ => false,
    }
}

/// The act of a deed taken up, where a sale to the addressee is offered to them ("I will sell you flour.").
pub(super) fn offered(act: mcl::Act, m: &Message) -> mcl::Act {
    let sells = matches!(m.nodes.first(), Some(Node::Ev { concept, .. }) if mcl::legend::name_of(*concept) == "Sell");
    if sells && act == mcl::Act::Promise { mcl::Act::Offer } else { act }
}

/// The promise of a deed of the speaker's own that no request or trade holds: "I will take it.", "I will go to the mill.",
/// "I will be there.".
pub(super) fn promised(m: &Message) -> Option<mcl::Act> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let name = mcl::legend::name_of(*concept);
    let place = roles.iter().any(|(r, _)| *r == mcl::Role::Place);
    let deed = matches!(name, "Take" | "Do" | "Go" | "Come" | "Aid" | "Stay" | "Wait" | "Return") || (name == "Be" && place);
    let plain = !attrs.negative && attrs.aspect.is_none() && attrs.modality == mcl::Modality::None;
    let later = attrs.tense.is_some_and(|t| t.0 == mcl::Tense::Future);
    let own = roles.iter().find(|(r, _)| matches!(r, mcl::Role::Agent | mcl::Role::Theme)).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    (deed && plain && later && matches!(own, Some(Node::En(mcl::Ent::Speaker)))).then_some(mcl::Act::Promise)
}

/// "Who is Bran?", "What is a wolf?", "What is your problem?": the question is what the one named, or the kind named, is; the asked thing is what is
/// said of it.
pub(super) fn about_the_named(m: Message) -> Message {
    let at = |r: mcl::Role| match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().position(|(x, _)| *x == r),
        _ => None,
    };
    let (Some(t), Some(q)) = (at(mcl::Role::Theme), at(mcl::Role::Quality)) else { return m };
    let mut out = m.clone();
    let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() else { return m };
    let node = |i: usize| m.nodes.get(usize::from(roles[i].1 .0));
    let named = match node(q) {
        Some(Node::En(mcl::Ent::Name(_))) => true,
        Some(Node::En(mcl::Ent::Desc { given, of, .. })) => !given || of.is_some(),
        _ => false,
    };
    if named && matches!(node(t), Some(Node::En(mcl::Ent::Asked))) {
        (roles[t].1, roles[q].1) = (roles[q].1, roles[t].1);
        return out.canonical();
    }
    m
}

/// A number of coins is an amount of money, wherever a line says it ("Can you lend me ten coins?").
pub(super) fn counted_coins(m: &mut Message) {
    let coin = mcl::legend::concept("Coin");
    for node in &mut m.nodes {
        if let Node::En(mcl::Ent::Desc { concept, count: Some(n), qualities, of: None, .. }) = node {
            if Some(*concept) == coin && qualities.is_empty() {
                *node = Node::Nu { n: u32::from(*n), coins: true };
            }
        }
    }
}

/// "I am Tom.": the name one has.
pub(super) fn told_name(m: Message) -> Message {
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return m };
    let of = |r: mcl::Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| Some((*id, m.nodes.get(usize::from(id.0))?)));
    let (Some((who, Node::En(mcl::Ent::Speaker))), Some((name, Node::En(mcl::Ent::Name(_))))) = (of(mcl::Role::Theme), of(mcl::Role::Quality)) else { return m };
    let Some(have) = mcl::legend::concept("Have") else { return m };
    if roles.len() != 2 || attrs.negative {
        return m;
    }
    let event = Node::Ev { concept: have, roles: vec![(mcl::Role::Agent, who), (mcl::Role::Theme, name)], attrs: *attrs };
    let mut out = m.clone();
    out.nodes[0] = event;
    out.canonical()
}
