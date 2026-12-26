//! News and work, answered from what the listener holds (docs/lingua.md 13.6): what
//! happened that was seen or heard, what was read on the board, who needs help, what there is to do.
//! Nothing is read from the world but the names of people and places a held claim names; the board
//! itself is not on the ground of a reply, so "the board" is what the listener has read of it (a claim
//! held as told by no one, one hop from the event: `Board::read` in `board.rs`).
//!
//! What a question wants (`Want`): `News` the newest, most confident event held; `Board` the newest
//! thing read on the board; `Help` a need of help or of goods held of another; `Work` work offered, a
//! place short of hands, else a need. One thing is told, not a list (a plan is one clause). A thing
//! seen or done by the listener, or a deed the listener holds with less than `HELD_AT` percent, is
//! not told. No news held is "Nothing much."; nothing held of the board, of help or of work is
//! "I don't know.".
//!
//! With the switch `memory` on a caller asks through `next_event`: the heaviest news is told
//! first (`news/weight.rs`) and none of them twice in one talk.
//!
//! An event of today is told in the present perfect's place as "today", one of yesterday as
//! "yesterday", an older one as "earlier" (the past tense, no day named).
//!
//! Wording: a theft (took when it was seen, a narration by the general view; stole when it was heard of or held as a
//! report), a gift (gave), a rescue (helped), a blow (attacked), a death (killed), a
//! quarrel (quarrelled with), a fright (frightened) and a beast's ruin of the fields ("A boar ruined
//! the fields."). What was heard from a person is said with the teller's name, as reported speech
//! ("Mara said that Bran stole the bread yesterday."); from someone unnamed, as heard.
//!
//! 5L3c: the reader reads "What news is there?", "Is there any news?", "What happened?", "Has anything
//! happened lately?", "What are people talking about these days?" (the news), "What is on the notice
//! board?" (the board) and "Do you know anyone who needs a hand?" (who needs help), besides "What's
//! new in town?", "Does anyone need help?", "Who needs help?", "Is there work?" and "Is there any
//! work here?". Not read yet, for the language lane: "Has anything interesting happened lately?"
//! ("interesting" is no quality of the legend), "What is there to do around here?" and "Is there
//! anything I could help you with?" (constructions of 5L4).
use kernel::{GameTime, PersonId};
use super::Said;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};
use world::{Evidence, Gist, Who, Stuff, Moment, Site};

use crate::speech::Ground;

/// Confidence in percent from which a claim is told as held; below it only what was heard is told, from here.
pub(crate) const HELD_AT: u32 = 30;
/// Confidence in percent from which it is told flat, and from which a thing read on the board is not "I think".
pub(crate) const SURE_AT: u32 = 80;
pub(crate) const THINK_AT: u32 = 50;

/// The one asked, the asker and the moment.
pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    /// The kinds of thing spoken of in this talk by either side (docs/lingua.md 22.16): said with "the", not "a". Empty where no
    /// talk is at hand, or the player is not the one asking.
    pub mentioned: &'a [lingua::mcl::Concept],
}

/// What a question wants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// "What's new in town?": what happened.
    News,
    /// "What is on the notice board?": what was read there.
    Board,
    /// "Does anyone need help?": who needs a hand.
    Help,
    /// "Is there work?": what there is to do.
    Work,
    /// "Is there any trouble?", "Is there a boar?": only a threat answers.
    Alarm(Concept),
}

