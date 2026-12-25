//! What is asked of the trade of the one asked (switch `worldgraph`, packet NT7): the tools it works with, what it makes a
//! thing of, whether it makes a thing, what a kind of its own trade does, and who buys from it. The facts are those of the
//! activities of the files whose doer is the resident's trade; who buys is told from the resident's own records of its
//! sales and from nothing else. Each answer is a message worded by the game's writer, as those of `frames_q` are.
use lingua::mcl::{Aspect, Modality, Tense};

use super::*;
use crate::answers::query::{self, Query};
use crate::answers::selfmodel::made_by_trade;

/// How many tools or materials one answer names.
const NAMED: usize = 3;

/// The plan to say first, the plans after it and what they rest on; `None` for any other line.
pub(crate) fn about_own(q: &Query, m: &Message, reg: Register) -> Option<(SpeechPlan, Vec<SpeechPlan>, Basis)> {
    let gr = graph();
    let mine = trade_entry(&q.g.sim.world().people.get(q.me.index())?.trade)?;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative {
        return None;
    }
    let now = matches!(attrs.tense, None | Some((Tense::Now, _)));
    let ent_of = |r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| node(m, x.1)).and_then(|n| match n {
        Node::En(e) => Some(e),
        _ => None,
    });
    let asked_of_me = ent_of(Role::Agent) == Some(&Ent::Addressee);
    let only = |a: Role, b: Role| roles.iter().all(|x| x.0 == a || x.0 == b);
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskWh, "Use") if now && asked_of_me && only(Role::Agent, Role::Theme) => {
            let theme = ent_of(Role::Theme)?;
            if *theme == Ent::Asked {
                return tell_used(gr, mine, &["instrument", "by"], None, reg);
            }
            // "What tools ...", "What wood ...": a kind of tool asks for the tools, a kind of material for the materials
            let kind = thing_entry(gr, theme)?;
            if gr.under(kind, "tool") {
                tell_used(gr, mine, &["instrument", "by"], None, reg)
            } else if gr.under(kind, "material") {
                tell_used(gr, mine, &["material"], Some(kind), reg)
            } else {
                None
            }
        }
        (MAct::AskWh, "Make") if now && asked_of_me && roles.iter().all(|x| matches!(x.0, Role::Agent | Role::Theme | Role::Source)) && ent_of(Role::Source) == Some(&Ent::Asked) => {
            tell_used(gr, mine, &["material"], None, reg)
        }
        (MAct::AskIf | MAct::Request, "Make") if asked_of_me && !matches!(attrs.tense, Some((Tense::Past, _)))
            && attrs.aspect.is_none_or(|a| a == Aspect::Habit) && !roles.iter().any(|x| x.0 == Role::Amount) => {
            let theme = ent_of(Role::Theme)?;
            let thing = thing_entry(gr, theme)?;
            let can = m.act == MAct::Request || attrs.modality == Modality::Can;
            if made_by_trade(gr, mine, thing) {
                Some((yes(theme, can, reg)?, Vec::new(), Basis::SelfModel))
            } else if !can {
                // "Do you brew the ale yourself?" of one who does not: who does. What cannot be made is said by the
                // older answer, which also looks at what the one asked holds.
                let (plan, basis) = plan_in(gr, Work::Who(act_making(gr, thing)?), q.me, q.g, reg)?;
                Some((plan, Vec::new(), basis))
            } else {
                None
            }
        }
        // "What does a clerk do?" asked of a clerk
        (MAct::AskWh, "Do") => crate::answers::kinds::own_reply(m, mine, reg),
        // "Who buys from you?": the sales the one asked remembers, and no guess
        (MAct::AskWh, "Buy") if now && ent_of(Role::Agent) == Some(&Ent::Asked) && ent_of(Role::Source) == Some(&Ent::Addressee) => {
            let sold = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 recipient:n2 t:past | n1 En addressee | n2 En asked").ok()?;
            let turn = query::answer_from(q, &sold, reg, |f| matches!(f.basis, Basis::Mem(_)))?;
            let basis = turn.parts[turn.main].basis;
            Some((turn.plan().clone(), Vec::new(), basis))
        }
        _ => None,
    }
}

/// The entry of the thing a participant names.
fn thing_entry(g: &Graph, e: &Ent) -> Option<GraphNode> {
    match e {
        Ent::Desc { concept, of: None, .. } | Ent::Kind(concept) => legend_entry_in(g, *concept),
        Ent::Entry(key) => g.by_key(*key),
        _ => None,
    }
}

/// What the activities of a trade name in the first of these roles that each fills, once each, in the order of the files.
fn used(g: &Graph, trade: GraphNode, roles: &[&str]) -> Vec<GraphNode> {
    let mut out = Vec::new();
    for act in g.work_of(trade) {
        if let Some(n) = roles.iter().find_map(|r| g.fixed(act, r)) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

/// "I use a loom and a spindle.": the tools or materials of the trade; of a kind asked, those of that kind when it has
/// any.
fn tell_used(g: &Graph, trade: GraphNode, roles: &[&str], of: Option<GraphNode>, reg: Register) -> Option<(SpeechPlan, Vec<SpeechPlan>, Basis)> {
    let mut found = used(g, trade, roles);
    if let Some(kind) = of {
        let id = &g.node(kind).id;
        if found.iter().any(|&n| g.under(n, id)) {
            found.retain(|&n| g.under(n, id));
        }
    }
    let said: Vec<Message> = found.into_iter().take(NAMED)
        .filter_map(|n| statement("Use", vec![(Role::Agent, Ent::Speaker), (Role::Theme, ent(g, n, false)?)]))
        .collect();
    let tongue = crate::speech::default_tongue();
    let joined = tongue.joined_values(&said).and_then(|j| tongue.plan_of(&j, reg).filter(|p| tongue.preserves_plan(&j, p)));
    let plan = match joined {
        Some(plan) => plan,
        None => tongue.plan_of(said.first()?, reg)?,
    };
    Some((plan, Vec::new(), Basis::SelfModel))
}

/// "I can make barrels.", or "I make barrels." of a question that asks what is done, not what can be.
fn yes(theme: &Ent, can: bool, reg: Register) -> Option<SpeechPlan> {
    let thing = match theme {
        Ent::Desc { concept, .. } | Ent::Kind(concept) => Ent::Kind(*concept),
        other => other.clone(),
    };
    let mut said = statement("Make", vec![(Role::Agent, Ent::Speaker), (Role::Theme, thing)])?;
    if let Some(Node::Ev { attrs, .. }) = said.nodes.first_mut() {
        if can {
            attrs.modality = Modality::Can;
        } else {
            attrs.aspect = Some(Aspect::Habit);
        }
    }
    let said = said.canonical();
    said.validate().ok()?;
    crate::speech::default_tongue().plan_of(&said, reg)
}

#[cfg(test)]
#[path = "own_tests.rs"]
mod tests;
