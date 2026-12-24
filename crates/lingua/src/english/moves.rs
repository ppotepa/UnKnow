//! Candidate meanings for turns whose interpretation needs the conversation.

use super::{
    adapt, Act, Analysis, Arg, Certainty, Concept, Content, Frame, Reading, Utterance, Wh,
};
use crate::mcl::{self, legend, Attrs, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use super::{dialogue::{Alias, Detail, Goods, Kin, Notice, Payment, Personal, Route}, Det, Time, Quality};

mod lookup;
pub use self::lookup::alias;
pub use self::lookup::local_seller;
pub use self::lookup::courtesy;
pub use self::lookup::matches_past;
pub use self::lookup::repeat;
pub use self::lookup::previous_words;
pub use self::lookup::story;
pub use self::lookup::day_account;
pub use self::lookup::meal;
pub use self::lookup::sleep_tonight;
pub use self::lookup::wares;
pub use self::lookup::counter;
pub use self::lookup::high_price;
pub use self::lookup::route;
pub use self::lookup::kin;
use self::lookup::description;
pub use self::lookup::condition;
mod work;
pub use self::work::work_about;
use self::work::help_question;
pub use self::work::notice;
pub use self::work::personal;
pub use self::work::goods;
pub use self::work::check_lot;
pub use self::work::lot_bid;
pub use self::work::can_deliver;
pub use self::work::decline;
pub use self::work::payment;
pub use self::work::challenge;
pub use self::work::challenge_about;
pub(super) use self::work::denial;
pub use self::work::invitation;
pub use self::work::referral;

fn named(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}

/// A recognized question about the addressee, including a confirmed repair.
pub fn detail(detail: Detail) -> Analysis {
    let mut reading = match detail {
        Detail::Name => {
            let mut content = Content::new(Concept::Name);
            content.owner = Arg::Addressee;
            content.thing = Arg::Asked;
            super::read::question_reading((Act::AskWh(Wh::What), content))
        }
        Detail::Age => super::speech::age_query("you", "are").expect("present addressee age"),
        Detail::Profession | Detail::Occupation =>
            super::speech::occupation_query("you").expect("addressee occupation"),
    };
    reading.confidence = 92;
    Analysis::from_reading(reading)
}

pub fn knowledge(item: Concept) -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Addressee;
    c.thing = named(item);
    let nodes = vec![
        event("Know", &[(Role::Agent, 1), (Role::Topic, 2)], Attrs::NONE),
        Node::En(Ent::Addressee),
        event("Be", &[(Role::Theme, 3), (Role::Quality, 4)], Attrs::NONE),
        Node::En(Ent::Desc { concept: item.mcl(), count: None, qualities: Vec::new(), given: false, of: None }),
        Node::En(Ent::Asked),
    ];
    structured(Act::AskWh(Wh::What), c, message(mcl::Act::AskWh, nodes))
}

pub fn daypart(part: Concept) -> Analysis {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.thing = named(part);
    analysis(Act::AskIf, Some(c))
}

pub fn origin() -> Analysis {
    let mut c = Content::new(Concept::Come);
    c.agent = Arg::Addressee;
    c.place = Arg::Thing { concept: Concept::Town, det: Det::This, referent: None };
    let nodes = vec![
        event("Come", &[(Role::Agent, 1), (Role::Source, 2), (Role::Goal, 3)], Attrs::NONE),
        Node::En(Ent::Addressee), description("Town"), Node::En(Ent::Unknown),
    ];
    structured(Act::AskIf, c, message(mcl::Act::AskIf, nodes))
}

pub fn residence(place: Option<u32>) -> Analysis {
    let mut c = Content::new(Concept::Live);
    c.agent = Arg::Addressee;
    c.place = if place.is_some() { Arg::Thing { concept: Concept::Place, det: Det::The, referent: None } } else { Arg::Asked };
    let nodes = vec![
        event("Live", &[(Role::Agent, 1), (Role::Place, 2)], Attrs::NONE),
        Node::En(Ent::Addressee), Node::En(place.map_or(Ent::Asked, Ent::Place)),
    ];
    let (act, mact) = if place.is_some() { (Act::AskIf, mcl::Act::AskIf) }
        else { (Act::AskWh(Wh::Where), mcl::Act::AskWh) };
    structured(act, c, message(mact, nodes))
}

