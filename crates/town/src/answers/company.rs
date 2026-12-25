//! What is put to the resident about being somewhere or doing a thing with the speaker: an invitation to a place, a proposal
//! or a wish for company, a deed asked of its daring. Decided from the message, the routine and the character.
use kernel::PlaceId;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Det, Quality};
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};
use lingua::response::Response;
use lingua::say::{Arg, Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::me::Me;
use super::{plans, requests, Said as _};

/// The answer: the first plan, the sentences after it, and the fixed words of the first when the language has them.
pub(crate) struct Answer {
    pub plan: SpeechPlan,
    pub more: Vec<SpeechPlan>,
    pub words: Option<Response>,
}

fn one(plan: SpeechPlan) -> Option<Answer> {
    Some(Answer { plan, more: Vec::new(), words: None })
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

fn role<'a>(m: &'a Message, roles: &[(Role, NodeId)], r: Role) -> Option<&'a Node> {
    roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id))
}

fn is(n: Option<&Node>, e: Ent) -> bool {
    n == Some(&Node::En(e))
}

fn moving(name: &str) -> bool {
    matches!(name, "Come" | "Go" | "Walk")
}

/// The place an invitation names, as the resident knows it.
fn goal(a: &requests::Ask, m: &Message, n: &Node) -> Option<PlaceId> {
    let at = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    match n {
        Node::En(Ent::Place(p)) => Some(PlaceId(*p)),
        Node::En(Ent::Name(k)) => match super::site::named(&at, m.names.get(usize::from(*k))?) {
            super::site::Named::One(id) => Some(id),
            _ => None,
        },
        Node::En(Ent::Desc { concept, .. }) => {
            let arg = Arg::Thing { concept: lingua::concepts::from_mcl(*concept)?, det: Det::The, referent: None };
            super::place::meant(&at, &arg)
        }
        _ => None,
    }
}

/// Going along is refused as "Come with me." is: nobody follows another, and the reason is the resident's own.
fn declined(a: &requests::Ask, pred: Concept) -> Option<Answer> {
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    one(requests::refusal(a, requests::Req::Escort(pred), pred, &me)?)
}

/// A word to be carried to another ("Tell the smith ..."): said to by the one asked, to neither of the two who talk.
fn errand(m: &Message, n: &Node) -> bool {
    let Node::Ev { concept, roles, attrs } = n else { return false };
    !attrs.negative && matches!(legend::name_of(*concept), "Say" | "Tell")
        && is(role(m, roles, Role::Agent), Ent::Addressee)
        && matches!(role(m, roles, Role::Recipient), Some(Node::En(Ent::Desc { .. } | Ent::Name(_) | Ent::Person(_) | Ent::Unknown)))
}

/// "Will you come to the inn tonight?": yes when the routine has the resident there then, else no and where it will be.
fn invited(a: &requests::Ask, m: &Message, place: PlaceId) -> Option<Answer> {
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    let Some(time) = plans::day_named(m) else {
        let here = p.slot_at((a.now.hour() * 60 + a.now.minute()) as u16).place;
        return if here == place { one(Say::bare(Act::Accept).register(a.reg).said()) } else { declined(a, Concept::Come) };
    };
    let (activity, there) = plans::longest(p, plans::part_of(m).unwrap_or((0, 1440)))?;
    if there == place {
        return one(Say::bare(Act::Accept).register(a.reg).said());
    }
    let instead = plans::at_slot(activity, world.place(there), false)
        .verb_group(Some(Tense::Future), None, Modality::None).time(time).register(a.reg).said();
    Some(Answer { plan: Say::bare(Act::Refuse).register(a.reg).said(), more: vec![instead], words: None })
}