fn is_thing(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

/// What the question wants, when it is one of this file's: the shapes the reader gives.
pub fn want(act: Act, c: &Content) -> Option<Want> {
    match (act, c.pred) {
        // "What's new in town?", "What is the news?": the thing asked, new or news.
        (Act::AskWh(Wh::What), Concept::Be) if c.thing == Arg::Asked && !c.neg => {
            if c.quality == Some(lingua::marks::Quality::New) && matches!(c.agent, Arg::Unknown | Arg::None) || is_thing(&c.agent, &[Concept::News]) {
                Some(Want::News)
            } else {
                None
            }
        }
        // "What happened?", "What is happening?", "What are people talking about these days?": the news. What
        // happened on a day, and not lately, is not read (the reader gives no such shape), so no time is asked.
        (Act::AskWh(Wh::What), Concept::Happen) if !c.neg && c.thing == Arg::Asked && !matches!(c.patient, Arg::Thing { .. }) && matches!(c.time, Time::None | Time::Now) => Some(Want::News),
        (Act::AskWh(Wh::What), Concept::Talk)
            if !c.neg && c.thing == Arg::Asked && is_thing(&c.agent, &[Concept::Person]) && matches!(c.time, Time::None | Time::Now) =>
        {
            Some(Want::News)
        }
        // "Has anything happened lately?"
        (Act::AskIf, Concept::Happen) if !c.neg && c.thing == Arg::Unknown && matches!(c.time, Time::None | Time::Now) => Some(Want::News),
        // "What is on the notice board?": the thing asked is on the board.
        (Act::AskWh(Wh::What), Concept::Be) if !c.neg && c.agent == Arg::Asked && is_thing(&c.place, &[Concept::NoticeBoard]) => Some(Want::Board),
        // "Is there any news?", "Is there work?", "Is there any work here?".
        (Act::AskIf, Concept::Be) if !c.neg && c.thing == Arg::None && c.quality.is_none_or(|q| q == lingua::marks::Quality::Near) => {
            if is_thing(&c.agent, &[Concept::News]) {
                Some(Want::News)
            } else if let Arg::Thing { concept: what @ (Concept::Trouble | Concept::Boar), .. } = c.agent {
                Some(Want::Alarm(what))
            } else if is_thing(&c.agent, &[Concept::Work, Concept::Job]) {
                Some(Want::Work)
            } else {
                None
            }
        }
        // "Do you have any jobs?": the reader gives a question of having, before it is one of stock.
        (Act::AskIf, Concept::Have) if !c.neg && c.agent == Arg::Addressee && is_thing(&c.thing, &[Concept::Job, Concept::Work]) => Some(Want::Work),
        // "Does anyone need help?", "Who needs help?".
        (Act::AskIf, Concept::Need) if !c.neg && is_thing(&c.thing, &[Concept::Help]) && matches!(c.agent, Arg::Thing { det: Det::Some, .. }) => Some(Want::Help),
        (Act::AskWh(Wh::Who), Concept::Need) if !c.neg && is_thing(&c.thing, &[Concept::Help]) && c.agent == Arg::Asked => Some(Want::Help),
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| want(act, c).is_some())
}

fn item_concept(t: Stuff) -> Option<Concept> {
    use world::items::Item as I;
    Some(match t {
        Stuff::Coins(_) => Concept::Coin,
        Stuff::Item(i) if i == I::Bread as u8 => Concept::Bread,
        Stuff::Item(i) if i == I::Meat as u8 => Concept::Meat,
        Stuff::Item(i) if i == I::Knife as u8 => Concept::Knife,
        Stuff::Item(i) if i == I::Spear as u8 => Concept::Spear,
        Stuff::Item(i) if i == I::Bow as u8 => Concept::Bow,
        Stuff::Item(i) if i == I::Jerkin as u8 => Concept::Jerkin,
        Stuff::Item(i) if i == I::Coat as u8 => Concept::Coat,
        Stuff::Item(i) if i == I::Draught as u8 => Concept::Draught,
        Stuff::Item(i) if i == I::Tonic as u8 => Concept::Tonic,
        Stuff::Item(i) if i == I::Hide as u8 => Concept::Hide,
        Stuff::Item(i) if i == I::Wood as u8 => Concept::Wood,
        Stuff::Item(i) if i == I::Herbs as u8 => Concept::Herb,
        _ => return None,
    })
}

/// The amount a held thing carries: the number of coins; none for an item.
fn item_amount(t: Stuff) -> Option<u32> {
    match t {
        Stuff::Coins(n) => Some(u32::from(n)),
        _ => None,
    }
}

fn bare(concept: Concept) -> Np {
    Np::Bare(concept)
}

/// A person or the town as the listener says them: "I", "you", a name.
fn who(a: &Ask, r: Who) -> Option<Np> {
    match r {
        Who::Person(p) if p == a.me => Some(Np::Speaker),
        Who::Person(p) if p == a.asker => Some(Np::Addressee),
        Who::Person(p) => a.g.sim.world().people.get(p.index()).map(|q| Np::Name(q.name.clone())),
        Who::Town => Some(Np::The(Concept::Town)),
        _ => None,
    }
}

fn place_of(a: &Ask, w: Site) -> Option<Np> {
    match w {
        Site::At(p) | Site::Near(p) => Some(Np::site(a.g.sim.world().place(p).name.clone(), p.0)),
        _ => None,
    }
}

/// The day of a claim as a time to say: today, yesterday, or "earlier" for any older or vaguer time.
fn time_of(a: &Ask, w: Moment) -> Option<Time> {
    let today = a.now.day() as u32;
    match w {
        Moment::Day(d) if d == today => Some(Time::Today),
        Moment::Day(d) if d + 1 == today => Some(Time::Yesterday),
        Moment::Day(d) | Moment::About(d) if d < today => Some(Time::Earlier),
        Moment::Lately | Moment::LongAgo => Some(Time::Earlier),
        _ => None,
    }
}

/// A beast or a person as the doer or the one done to: a person as `who` says them, a beast as "a boar".
fn doer(a: &Ask, r: Who) -> Option<Np> {
    match r {
        Who::Beast(b) if b == world::social::beast::BOAR => Some(super::common::np_for(a.g.sim.world(), Concept::Boar, a.mentioned.contains(&Concept::Boar.mcl()))),
        Who::Beast(_) | Who::SomeBeast => None,
        // someone not known: the composer says the event in the passive ("Mara was attacked.")
        Who::Someone | Who::Unknown => Some(Np::Unknown),
        r => who(a, r).filter(|g| matches!(g, Np::Name(_) | Np::Speaker | Np::Addressee)),
    }
}

/// The day a claim is about, for ordering: later is newer, none the oldest.
fn day_of(w: Moment) -> u32 {
    match w {
        Moment::Day(d) | Moment::About(d) => d + 1,
        _ => 0,
    }
}

/// What happened, as a clause, where the language has the verb.
///
/// A theft is told as a theft (`Steal`): a report, a rumour or a judgement keeps the word. Only the narration of an
/// observation uses the general view (`Take`), through [`narrated`].
pub(crate) fn event(a: &Ask, f: &Gist) -> Option<Say> {
    event_as(a, f, false, false)
}

/// As [`event`]; with `view` a theft is worded by its general concept, `Take` (narrating what was seen).
///
/// With `from` the one robbed is the patient ("stole the coin from Fala."), not the owner of the thing ("stole Fala's coin."):
/// the clause of a theft has a message of its own only that way, and a line reported from a teller ("Fana said that ...")
/// needs one, or the report would lose its teller.
fn event_as(a: &Ask, f: &Gist, view: bool, from: bool) -> Option<Say> {
    if f.mode != world::Stance::Fact {
        return None;
    }
    let mut k;
    match f.verb {
        "Steal" => {
            // The listener does not confess a theft of their own.
            if f.agent == Who::Person(a.me) {
                return None;
            }
            let verb = if view { Concept::Take } else { Concept::Steal };
            k = Say::new(Act::Assert, verb).agent(who(a, f.agent).filter(|g| *g != Np::The(Concept::Town))?).thing(bare(item_concept(f.thing)?)).qty_if(item_amount(f.thing));
            if let Who::Person(_) = f.patient {
                k = if from { k.patient(who(a, f.patient)?) } else { k.owner(who(a, f.patient)?) };
            }
        }
        "Give" => {
            k = Say::new(Act::Assert, Concept::Give)
                .agent(who(a, f.agent).filter(|g| matches!(g, Np::Name(_) | Np::Speaker | Np::Addressee))?)
                .patient(who(a, f.patient).filter(|g| matches!(g, Np::Name(_) | Np::Speaker | Np::Addressee))?)
                .thing(bare(item_concept(f.thing)?))
                .qty_if(item_amount(f.thing));
        }
        "Aid" => {
            k = Say::new(Act::Assert, Concept::HelpV)
                .agent(who(a, f.agent).filter(|g| matches!(g, Np::Name(_) | Np::Speaker | Np::Addressee))?)
                .patient(who(a, f.patient).filter(|g| matches!(g, Np::Name(_) | Np::Speaker | Np::Addressee))?);
        }
        // A blow, a death, a quarrel: the listener does not tell one of their own doing.
        "Attack" | "Kill" | "Quarrel" | "Insult" => {
            if f.agent == Who::Person(a.me) {
                return None;
            }
            let verb = match f.verb {
                "Attack" => Concept::Attack,
                "Kill" => Concept::Kill,
                _ => Concept::Quarrel,
            };
            k = Say::new(Act::Assert, verb).agent(doer(a, f.agent)?).patient(doer(a, f.patient)?);
        }
        "Frighten" => {
            k = Say::new(Act::Assert, Concept::Frighten).agent(doer(a, f.agent).unwrap_or(Np::Unknown)).patient(doer(a, f.patient)?);
        }
        "Ruin" => {
            let thing = match f.thing {
                Stuff::Fields => Np::The(Concept::Field),
                Stuff::Stores => Np::The(Concept::Food),
                _ => return None,
            };
            k = Say::new(Act::Assert, Concept::Ruin).agent(doer(a, f.agent).unwrap_or_else(|| super::common::np_for(a.g.sim.world(), Concept::Boar, a.mentioned.contains(&Concept::Boar.mcl())))).thing(thing);
        }
        _ => return None,
    }
    // What the beast still does today is said as going on.
    if f.verb == "Ruin" && a.g.sim.trouble().is_some() && time_of(a, f.time) == Some(Time::Today) {
        k = k.verb_group(Some(lingua::mcl::Tense::Now), Some(lingua::mcl::Aspect::Ongoing), lingua::mcl::Modality::None);
    }
    if let Some(p) = place_of(a, f.place) {
        k = k.place(p);
    }
    Some(k.time(time_of(a, f.time)?))
}

/// The clause a maker gives for a held claim. A theft that the listener saw is narrated by its general view
/// ("Bran took Mara's bread yesterday."): an observation says what was done, not what it was called. A theft that
/// was only told, heard of or held as an opinion keeps its own word, `Steal`: a taking is not an accusation.
fn made(a: &Ask, h: &know::Held, make: fn(&Ask, &Gist) -> Option<Say>) -> Option<Say> {
    let g = h.claim.gist();
    let k = make(a, g)?;
    // A theft told by a named person is reported ("Fana said that ..."): its clause then has the victim as patient.
    let k = if g.verb == "Steal" && told_by_name(a, h).is_some() { event_as(a, g, false, true).unwrap_or(k) } else { k };
    narrated(a, h, g).unwrap_or(Some(k))
}

/// The general view of a theft the listener saw (`Some(view)`), or none where the claim is not a witnessed theft.
fn narrated(a: &Ask, h: &know::Held, g: &Gist) -> Option<Option<Say>> {
    if g.verb == "Steal" && matches!(h.evidence, Evidence::Own | Evidence::Witnessed) {
        Some(event_as(a, g, true, false))
    } else {
        None
    }
}

/// A need of help or of goods, held of another: "Yora needs help.", "Yora needs wood at the mill."
fn need(a: &Ask, f: &Gist) -> Option<Say> {
    if f.mode != world::Stance::Fact || f.verb != "Need" || f.agent == Who::Person(a.me) || f.agent == Who::Person(a.asker) {
        return None;
    }
    let agent = who(a, f.agent).filter(|g| *g != Np::Speaker)?;
    let thing = match f.thing {
        Stuff::Help => bare(Concept::Help),
        Stuff::Work => bare(Concept::Work),
        t => bare(item_concept(t)?),
    };
    let mut k = Say::new(Act::Assert, Concept::Need).agent(agent).thing(thing).qty_if(item_amount(f.thing));
    if let Some(p) = place_of(a, f.place) {
        k = k.place(p);
    }
    Some(k)
}

/// Work offered, or a place that wants hands: "A job is at the mill.", "Work is at the mill."
fn job(a: &Ask, f: &Gist) -> Option<Say> {
    if f.mode != world::Stance::Fact {
        return None;
    }
    let place = place_of(a, f.place)?;
    let agent = match (f.verb, f.thing) {
        ("Offer", Stuff::Work) if matches!(f.patient, Who::Unknown | Who::Town) || f.patient == Who::Person(a.asker) =>
            Np::A(Concept::Job),
        ("Need", Stuff::Help | Stuff::Work) if f.agent == Who::Town => bare(Concept::Work),
        _ => return None,
    };
    Some(Say::new(Act::Assert, Concept::Be).agent(agent).place(place))
}

/// The work an open request the listener backs asks, as help wanted with its reward: "The town needs
/// help for 13 coins." Read from the request book (the first open one by id whose cause stands). The
/// realizer has no word yet for the deed itself ("kill the boar": `Kill` and `Boar` are among the
/// concepts only read), so the line says the need and the pay, as `need` says a need of the town.
pub(crate) fn request_work(a: &Ask) -> Option<SpeechPlan> {
    work_request(a).map(|r| work_line(a, r)).or_else(|| own_need(a))
}

/// The request `request_work` speaks of: the first open one the listener backs whose cause stands.
pub(crate) fn work_request<'a>(a: &Ask<'a>) -> Option<&'a crate::request::Request> {
    a.g.requests.iter().find(|r| r.open() && r.backs(a.me) && !r.beast_gone(a.g.sim))
}

