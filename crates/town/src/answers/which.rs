//! A first name that two residents the listener knows bear: it asks which is meant, and a surname or a trade
//! said next answers.

use kernel::PersonId;
use lingua::marks::Register;
use lingua::mcl::{Act, Certainty, Ent, Message, Node, NodeId, Op, Source};
use lingua::speech_plan::SpeechPlan;

use crate::speech::Ground;

/// The most names a question of this kind lists.
const MOST: usize = 4;

fn first(name: &str) -> &str {
    name.split_whitespace().next().unwrap_or("")
}

/// The residents `me` knows who bear `name` as their first name, when there are two or more.
pub(crate) fn bearers(g: &Ground, me: PersonId, name: &str) -> Vec<PersonId> {
    let out: Vec<PersonId> = g.sim.world().people.iter().filter(|p| p.id != me && first(&p.name) == name && g.soc.minds.relation(me, p.id).familiarity > 0).map(|p| p.id).collect();
    if out.len() < 2 { Vec::new() } else { out }
}

/// "Do you mean Bedre Harlley or Bedre Brantham?", or none when the name is not in doubt or has no words.
pub(crate) fn ask(g: &Ground, me: PersonId, name: &str, reg: Register) -> Option<SpeechPlan> {
    let names: Vec<String> = bearers(g, me, name).iter().take(MOST).filter_map(|p| g.sim.world().people.get(p.index()).map(|p| p.name.clone())).collect();
    if names.len() < 2 {
        return None;
    }
    let ids = (1..=names.len() as u8).map(NodeId).collect();
    let mut nodes = vec![Node::Op { op: Op::Or, args: ids }];
    nodes.extend((0..names.len() as u8).map(|k| Node::En(Ent::Name(k))));
    let m = Message { act: Act::Clarify, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names }.canonical();
    m.validate().ok()?;
    crate::speech::default_tongue().plan_of(&m, reg)
}

/// The question `asked` with the doubtful name made whole, when `answer` picks out one of its bearers by surname
/// or by trade.
pub(crate) fn fill(g: &Ground, me: PersonId, asked: &Message, answer: &Message) -> Option<Message> {
    let world = g.sim.world();
    let (at, candidates) = asked.names.iter().enumerate().map(|(i, n)| (i, bearers(g, me, n))).find(|(_, b)| !b.is_empty())?;
    let picks = |p: PersonId| {
        let Some(person) = world.people.get(p.index()) else { return false };
        let surname = person.name.split_whitespace().last().unwrap_or("");
        answer.names.iter().any(|n| n == surname || *n == person.name)
            || answer.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))
                if lingua::concepts::from_mcl(*concept).is_some_and(|c| super::people::trade_concept_wide(&person.trade) == Some(c))))
    };
    let mut hit = candidates.iter().copied().filter(|&p| picks(p));
    let (one, None) = (hit.next()?, hit.next()) else { return None };
    let mut full = asked.clone();
    *full.names.get_mut(at)? = world.people.get(one.index())?.name.clone();
    Some(full)
}
