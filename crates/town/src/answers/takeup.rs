//! Taking up a posted request by speech (docs/lingua.md 22.14): "I will kill the boar for 15 coins." said to one who backs
//! the request is an offer to do it. The one asked weighs the speaker as they weigh anyone who takes it up from the menu
//! (`request::decide`), says the answer, and the deed `TakeUp` has `Life` write the same terms down; "Yes." to a counter
//! is `Accept`. A line that does not name a request the resident backs, or names the wrong one, is never agreed to: the
//! resident says what they back, or that they know of nothing. Only what is true of the request book is said.
use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use world::Who;

use crate::reply::Deed;
use super::Said;
use crate::report::Answer;
use crate::request::{decide, Request};
use crate::speech::Ground;

/// The one asked, the speaker and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// The last line this resident said in the talk, which tells whether the request is the one in talk.
    pub again: Option<&'a SpeechPlan>,
}

/// How the offer names the request.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Named {
    /// "I will kill the boar": the deed itself.
    Deed,
    /// "I can do it": only the request in talk.
    It,
    /// "I can kill it": the kill asked by the request in talk.
    Slay,
}

/// The offer read: how it names the request, and the coins said. A sum put to one who backs the request in talk
/// ("Make it fifteen.", "Can you do fifteen?") is the offer to do it for that sum: the same terms the menu's "Offer to
/// do it for" writes (packet L3).
fn offer(act: Act, c: &Content) -> Option<(Named, Option<u32>)> {
    if !matches!(act, Act::Promise | Act::Offer | Act::Propose) || c.neg || c.agent != Arg::Speaker || c.source != Arg::None || c.link.is_some() {
        return None;
    }
    let beast = is_beast;
    match c.pred {
        Concept::Kill if act != Act::Propose && (beast(&c.patient) || beast(&c.thing)) => Some((Named::Deed, c.coins)),
        Concept::Kill if act != Act::Propose && matches!(c.patient, Arg::Unknown | Arg::Third(2)) => Some((Named::Slay, c.coins)),
        Concept::Do if act != Act::Propose && c.patient == Arg::None => Some((Named::It, c.coins)),
        // A sum: only the request in talk can be meant (`counters_a_request` checks there is one).
        Concept::Pay if act == Act::Propose && c.coins.is_some() => Some((Named::It, c.coins)),
        _ => None,
    }
}

/// True when the line is an offer to do a request, which this file answers.
pub fn asks(act: Act, c: &Content) -> bool {
    act != Act::Propose && offer(act, c).is_some_and(|(named, _)| named != Named::Slay)
}

/// "I can kill it for you.": "it" is the beast a request asks to be killed, one backed here or posted on the board.
pub fn slays_in_talk(a: &Ask, act: Act, c: &Content) -> bool {
    offer(act, c).is_some_and(|(named, _)| named == Named::Slay)
        && (a.g.requests.iter().any(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim) && kills_beast(r))
            || posted_to(a, kills_beast).is_some() || beast_killed(a).is_some())
}

/// Who killed the beast, as held, once its trouble is over: what one who offers to kill it is told.
fn beast_killed(a: &Ask) -> Option<SpeechPlan> {
    let ask = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    super::news::beast_killed(&ask)
}

/// What the posted job against the beast pays, for one who backs none.
pub(crate) fn posted_pay(a: &Ask) -> Option<SpeechPlan> {
    let r = posted_to(a, kills_beast).filter(|r| r.reward() > 0)?;
    Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).certainty(Certainty::Sure).register(a.reg).said())
}

/// The posted request a line means to one who backs none: the one in talk, else the only one of its kind on the board.
pub(super) fn posted_to<'a>(a: &Ask<'a>, fits: fn(&Request) -> bool) -> Option<&'a Request> {
    if a.g.requests.iter().any(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim)) {
        return None;
    }
    let open = || a.g.requests.iter().filter(|r| r.open() && !r.beast_gone(a.g.sim) && r.author != a.asker && fits(r));
    open().find(|r| in_talk(a, r)).or_else(|| {
        let mut all = open();
        all.next().filter(|_| all.next().is_none())
    })
}

