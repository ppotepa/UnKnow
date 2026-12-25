//! "Who did you go with?", "Who were you with at the inn?": the company of a deed of its own that it holds.
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Role, Tense};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::Ask;

/// Who stood beside the one asked in the latest held deed of this event; of one only said to be somewhere, in any.
pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != MAct::AskWh || attrs.negative || !matches!(attrs.tense, Some((Tense::Past, _))) {
        return None;
    }
    let ent = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let me = Node::En(Ent::Addressee);
    if ent(Role::Side) != Some(&Node::En(Ent::Asked)) || ent(Role::Agent) != Some(&me) && ent(Role::Theme) != Some(&me) {
        return None;
    }
    let any = legend::name_of(*concept) == "Be";
    let (_, with) = crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .filter(|h| h.claim.asserts() && !h.claim.beyond() && h.claim.doer() == Some(a.me))
        .filter_map(|h| {
            let held = h.claim.message();
            let Some(Node::Ev { concept: c, roles, .. }) = held.nodes.first() else { return None };
            if !any && c != concept {
                return None;
            }
            let side = |id: &NodeId| match held.nodes.get(usize::from(id.0)) {
                Some(Node::En(Ent::Person(p))) => Some(*p),
                _ => None,
            };
            let with = roles.iter().find(|(r, _)| *r == Role::Side).and_then(|(_, id)| side(id))?;
            Some((h.claim.day(), with))
        })
        .max()?;
    let asked = roles.iter().find(|(r, _)| *r == Role::Side).map(|(_, id)| usize::from(id.0))?;
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = lingua::mcl::Certainty::Sure;
    *said.nodes.get_mut(asked)? = Node::En(Ent::Person(with));
    for n in &mut said.nodes {
        match n {
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            _ => {}
        }
    }
    let said = said.canonical();
    said.validate().ok()?;
    crate::speech::default_tongue().plan_of(&said, a.reg)
}
