//! "What do you do for fun?", "Do you have any hobbies?": the pastime of the one asked (`world::Bio::pastime`), said as a
//! habit of its own. A plain matter, told to everyone.
use lingua::mcl::{legend, Act as MAct, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source};
use lingua::speech_plan::SpeechPlan;
use world::Pastime;

use super::Ask;

/// The legend's event of a pastime.
fn event_of(p: Pastime) -> &'static str {
    match p {
        Pastime::Sing => "Sing",
        Pastime::Walk => "Walk",
        Pastime::Swim => "Swim",
        Pastime::Dance => "Dance",
        Pastime::Read => "Read",
    }
}

/// The event of the pastime of the one asked; none in a world with no bios.
pub(crate) fn pastime_of(a: &Ask) -> Option<&'static str> {
    a.g.sim.world().bio(a.me)?.pastime.map(event_of)
}

/// Whether the line asks for a pastime of the addressee, or whether it has one.
fn asks_pastime(m: &Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    if attrs.negative {
        return false;
    }
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(*id));
    let is_pastime = |n: &Node| matches!(n, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Pastime");
    let yours = |n: &Node| matches!(n, Node::En(Ent::Desc { of: Some(of), .. }) if node(*of) == Some(&Node::En(Ent::Addressee)));
    match (m.act, legend::name_of(*concept)) {
        (MAct::AskWh, "Be") => {
            roles.iter().any(|(_, id)| node(*id) == Some(&Node::En(Ent::Asked)))
                && roles.iter().any(|(_, id)| node(*id).is_some_and(|n| is_pastime(n) && yours(n)))
        }
        (MAct::AskIf, "Have") => at(Role::Agent) == Some(&Node::En(Ent::Addressee)) && at(Role::Theme).is_some_and(is_pastime),
        _ => false,
    }
}

/// "I sing.", "I walk.": the answer to either question, or none when the line is neither.
pub(crate) fn pastime(a: &Ask, m: &Message) -> Option<SpeechPlan> {
    if !asks_pastime(m) {
        return None;
    }
    let deed = legend::concept(pastime_of(a)?)?;
    let nodes = vec![Node::Ev { concept: deed, roles: vec![(Role::Agent, NodeId(1))], attrs: Attrs::NONE }, Node::En(Ent::Speaker)];
    let said = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names: Vec::new() };
    said.validate().ok()?;
    crate::speech::default_tongue().plan_of(&said, a.reg)
}