/// Whom the notice sends a taker to: "You should ask Alta Garr.", its author.
pub(crate) fn referral(a: &Ask, r: &Request) -> Option<SpeechPlan> {
    let author = a.g.sim.world().people.get(r.author.index())?;
    Some(Say::new(Act::Assert, Concept::Ask).agent(Np::Addressee).patient(Np::Name(author.name.clone()))
        .verb_group(None, None, lingua::mcl::Modality::Should).certainty(Certainty::Sure).register(a.reg).plan())
}

/// The pay after that very line: "The job pays 28 coins."
pub(crate) fn referral_pay(a: &Ask, said: &SpeechPlan) -> Option<SpeechPlan> {
    let r = a.g.requests.iter().find(|r| r.open() && !r.backs(a.me) && r.reward() > 0 && referral(a, r).as_ref() == Some(said))?;
    Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).certainty(Certainty::Sure).register(a.reg).said())
}

/// "I will take the job." to one who backs nothing, right after the job was said.
pub fn takes_unbacked(a: &Ask, act: Act, c: &Content) -> bool {
    matches!(act, Act::Promise | Act::Offer) && !c.neg && c.agent == Arg::Speaker && c.pred == Concept::Take
        && matches!(c.thing, Arg::Thing { concept: Concept::Job, .. })
        && job_said(a).is_some()
}

/// The request whose work line or reward was the last line, when the one asked backs none.
pub(crate) fn job_said<'a>(a: &Ask<'a>) -> Option<&'a Request> {
    let said = a.again.and_then(|p| p.utt.content.as_ref())?;
    let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    posted_to(a, |_| true).filter(|r| super::news::work_line(&news, r).utt.content.as_ref() == Some(said) || said.coins == Some(u32::from(r.reward())))
}

/// True when the line is a sum put as a counter ("Make it fifteen."): the reader's `Propose` of a payment.
pub fn counters(act: Act, c: &Content) -> bool {
    act == Act::Propose && offer(act, c).is_some()
}

/// True when the line is a counter of the request in talk: a sum, and one open request this resident backs that the
/// last line said was. The game sends such a line here only when no price of goods is open between the two
/// (`reply::respond::takeup`); `reply` then weighs it as the menu's offer of terms is weighed.
pub fn counters_a_request(a: &Ask, act: Act, c: &Content) -> bool {
    counters(act, c) && a.g.requests.iter().any(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim) && in_talk(a, r))
}

/// A cut of meat held out to the resident.
pub fn meat_gift(act: Act, c: &Content) -> bool {
    if c.neg || c.link.is_some() || !matches!(c.thing, Arg::Thing { concept: Concept::Meat, .. }) {
        return false;
    }
    // the rule `offer-thing` (data/intentions.txt) has made "Do you want the meat?" an offer to give it
    if act == Act::Offer && c.pred == Concept::Give {
        return c.agent == Arg::Speaker;
    }
    if c.agent != Arg::Addressee {
        return false;
    }
    // A plain statement ("You have the meat.") says what is so and gives nothing: only a permission
    // ("You can have the meat.", "You may take it.") held out as a statement is a gift. The reader keeps the modal in the
    // attributes of the message the frame carries (the frame's own field stays empty), so both are looked at.
    let permits = || {
        let allowed = |m: lingua::mcl::Modality| matches!(m, lingua::mcl::Modality::Can | lingua::mcl::Modality::May);
        c.frame.as_ref().is_some_and(|f| {
            allowed(f.modality)
                || f.message.as_ref().is_some_and(|m| matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { attrs, .. }) if allowed(attrs.modality)))
        })
    };
    match c.pred {
        Concept::Want => act == Act::Offer,
        Concept::Have | Concept::Take => match act {
            Act::Assert => permits(),
            Act::Offer | Act::Propose | Act::Request => true,
            _ => false,
        },
        _ => false,
    }
}

#[cfg(test)]
mod meat_tests {
    use super::*;
    use lingua::marks::Det;
    use lingua::speech_plan::Frame;
    use lingua::mcl::Modality;

    fn held_out(pred: Concept, modality: Option<Modality>) -> Content {
        let mut c = Content::new(pred);
        c.agent = Arg::Addressee;
        c.thing = Arg::Thing { concept: Concept::Meat, det: Det::The, referent: None };
        c.frame = modality.map(|modality| Frame { tense: None, aspect: None, modality, act: None, message: None });
        c
    }

