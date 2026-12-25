//! Its own name asked by naming it: "Are you Bedre?", "Which Bedre are you?".
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, NodeId, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::Ask;
use crate::answers::Said;

/// Whether the clause at `ev` says of the one asked that it is someone of a name, or of someone of a name that it is the one asked.
fn named(m: &Message, ev: usize) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev) else { return false };
    let at = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
    let me = |n: Option<&Node>| n == Some(&Node::En(Ent::Addressee));
    let name = |n: Option<&Node>| matches!(n, Some(Node::En(Ent::Name(_) | Ent::Person(_))));
    legend::name_of(*concept) == "Be" && !attrs.negative && crate::answers::extra::core(m, roles) == 2
        && (me(at(Role::Theme)) && name(at(Role::Quality)) || name(at(Role::Theme)) && me(at(Role::Quality)))
}

/// "My name is Bedre Brantham.": the whole name settles which one it is, and that it is not another.
pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let asked = match (m.act, m.nodes.first()?) {
        (MAct::AskIf, Node::Ev { .. }) => named(m, 0),
        (MAct::AskWh, Node::Op { args, .. }) => args.iter().any(|id| named(m, usize::from(id.0))),
        _ => false,
    };
    let name = a.g.sim.world().people.get(a.me.index()).filter(|_| asked)?.name.clone();
    Some(Say::new(Act::Assert, Concept::Name).owner(Np::Speaker).thing(Np::Name(name)).register(a.reg).said())
}
