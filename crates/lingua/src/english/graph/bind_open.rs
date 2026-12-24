//! What the talk or the line leaves of a clause within the clause (docs/lingua.md 22.25): a quality with no verb ("I want it dead."), what
//! one thinks when it was just said ("Don't you think?"), and what a person believed has told.

use super::clause::{Asks, Bound, Item, Shape};
use super::valency::someone;
use crate::english::frames;
use crate::mcl::legend;
use crate::mcl::{Aspect, Attrs, Concept, Ent, Modality, Node, NodeId, Role, Tense};

/// What is so now.
const STATE: Attrs = Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::State), negative: false, modality: Modality::None };

/// Whether the event has no doer: its subject is what it is so of ("The axe belongs to the smith.").
pub(super) fn undergone(concept: Concept) -> bool {
    let sig = legend::signature(concept);
    let has = |r: &Role| sig.may.contains(r) || sig.needs.iter().any(|n| n.contains(r));
    has(&Role::Theme) && !has(&Role::Agent)
}

/// "I want it dead.": a quality the verb takes as what its deed is about is that of the thing beside it, a clause with no verb.
pub(super) fn small(way: &mut Bound, items: &[Item], from: usize) {
    let quality = |id: NodeId| items.iter().any(|i| i.node == id && i.shape == Shape::Quality);
    let Some(topic) = way.roles.iter().position(|(r, id)| *r == Role::Topic && quality(*id)) else { return };
    let Some(theme) = way.roles.iter().position(|(r, _)| *r == Role::Theme) else { return };
    let (Some(be), Ok(id)) = (legend::concept("Be"), u8::try_from(from + way.nodes.len() + 1)) else { return };
    way.nodes.push(be_so(be, way.roles[theme].1, way.roles[topic].1));
    way.roles[topic].1 = NodeId(id);
    way.roles.remove(theme);
    way.small = true;
}

/// "What do you think?", "Don't you think?": one thinks that something is so, and what is so of it is asked, or was just said.
pub(super) fn opined(way: &Bound, items: &[Item], ents: &[Node]) -> Option<Bound> {
    let from = ents.len();
    if way.class != Some(frames::VerbClass::Cognition) || !legend::signature(way.concept).proposition.contains(&Role::Topic) {
        return None;
    }
    let mut way = Bound { nodes: way.nodes.clone(), roles: way.roles.clone(), ..*way };
    let topic = way.roles.iter().position(|(r, _)| *r == Role::Topic)?;
    let id = way.roles[topic].1;
    let k = usize::from(id.0);
    let held = ents.iter().chain(&way.nodes).nth(k.wrapping_sub(1));
    // "He believes in dragons.": that there are any
    if items.iter().any(|i| i.node == id && i.shape == Shape::Prep("in".to_string()) && i.asks.is_none() && !someone(&i.held)) {
        way.nodes.push(Node::Ev { concept: legend::concept("Exist")?, roles: vec![(Role::Agent, id)], attrs: STATE });
        way.roles[topic].1 = NodeId(u8::try_from(from + way.nodes.len()).ok()?);
        return Some(way);
    }
    // a clause cut short, not a pronoun the line says ("Do you believe it?"), whose reading `voiced` gives
    let who = items.iter().any(|i| i.node == id && i.asks == Some(Asks::Person));
    if who || !(held == Some(&Node::En(Ent::Asked)) || held == Some(&Node::En(Ent::Unknown)) && k > from) {
        return None;
    }
    let next = u8::try_from(from + way.nodes.len() + 1).ok()?;
    way.nodes.extend([Node::En(Ent::Unknown), be_so(legend::concept("Be")?, NodeId(next), id)]);
    way.roles[topic].1 = NodeId(next + 1);
    way.small = true;
    Some(way)
}

/// A clause that says a quality of a thing.
pub(super) fn be_so(be: Concept, theme: NodeId, quality: NodeId) -> Node {
    Node::Ev { concept: be, roles: vec![(Role::Theme, theme), (Role::Quality, quality)], attrs: STATE }
}

/// A person believed is what they told: where the event needs a proposition as its topic and the line names an entity, the topic is
/// what that one told the agent.
pub(super) fn voiced(way: &Bound, items: &[Item], ents: &[Node]) -> Option<Bound> {
    let topic = way.roles.iter().position(|(r, _)| *r == Role::Topic)?;
    let agent = way.roles.iter().find(|(r, _)| *r == Role::Agent)?.1;
    let item = items.iter().find(|i| i.node == way.roles[topic].1 && i.shape == Shape::Group)?;
    let voice = someone(&item.held) && item.asks != Some(Asks::Thing);
    if way.class != Some(frames::VerbClass::Cognition) || !voice || !legend::signature(way.concept).proposition.contains(&Role::Topic) {
        return None;
    }
    let next = u8::try_from(ents.len() + way.nodes.len()).ok()?;
    let (tell, matter) = (NodeId(next.checked_add(1)?), NodeId(next.checked_add(2)?));
    let attrs = Attrs { tense: Some((Tense::Past, None)), aspect: None, negative: false, modality: Modality::None };
    let mut nodes = way.nodes.clone();
    nodes.push(Node::Ev { concept: legend::concept("Tell")?, roles: vec![(Role::Agent, item.node), (Role::Recipient, agent), (Role::Topic, matter)], attrs });
    nodes.push(Node::En(Ent::Unknown));
    let mut roles = way.roles.clone();
    roles[topic].1 = tell;
    Some(Bound { concept: way.concept, roles, nodes, class: way.class, purpose: None, small: false, which: way.which })
}