    #[test]
    fn a_plain_statement_of_having_the_meat_is_not_a_gift_but_a_permission_is() {
        let plain = held_out(Concept::Have, Some(Modality::None));
        assert!(!meat_gift(Act::Assert, &plain), "\"You have the meat.\" gives nothing");
        assert!(!meat_gift(Act::Assert, &held_out(Concept::Have, None)), "no verb group: not a permission");
        for m in [Modality::Can, Modality::May] {
            assert!(meat_gift(Act::Assert, &held_out(Concept::Have, Some(m))), "\"You can have the meat.\" ({m:?})");
        }
        assert!(!meat_gift(Act::Assert, &held_out(Concept::Have, Some(Modality::Must))));
        // an offer or a request is meant to be taken up whatever the verb group says
        assert!(meat_gift(Act::Offer, &plain));
        let mut denied = held_out(Concept::Have, Some(Modality::Can));
        denied.neg = true;
        assert!(!meat_gift(Act::Assert, &denied));
    }
}

/// True when the request asks for the boar (or a beast) to be killed.
pub(super) fn kills_beast(r: &Request) -> bool {
    let g = r.want.gist();
    matches!(g.verb, "Kill" | "Hunt") && matches!(g.patient, Who::Beast(_) | Who::SomeBeast)
}

/// The open request of this resident's the speaker's last terms are a counter to: only when there is one.
pub fn open_counter(me: PersonId, asker: PersonId, requests: &[Request]) -> Option<(u32, u16)> {
    let mut held = requests.iter().filter(|r| r.open() && r.terms_of(asker).is_some_and(|t| t.with == me && t.answer == Answer::Counter));
    let r = held.next()?;
    held.next().is_none().then(|| (r.id, r.terms_of(asker).map_or(0, |t| t.reward)))
}

/// The open counter, when the last line this resident said is that offer (act Offer, verb Pay, the same coins): a bare
/// "yes" to anything else accepts nothing.
pub fn counter_in_talk(me: PersonId, asker: PersonId, requests: &[Request], again: Option<&SpeechPlan>) -> Option<(u32, u16)> {
    let (id, reward) = open_counter(me, asker, requests)?;
    let said = again?;
    let c = said.utt.content.as_ref()?;
    (said.utt.act == Act::Offer && c.pred == Concept::Pay && c.coins == Some(u32::from(reward))).then_some((id, reward))
}

/// "Yes." to a counter: the terms are agreed at the sum countered with.
pub fn accept(a: &Ask) -> Option<(SpeechPlan, Deed)> {
    let (id, reward) = counter_in_talk(a.me, a.asker, a.g.requests, a.again)?;
    let r = a.g.requests.iter().find(|r| r.id == id)?;
    let said = pay_say(r, u32::from(reward)).register(a.reg).said();
    Some((said, Deed::Accept { id }))
}

/// The answer to an offer to do a request, and the deed that writes the terms.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<(SpeechPlan, Option<Deed>)> {
    let (named, said) = offer(act, c)?;
    let mine: Vec<&Request> = a.g.requests.iter().filter(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim)).collect();
    let talked = |r: &Request| in_talk(a, r);
    let found: Vec<&Request> = match named {
        Named::Deed => mine.iter().copied().filter(|r| kills_beast(r)).collect(),
        Named::It => mine.iter().copied().filter(|r| talked(r)).collect(),
        Named::Slay => mine.iter().copied().filter(|r| kills_beast(r)).collect(),
    };
    let one = match (named, found.as_slice(), mine.as_slice()) {
        (Named::Deed, [r], _) => Some(*r),
        (Named::It, [r], [_]) => Some(*r),
        (Named::Slay, [r], _) => Some(*r),
        _ => None,
    };
    let Some(r) = one else {
        // Backed by others: the taker is sent to the one who posted it.
        let fits: fn(&Request) -> bool = match named {
            Named::Deed | Named::Slay => kills_beast,
            Named::It => |_| true,
        };
        if let Some(said) = posted_to(a, fits).and_then(|r| referral(a, r)) {
            return Some((said, None));
        }
        // Not one request that is plainly meant: say what is open, or that nothing is known of.
        let ask = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
        let plan = super::news::work_request(&ask).map(|r| super::news::work_line(&ask, r)).unwrap_or_else(|| match named {
            // "I'll do it." with no request open: the word is taken, and nothing is owed.
            Named::It => Say::bare(Act::Accept).certainty(Certainty::Sure).register(a.reg).said(),
            // the beast is dead: who killed it; one still about, with no notice up, is welcome help
            Named::Deed | Named::Slay => beast_killed(a).unwrap_or_else(|| match a.g.sim.trouble() {
                Some(_) => Say::bare(Act::Thank).register(a.reg).said(),
                None => crate::answers::nonanswer::not_known(None, a.reg),
            }),
        });
        return Some((plan, None));
    };
    Some(terms(a, r, said))
}

