//! Requests and commands the reader already reads ("Can you help me?", "Come with me.", "Wait here.", "Tell me more.",
//! "Can you spare a coin?", "Can I stay here tonight?", "Open the shop."), decided from what is true of the one asked
//! and answered with a reason the composer can say (`because`), never with a bare "No thanks." (packet 2 of
//! docs/measures/gaps.md; the generic reason of docs/dialogs/fixes/F5c.md step 3).
//!
//! The generic reason is a small table, `causes`: for each kind of request the causes that can stand in the way, in
//! the order they are tried. A cause holds or not from `Me` (the hour, the hunger, the routine, the purse, the
//! asker's familiarity), and the first that holds is the reason. A request nothing in the table grounds is not
//! refused: the resident says they did not understand it. Where the game has no such action (nobody follows
//! another, waits on a word, or lets a bed on a word) the answer is a refusal whose reason is real, or a plain
//! statement of what is so; it never promises what the town does not do.
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Quality, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

use super::me::Me;
use super::Said;
use crate::reply::Deed;
use crate::speech::Ground;

/// "Don't tell anyone.": the one addressed is asked not to tell.
pub(crate) fn asks_silence(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    m.act == MAct::Request && attrs.negative && legend::name_of(*concept) == "Tell"
        && roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Addressee)))
}

/// The one asked, the asker and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// How willing the one asked is to talk to the asker, 0 to 100 (`reply::willing_toward` with the bias).
    pub willing: u8,
}

/// What a request asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Req {
    /// "Can you help me?": help with something, not yet said what.
    Help,
    /// "Can I help you?": the asker offers.
    HelpYou,
    /// "Can I work for you?"
    WorkFor,
    /// "Come with me.", "Can you walk with me?": to go along; the town has no one following another.
    Escort(Concept),
    /// "Wait here.", "Stay here.": to stay where they are.
    Wait,
    /// "Can I stay here tonight?", "May I sleep here?"
    Lodge(Concept),
    /// "Open the shop.", "Open the door."
    Open,
    /// "Tell me more.", "Go on.", "Say something.", "Tell me something."
    TellMore,
    /// "Can you spare a coin?", "Can you give me a coin?"
    GiveCoin(Concept),
    /// "Leave me alone."
    LeaveMe,
}

fn thing_is(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

/// Whether the message the content carries is of the event `name` of the legend.
fn event_is(c: &Content, name: &str) -> bool {
    use lingua::mcl::{legend, Node};
    let root = c.frame.as_ref().and_then(|f| f.message.as_ref()).and_then(|m| m.nodes.first());
    matches!(root, Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == name)
}

/// "Tell Alta that I will come.": words for someone else, or a clause to pass on, are no request for more talk.
fn for_another(c: &Content) -> bool {
    use lingua::mcl::{Ent, Node, Role};
    let Some(m) = c.frame.as_ref().and_then(|f| f.message.as_ref()) else { return false };
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    roles.iter().any(|(r, id)| match (r, m.nodes.get(usize::from(id.0))) {
        (Role::Recipient, Some(Node::En(e))) => !matches!(e, Ent::Speaker),
        (Role::Topic, Some(Node::Ev { .. } | Node::Op { .. })) => true,
        _ => false,
    })
}

pub fn want(act: Act, c: &Content) -> Option<Req> {
    let me_asked = c.agent == Arg::Addressee;
    // "Will you come with me?" asks the same as "Come with me.": both are answered as a request to come along. "Come here." and
    // "Come back." name no goal, and it is the asker.
    let nowhere = act == Act::Request && c.pred == Concept::Come && c.thing == Arg::None && c.patient == Arg::None && c.place == Arg::None;
    let escort = matches!(c.pred, Concept::Come | Concept::Go) && me_asked && (c.thing == Arg::Speaker || c.patient == Arg::Speaker || nowhere);
    if c.neg || stance(act, c) == Some(Stance::Report) || !(act == Act::Request || (act == Act::AskIf && escort)) {
        return None;
    }
    match c.pred {
        Concept::HelpV if me_asked => Some(Req::Help),
        Concept::Ask if c.agent == Arg::Speaker && c.patient == Arg::Addressee && thing_is(&c.thing, &[Concept::Thing]) => Some(Req::Help),
        Concept::HelpV if c.agent == Arg::Speaker && c.patient == Arg::Addressee => Some(Req::HelpYou),
        Concept::WorkV if c.agent == Arg::Speaker && c.patient == Arg::Addressee => Some(Req::WorkFor),
        Concept::Come | Concept::Go if escort => Some(Req::Escort(c.pred)),
        // the content has no verb "to wait" of its own: the event is in the message it carries
        Concept::Do if me_asked && event_is(c, "Wait") => Some(Req::Wait),
        Concept::Stay if me_asked => Some(Req::Wait),
        Concept::Stay | Concept::Sleep | Concept::Rest if c.agent == Arg::Speaker => Some(Req::Lodge(c.pred)),
        Concept::Open if me_asked && matches!(c.thing, Arg::Thing { .. }) => Some(Req::Open),
        Concept::Say if me_asked && !for_another(c) && (matches!(c.thing, Arg::None | Arg::Unknown) || thing_is(&c.thing, &[Concept::Thing])) => Some(Req::TellMore),
        Concept::Tell if me_asked && !for_another(c) && thing_is(&c.thing, &[Concept::Thing]) => Some(Req::TellMore),
        Concept::Give if me_asked && (c.thing == Arg::None || thing_is(&c.thing, &[Concept::Coin])) => Some(Req::GiveCoin(Concept::Give)),
        Concept::Leave if me_asked && (c.patient == Arg::Speaker || c.thing == Arg::Speaker) => Some(Req::LeaveMe),
        _ => None,
    }
}

pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

/// How a line that sounds like a request for goods is meant, read from the typed reading (the act, the roles, the
/// reported source, the link and the modality of the frame), never from its words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stance {
    /// Asked of the listener, the one it is for said: "Bring me bread.", "Could you bring me bread?" (the polite
    /// form asks the same).
    Ask,
    /// Asked of the listener, but for whom is not said: "Could you bring bread?" Nothing is done before that is asked.
    Open,
    /// Whether the listener is able to: a question, which settles nothing and moves nothing.
    Ability,
    /// Said of what another asked: "He asked if you could bring bread." It asks nothing of the listener.
    Report,
}