pub fn who_has_trade(trade: Concept) -> Analysis {
    let mut c = Content::new(Concept::Be);
    c.agent = named(trade);
    c.thing = Arg::Asked;
    analysis(Act::AskWh(Wh::Who), Some(c))
}

pub fn acquaintance(name: String, when: Time) -> Analysis {
    let mut c = Content::new(Concept::Meet);
    c.agent = Arg::Addressee;
    c.patient = Arg::Name(name.clone());
    c.time = when.clone();
    let mut roles = vec![(Role::Agent, 1), (Role::Patient, 2)];
    let mut nodes = vec![Node::En(Ent::Unknown), Node::En(Ent::Addressee), Node::En(Ent::Name(0))];
    if matches!(when, Time::Yesterday | Time::Today) {
        roles.push((Role::Time, 3));
        nodes.push(description(if when == Time::Today { "Today" } else { "Yesterday" }));
    }
    nodes[0] = event("Meet", &roles, Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE });
    let mut m = message(mcl::Act::AskIf, nodes);
    m.names.push(name);
    structured(Act::AskIf, c, m)
}

/// "How well do you know Yora?": whether the listener knows the person; the degree is left to the answer.
pub fn closeness(name: String) -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Addressee;
    c.patient = Arg::Name(name);
    analysis(Act::AskIf, Some(c))
}

/// "Are you waiting for someone?": no concept says waiting, so the meaning kept is that of staying.
pub fn waiting(name: Option<String>) -> Analysis {
    let mut c = Content::new(Concept::Stay);
    c.agent = Arg::Addressee;
    if let Some(name) = name { c.patient = Arg::Name(name); }
    analysis(Act::AskIf, Some(c))
}

/// A question about a claim just talked of. Which claim it is belongs to the talk.
pub fn held(question: &super::dialogue::Held) -> Analysis {
    use super::dialogue::Held;
    let mut c = Content::new(Concept::Know);
    let act = match question {
        Held::HowKnow | Held::True => { c.agent = Arg::Addressee; Act::AskWh(Wh::Why) }
        Held::WhoSays => { c = Content::new(Concept::Say); c.agent = Arg::Asked; Act::AskWh(Wh::Who) }
        Held::SameSay { name } => { c = Content::new(Concept::Say); c.agent = Arg::Name(name.clone()); Act::AskIf }
        Held::WhoElse => { c.agent = Arg::Asked; Act::AskWh(Wh::Who) }
        Held::Saw => { c = Content::new(Concept::See); c.agent = Arg::Addressee; Act::AskIf }
        Held::Heard => { c = Content::new(Concept::Hear); c.agent = Arg::Addressee; Act::AskWh(Wh::Where) }
    };
    analysis(act, Some(c))
}

/// "What did you quarrel about?": the event; what it was over has no place in a message.
pub fn dispute(event: Concept, listener: bool, name: Option<String>) -> Analysis {
    let mut c = Content::new(event);
    c.agent = match name {
        Some(name) => Arg::Name(name),
        None if listener => Arg::Addressee,
        None => Arg::Unknown,
    };
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::AskWh(Wh::Why), Some(c))
}

/// "I was wrong about that.": what is kept is that the speaker did not know. Which claim falls is not in the words:
/// it is the last one the speaker gave the listener.
pub fn withdrawal() -> Analysis {
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Speaker;
    c.neg = true;
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::Assert, Some(c))
}

/// "Why?", "Why not?": the reason of what the listener has just said or refused. The content is that of the line it points back
/// to; the message is the question alone, as the row `ask-grounds` has it, for the line's own message says another act.
pub fn why_said(content: Content) -> Analysis {
    let past = Attrs { tense: Some((Tense::Past, None)), ..Attrs::NONE };
    let nodes = vec![event("Refuse", &[(Role::Agent, 1), (Role::Cause, 2)], past), Node::En(Ent::Addressee), Node::En(Ent::Asked)];
    structured(Act::AskWh(Wh::Why), content, message(mcl::Act::AskWh, nodes))
}

/// "Why did you walk away?"
pub fn why_left() -> Analysis {
    let mut c = Content::new(Concept::Leave);
    c.agent = Arg::Addressee;
    c.frame = Some(Frame { tense: Some(Tense::Past), aspect: None, modality: Modality::None, act: None, message: None });
    analysis(Act::AskWh(Wh::Why), Some(c))
}