/// The line that tells a request as work: "Someone should kill the boar." for the boar, else the town's need and its reward.
pub(crate) fn work_line(a: &Ask, r: &crate::request::Request) -> SpeechPlan {
    let coins = u32::from(r.reward());
    let k = match r.want.gist() {
        // The reward is the second part of the line (`job_pay`), the deed has no role for coins. Kept with its message
        // (`plan`, not `said`: an unknown agent would drop the modal).
        g if g.verb == "Kill" && matches!(g.patient, Who::Beast(b) if b == world::social::beast::BOAR) => {
            return Say::new(Act::Assert, Concept::Kill).agent(Np::Unknown).patient(Np::The(Concept::Boar))
                .verb_group(None, None, lingua::mcl::Modality::Should).certainty(Certainty::Sure).register(a.reg).plan();
        }
        _ => Say::new(Act::Assert, Concept::Need).agent(Np::The(Concept::Town)).thing(bare(Concept::Help)).coins(coins),
    };
    k.certainty(Certainty::Sure).register(a.reg).said()
}

/// The second part of the work line `request_work` says for a deed: "The job pays 13 coins." Only for that very plan.
pub(crate) fn job_pay(a: &Ask, said: &SpeechPlan) -> Option<SpeechPlan> {
    let r = work_request(a)?;
    // "Somebody killed the boar." has the roles of the work line and another frame: the deed is told, not asked for
    let mood = |p: &SpeechPlan| p.utt.content.as_ref().and_then(|c| c.frame.as_ref()).map(|f| (f.tense, f.modality));
    let line = work_line(a, r);
    if line != *said || mood(&line) != mood(said) || said.utt.content.as_ref().is_none_or(|c| c.pred != Concept::Kill) {
        return None;
    }
    pay_asked(a)
}

