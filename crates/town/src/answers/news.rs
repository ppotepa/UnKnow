//! News and work, answered from what the listener holds (masterplan 4S6; docs/lingua.md 13.6): what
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
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Det, Register, SpeechPlan, Time, Wh};
use world::{Evidence, Gist, Who, Stuff, Moment, Site};

use crate::speech::Ground;

/// Confidence in percent from which a claim is told as held; below it only what was heard is told, from here.
const HELD_AT: u32 = 30;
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
}

fn is_thing(a: &Arg, concepts: &[Concept]) -> bool {
    matches!(a, Arg::Thing { concept, .. } if concepts.contains(concept))
}

/// What the question wants, when it is one of this file's: the shapes the reader gives.
pub fn want(act: Act, c: &Content) -> Option<Want> {
    match (act, c.pred) {
        // "What's new in town?", "What is the news?": the thing asked, new or news.
        (Act::AskWh(Wh::What), Concept::Be) if c.thing == Arg::Asked && !c.neg => {
            if c.quality == Some(lingua::english::Quality::New) && matches!(c.agent, Arg::Unknown | Arg::None) || is_thing(&c.agent, &[Concept::News]) {
                Some(Want::News)
            } else {
                None
            }
        }
        // "What happened?", "What is happening?", "What are people talking about these days?": the news. What
        // happened on a day, and not lately, is not read (the reader gives no such shape), so no time is asked.
        (Act::AskWh(Wh::What), Concept::Happen) if !c.neg && c.thing == Arg::Asked && matches!(c.time, Time::None | Time::Now) => Some(Want::News),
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
        (Act::AskIf, Concept::Be) if !c.neg && c.thing == Arg::None && c.quality.is_none() => {
            if is_thing(&c.agent, &[Concept::News]) {
                Some(Want::News)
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
    if f.mode != world::Stance::Fact || f.verb != "Need" || f.agent == Who::Person(a.me) {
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
    work_request(a).map(|r| work_line(a, r))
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
    Some(Say::new(Act::Assert, Concept::Pay).agent(Np::The(Concept::Job)).coins(u32::from(r.reward())).certainty(Certainty::Sure).register(a.reg).said())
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
fn nothing_much(reg: Register) -> SpeechPlan {
    Say::bare(Act::Assert).certainty(Certainty::Sure).register(reg).said()
}

/// The best held claim that `make` can word: newest day first, then the most confident, then the
/// strongest evidence, then the claim itself (a total order, so the answer is the same on each call).
fn best(a: &Ask, board_only: bool, makers: &[fn(&Ask, &Gist) -> Option<Say>]) -> Option<SpeechPlan> {
    select(a, board_only, makers, false, &[])
}

/// Two differently supported claims can still yield the same story. Compare
/// what could actually be told, including the participants, place and time.
pub(crate) fn report_id(plan: &SpeechPlan) -> u64 {
    lingua::english::speech::said(plan).0.fingerprint()
}

pub(crate) fn another(a: &Ask, topic: lingua::english::dialogue::Notice, seen: &[u64]) -> Option<SpeechPlan> {
    use lingua::english::dialogue::Notice;
    match topic {
        Notice::News | Notice::More | Notice::Today =>
            select(a, false, &[event], topic == Notice::Today, seen),
        Notice::OtherHelp => select(a, false, &[need], false, seen),
        Notice::Jobs | Notice::NeedWork => select(a, false, &[job], false, &[]).or_else(|| request_work(a)),
        Notice::Hiring => select(a, false, &[job], false, &[]),
        Notice::HiringHere => select(a, false, &[|ask, fact| {
            if fact.agent == Who::Person(ask.me) { job(ask, fact) } else { None }
        }], false, &[]),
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

/// The claim a told line was about: the one held now that would be told with the same meaning.
pub(crate) fn claim_told(a: &Ask, said: &lingua::mcl::Message) -> Option<know::claim::Claim> {
    let said = said.canonical();
    let makers: [fn(&Ask, &Gist) -> Option<Say>; 3] = [event, job, need];
    a.g.soc.minds.held_of(a.me).iter().find(|h| makers.iter().any(|make| made(a, h, *make)
        .is_some_and(|k| lingua::english::speech::said(&told_line(a, h, k)).0.canonical() == said)))
        .map(|h| h.claim.clone())
}

fn select(a: &Ask, board_only: bool, makers: &[fn(&Ask, &Gist) -> Option<Say>], today: bool, seen: &[u64]) -> Option<SpeechPlan> {
    let mut held: Vec<&know::Held> = a.g.soc.minds.held_of(a.me).iter().filter(|h| u32::from(h.confidence.0) * 100 / 65_535 >= HELD_AT && (!board_only || from_board(h))).collect();
    held.sort_by(|x, y| {
        let key = |h: &know::Held| (day_of(h.claim.gist().time), h.confidence.0, h.evidence);
        key(y).cmp(&key(x)).then_with(|| y.claim.cmp(&x.claim))
    });
    for h in held {
        if today && !matches!(h.claim.gist().time, Moment::Day(d) if d == a.now.day() as u32) {
            continue;
        }
        for make in makers {
            if let Some(k) = made(a, h, *make) {
                let plan = told_line(a, h, k);
                if seen.is_empty() || !seen.contains(&report_id(&plan)) {
                    return Some(plan);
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
        Want::Board => best(a, true, &[event, job, need]),
        Want::Help => best(a, false, &[need]),
        Want::Work => best(a, false, &[job]).or_else(|| request_work(a)).or_else(|| best(a, false, &[need])),
    };
    plan.unwrap_or_else(|| nothing(a.reg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use know::fx::{Belief, GistForms};
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    struct Town {
        sim: Sim,
        soc: Society,
        projects: Projects,
        stands: Vec<Stand>,
        requests: Vec<crate::request::Request>,
    }

    fn town() -> Town {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let sim = Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let mut soc = Society::from_world(sim.world(), persona, sim.now());
        // the town starts with the beliefs of its start (a deed of each); these tests hold what they say they hold
        soc.minds.cap_held(0);
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        Town { sim, soc, projects: Projects::new(), stands, requests: Vec::new() }
    }

    const DAY: u32 = 70;

    impl Town {
        fn said(&self, p: Option<SpeechPlan>) -> String {
            crate::answer::old_composer();
            let mut every = Concept::every();
            every.sort();
            every.dedup();
            let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
            Engine.realize(&p.expect("a plan"), &cx).text
        }

        fn with<R>(&self, me: PersonId, asker: PersonId, f: impl FnOnce(&Ask) -> R) -> R {
            let g = Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &self.requests };
            f(&Ask { me, asker, now: GameTime(u64::from(DAY) * 86_400 + 40_000), reg: Register::Plain, g: &g, mentioned: &[] })
        }

        /// What `me` tells `asker` to a wanted thing.
        fn tell(&self, me: PersonId, asker: PersonId, w: Want) -> String {
            self.said(self.with(me, asker, |a| Some(tell(a, w))))
        }

        /// What `me` tells `asker` to a line, read by the reader.
        fn ask(&self, me: PersonId, asker: PersonId, line: &str) -> String {
            let analysis = Engine.analyze(line, &LanguageContext::everything());
            let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
            let said = self.with(me, asker, |a| r.utt.content.as_ref().and_then(|c| reply(a, r.utt.act, c)));
            match said {
                Some(p) => Engine.realize(&p, &LanguageContext::everything()).text,
                None => "(not a question of news)".to_string(),
            }
        }

        fn ids(&self) -> (PersonId, PersonId, PersonId, PersonId) {
            let ids: Vec<PersonId> = self.sim.world().people.iter().map(|p| p.id).collect();
            (ids[0], ids[1], ids[2], ids[3])
        }

        fn name(&self, p: PersonId) -> String {
            self.sim.world().people[p.index()].name.clone()
        }

        fn hold(&mut self, who: PersonId, f: Gist, confidence: u8, evidence: Evidence, teller: Option<PersonId>, hops: u8) {
            let b = Belief { claim: f, confidence: Unit::from_percent(confidence), evidence, teller, via: None, hops, acquired: GameTime(0), worn: 0 };
            self.soc.minds.learn(who, b);
        }

        fn place_name(&self) -> (kernel::PlaceId, String) {
            let p = &self.sim.world().places[1];
            (p.id, p.name.clone())
        }
    }

    fn bread() -> Stuff {
        Stuff::Item(world::items::Item::Bread as u8)
    }

    fn theft(by: PersonId, from: PersonId, day: u32) -> Gist {
        Gist::new("Steal").agent(Who::Person(by)).patient(Who::Person(from)).thing(bread()).on(Moment::Day(day))
    }

    const DONT: &str = "I don't know.";
    /// No news held (4S6).
    const NOTHING: &str = "Nothing much.";

    #[test]
    fn a_request_the_listener_backs_is_work_with_its_reward() {
        let mut t = town();
        // a town with its boar (the default size has no lair)
        t.sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
        t.stands = resident_stands(&t.sim);
        assert!(t.sim.trouble().is_some(), "the boar is up");
        let (me, asker, other, _) = t.ids();
        assert_eq!(t.tell(me, asker, Want::Work), DONT, "no request, no work");
        let want = know::claim::Claim::from_gist(&Gist::new("Kill").patient(Who::Beast(world::beast::BOAR)));
        t.requests.push(crate::request::Request { id: 1, want, author: me, backers: vec![(me, 8), (other, 5)], day: DAY, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None });
        let said = t.tell(me, asker, Want::Work);
        assert_eq!(said, "Someone should kill the boar.");
        let pay = t.with(me, asker, |a| super::job_pay(a, &request_work(a).expect("work")));
        assert_eq!(t.said(pay), "The job pays 13 coins.");
        assert_eq!(t.tell(other, asker, Want::Work), said, "a backer tells it too");
        let third = t.ids().3;
        assert_eq!(t.tell(third, asker, Want::Work), DONT, "one who backs none knows of none");
        t.requests[0].done = Some(1);
        assert_eq!(t.tell(me, asker, Want::Work), DONT, "a done request is no work");
    }

    #[test]
    fn what_happened_is_the_newest_most_confident_thing_held() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        assert_eq!(t.tell(me, asker, Want::News), NOTHING, "nothing held");
        let (b, m) = (t.name(bran), t.name(mara));
        // One from five days ago is told as "earlier" (4S6).
        t.hold(me, theft(bran, mara, DAY - 5), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{b} took {m}'s bread earlier."));
        // Yesterday's is told, and today's before it.
        t.hold(me, theft(mara, bran, DAY - 1), 90, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{m} took {b}'s bread yesterday."));
        t.hold(me, theft(bran, mara, DAY), 90, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{b} takes {m}'s bread today."));
        // Of one day, the more confident.
        let mut t = town();
        t.hold(me, theft(bran, mara, DAY - 1), 60, Evidence::Witnessed, None, 0);
        t.hold(me, theft(mara, bran, DAY - 1), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{m} took {b}'s bread yesterday."));
        let said = t.tell(me, asker, Want::News);
        println!("{said}");
    }

    #[test]
    fn a_theft_seen_is_narrated_as_a_taking_and_a_theft_heard_of_stays_a_theft() {
        let (me, asker, bran, mara) = town().ids();
        let (b, m) = (town().name(bran), town().name(mara));
        // Seen (or done): the narration of an observation uses the general view.
        let mut t = town();
        t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{b} took {m}'s bread yesterday."));
        // Hearsay: the word is the claim's own, so a taking is not told where a theft is held.
        let mut t = town();
        t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Hearsay, None, 2);
        let said = t.tell(me, asker, Want::News);
        assert_eq!(said, format!("I heard that {b} stole {m}'s bread yesterday."));
        assert!(!said.contains("took"), "{said}");
    }

    #[test]
    fn a_theft_told_by_a_named_teller_keeps_the_teller() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        let (b, m) = (t.name(bran), t.name(mara));
        // the teller is kept: a theft told by a named person is reported, and still a theft
        t.hold(me, theft(bran, asker, DAY - 1), 70, Evidence::Told, Some(mara), 1);
        assert_eq!(t.tell(me, asker, Want::News), format!("{m} said that {b} stole bread from you yesterday."));
    }

    #[test]
    fn what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        t.hold(me, theft(bran, mara, DAY - 1), 70, Evidence::Told, Some(asker), 1);
        let (b, m) = (t.name(bran), t.name(mara));
        assert_eq!(t.tell(me, asker, Want::News), format!("I heard that {b} stole {m}'s bread yesterday."));
        // A named teller remains attached to the allegation when it is repeated.
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        // Use a claim not already present in the generated world, so this belief remains sourced
        // to Mara rather than being corroborated by the listener's prior observation.
        t.hold(me, Gist::new("Steal").agent(Who::Person(bran)).patient(Who::Person(asker)).thing(Stuff::Coins(3)).on(Moment::Day(DAY - 1)), 70, Evidence::Told, Some(mara), 1);
        assert_eq!(
            t.tell(me, asker, Want::News),
            format!("{} said that {} stole three coins from you yesterday.", t.name(mara), t.name(bran))
        );
        // Thought, not known: a witnessed thing held at 60 percent.
        let mut t = town();
        t.hold(me, theft(bran, mara, DAY - 1), 60, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("I think {b} took {m}'s bread yesterday."));
        // A rumour held under the floor is not told.
        let mut t = town();
        t.hold(me, theft(bran, mara, DAY - 1), 10, Evidence::Hearsay, None, 2);
        assert_eq!(t.tell(me, asker, Want::News), NOTHING);
    }

    #[test]
    fn what_cannot_be_worded_or_is_ones_own_is_passed_over() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        // A quarrel is told (4S6); the listener's own theft is not confessed.
        t.hold(me, Gist::new("Quarrel").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
        t.hold(me, theft(me, mara, DAY - 1), 95, Evidence::Own, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{} quarrelled with {} yesterday.", t.name(bran), t.name(mara)));
        // A newer thing is told before it.
        t.hold(me, Gist::new("Aid").agent(Who::Person(bran)).patient(Who::Person(mara)).on(Moment::Day(DAY)), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{} helps {} today.", t.name(bran), t.name(mara)));
    }

    #[test]
    fn a_private_offer_of_work_is_not_a_public_vacancy() {
        let mut t = town();
        let (me, asker, employer, other) = t.ids();
        let (place, name) = t.place_name();
        let offer = Gist::new("Offer").agent(Who::Person(employer)).patient(Who::Person(other))
            .thing(Stuff::Work).at(Site::At(place));
        t.hold(me, offer, 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Work), DONT);
        assert_eq!(t.tell(me, other, Want::Work), format!("A job is at {name}."));
    }

    #[test]
    fn the_board_is_what_was_read_there() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        let (place, pname) = t.place_name();
        assert_eq!(t.tell(me, asker, Want::Board), DONT, "nothing read");
        // An event witnessed is no board reading; a notice read (told by none, one hop) is.
        t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Board), DONT);
        t.hold(me, Gist::new("Offer").agent(Who::Person(bran)).thing(Stuff::Work).at(Site::At(place)).on(Moment::Day(DAY - 2)), 60, Evidence::Told, None, 1);
        assert_eq!(t.tell(me, asker, Want::Board), format!("A job is at {pname}."));
        let said = t.tell(me, asker, Want::Board);
        println!("{said}");
    }

    #[test]
    fn who_needs_help_is_a_need_held() {
        let mut t = town();
        let (me, asker, yora, _) = t.ids();
        let (place, pname) = t.place_name();
        assert_eq!(t.tell(me, asker, Want::Help), DONT);
        // One's own need is not told as another's; a need of another is.
        t.hold(me, Gist::new("Need").agent(Who::Person(me)).thing(Stuff::Help), 95, Evidence::Own, None, 0);
        assert_eq!(t.tell(me, asker, Want::Help), DONT);
        t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Help), format!("{} needs help at {pname}.", t.name(yora)));
        // Goods needed are told too, newest first.
        t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(bread()).on(Moment::Day(DAY - 1)), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Help), format!("{} needs bread.", t.name(yora)));
    }

    #[test]
    fn what_there_is_to_do_is_work_offered_or_a_need() {
        let mut t = town();
        let (me, asker, yora, _) = t.ids();
        let (place, pname) = t.place_name();
        assert_eq!(t.tell(me, asker, Want::Work), DONT);
        // Only a need held: the need is the work.
        t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Work), format!("{} needs help.", t.name(yora)));
        // A place short of hands, or work offered, comes first.
        t.hold(me, Gist::new("Need").agent(Who::Town).thing(Stuff::Help).at(Site::At(place)), 90, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::Work), format!("Work is at {pname}."));
    }

    #[test]
    fn the_reader_reads_the_questions_it_can() {
        let t = town();
        let (me, asker, ..) = t.ids();
        for line in ["What's new in town?", "Does anyone need help?", "Who needs help?", "Is there work?", "Is there any work here?"] {
            let said = t.ask(me, asker, line);
            assert!(said == DONT || (line.starts_with("What's new") && said == NOTHING), "{line}: {said}");
        }
        let mut t = town();
        let (_, _, yora, _) = t.ids();
        let (place, pname) = t.place_name();
        t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help), 95, Evidence::Witnessed, None, 0);
        t.hold(me, Gist::new("Offer").agent(Who::Person(yora)).thing(Stuff::Work).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
        for line in ["Does anyone need help?", "Who needs help?"] {
            assert_eq!(t.ask(me, asker, line), format!("{} needs help.", t.name(yora)), "{line}");
        }
        for line in ["Is there work?", "Is there any work here?"] {
            assert_eq!(t.ask(me, asker, line), format!("A job is at {pname}."), "{line}");
        }
        t.hold(me, theft(yora, asker, DAY - 1), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.ask(me, asker, "What's new in town?"), format!("{} took your bread yesterday.", t.name(yora)));
    }

    /// 5L3c: the five questions of 4S6 that the reader could not read are read and get the answer of their want.
    #[test]
    fn the_five_questions_of_the_news_are_read_and_answered() {
        let mut t = town();
        let (me, asker, yora, mara) = t.ids();
        let (place, pname) = t.place_name();
        for line in [
            "What news is there?",
            "What happened?",
            "What is on the notice board?",
            "What are people talking about these days?",
            "Do you know anyone who needs a hand?",
            "Has anything happened lately?",
            "Is there any news?",
        ] {
            // with nothing held: "Nothing much." for a line read as news, "I don't know." for one the reader does not
            // read as news yet (the reader reads more of them as it grows: "What news is there?" since 2026-12-17)
            let said = t.ask(me, asker, line);
            assert!(said == NOTHING || said == DONT, "{line}: {said}");
        }
        t.hold(me, Gist::new("Need").agent(Who::Person(yora)).thing(Stuff::Help).at(Site::At(place)), 95, Evidence::Witnessed, None, 0);
        t.hold(me, theft(yora, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
        t.hold(me, Gist::new("Offer").agent(Who::Person(mara)).thing(Stuff::Work).at(Site::At(place)).on(Moment::Day(DAY - 2)), 60, Evidence::Told, None, 1);
        let (y, m) = (t.name(yora), t.name(mara));
        for line in ["What news is there?", "What happened?", "What are people talking about these days?", "Has anything happened lately?", "Is there any news?"] {
            assert_eq!(t.ask(me, asker, line), format!("{y} took {m}'s bread yesterday."), "{line}");
        }
        assert_eq!(t.ask(me, asker, "Do you know anyone who needs a hand?"), format!("{y} needs help at {pname}."));
        assert_eq!(t.ask(me, asker, "What is on the notice board?"), format!("A job is at {pname}."));
    }

    #[test]
    fn other_questions_are_not_taken() {
        let t = town();
        let (me, asker, ..) = t.ids();
        for line in ["Where do you work?", "Is it late?", "What is the bread?", "Who is Mara?", "Is it good?"] {
            let a = Engine.analyze(line, &LanguageContext::everything());
            let taken = a.readings.first().is_some_and(|r| asks(r.utt.act, r.utt.content.as_ref()));
            assert!(!taken, "{line}");
        }
        let _ = (me, asker);
    }

    /// A probe-like run: two residents of seed 1 are asked the same questions, once with nothing
    /// held beyond what the town began with, once with what each heard.
    #[test]
    fn two_villagers_are_asked() {
        let mut t = town();
        let (a, b, bran, mara) = t.ids();
        let (place, _) = t.place_name();
        t.hold(a, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
        t.hold(b, theft(bran, mara, DAY - 1), 70, Evidence::Told, Some(a), 1);
        t.hold(b, Gist::new("Need").agent(Who::Person(mara)).thing(Stuff::Help).at(Site::At(place)), 90, Evidence::Told, None, 1);
        t.hold(b, Gist::new("Offer").agent(Who::Person(bran)).thing(Stuff::Work).at(Site::At(place)), 90, Evidence::Told, None, 1);
        for (me, asker) in [(a, b), (b, a)] {
            for line in ["What's new in town?", "Does anyone need help?", "Is there work?"] {
                println!("NEWS {}: {line} -> {}", t.name(me), t.ask(me, asker, line));
            }
            println!("NEWS {}: board -> {}", t.name(me), t.tell(me, asker, Want::Board));
        }
        assert_ne!(t.ask(a, b, "What's new in town?"), t.ask(b, a, "What's new in town?"));
    }

    #[test]
    fn a_told_gift_of_coins_keeps_its_amount() {
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        t.hold(me, Gist::new("Give").agent(Who::Person(bran)).patient(Who::Person(asker)).thing(Stuff::Coins(2)).on(Moment::Day(DAY - 1)), 70, Evidence::Told, Some(mara), 1);
        let said = t.tell(me, asker, Want::News);
        assert!(said.contains("two coins"), "{said}");
        assert!(said.contains("gave you"), "{said}");
    }

    #[test]
    fn an_item_has_no_amount() {
        assert_eq!(item_amount(bread()), None);
        assert_eq!(item_amount(Stuff::Item(world::items::Item::Meat as u8)), None);
        assert_eq!(item_amount(Stuff::Coins(7)), Some(7));
        // a stolen bread keeps its word and no number, seen or heard of
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Witnessed, None, 0);
        assert_eq!(t.tell(me, asker, Want::News), format!("{} took {}'s bread yesterday.", t.name(bran), t.name(mara)));
        let mut t = town();
        let (me, asker, bran, mara) = t.ids();
        t.hold(me, theft(bran, mara, DAY - 1), 95, Evidence::Hearsay, None, 2);
        assert_eq!(t.tell(me, asker, Want::News), format!("I heard that {} stole {}'s bread yesterday.", t.name(bran), t.name(mara)));
    }

    #[test]
    fn no_news_line_is_silent() {
        // Every line of the corpus on news, and the two on work, is answered by someone: a reply, if
        // only to ask what is meant (never silence).
        let rows: Vec<&str> = include_str!("../../../../docs/chat-english-baseline.tsv")
            .lines()
            .skip(1)
            .filter(|l| l.starts_with("news\t") || l.starts_with("work\t"))
            .map(|l| l.split('\t').nth(1).unwrap_or(""))
            .collect();
        assert!(rows.len() >= 14);
        for line in rows {
            let (_, text) = crate::pin_said::back_to(line);
            println!("CORPUS {line:?} -> {text}");
            assert!(!text.is_empty(), "silent: {line}");
        }
    }
    include!("news_amount_tests.rs");
}