/// "How can I get bread?": whether the one who wants the goods can have them. The way is left to the answer.
pub fn way(mine: bool, goods: Concept) -> Analysis {
    let mut c = Content::new(Concept::Have);
    c.agent = if mine { Arg::Speaker } else { Arg::Addressee };
    c.thing = named(goods);
    c.frame = Some(Frame { tense: None, aspect: None, modality: Modality::Can, act: None, message: None });
    analysis(Act::AskIf, Some(c))
}

pub fn work(query: super::dialogue::Work) -> Analysis {
    work_about(query, None)
}

/// The borrower is asking why the addressee declined to lend, not refusing a loan.
pub fn why_loan(item: Concept) -> Analysis {
    let nodes = vec![
        event("Lend", &[(Role::Agent, 1), (Role::Theme, 2), (Role::Recipient, 3)],
            Attrs { negative: true, ..Attrs::NONE }),
        Node::En(Ent::Addressee),
        Node::En(Ent::Desc { concept: item.mcl(), count: None, qualities: Vec::new(), given: true, of: None }),
        Node::En(Ent::Speaker),
    ];
    let mut c = Content::new(Concept::Lend);
    c.agent = Arg::Addressee;
    c.patient = Arg::Speaker;
    c.thing = named(item);
    c.neg = true;
    structured(Act::AskWh(Wh::Why), c, reason(nodes))
}

pub fn why_stock(item: Option<Concept>) -> Analysis {
    let (pred, theme) = match item {
        Some(goods) => (Concept::Have, goods),
        None => (Concept::Sell, Concept::Thing),
    };
    let nodes = vec![
        event(legend::name_of(pred.mcl()), &[(Role::Agent, 1), (Role::Theme, 2)], Attrs { negative: true, ..Attrs::NONE }),
        Node::En(Ent::Addressee),
        Node::En(Ent::Desc { concept: theme.mcl(), count: None, qualities: Vec::new(), given: true, of: None }),
    ];
    let mut c = Content::new(pred);
    c.agent = Arg::Addressee;
    c.thing = named(theme);
    c.neg = true;
    structured(Act::AskWh(Wh::Why), c, reason(nodes))
}

/// An unfinished conversational move supplies no proposition.
/// A question again with its two people put right: "You, not me." wants the listener as the one who acts.
/// None when neither of the two stands in that place, so that nobody else is ever put there.
pub fn roles_repaired(question: &Message, agent_is_listener: bool) -> Option<Analysis> {
    let actor = match question.nodes.first()? {
        Node::Op { op, args } if op.has_holder() => *args.first()?,
        Node::Ev { roles, .. } => roles.iter().find(|(role, _)| *role == Role::Agent)?.1,
        _ => return None,
    };
    let listens = match question.nodes.get(usize::from(actor.0))? {
        Node::En(Ent::Addressee) => true,
        Node::En(Ent::Speaker) => false,
        _ => return None,
    };
    let mut m = question.clone();
    if listens != agent_is_listener {
        for node in &mut m.nodes {
            if let Node::En(who) = node {
                *who = match *who {
                    Ent::Speaker => Ent::Addressee,
                    Ent::Addressee => Ent::Speaker,
                    _ => continue,
                };
            }
        }
        m = m.canonical();
    }
    m.validate().ok()?;
    let plan = super::speech::plan_of_message(&m, super::Register::Plain)?;
    Some(Analysis::from_reading(Reading { utt: plan.utt, confidence: 80, certainty: plan.certainty }))
}

pub use crate::voice::fragment;

/// Whether the message asks of the speaker's own past asking without saying who was asked, the topic and the time as they are;
/// the one addressed is then put there.
pub fn asks_whoever(m: &mut Message) -> bool {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let at = |r: Role| roles.iter().find(|p| p.0 == r).map(|p| usize::from(p.1.0));
    let is = |r: Role, e: Ent| at(r).and_then(|i| m.nodes.get(i)) == Some(&Node::En(e));
    let past = matches!(attrs.tense, Some((Tense::Past, _))) && *concept == Concept::Ask.mcl();
    let earlier = at(Role::Time).and_then(|i| m.nodes.get(i)).is_some_and(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if mcl::legend::name_of(*concept) == "Earlier"));
    let named = is(Role::Topic, Ent::Unknown) || at(Role::Until).is_some() || earlier;
    if !past || named || !is(Role::Agent, Ent::Speaker) || !(is(Role::Recipient, Ent::Unknown) || is(Role::Recipient, Ent::Addressee)) {
        return false;
    }
    let Some(whom) = at(Role::Recipient) else { return false };
    m.nodes[whom] = Node::En(Ent::Addressee);
    *m = m.canonical();
    m.validate().is_ok()
}