/// The parts of a turn that say the work of a request, resting on the belief that is its wish (`Basis::Held`, by the key of the
/// claim): the line of the deed ("Someone should kill the boar.") and what the job pays. A part that names its ground already, or
/// says anything else, is left as it is.
pub(crate) fn grounded(mut turn: crate::reply::Turn, me: PersonId, asker: PersonId, g: &Ground, now: GameTime) -> crate::reply::Turn {
    for i in 0..turn.parts.len() {
        if turn.parts[i].basis != crate::basis::Basis::Unset {
            continue;
        }
        let plan = turn.parts[i].said.plan.clone();
        let a = Ask { me, asker, now, reg: plan.register, g, mentioned: &[] };
        let Some(r) = work_request(&a) else { continue };
        let line = work_line(&a, r);
        if line == plan || job_pay(&a, &line).is_some_and(|pay| pay == plan) {
            let mut h = kernel::Hash64::new();
            r.want.hash_into(&mut h);
            turn.parts[i].basis = crate::basis::Basis::Held(h.finish());
        }
    }
    turn
}

/// A thing read on the board: told by no one, one hop from what it says.
fn from_board(h: &know::Held) -> bool {
    h.evidence == Evidence::Told && h.teller.is_none() && h.hops == 1
}

/// How a held claim is told: sure, thought, heard, or guessed.
fn certainty(h: &know::Held, board: bool) -> Certainty {
    let pct = u32::from(h.confidence.0) * 100 / 65_535;
    match h.evidence {
        Evidence::Own | Evidence::Witnessed if pct >= SURE_AT => Certainty::Sure,
        _ if board && pct >= THINK_AT => Certainty::Sure,
        Evidence::Own | Evidence::Witnessed if pct >= THINK_AT => Certainty::Think,
        Evidence::Told | Evidence::Hearsay if !board && pct >= THINK_AT => Certainty::Heard,
        _ => Certainty::Guess,
    }
}


