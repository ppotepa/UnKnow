//! What one answers of one's own mind and of whom to turn to: a fear, by how one takes chances; the gods, by whether one worships; and
//! the warden, to one who asks whom to tell.
use super::*;
use lingua::mcl::{legend, Op};
use lingua::say::{Np, Say};
use crate::answers::Said as _;
use world::Activity;

/// From this readiness to take chances on a danger asked of is not feared.
const DARES: u8 = 50;
/// From this suspicion on one who never worships does not believe.
const DOUBTS: u8 = 60;

pub(super) fn answer(q: &Query, question: &Message, reg: Register) -> Option<SpeechPlan> {
    whom_to_tell(q, question, reg).or_else(|| said_back(q, question, reg))
}

/// "I'm not afraid.", "I believe in the gods.": the question said back, or its no; of a fear, the feeling alone.
fn said_back(q: &Query, question: &Message, reg: Register) -> Option<SpeechPlan> {
    let (concept, roles, attrs) = event(question)?;
    if question.act != MAct::AskIf || attrs.negative || tense(attrs) != Tense::Now || !asks_of_the_one_asked(question) {
        return None;
    }
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(question, *id));
    let person = q.g.sim.world().people.get(q.me.index())?;
    let so = match legend::name_of(concept) {
        "Feel" if at(Role::Topic).is_some() && matches!(at(Role::Quality), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Afraid") =>
            person.character.risk < DARES,
        "Believe" => {
            let Some(Node::Ev { concept, roles, .. }) = at(Role::Topic) else { return None };
            let holy = roles.iter().find(|(r, _)| matches!(r, Role::Agent | Role::Theme)).and_then(|(_, id)| match node(question, *id)? {
                Node::En(e) => super::super::super::restated::kind_of(e),
                _ => None,
            }).is_some_and(|(n, _)| worldgraph::graph().w(n, "mood:holy") > 0);
            if legend::name_of(*concept) != "Exist" || !holy {
                return None;
            }
            person.routine.iter().any(|s| s.activity == Activity::Worship) || person.character.suspicion < DOUBTS
        }
        _ => return None,
    };
    if legend::name_of(concept) == "Feel" {
        return Some(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(lingua::marks::Quality::Afraid).negated(!so).register(reg).said());
    }
    let mut found = denied(q, question)?;
    if let Some(Node::Ev { attrs, .. }) = found.message.nodes.first_mut() {
        attrs.negative = !so;
    }
    let tongue = crate::speech::default_tongue();
    tongue.plan_of(&found.message, reg).filter(|p| tongue.preserves_plan(&found.message, p))
}

/// "You should talk to the warden.", to "Who should I tell?" and "Who should I speak to first?"
fn whom_to_tell(q: &Query, question: &Message, reg: Register) -> Option<SpeechPlan> {
    // under a condition ("if I need the warden") it is the same question
    let clause = match question.nodes.first()? {
        Node::Op { op: Op::If(_), args } => node(question, *args.get(1)?)?,
        n => n,
    };
    let Node::Ev { concept, roles, attrs } = clause else { return None };
    let is = |r: Role, e: Ent| roles.iter().any(|(x, id)| *x == r && node(question, *id) == Some(&Node::En(e.clone())));
    if question.act != MAct::AskWh || attrs.negative || !matches!(legend::name_of(*concept), "Talk" | "Tell" | "Say") || !is(Role::Agent, Ent::Speaker) || !is(Role::Recipient, Ent::Asked) {
        return None;
    }
    let world = q.g.sim.world();
    let office = ["warden", "clerk"].into_iter().find(|t| world.people.iter().any(|p| p.trade == *t && p.id != q.me))?;
    let whom = Ent::Desc { concept: crate::concepts::mcl_of_trade(office)?, count: None, qualities: Vec::new(), of: None, given: true };
    let attrs = lingua::mcl::Attrs { modality: Modality::Should, ..lingua::mcl::Attrs::NONE };
    let nodes = vec![
        Node::Ev { concept: legend::concept("Talk")?, roles: vec![(Role::Agent, NodeId(1)), (Role::Recipient, NodeId(2))], attrs },
        Node::En(Ent::Addressee),
        Node::En(whom),
    ];
    let m = Message { act: MAct::Assert, certainty: MCertainty::Sure, nodes, names: Vec::new(), ..question.clone() }.canonical();
    m.validate().ok()?;
    let tongue = crate::speech::default_tongue();
    tongue.plan_of(&m, reg).filter(|p| tongue.preserves_plan(&m, p))
}