/// A location question whose topic is the addressee's place of work.
pub fn work_location() -> Analysis {
    let mut content = Content::new(Concept::WorkV);
    content.agent = Arg::Addressee;
    content.place = Arg::Asked;
    Analysis::from_reading(super::read::question_reading((Act::AskWh(Wh::Where), content)))
}

/// Keep all the roles and attributes of the previous question. Check that
/// the substituted noun really filled its topic, never a time or participant.
pub fn follow_question(m: Message, expected: Concept, item: Concept) -> Option<Analysis> {
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if m.act != mcl::Act::AskIf || *concept != expected.mcl() || m.validate().is_err() {
        return None;
    }
    let role = |r| m.nodes.get(roles.iter().find(|p| p.0 == r)?.1.0 as usize);
    let mut c = Content::new(expected);
    let slot = match expected {
        Concept::Ask if matches!(attrs.tense, Some((Tense::Past, _)))
            && role(Role::Agent) == Some(&Node::En(Ent::Speaker)) && role(Role::Recipient) == Some(&Node::En(Ent::Addressee)) => {
            c.agent = Arg::Speaker;
            c.patient = Arg::Addressee;
            Role::Topic
        }
        Concept::Have if plain_present(attrs) && roles.len() == 2 && role(Role::Agent) == Some(&Node::En(Ent::Addressee)) => {
            c.agent = Arg::Addressee;
            Role::Theme
        }
        _ => return None,
    };
    if !matches!(role(slot), Some(Node::En(Ent::Desc { concept, .. })) if *concept == item.mcl()) {
        return None;
    }
    c.thing = Arg::Thing { concept: item, det: super::Det::Bare, referent: None };
    Some(structured(Act::AskIf, c, m))
}

/// Whether an event says nothing but the present state, as a bare reading or as the implied defaults fill it
/// ("Do you have bread?" is `t:now a:state` once heard).
fn plain_present(attrs: &Attrs) -> bool {
    attrs.modality == mcl::Modality::None
        && !attrs.negative
        && matches!(attrs.tense, None | Some((Tense::Now, None)))
        && matches!(attrs.aspect, None | Some(mcl::Aspect::State))
}

/// The cause of the question's main event is the single open answer.
fn reason(mut nodes: Vec<Node>) -> Message {
    let open = nodes.len() as u8;
    let cause = open + 1;
    let effect = open + 2;
    nodes.push(Node::En(Ent::Asked));
    nodes.push(event("Happen", &[(Role::Topic, open)], Attrs::NONE));
    let root = Node::Op {
        op: Op::Because,
        args: vec![NodeId(effect), NodeId(cause)],
    };
    let main = std::mem::replace(&mut nodes[0], root);
    nodes.push(main);
    message(mcl::Act::AskWh, nodes)
}

fn event(name: &str, roles: &[(Role, u8)], attrs: Attrs) -> Node {
    Node::Ev {
        concept: legend::concept(name).expect("known dialogue event"),
        roles: roles.iter().map(|&(role, id)| (role, NodeId(id))).collect(),
        attrs,
    }
}

fn message(act: mcl::Act, nodes: Vec<Node>) -> Message {
    Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes,
        names: Vec::new(),
    }
}

fn structured(act: Act, mut content: Content, message: Message) -> Analysis {
    debug_assert!(message.validate().is_ok(), "invalid conversational graph: {}", message.spell());
    content.frame = Some(Frame {
        tense: None,
        aspect: None,
        modality: Modality::None,
        act: None,
        message: Some(Box::new(message.canonical())),
    });
    analysis(act, Some(content))
}

fn analysis(act: Act, content: Option<Content>) -> Analysis {
    let reading = Reading {
        utt: Utterance {
            act,
            content,
            cue: None,
        },
        confidence: 80,
        certainty: Certainty::Sure,
    };
    Analysis {
        readings: vec![reading.clone()],
        unknown: Vec::new(),
        class_only: Vec::new(),
        missing: Vec::new(),
        unsupported: None,
        ambiguous_ref: false,
        sentences: vec![reading],
        alternatives: Vec::new(),
        seq: Default::default(),
        marks: Vec::new(),
    }
}

#[cfg(test)]
mod tests;