/// The stance of a line about bringing or giving goods; none for any other line.
pub fn stance(act: Act, c: &Content) -> Option<Stance> {
    use lingua::mcl::{Modality, Op};
    if !matches!(c.pred, Concept::Bring | Concept::Give) {
        return None;
    }
    let reported = c.source != Arg::None
        || c.link.as_ref().is_some_and(|l| matches!(l.op, Op::Says | Op::AsksWhether | Op::AsksFor(_)));
    if reported {
        return Some(Stance::Report);
    }
    if c.agent != Arg::Addressee || c.neg {
        return None;
    }
    let able = c.frame.as_ref().is_some_and(|f| matches!(f.modality, Modality::Can | Modality::May));
    match act {
        Act::Request if c.patient == Arg::Speaker => Some(Stance::Ask),
        Act::Request if c.patient == Arg::None => Some(Stance::Open),
        Act::AskIf if able => Some(Stance::Ability),
        _ => None,
    }
}

/// Familiarity below which the asker is a stranger to the one asked.
const STRANGER_BELOW: i32 = 15;

/// What can stand in the way of a request; each holds or not from the facts of the one asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    /// At work now: "I am working."
    Working,
    Hungry,
    /// The small hours: "It is late."
    Late,
    /// The routine moves them on soon: "I am going to work."
    Leaving,
    /// The asker is unknown to them: "I don't know you."
    Stranger,
    /// Always true of anyone: "I need coins."
    NeedsCoins,
    /// Always true: they have a place and a work of their own: "I work at X."
    Duty,
}

/// The reasons that can stand in the way of each kind of request, in the order they are tried (the generic
/// reason of F5c step 3, as data). A request of a kind not listed has none and is not refused with one.
pub fn causes(req: Req) -> &'static [Cause] {
    match req {
        Req::Help | Req::TellMore => &[Cause::Hungry, Cause::Late, Cause::Leaving],
        Req::Escort(_) => &[Cause::Late, Cause::Working, Cause::Hungry, Cause::Leaving, Cause::Duty],
        Req::Wait => &[Cause::Leaving],
        Req::GiveCoin(_) => &[Cause::Stranger, Cause::NeedsCoins],
        Req::Lodge(_) | Req::Open | Req::HelpYou | Req::WorkFor | Req::LeaveMe => &[],
    }
}

/// Whether a cause may be told to this asker: what is private to the body or the purse is told to one they know, and
/// not to a stranger, who is given a reason of the hour, the work or the acquaintance instead, or none.
pub(crate) fn disclosable(cause: Cause, me: &Me) -> bool {
    !matches!(cause, Cause::Hungry | Cause::NeedsCoins) || me.familiarity >= STRANGER_BELOW
}

