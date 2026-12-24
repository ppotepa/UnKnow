//! Faith, from the only sources the world has: a worship slot in the day, or work at a shrine.
use kernel::PlaceId;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role};
use lingua::speech_plan::SpeechPlan;
use worldgraph::graph;
use world::{Activity, PlaceKind};

use super::ties::said;
use crate::answers::own::Ask;

fn shrine(a: &Ask) -> Option<PlaceId> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    p.routine.iter().find(|s| s.activity == Activity::Worship).map(|s| s.place)
        .or_else(|| (world.place(p.work).kind == PlaceKind::Shrine).then_some(p.work))
}

pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || attrs.tense.is_some_and(|(t, _)| t == lingua::mcl::Tense::Past) || !(m.act == MAct::Request && legend::name_of(*concept) == "Pray" || matches!(m.act, MAct::AskIf | MAct::AskWh)) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if at(Role::Agent) != Some(&Node::En(Ent::Addressee)) {
        return None;
    }
    let god = |n: Option<&Node>| {
        let Some(Node::Ev { roles, .. }) = n else { return false };
        roles.iter().any(|(_, id)| match m.nodes.get(usize::from(id.0)) {
            Some(Node::En(Ent::Entry(k))) => graph().by_key(*k).is_some() && graph().by_key(*k) == graph().by_name("god"),
            _ => false,
        })
    };
    let name = legend::name_of(*concept);
    if !(name == "Pray" || name == "Believe" && god(at(Role::Topic))) {
        return None;
    }
    match shrine(a) {
        Some(place) => {
            let site = a.g.sim.world().place(place).name.clone();
            said(a, "Pray", vec![(Role::Agent, Ent::Speaker), (Role::Place, Ent::Name(0))], None, vec![site], false, false)
        }
        None => said(a, "Pray", vec![(Role::Agent, Ent::Speaker)], None, Vec::new(), true, false),
    }
}