/// "I will take the job.": the request `id` is taken up with one who backs it, however the talk named it.
pub(crate) fn take(a: &Ask, id: u32) -> Option<(SpeechPlan, Option<Deed>)> {
    let r = a.g.requests.iter().find(|r| r.id == id && r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim))?;
    let (said, deed) = terms(a, r, None);
    Some((said, deed))
}

/// The one open request this resident backs, when there is just one.
pub(crate) fn sole_backed(me: PersonId, g: &Ground) -> Option<u32> {
    let mut mine = g.requests.iter().filter(|r| r.open() && r.backs(me) && !r.beast_gone(g.sim));
    let r = mine.next()?;
    mine.next().is_none().then_some(r.id)
}

/// The pay of `r` as one who backs it says it: their own promise when they alone back it, else what the job pays.
pub(super) fn pay_say(r: &Request, coins: u32) -> Say {
    if r.backers.len() == 1 {
        Say::new(Act::Promise, Concept::Pay).agent(Np::Speaker).patient(Np::Addressee).coins(coins)
    } else {
        Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(coins)
    }
}

/// The answer to one who offers to do `r`, for the coins said or the posted reward.
fn terms(a: &Ask, r: &Request, said: Option<u32>) -> (SpeechPlan, Option<Deed>) {
    // Agreed with this resident already: the agreement is said again, nothing is written.
    if let Some(t) = r.terms_of(a.asker).filter(|t| t.answer == Answer::Agree && t.with == a.me) {
        let k = pay_say(r, u32::from(t.reward));
        return (k.certainty(Certainty::Sure).register(a.reg).said(), None);
    }
    let today = a.now.day() as u32;
    if !r.may_offer(a.asker, today) {
        let k = Say::new(Act::Assert, Concept::Ask).agent(Np::Addressee).patient(Np::Speaker).time(Time::Today).verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
        return (k.certainty(Certainty::Sure).register(a.reg).said(), None);
    }
    let ask = said.map_or(r.reward(), |n| n.min(u32::from(u16::MAX)) as u16);
    let seed = a.g.sim.world().params.seed;
    let (answer, reward) = decide(a.g.requests, seed, a.g.sim, a.g.soc, a.me, a.asker, r.id, ask);
    let say = match answer {
        Answer::Agree => pay_say(r, u32::from(reward)),
        // "I can pay you 14 coins.": the realizer drops a modal on `Pay`, an offer says it.
        Answer::Counter => Say::new(Act::Offer, Concept::Pay).agent(Np::Speaker).patient(Np::Addressee).coins(u32::from(reward)),
        // Another has agreed to it: "Tom does it." (the name is the world's, the one who agreed).
        _ if r.terms.iter().any(|t| t.answer == Answer::Agree && t.taker != a.asker) => {
            let other = r.terms.iter().find(|t| t.answer == Answer::Agree && t.taker != a.asker).and_then(|t| a.g.sim.world().people.get(t.taker.index()));
            match other {
                Some(p) => Say::new(Act::Assert, Concept::Do).agent(Np::Name(p.name.clone())).thing(Np::Dummy),
                None => Say::new(Act::Refuse, Concept::HelpV).agent(Np::Speaker),
            }
        }
        // The weighing found the speaker wanting: a refusal (the realizer has no word for "trust" as a verb yet).
        _ => Say::new(Act::Refuse, Concept::HelpV).agent(Np::Speaker),
    };
    let deed = Deed::TakeUp { id: r.id, ask, answer, reward };
    (say.certainty(Certainty::Sure).register(a.reg).said(), Some(deed))
}