/// "I don't know.": nothing held that the question wants.
fn nothing(reg: Register) -> SpeechPlan {
    Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said()
}

/// "Nothing much.": no news held.
pub(crate) fn nothing_much(reg: Register) -> SpeechPlan {
    Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said()
}

/// The best held claim that `make` can word: newest day first, then the most confident, then the
/// strongest evidence, then the claim itself (a total order, so the answer is the same on each call).
fn best(a: &Ask, board_only: bool, makers: &[fn(&Ask, &Gist) -> Option<Say>]) -> Option<SpeechPlan> {
    select(a, board_only, makers, false, &[], None)
}

/// One admitted event as held, before wording. The occurrence and the roots of support
/// travel with the selected part. Only the exact report id is used for attribution.
#[derive(Clone, Debug)]
pub(crate) struct Event {
    content: u64,
    support: know::HeldSupport,
}

impl Event {
    fn same(&self, prior: &Self) -> bool {
        self.content == prior.content && self.support.same_occurrence(&prior.support)
    }

    fn covered(&self, prior: &Self) -> bool {
        self.same(prior) && !self.support.adds_witness(&prior.support)
    }

    pub(crate) fn remember(&self, delivered: &mut Vec<Self>) {
        if let Some(prior) = delivered.iter_mut().find(|e| self.same(e)) {
            prior.support.include(&self.support);
        } else {
            if delivered.len() == 8 { delivered.remove(0); }
            delivered.push(self.clone());
        }
    }

