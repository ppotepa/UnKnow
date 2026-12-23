//! Whether a message is what a row of the grammar means, and which node of it each place of the row says.

use crate::english::graph::bind::{Fix, Spoken, TenseSpec};
use crate::mcl::{select, Act, Aspect, Certainty, Ent, Message, Node, NodeId, Op, Role, Source, Tense};

/// Where a message meets a row: the event the verb stands for, and the node of each place of the row, in the order of its binds;
/// none for an optional place the message has nothing for.
pub(super) struct Hit {
    pub ev: NodeId,
    pub slots: Vec<Option<NodeId>>,
}

fn is_unsaid(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Unknown | Ent::Asked) | Node::Ev { .. } | Node::Op { .. } | Node::Nx { .. })
}

/// Whether the message is exactly what the recipe means, and the nodes of its places if so.
pub(super) fn meets(spec: &Spoken, m: &Message) -> Option<Hit> {
    // the certainty a reading of the row gives: a question is asked in doubt, anything else is sure
    let certainty = if matches!(spec.act, Act::AskIf | Act::AskWh) { Certainty::DontKnow } else { Certainty::Sure };
    if m.act != spec.act || m.certainty != certainty || m.source != Source::None {
        return None;
    }
    let hit = if spec.is_graph() {
        let (ev, holes) = spec.fits(m)?;
        Hit { ev, slots: holes.into_iter().map(Some).collect() }
    } else {
        event(spec, m)?
    };
    // the words of each place would be read back as what they stand for
    let taken = spec.binds.iter().zip(&hit.slots).all(|(slot, id)| match id {
        Some(id) => m.nodes.get(usize::from(id.0)).is_some_and(|n| spec.takes(slot, n)),
        None => slot.opt,
    });
    taken.then_some(hit)
}

/// The match of a row that means one event with its roles.
fn event(spec: &Spoken, m: &Message) -> Option<Hit> {
    let (ev, wrapper) = select::root_event(m)?;
    let wrapped = match wrapper {
        None => false,
        Some(Op::Not) => true,
        Some(_) => return None,
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(usize::from(ev.0)) else { return None };
    let held: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
    if (attrs.negative || wrapped) != spec.negative || !spec.event.takes(*concept, &held) {
        return None;
    }
    let tense_ok = match (spec.tense, attrs.tense) {
        (Some(TenseSpec::Is(t)), Some((u, _))) => t == u,
        // a row that gives no tense also says a state of now ("I need sleep.")
        (Some(TenseSpec::Aux), Some(_)) | (None, None) => true,
        (None, Some((Tense::Now, None))) => attrs.aspect == Some(Aspect::State),
        _ => false,
    };
    if !tense_ok || !(spec.aspect == attrs.aspect || (spec.aspect.is_none() && spec.tense.is_none() && attrs.aspect == Some(Aspect::State))) || spec.modality != attrs.modality {
        return None;
    }
    let mut slots: Vec<Option<NodeId>> = vec![None; spec.binds.len()];
    for (role, id) in roles {
        let node = m.nodes.get(usize::from(id.0))?;
        if let Some((_, fix)) = spec.fixed.iter().find(|(r, _)| r == role) {
            let same = match (fix, node) {
                (Fix::Unknown, Node::En(Ent::Unknown))
                | (Fix::Asked, Node::En(Ent::Asked))
                | (Fix::Speaker, Node::En(Ent::Speaker))
                | (Fix::Addressee, Node::En(Ent::Addressee)) => true,
                (Fix::Desc(want), Node::En(Ent::Desc { concept, .. })) => want == concept,
                _ => false,
            };
            if !same {
                return None;
            }
        } else {
            let place = spec.binds.iter().position(|b| b.role == *role)?;
            if is_unsaid(node) {
                return None;
            }
            slots[place] = Some(*id);
        }
    }
    spec.fixed.iter().all(|(r, _)| held.contains(r)).then_some(Hit { ev, slots })
}

/// Whether every `require` nothing consumed is the preposition of a phrase whose place the message has nothing for.
pub(super) fn prepositions_only(spec: &Spoken, used: &[bool], hit: &Hit) -> bool {
    spec.requires.iter().zip(used).filter(|(_, u)| !**u).all(|((path, _), _)| {
        let phrase = &path[..path.len().saturating_sub(1)];
        path.last().is_some_and(|l| l == "p")
            && spec.binds.iter().zip(&hit.slots).filter(|(b, _)| b.path.len() > 1 && b.path[..b.path.len() - 1] == *phrase).all(|(_, id)| id.is_none())
    })
}