/// The clause that says why, when the cause holds for `me` (`work` is the name of their place of work).
pub(crate) fn because(cause: Cause, me: &Me, work: &str) -> Option<Say> {
    let said = |pred: Concept| Say::new(Act::Assert, pred).agent(Np::Speaker);
    match cause {
        Cause::Working if me.working && me.at_work => Some(said(Concept::WorkV).ongoing()),
        Cause::Hungry if me.hungry() => Some(said(Concept::Be).quality(Quality::Hungry)),
        Cause::Late if me.late() => Some(Say::new(Act::Assert, Concept::Be).agent(Np::Dummy).quality(Quality::Late)),
        Cause::Leaving if me.next_in <= 30 => match me.next {
            world::Activity::Work => Some(said(Concept::Go).place(Np::Bare(Concept::Work)).ongoing()),
            world::Activity::Sleep => Some(said(Concept::Want).thing(Np::Bare(Concept::Sleep))),
            world::Activity::Meal => Some(said(Concept::Want).thing(Np::Bare(Concept::Eat))),
            _ => None,
        },
        Cause::Stranger if me.familiarity < STRANGER_BELOW => Some(said(Concept::Know).patient(Np::Addressee).no()),
        Cause::NeedsCoins => Some(said(Concept::Need).thing(Np::Bare(Concept::Coin))),
        Cause::Duty if !work.is_empty() => Some(said(Concept::WorkV).place(Np::Name(work.to_string()))),
        _ => None,
    }
}

/// The first cause of the request that holds, as the reason of a refusal of `pred`; none when none holds.
pub(super) fn refusal(a: &Ask, req: Req, pred: Concept, me: &Me) -> Option<SpeechPlan> {
    let world = a.g.sim.world();
    let work = world.people.get(a.me.index()).map(|p| world.place(p.work).name.clone()).unwrap_or_default();
    // Of the causes that hold, the strongest, or the next one by a seeded draw: a person has several reasons at once.
    let holds: Vec<Cause> = causes(req).iter().copied().filter(|c| because(*c, me, &work).is_some()).collect();
    let holding: Vec<Say> = holds.iter().filter(|c| disclosable(**c, me)).filter_map(|c| because(*c, me, &work)).collect();
    // A cause that holds and may not be told (the body or the purse, to a stranger) still stands in the way: the refusal
    // is made and gives the reason that is true of the same asker and may be told, that they are not known.
    if holding.is_empty() && !holds.is_empty() {
        let said = Say::new(Act::Refuse, pred).agent(Np::Speaker).register(a.reg);
        return Some(match because(Cause::Stranger, me, &work) {
            Some(why) => said.because(why).said(),
            None => said.said(),
        });
    }
    let pick = super::me::draw(a.g, a.me, a.asker, a.now, 4, holding.len().min(2));
    let why = holding.into_iter().nth(pick)?;
    Some(Say::new(Act::Refuse, pred).agent(Np::Speaker).because(why).register(a.reg).said())
}

/// The refusal of any request the reader read and no arm grounds: with a reason from the hour or the body when
/// one holds, else none (the caller then says it did not understand, which is honest: nothing grounds it).
pub fn generic_refusal(a: &Ask, c: &Content) -> Option<SpeechPlan> {
    // Only what is asked of the resident is refused for a reason of the body or the hour; work does not stand in the way
    // of an ordinary request (a keeper answers at the counter), and a line that asks nothing of them is not a request.
    if c.agent != Arg::Addressee {
        return None;
    }
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let holds: Vec<Cause> = [Cause::Late, Cause::Hungry].into_iter().filter(|k| because(*k, &me, "").is_some()).collect();
    match holds.iter().find(|k| disclosable(**k, &me)).and_then(|k| because(*k, &me, "")) {
        Some(why) => Some(Say::new(Act::Refuse, c.pred).agent(Np::Speaker).because(why).register(a.reg).said()),
        // A cause that may not be told to this asker: refused, with the reason that may be told (they are not known).
        None if !holds.is_empty() => {
            let said = Say::new(Act::Refuse, c.pred).agent(Np::Speaker).register(a.reg);
            Some(match because(Cause::Stranger, &me, "") {
                Some(why) => said.because(why).said(),
                None => said.said(),
            })
        }
        None => None,
    }
}

/// The reason of a refusal this file made, as a message (docs/lingua.md 22.16): the cause the plan carries, or, for a
/// refusal that names none (the one asked was not willing), what the relation to the asker decides. `None` for a plan that
/// refuses nothing, or whose cause no valid message says whole.
pub(crate) fn reason_of(a: &Ask, plan: &SpeechPlan) -> Option<lingua::mcl::Message> {
    if plan.utt.act != Act::Refuse {
        return None;
    }
    match plan.utt.content.as_ref().and_then(|c| c.reason.as_deref()) {
        Some(cause) => super::own::reason_message(cause),
        None => super::own::refusal_reason(a.me, a.asker, a.g, false),
    }
}