    pub(crate) fn hash_into(&self, h: &mut kernel::Hash64) {
        h.u64(self.content);
        self.support.hash_into(h);
    }
}

/// Only a discourse mark is irrelevant here. Keep ids, dates, roles, polarity and
/// nested scopes even when several different claims can be worded identically.
fn content_of(message: &lingua::mcl::Message) -> u64 {
    use lingua::mcl::{Ent, Node};
    if !message.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { given: true, .. }))) {
        return message.fingerprint();
    }
    let mut local = message.clone();
    for node in &mut local.nodes {
        if let Node::En(Ent::Desc { given, .. }) = node {
            *given = false;
        }
    }
    local.fingerprint()
}

/// A change of register or article cannot turn a previous report into the next event.
/// No current or previous choice is recorded here. Only the delivery step can do that.
pub(crate) fn next_event(a: &Ask, today: bool, delivered: &[Event], beside: Option<&Event>, persons: Option<&[PersonId]>) -> Option<(SpeechPlan, Event)> {
    choose(a, false, &[event], today, persons, |index, h, plan| {
        let support = a.g.soc.minds.held_support(a.me, index)?;
        let stamp = Event { content: content_of(h.claim.message()), support };
        (!delivered.iter().chain(beside).any(|e| stamp.covered(e))).then_some((plan, stamp))
    })
}

/// Two differently supported claims can still yield the same story. Compare
/// what could actually be told, including the participants, place and time.
pub(crate) fn report_id(plan: &SpeechPlan) -> u64 {
    crate::speech::default_tongue().said(plan).0.fingerprint()
}

pub(crate) fn another(a: &Ask, topic: lingua::asked::Notice, seen: &[u64]) -> Option<SpeechPlan> {
    use lingua::asked::Notice;
    match topic {
        Notice::News | Notice::More | Notice::Today =>
            select(a, false, &[event], topic == Notice::Today, seen, None),
        Notice::OtherHelp => select(a, false, &[need], false, seen, None),
        Notice::Jobs | Notice::NeedWork => select(a, false, &[job], false, &[], None).or_else(|| request_work(a)),
        Notice::Hiring => select(a, false, &[job], false, &[], None),
        Notice::HiringHere => select(a, false, &[|ask, fact| {
            if fact.agent == Who::Person(ask.me) { job(ask, fact) } else { None }
        }], false, &[], None),
    }
}

/// The named person a claim is heard from: "Mara said that ..." (a claim told, not seen, with a person for its teller).
fn told_by_name(a: &Ask, h: &know::Held) -> Option<Np> {
    if certainty(h, from_board(h)) != Certainty::Heard {
        return None;
    }
    h.teller.and_then(|t| who(a, Who::Person(t))).filter(|t| matches!(t, Np::Name(_)))
}

/// The line a held claim is told with.
fn told_line(a: &Ask, h: &know::Held, k: Say) -> SpeechPlan {
    let c = certainty(h, from_board(h));
    // A thing heard from a person names them: "Mara told me that ..." (reported speech, sure that it was said).
    let told = told_by_name(a, h);
    match told {
        Some(t) => k.said_by(t).certainty(Certainty::Sure).register(a.reg).said(),
        None => k.certainty(c).register(a.reg).said(),
    }
}

