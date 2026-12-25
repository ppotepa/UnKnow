//! "What do you hunt / gather / guard / build?": the thing of a deed done by trade, from the relation of the world's files
//! that bears the deed's name.
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role, Tense};
use lingua::speech_plan::SpeechPlan;

use crate::answers::own::Ask;

/// The thing the trade's relation of this deed, or of a wider one, names with the most weight.
fn object(trade: &str, deed: lingua::mcl::Concept) -> Option<lingua::mcl::Concept> {
    let files = worldgraph::graph();
    let mine = crate::graph_view::trade_entry(trade)?;
    std::iter::once(deed).chain(dict::related(deed, Rel::KindOf)).find_map(|d| {
        let rel = format!("{}s", legend::name_of(d).to_lowercase());
        let mut rows: Vec<_> = files.rels.iter().filter(|r| r.r == rel && r.a == mine).collect();
        rows.sort_by_key(|r| std::cmp::Reverse(r.w));
        rows.into_iter().find_map(|r| files.names_of("legend", r.b).find_map(legend::concept))
    })
}

pub(super) fn answer(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let now = attrs.tense.is_none_or(|(t, _)| t == Tense::Now);
    if m.act != MAct::AskWh || attrs.negative || !now {
        return None;
    }
    let ent = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if ent(Role::Agent) != Some(&Node::En(Ent::Addressee)) {
        return None;
    }
    let asked = roles.iter().filter(|(r, _)| matches!(r, Role::Theme | Role::Patient))
        .map(|(_, id)| usize::from(id.0)).find(|at| m.nodes.get(*at) == Some(&Node::En(Ent::Asked)))?;
    let trade = &a.g.sim.world().people.get(a.me.index())?.trade;
    let desc = |concept| Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false });
    let (thing, negative) = match object(trade, *concept) {
        Some(thing) => (desc(thing), false),
        // the files give a guard's watch no relation: it is over the town, by the want of safety the trade eases
        None if legend::name_of(*concept) == "Protect" => {
            let guards = crate::answers::statement::heeds::guards(trade);
            (desc(legend::concept(if guards { "Town" } else { "Thing" })?), !guards)
        }
        None => return None,
    };
    let mut said = m.clone();
    said.act = MAct::Assert;
    said.certainty = lingua::mcl::Certainty::Sure;
    *said.nodes.get_mut(asked)? = thing;
    for n in &mut said.nodes {
        match n {
            Node::En(e @ Ent::Addressee) => *e = Ent::Speaker,
            Node::En(e @ Ent::Speaker) => *e = Ent::Addressee,
            _ => {}
        }
    }
    if let Some(Node::Ev { attrs, .. }) = said.nodes.first_mut() {
        attrs.negative = negative;
    }
    let said = said.canonical();
    said.validate().ok()?;
    crate::speech::default_tongue().plan_of(&said, a.reg)
}