/// The reason of a decline of an offer to do a request, as a message (docs/lingua.md 22.16): what the plan itself says
/// ("Tom does it." when another has agreed), else what the relation to the asker decides. `None` when the offer was not
/// declined.
pub(crate) fn decline_reason(a: &Ask, said: &SpeechPlan, deed: Option<&Deed>) -> Option<lingua::mcl::Message> {
    if !matches!(deed, Some(Deed::TakeUp { answer: Answer::Decline, .. })) {
        return None;
    }
    match said.utt.act {
        Act::Refuse => super::own::refusal_reason(a.me, a.asker, a.g, false),
        _ => said.utt.content.as_ref().and_then(super::own::reason_message),
    }
}

/// True when the last line this resident said in the talk was this request: its work line, or one naming its reward.
fn in_talk(a: &Ask, r: &Request) -> bool {
    let Some(said) = a.again.and_then(|p| p.utt.content.as_ref()) else { return false };
    let news = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    // the work line of this request (the deed, said without its reward), or a line that names its reward
    super::news::work_line(&news, r).utt.content.as_ref() == Some(said) || said.coins == Some(u32::from(r.reward()))
        // the referral to its author, and a line that speaks of the beast, are of it too
        || referral(a, r).is_some_and(|p| p.utt.content.as_ref() == Some(said))
        || (kills_beast(r) && [&said.agent, &said.patient, &said.thing].into_iter().any(is_beast))
        // the sum the one asked put forward in a counter of their own is the request too
        || (said.pred == Concept::Pay && said.coins.is_some())
}

/// The questions about the notice itself: "Did you post a notice?", "What is the reward?".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Posted {
    Did,
    Reward,
}

fn is_thing(a: &Arg, concept: Concept) -> bool {
    matches!(a, Arg::Thing { concept: c, .. } if *c == concept)
}

fn posted(act: Act, c: &Content) -> Option<Posted> {
    if c.neg || c.link.is_some() {
        return None;
    }
    match act {
        Act::AskIf if c.pred == Concept::Post && c.agent == Arg::Addressee && is_thing(&c.thing, Concept::Notice) => Some(Posted::Did),
        Act::AskWh(lingua::acts::Wh::What) if c.pred == Concept::Be && is_thing(&c.agent, Concept::Reward) && c.thing == Arg::Asked => Some(Posted::Reward),
        Act::AskWh(lingua::acts::Wh::HowMuch) if c.pred == Concept::Pay && (c.agent == Arg::Addressee || is_thing(&c.agent, Concept::Town)) && matches!(c.thing, Arg::None | Arg::Unknown | Arg::Asked) => Some(Posted::Reward),
        _ => None,
    }
}

/// True when the line asks about the notice this resident posted or backs.
pub fn asks_posted(act: Act, c: &Content) -> bool {
    posted(act, c).is_some()
}

/// The answer from the request book: "Someone should kill the boar for 13 coins." or that they did not post one; the
/// reward of the request in talk, else of the only one they back, else that they do not know.
pub fn reply_posted(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let kind = posted(act, c)?;
    let mine: Vec<&Request> = a.g.requests.iter().filter(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim)).collect();
    let ask = super::news::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g, mentioned: &[] };
    let dont = || crate::answers::nonanswer::not_known(None, a.reg);
    match kind {
        Posted::Did => {
            if mine.iter().any(|r| r.author == a.me) {
                return super::news::request_work(&ask).or_else(|| Some(dont()));
            }
            let did = Say::new(Act::Assert, Concept::Post).agent(Np::Speaker).thing(Np::A(Concept::Notice)).no()
                .verb_group(Some(lingua::mcl::Tense::Past), None, lingua::mcl::Modality::None);
            Some(did.certainty(Certainty::Sure).register(a.reg).said())
        }
        Posted::Reward => {
            let talked: Vec<&&Request> = mine.iter().filter(|r| in_talk(a, r)).collect();
            let r = match (talked.as_slice(), mine.as_slice()) {
                ([r], _) => **r,
                (_, [r]) => *r,
                // With none backed, the notice says it: the one in talk, else the only one.
                (_, []) if posted_to(a, |_| true).is_some() => posted_to(a, |_| true)?,
                // With none backed, a yes-or-no question is not met with "Which job?".
                (_, []) if act == Act::AskIf => return Some(dont()),
                _ => return super::news::pay_asked(&ask).or_else(|| Some(if mine.is_empty() && is_thing(&c.agent, Concept::Town) {
                    // No request is open: there is no reward to name, and no job to ask which.
                    Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::A(Concept::Reward)).no().register(a.reg).said()
                } else if mine.is_empty() && !a.g.requests.iter().any(|r| r.open()) {
                    // with no job there is none is asked about: the need is the work, else there is none
                    super::news::own_need(&ask).unwrap_or_else(|| Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Work)).no().register(a.reg).said())
                } else {
                    lingua::response::Response::WhichJob.plan(a.reg)
                })),
            };
            let k = Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward()));
            Some(k.certainty(Certainty::Sure).register(a.reg).said())
        }
    }
}