/// The decision for a request of this file's: the plan and the deed it carries.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<(SpeechPlan, Option<Deed>)> {
    let req = want(act, c)?;
    let me = Me::of(a.me, a.asker, a.now, a.g)?;
    let world = a.g.sim.world();
    let p = world.people.get(a.me.index())?;
    let said = |s: Say| s.register(a.reg).said();
    Some(match req {
        // Willing, fed, not about to leave: "What do you need?"; else the reason they cannot now.
        Req::Help => match refusal(a, req, Concept::HelpV, &me) {
            Some(r) => (r, None),
            None if a.willing >= 45 => (crate::reply::ask_need(a.reg), None),
            None => (said(Say::new(Act::Refuse, Concept::HelpV).agent(Np::Speaker)), None),
        },
        Req::HelpYou => (said(Say::new(Act::Assert, Concept::Need).agent(Np::Speaker).thing(Np::Bare(Concept::Help)).no()), None),
        Req::WorkFor => (said(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Work)).no()), None),
        // Nobody follows another in this town: a refusal with the real reason, the work they have to do last.
        Req::Escort(pred) => (refusal(a, req, pred, &me)?, None),
        // They stay where the routine keeps them, and say so; with the routine about to move them, they say why not.
        Req::Wait => match refusal(a, req, Concept::Stay, &me) {
            Some(r) => (r, None),
            None => {
                let here = world.place(p.slot_at((a.now.hour() * 60 + a.now.minute()) as u16).place).name.clone();
                (said(Say::new(Act::Assert, Concept::Stay).agent(Np::Speaker).ongoing().place(Np::Name(here))), None)
            }
        },
        // the keeper of the inn answers for its own house
        Req::Lodge(_) if world.place(p.work).kind == world::PlaceKind::Tavern => (crate::infer::lodging(a.me, a.g, a.reg)?, None),
        // A bed is not let on a word: the town's beds are the winter offers, so what is said is what is held.
        Req::Lodge(pred) => {
            let at = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
            // To sleep, asked of one who does not work at the inn: where one can is told, "there" bound or not.
            match super::place::known_inn(&at).filter(|inn| pred == Concept::Sleep && world.place(p.work).name != *inn) {
                Some(inn) => (said(Say::new(Act::Offer, Concept::Sleep).agent(Np::Addressee).place(Np::Name(inn))), None),
                None => (said(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Room)).no()), None),
            }
        }
        Req::Open => {
            let thing = match &c.thing {
                Arg::Thing { concept, .. } => *concept,
                _ => Concept::Shop,
            };
            if me.at_work && me.working {
                (said(Say::new(Act::Assert, Concept::Be).agent(Np::The(thing)).quality(Quality::Shut).no()), None)
            } else if me.late() {
                (said(Say::new(Act::Assert, Concept::Be).agent(Np::The(thing)).quality(Quality::Shut)), None)
            } else {
                (said(Say::new(Act::Assert, Concept::WorkV).agent(Np::Speaker).place(Np::This(Concept::Place)).no()), None)
            }
        }
        Req::TellMore => {
            if let Some(r) = refusal(a, req, Concept::Tell, &me) {
                return Some((r, None));
            }
            // What the listener holds of the town, as for "What happened?"; nothing held is said so.
            let mut what = Content::new(Concept::Happen);
            what.thing = Arg::Asked;
            let ask = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
            match super::news::reply(&ask, Act::AskWh(lingua::acts::Wh::What), &what) {
                Some(p) if p.utt.act != Act::Clarify && p.certainty != lingua::marks::Certainty::DontKnow => (p, None),
                _ => (said(Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::News)).no()), None),
            }
        }
        Req::GiveCoin(pred) => (refusal(a, req, pred, &me)?, None),
        Req::LeaveMe => (said(Say::bare(Act::Farewell)), Some(Deed::Leave)),
    })
}

#[cfg(test)]
mod silence_tests {
    #[test]
    fn only_a_request_not_to_tell_asks_for_silence() {
        let line = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 neg | n1 En addressee | n2 En D Person | n3 Nx 0+0";
        let parse = |text: &str| lingua::mcl::Message::parse(text).expect("a message");
        assert!(super::asks_silence(&parse(line)));
        assert!(!super::asks_silence(&parse(&line.replace(" neg ", " "))));
    }
}
