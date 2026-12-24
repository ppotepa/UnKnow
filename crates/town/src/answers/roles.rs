//! "Who is the priest?", "Is there a healer in town?": a role no trade is named by, held by whom the world's files say.
use kernel::PersonId;
use lingua::mcl::{Act as MAct, Ent, Message, Node, Role, legend};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use lingua::acts::Act;
use lingua::concepts::Concept;
use worldgraph::{graph, Named};

use super::own::Ask;
use super::Said as _;
use crate::speech::Ground;

pub(crate) fn stand_in(g: &Ground, key: u32) -> Option<PersonId> {
    let graph = graph();
    let role = graph.by_key(key)?;
    let Named::Concept(trade) = graph.named("stands", &graph.node(role).id)? else { return None };
    g.sim.world().people.iter().find(|p| crate::graph_view::trade_entry(&p.trade) == Some(trade)).map(|p| p.id)
}

pub(crate) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative || legend::name_of(*concept) != "Be" || !matches!(m.act, MAct::AskWh | MAct::AskIf) {
        return None;
    }
    // only who holds the role, or whether there is one in town: not where they are, nor how they fare
    let ask = m.act == MAct::AskWh;
    let mut asked = false;
    for (r, id) in roles {
        match (r, m.nodes.get(usize::from(id.0))) {
            (Role::Theme | Role::Quality, Some(Node::En(Ent::Entry(_)))) => {}
            (Role::Theme | Role::Quality, Some(Node::En(Ent::Asked))) if ask => asked = true,
            (Role::Place, Some(Node::En(Ent::Desc { concept, .. }))) if !ask && legend::name_of(*concept) == "Town" => {}
            _ => return None,
        }
    }
    if ask && !asked || matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _))) {
        return None;
    }
    let key = roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Quality)).find_map(|(_, id)| match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Entry(k))) => Some(*k),
        _ => None,
    })?;
    let who = stand_in(a.g, key)?;
    let p = a.g.sim.world().people.get(who.index())?;
    let trade = crate::concepts::mcl_of_trade(&p.trade).and_then(lingua::concepts::from_mcl)?;
    let name = if who == a.me { Np::Speaker } else { Np::Name(p.name.clone()) };
    Some(Say::new(Act::Assert, Concept::Be).agent(name).thing(Np::The(trade)).register(a.reg).said())
}