fn is_beast(a: &Arg) -> bool {
    matches!(a, Arg::Thing { concept: Concept::Boar | Concept::Animal, .. })
}

/// Whether the line is the speaker's plain report that they killed a beast ("I killed the boar."): not a denial, a report of
/// another's word, or a conditional.
pub(super) fn deed_told(c: &Content) -> bool {
    c.pred == Concept::Kill && c.agent == Arg::Speaker && !c.neg && c.source == Arg::None && c.link.is_none() && (is_beast(&c.patient) || is_beast(&c.thing))
}

/// What a report of the deed ("I killed the boar.") is met with.
pub enum Report {
    /// The parts to say: thanks, and the sum when the speaker took the request up and was agreed with.
    Said(Vec<SpeechPlan>),
    /// The listener holds what belies the kill: the doubt is said (`listening::doubt_reply`).
    Doubt,
}

/// "I killed the boar.": to a taker who agreed, "Thank you." and "I will pay you 13 coins."; to one who took up nothing,
/// "Thank you." alone; when the listener holds the contrary, a doubt. Only for one who backs a request for a kill.
pub fn reported(a: &Ask, c: &Content, norms: bool) -> Option<Report> {
    if !deed_told(c) {
        return None;
    }
    let r = a.g.requests.iter().find(|r| r.open() && r.backs(a.me) && kills_beast(r))?;
    let deed = r.deed_by(a.asker);
    let minds = &a.g.soc.minds;
    let told = minds.held_of(a.me).iter().find(|h| crate::claims::does(&h.claim, &deed)).map(|h| h.claim.clone());
    if let Some(told) = told {
        if minds.held_of(a.me).iter().any(|h| h.evidence >= world::Evidence::Witnessed && crate::claims::belies_kill(&h.claim, &told)) {
            return Some(Report::Doubt);
        }
    }
    // With `norms` the word alone is no proof while the trouble goes on: the meat is asked for, and nothing is promised.
    if norms && crate::plausible::plausible(&deed, a.me, a.asker, a.g).1 == crate::plausible::UNPROVEN {
        let proof = Say::new(Act::AskIf, Concept::Have).agent(Np::Addressee).thing(Np::The(Concept::Meat)).register(a.reg).said();
        return Some(Report::Said(vec![proof]));
    }
    let thanks = Say::bare(Act::Thank).register(a.reg).plan();
    let agreed = r.terms_of(a.asker).filter(|t| t.answer == Answer::Agree);
    Some(Report::Said(match agreed {
        Some(t) => vec![thanks, pay_say(r, u32::from(t.reward)).register(a.reg).said()],
        None => vec![thanks],
    }))
}

#[cfg(test)]
mod counter_tests {
    use super::*;

    fn pay(coins: u32) -> Content {
        let mut c = Content::new(Concept::Pay);
        c.agent = Arg::Speaker;
        c.patient = Arg::Addressee;
        c.coins = Some(coins);
        c
    }

    #[test]
    fn a_proposed_sum_is_a_counter_and_not_an_offer_of_the_deed() {
        let c = pay(15);
        assert!(counters(Act::Propose, &c) && !asks(Act::Propose, &c), "\"Make it fifteen.\" counters the request in talk");
        assert!(!counters(Act::Promise, &c), "a promised payment is not a counter");
        let mut none = pay(15);
        none.coins = None;
        assert!(!counters(Act::Propose, &none), "a proposal without a sum is none");
    }
}