/// A held belief as news words it.
pub(crate) fn belief_line(a: &Ask, h: &know::Held) -> Option<SpeechPlan> {
    made(a, h, event).map(|k| told_line(a, h, k))
}

/// The claim behind a report of this talk, by the report's id.
pub(crate) fn claim_reported(a: &Ask, id: u64) -> Option<know::claim::Claim> {
    let makers: [fn(&Ask, &Gist) -> Option<Say>; 3] = [event, job, need];
    crate::answers::hush::held_of(&a.g.soc.minds, a.me)
        .find(|h| makers.iter().any(|make| made(a, h, *make).is_some_and(|k| report_id(&told_line(a, h, k)) == id)))
        .map(|h| h.claim.clone())
}

/// The claim a told line was about: the one held now that would be told with the same meaning.
pub(crate) fn claim_told(a: &Ask, said: &lingua::mcl::Message) -> Option<know::claim::Claim> {
    let said = said.canonical();
    let makers: [fn(&Ask, &Gist) -> Option<Say>; 3] = [event, job, need];
    crate::answers::hush::held_of(&a.g.soc.minds, a.me).find(|h| makers.iter().any(|make| made(a, h, *make)
        .is_some_and(|k| crate::speech::default_tongue().said(&told_line(a, h, k)).0.canonical() == said)))
        .map(|h| h.claim.clone())
}

fn select(a: &Ask, board_only: bool, makers: &[fn(&Ask, &Gist) -> Option<Say>], today: bool, seen: &[u64], weighed: Option<&[kernel::PersonId]>) -> Option<SpeechPlan> {
    choose(a, board_only, makers, today, weighed, |_, _, plan| {
        (seen.is_empty() || !seen.contains(&report_id(&plan))).then_some(plan)
    })
}

fn choose<R>(a: &Ask, board_only: bool, makers: &[fn(&Ask, &Gist) -> Option<Say>], today: bool, weighed: Option<&[PersonId]>,
    mut accept: impl FnMut(usize, &know::Held, SpeechPlan) -> Option<R>) -> Option<R> {
    let mut held: Vec<_> = crate::answers::hush::indexed(&a.g.soc.minds, a.me).filter(|(_, h)| u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && (!board_only || from_board(h))).collect();
    // Without `weighed` every weight is 0 and the order is day, confidence, evidence.
    held.sort_by_cached_key(|(_, h)| {
        let weight = weighed.map_or(0, |persons| weight::weight(a, h, persons));
        std::cmp::Reverse((weight, day_of(h.claim.gist().time), h.confidence.0, h.evidence, h.claim.clone()))
    });
    for (index, h) in held {
        if today && !matches!(h.claim.gist().time, Moment::Day(d) if d == a.now.day() as u32) {
            continue;
        }
        for make in makers {
            if let Some(k) = made(a, h, *make) {
                let plan = told_line(a, h, k);
                if let Some(choice) = accept(index, h, plan) {
                    return Some(choice);
                }
            }
        }
    }
    None
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one.
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    Some(tell(a, want(act, c)?))
}

/// The answer to what is wanted: what is held, else "I don't know.".
pub fn tell(a: &Ask, w: Want) -> SpeechPlan {
    let plan = match w {
        Want::News => return best(a, false, &[event]).unwrap_or_else(|| nothing_much(a.reg)),
        Want::Alarm(what) => return alarm::alarm(a, what),
        // The board is public: what the listener read of it, else the request posted there (`notice::board_line`).
        Want::Board => best(a, true, &[event, job, need]).or_else(|| super::notice::board_line(a)),
        Want::Help => best(a, false, &[need]),
        Want::Work => best(a, false, &[job]).or_else(|| request_work(a)).or_else(|| best(a, false, &[need])),
    };
    plan.unwrap_or_else(|| nothing(a.reg))
}

mod alarm;
mod need;
mod weight;
pub(crate) use weight::{spoken_of, stance};
pub(crate) use need::{need_price, own_need};
mod pay;
pub(crate) use pay::pay_asked;
pub(crate) use alarm::{beast_belief, beast_killed, posted_boar, whereabouts};

#[cfg(test)]
mod tests;
