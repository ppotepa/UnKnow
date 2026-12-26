//! What a resident knows of its own work, from the activities of `world/packs/core/concepts/80-activities.txt`: the
//! material and the instrument an activity of its trade names, and the things a product is made with. Only what the files hold is said; nothing is made up about a customer or a past deed.
//!
//! * A question of what the one asked uses or works with, of a kind or of none: what its activities use that is of it.
//! * "A saw or an axe?": the ones of the two that its activities use.
//! * What a thing is made with: what the activity that results in it uses, said of the one who does it.

use super::*;
use lingua::mcl::Op;

/// The entries an activity puts in the roles of what is used.
const USED: [&str; 2] = ["material", "instrument"];

/// The answer to a question of this file, said by one of the trade `mine`; `None` for any other line.
pub(crate) fn reply(m: &Message, mine: GraphNode, reg: Register) -> Option<(SpeechPlan, Basis)> {
    let g = graph();
    let says = said(g, m, mine)?;
    let tongue = crate::speech::default_tongue();
    let sure: Vec<Message> = says.into_iter().filter(|x| tongue.plan_of(x, reg).is_some_and(|p| tongue.preserves_plan(x, &p))).collect();
    let first = plans(&Told { sentences: vec![sure], basis: Basis::SelfModel }, reg).into_iter().next()?;
    Some((first, Basis::SelfModel))
}

/// What the activities whose doer is `doer` use, each entry once, in the order of the files.
fn used(g: &Graph, acts: &[GraphNode]) -> Vec<GraphNode> {
    let mut out = Vec::new();
    for &a in acts {
        for n in USED.iter().filter_map(|r| g.fixed(a, r)) {
            if !out.contains(&n) {
                out.push(n);
            }
        }
    }
    out
}

fn said(g: &Graph, m: &Message, mine: GraphNode) -> Option<Vec<Message>> {
    let own: Vec<GraphNode> = g.activities().into_iter().filter(|&a| g.doer_of(&g.resolve(a)) == Some(mine)).collect();
    let uses = |who: &Ent, what: GraphNode| message(false, "Use", vec![(Role::Agent, who.clone()), (Role::Theme, ent(g, what, false))], false);
    let under = |n: GraphNode, kind: GraphNode| g.under(n, &g.node(kind).id);
    let events = || m.nodes.iter().filter_map(|n| match n {
        Node::Ev { concept, roles, .. } => Some((legend::name_of(*concept), roles)),
        _ => None,
    });
    let at = |roles: &[(Role, NodeId)], r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| node(m, x.1));
    let thing = |roles: &[(Role, NodeId)], r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| kind_named(g, m, x.1));
    let yours = |roles: &[(Role, NodeId)]| at(roles, Role::Agent) == Some(&Node::En(Ent::Addressee));
    // "Do you use a saw or an axe?"
    if m.act == MAct::AskIf && matches!(m.nodes.first(), Some(Node::Op { op: Op::Or, .. })) {
        let asked: Vec<GraphNode> = events().filter(|(name, roles)| *name == "Use" && yours(roles)).filter_map(|(_, roles)| thing(roles, Role::Theme)).collect();
        let have = used(g, &own);
        return Some(have.into_iter().filter(|&n| asked.iter().any(|&k| under(n, k))).filter_map(|n| uses(&Ent::Speaker, n)).collect());
    }
    if m.act != MAct::AskWh {
        return None;
    }
    // what is asked is the thing used: a question for a time, a place, a person or a how goes past
    let roles_asked: Vec<Role> = events().flat_map(|(_, roles)| roles.iter().filter(|x| node(m, x.1) == Some(&Node::En(Ent::Asked))).map(|x| x.0)).collect();
    let asked = !roles_asked.is_empty() && roles_asked.iter().all(|r| matches!(r, Role::Theme | Role::Instrument | Role::Quality));
    for (name, roles) in events() {
        // "What kind of wood do you work with?", "What tools do you use?"
        // working with somebody ("Who do you work with?") asks for no thing: of work only the tool or the kind is
        if yours(roles) && asked && (name == "Use" || name == "Labour" && !roles_asked.contains(&Role::Theme)) {
            let kind = thing(roles, Role::Theme).or_else(|| thing(roles, Role::Instrument));
            let mut have: Vec<GraphNode> = used(g, &own).into_iter().filter(|&n| kind.is_none_or(|k| under(n, k))).collect();
            // "What kind of wood?": the narrower kinds say more than the word of the question
            if have.iter().any(|&n| Some(n) != kind) {
                have.retain(|&n| Some(n) != kind);
            }
            let mut said: Vec<Message> = have.into_iter().filter_map(|n| uses(&Ent::Speaker, n)).collect();
            said.dedup();
            said.truncate(VALUES);
            return Some(said);
        }
        // "What do you cook your bread with?", "How do you bake bread?"
        let how = at(roles, Role::Instrument);
        if how == Some(&Node::En(Ent::Asked)) {
            let product = thing(roles, Role::Theme)?;
            let makers: Vec<GraphNode> = g.makers(product);
            let ours: Vec<GraphNode> = makers.iter().copied().filter(|a| own.contains(a)).collect();
            let (acts, who) = match ours.is_empty() {
                false => (ours, Ent::Speaker),
                true => {
                    let doer = makers.iter().find_map(|&a| g.doer_of(&g.resolve(a)))?;
                    (makers, ent(g, doer, false))
                }
            };
            return Some(used(g, &acts).into_iter().filter_map(|n| uses(&who, n)).take(VALUES).collect());
        }
    }
    None
}

/// The entry a participant names, whoever's it is: "your bread" is bread.
fn kind_named(g: &Graph, m: &Message, id: NodeId) -> Option<GraphNode> {
    match node(m, id)? {
        Node::En(Ent::Desc { concept, .. }) | Node::En(Ent::Kind(concept)) => entry_of(g, *concept),
        Node::En(Ent::Entry(key)) => g.by_key(*key),
        _ => None,
    }
}