pub(crate) fn reply(a: &requests::Ask, m: &Message) -> Option<Answer> {
    // "Did you go to the inn?" asks what was, which is no invitation and no dare
    if m.nodes.iter().any(|n| matches!(n, Node::Ev { attrs, .. } if attrs.tense.is_some_and(|(t, _)| t == lingua::mcl::Tense::Past) || attrs.aspect == Some(lingua::mcl::Aspect::Done))) {
        return None;
    }
    // "I'd like to stay two nights.": the keeper of an inn answers for its house
    if let Some(Node::Op { op: Op::Wants, args }) = m.nodes.first() {
        if args.iter().any(|id| matches!(node(m, *id), Some(Node::Ev { concept, roles, attrs }) if !attrs.negative
            && matches!(legend::name_of(*concept), "Stay" | "Sleep") && is(role(m, roles, Role::Agent), Ent::Speaker))) {
            if let Some(plan) = crate::infer::lodging(a.me, a.g, a.reg) {
                return Some(Answer { plan, more: Vec::new(), words: None });
            }
        }
        return wished_together(a, m, args);
    }
    if let Some(Node::Op { op, args }) = m.nodes.first() {
        if m.act != MAct::Request {
            return None;
        }
        return match op {
            // "Come and see me tomorrow."
            Op::And if args.iter().any(|id| matches!(node(m, *id), Some(Node::Ev { concept, roles, .. })
                if legend::name_of(*concept) == "Come" && is(role(m, roles, Role::Agent), Ent::Addressee))) => declined(a, Concept::Come),
            // "If you see the smith, tell him ..."
            Op::If(_) if args.get(1).and_then(|id| node(m, *id)).is_some_and(|n| errand(m, n)) => declined(a, Concept::HelpV),
            _ => None,
        };
    }
    if m.act == MAct::Request && m.nodes.first().is_some_and(|n| errand(m, n)) {
        return declined(a, Concept::HelpV);
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if attrs.negative {
        return None;
    }
    let name = legend::name_of(*concept);
    let agent = role(m, roles, Role::Agent);
    let pred = if name == "Come" { Concept::Come } else { Concept::Go };
    // "Could you kill a boar?": a matter of daring. The line may come as a request (its "could" lost) or as a question.
    let asked_of_me = matches!(m.act, MAct::Request | MAct::AskIf) && is(agent, Ent::Addressee);
    if asked_of_me && name == "Kill" {
        let Some(Node::En(Ent::Desc { concept: beast, .. })) = role(m, roles, Role::Patient) else { return None };
        let animal = legend::concept("Animal")?;
        if !lingua::mcl::dict::is_a(*beast, animal) {
            return None;
        }
        let bold = a.g.sim.world().people.get(a.me.index())?.character.risk >= crate::slight::BOLD_RISK;
        let say = Say::new(Act::Assert, Concept::Kill).agent(Np::Speaker).patient(Np::A(lingua::concepts::from_mcl(*beast)?))
            .verb_group(None, None, Modality::Can);
        return one(if bold { say } else { say.no() }.register(a.reg).said());
    }
    // "Would you leave this town?": its work holds it.
    if asked_of_me && name == "Leave" && matches!(role(m, roles, Role::Source), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Town") {
        let me = Me::of(a.me, a.asker, a.now, a.g)?;
        let p = a.g.sim.world().people.get(a.me.index())?;
        let work = a.g.sim.world().place(p.work).name.clone();
        let say = Say::new(Act::Refuse, Concept::Leave).agent(Np::Speaker);
        return one(match requests::because(requests::Cause::Duty, &me, &work) {
            Some(why) => say.because(why).register(a.reg).said(),
            None => say.register(a.reg).said(),
        });
    }
    // "Could you wait a moment?" ("Stay at the inn." names a place and is not this)
    if asked_of_me && name == "Stay" && matches!(role(m, roles, Role::Place), None | Some(Node::En(Ent::Entry(_)))) {
        let me = Me::of(a.me, a.asker, a.now, a.g)?;
        if let Some(no) = requests::refusal(a, requests::Req::Wait, Concept::Stay, &me) {
            return one(no);
        }
        // nothing calls it away: it is where it is
        let world = a.g.sim.world();
        let slot = world.people.get(a.me.index())?.slot_at((a.now.hour() * 60 + a.now.minute()) as u16);
        let here = world.places.get(slot.place.index())?.name.clone();
        return one(Say::new(Act::Assert, Concept::Stay).agent(Np::Speaker).ongoing().place(Np::Name(here)).register(a.reg).said());
    }
    // "Let's go to the well."
    if m.act == MAct::Propose && moving(name) {
        return declined(a, pred);
    }
    // "Can I walk with you?"
    if m.act == MAct::AskIf && moving(name) && is(agent, Ent::Speaker)
        && [Role::Goal, Role::Patient, Role::Side].into_iter().any(|r| is(role(m, roles, r), Ent::Addressee))
    {
        return declined(a, pred);
    }
    // "Can you take me there?" is company asked for; "Could you teach me?" is time asked for: both are declined with a reason.
    if matches!(m.act, MAct::Request | MAct::AskIf) && is(agent, Ent::Addressee) && is(role(m, roles, Role::Theme), Ent::Speaker) {
        if name == "Take" {
            return declined(a, Concept::Go);
        }
        if name == "Teach" {
            return declined(a, Concept::HelpV);
        }
    }
    // "May I ask you something?": leave to speak, given unless one is not willing to talk.
    if matches!(m.act, MAct::Request | MAct::AskIf) && name == "Ask" && matches!(attrs.modality, Modality::May | Modality::Can)
        && is(agent, Ent::Speaker) && is(role(m, roles, Role::Recipient), Ent::Addressee)
        && matches!(role(m, roles, Role::Topic), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Thing")
    {
        if a.willing < 25 {
            return one(Say::bare(Act::Refuse).register(a.reg).said());
        }
        let words = lingua::response::Response::Agreed;
        return Some(Answer { plan: words.plan(a.reg), more: Vec::new(), words: Some(words) });
    }
    // "Will you come to the inn tonight?", "Come to the inn."
    // "Do you go to the inn often?" asks of a habit and invites nobody.
    if matches!(m.act, MAct::Request | MAct::Invite | MAct::AskIf) && matches!(name, "Come" | "Go") && is(agent, Ent::Addressee) && !super::habit::is_habit(m) {
        let to = role(m, roles, Role::Goal)?;
        return invited(a, m, goal(a, m, to)?);
    }
    None
}

/// "Do you want to eat with me?": the act wished has the speaker beside the one asked. Food when hungry, else no and why;
/// going along is declined as any other.
fn wished_together(a: &requests::Ask, m: &Message, args: &[NodeId]) -> Option<Answer> {
    let [who, what] = args else { return None };
    if !matches!(m.act, MAct::AskIf) || !is(node(m, *who), Ent::Addressee) {
        return None;
    }
    let Some(Node::Ev { concept, roles, attrs }) = node(m, *what) else { return None };
    if attrs.negative || !is(role(m, roles, Role::Side), Ent::Speaker) {
        return None;
    }
    let name = legend::name_of(*concept);
    if moving(name) {
        return declined(a, if name == "Come" { Concept::Come } else { Concept::Go });
    }
    if name != "Eat" {
        return None;
    }
    if Me::of(a.me, a.asker, a.now, a.g)?.hungry() && a.willing >= 25 {
        return one(Say::bare(Act::Accept).register(a.reg).said());
    }
    let why = Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Hungry).no();
    one(Say::new(Act::Refuse, Concept::Eat).agent(Np::Speaker).because(why).register(a.reg).said())
}

/// "Here are your 2 coins." to one who is owed nothing: said so, and nothing is taken.
pub(crate) fn unowed(m: &Message, owed: bool, reg: lingua::marks::Register) -> Option<Answer> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let coins = |r: Role| matches!(role(m, roles, r), Some(Node::Nu { coins: true, .. }));
    // "Could you make it five coins?" with no price open: nothing to lower. A thing not yet named ("a cup") is an order.
    if !owed && !attrs.negative && m.act == MAct::Request && legend::name_of(*concept) == "Make" && coins(Role::Amount)
        && matches!(role(m, roles, Role::Theme), Some(Node::En(Ent::Desc { given: true, .. } | Ent::Unknown)))
    {
        return Some(Answer { plan: Say::bare(Act::Refuse).register(reg).said(), more: Vec::new(), words: None });
    }
    if owed || attrs.negative || !matches!(attrs.tense, None | Some((Tense::Now, _))) || !matches!(m.act, MAct::Assert | MAct::Offer)
        || legend::name_of(*concept) != "Give" || !is(role(m, roles, Role::Agent), Ent::Speaker)
        || !is(role(m, roles, Role::Recipient), Ent::Addressee) || !(coins(Role::Theme) || coins(Role::Amount))
    {
        return None;
    }
    let words = Response::NothingOwed { mine: false };
    Some(Answer { plan: words.plan(reg), more: Vec::new(), words: Some(words) })
}
