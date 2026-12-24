//! A short line that leans on what was just said, made whole as a typed message: a new thing named asks the question
//! before it again, and a bare "Where?" after a ware not to be had asks who has it.

use super::*;
use lingua::mcl::{Act as MAct, Attrs, Certainty as MCertainty, Ent, Message, Node, NodeId, Role, Source as MSource, Tense};

/// The reading of the line replaced by the whole message.
fn whole(message: &Message, line: &Analysis) -> Option<Analysis> {
    let plan = crate::speech::default_tongue().plan_of(message, Register::Plain)?;
    let reading = lingua::speech_plan::Reading { utt: plan.utt, confidence: 85, certainty: plan.certainty };
    let mut out = line.clone();
    out.readings = vec![reading.clone()];
    out.sentences = vec![reading];
    out.unknown.clear();
    out.class_only.clear();
    out.missing.clear();
    out.unsupported = None;
    out.ambiguous_ref = false;
    Some(out)
}

/// "And the smith?" after "Where is the inn?": the open question before, of the thing now named.
pub(super) fn again(asked: Option<&Message>, thing: Concept, line: &Analysis) -> Option<Analysis> {
    let asked = asked.filter(|m| m.act == MAct::AskWh)?;
    let fix = Message {
        nodes: vec![Node::En(Ent::Desc { concept: thing.mcl(), count: None, qualities: Vec::new(), of: None, given: true })],
        names: Vec::new(),
        ..asked.clone()
    };
    match know::context::amend(asked, &fix, None) {
        know::context::Amend::Changed(m) => whole(&m, line),
        know::context::Amend::Ask => None,
    }
}

/// "Where?" after "I don't have bread.": who sells it.
pub(super) fn who_sells(item: Concept, line: &Analysis) -> Option<Analysis> {
    let read = message(line)?;
    let Some(Node::Ev { concept, roles, .. }) = read.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| read.nodes.get(usize::from(id.0)));
    let bare = read.act == MAct::AskWh && lingua::mcl::legend::name_of(*concept) == "Be"
        && at(Role::Theme) == Some(&Node::En(Ent::Unknown)) && at(Role::Place) == Some(&Node::En(Ent::Asked)) && roles.len() == 2;
    if !bare {
        return None;
    }
    let nodes = vec![
        Node::Ev { concept: lingua::mcl::legend::concept("Sell")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
            attrs: Attrs { tense: Some((Tense::Now, None)), ..Attrs::NONE } },
        Node::En(Ent::Asked),
        Node::En(Ent::Desc { concept: item.mcl(), count: None, qualities: Vec::new(), of: None, given: false }),
    ];
    let ask = Message { act: MAct::AskWh, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: MCertainty::DontKnow,
        source: MSource::None, nodes, names: Vec::new() }.canonical();
    ask.validate().ok()?;
    whole(&ask, line)
}

/// "I will buy a loaf of bread.": a purchase of one's own that is yet to come, said as a statement to the one spoken to,
/// is the order "I will take a loaf." is.
pub(super) fn ordered(a: &Analysis) -> Option<Form> {
    use lingua::mcl::{legend, Act as M, Ent, Modality, Node, Role, Tense};
    let m = super::message(a)?;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let node = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let coming = matches!(m.act, M::Assert | M::Promise) && legend::name_of(*concept) == "Buy" && attrs.modality == Modality::None
        && matches!(attrs.tense, Some((Tense::Future, _)));
    // "One loaf of bread, please.": a ware asked for by its count
    let asked = m.act == M::Request && legend::name_of(*concept) == "Have" && attrs.modality == Modality::Can
        && matches!(node(Role::Theme), Some(Node::En(Ent::Desc { count: Some(_), .. })));
    if !(coming || asked) || attrs.negative || node(Role::Agent) != Some(&Node::En(Ent::Speaker)) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept, count, .. })) = node(Role::Theme) else { return None };
    let item = lingua::concepts::from_mcl(*concept).filter(|c| crate::reply::kind_of(*c).is_some())?;
    Some(Form::TakeNamed { item, count: count.map(u32::from) })
}
