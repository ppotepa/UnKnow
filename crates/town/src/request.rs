//! Requests: wishes posted on the board with a reward, and how they are
//! taken up, done and paid.
//!
//! ```text
//! post      a person who wishes something posts it with their coins
//! back      another who wishes the same adds their coins and is listed on it
//! take up   someone offers its author (or a backer) to do it; they weigh the
//!           one who offers and agree, counter with a sum, or decline
//! done      the deed is done and one of those who back it holds it as so:
//!           each backer pays their share to the one who did it, and warms to them
//! found out a claim that was paid and is belied by what a backer sees later
//!           costs what a lie costs, and the request goes up again
//! ```
//!
//! Every step is a report with its causes, so the chronicle shows the chain.

use kernel::rng::stream;
use kernel::{draw_below, PersonId, Unit};
use overmind::{Bond, Op, DISTRUST};
use know::claim::Claim;
use know::Held;
use lingua::mcl::Message;
use world::{About, Attribute, Evidence, Stance, Namer};

use crate::board::{beast_of, Draft, Section, Source};
use crate::claims::{belies_kill, deed_by_claim, does, lie_of, offered_on, same_wish_claim};
use crate::names::SpeechNames;
use crate::norms::DutyStatus;
use crate::report::{Act, Answer, Cause, What};
use crate::{Ctx, Life};

/// Separates the draws of weighing a taker from every other use of the talk stream.
const TERMS: u64 = 0x5445_524D;
/// Days a request whose beast is dead waits for its taker to be known before it lapses.
const OWED_DAYS: u32 = 3;
/// Points of liking and of trust each backer gives the one who did what they asked.
const THANKS: (i8, i8) = (6, 4);
/// What a lie found out costs in liking and in trust, as a refuted telling does.
const LIE: (i8, i8) = (-15, -40);

/// The terms agreed (or not) between one who offered to do a request and the
/// one who answered for it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Terms {
    /// The one who offered to do it.
    pub taker: PersonId,
    /// The author or backer they agreed with.
    pub with: PersonId,
    /// The reward agreed, or countered with.
    pub reward: u16,
    /// The day the terms were made.
    pub day: u32,
    /// The mark of the answer.
    pub mark: u32,
    pub answer: Answer,
}

/// A request on the board: the wish, its author and backers with what each
/// put in, the terms made with those who offered to do it, and whether it is done.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Request {
    pub id: u32,
    /// The wish, in the author's name: `wants(cas kill(agent:someone patient:boar))`.
    pub want: Claim,
    pub author: PersonId,
    /// Everyone who put coins in, the author first, with their share.
    pub backers: Vec<(PersonId, u16)>,
    pub day: u32,
    /// The mark of the posting.
    pub mark: u32,
    pub terms: Vec<Terms>,
    /// The mark of the report that it was done, once it is.
    pub done: Option<u32>,
    /// Who did it, and the frame the one who came to know of it held.
    pub by: Option<(PersonId, Claim)>,
    /// True when it lapsed: its cause went away with nobody known to have done it.
    pub lapsed: bool,
    /// True when it was paid on a claim that was not so; false once found out.
    pub false_claim: bool,
    /// The day its cause was first seen gone.
    pub gone: Option<u32>,
}

impl Request {
    /// The reward: the sum of every share.
    pub fn reward(&self) -> u16 {
        self.backers.iter().map(|b| b.1).sum()
    }

    /// True while it can still be done and paid.
    pub fn open(&self) -> bool {
        self.done.is_none() && !self.lapsed
    }

    /// True when the person put coins into it.
    pub fn backs(&self, who: PersonId) -> bool {
        self.backers.iter().any(|b| b.0 == who)
    }

    /// The beast it asks to be killed is dead: the town's trouble is over.
    pub fn beast_gone(&self, sim: &sim::Sim) -> bool {
        self.want.gist().verb == "Kill" && sim.trouble().is_none()
    }

    /// The terms a taker holds, the latest first.
    pub fn terms_of(&self, taker: PersonId) -> Option<&Terms> {
        self.terms.iter().rev().find(|t| t.taker == taker)
    }

    /// True when a taker may offer to do it on a day: they do not back it
    /// themselves, and have made no terms on it, or the last were declined or
    /// lapsed on an earlier day.
    pub fn may_offer(&self, taker: PersonId, today: u32) -> bool {
        !self.backs(taker) && self.terms_of(taker).is_none_or(|t| matches!(t.answer, Answer::Decline | Answer::Void) && t.day < today)
    }

    /// The deed that does it, by a doer: `kill(agent:you patient:boar)`.
    pub fn deed_by(&self, doer: PersonId) -> Claim {
        deed_by_claim(&self.want, doer)
    }
}

/// How the one asked weighs a taker: their trust, half their liking, a
/// quarter of how high the taker stands in the town, how the taker seems
/// (twice the weapon in hand, twice their Body, less 15 when hurt), and a
/// draw of 0 to 19, less 5. Nothing is paid until the deed is done, so a
/// stranger of middling build is mostly taken on. A taker they distrust (trust -30
/// or less) or know to have lied to them gets nothing.
pub(crate) fn weigh(seed: u64, sim: &sim::Sim, soc: &overmind::Society, with: PersonId, taker: PersonId) -> Option<i32> {
    let rel = soc.minds.relation(with, taker);
    let lied = soc.minds.held_of(with).iter().any(|b| { let c = b.claim.gist(); c.verb == "Lie" && c.doer() == Some(taker) && c.mode == Stance::Fact });
    if rel.trust <= DISTRUST || lied {
        return None;
    }
    // A visitor may have no row in the society: a neutral weapon, build and health.
    let armed = soc.goods.get(taker.index()).and_then(|h| h.wielded).map_or(0, |w| w.effect().attack as i32) * 2;
    let body = soc.people.get(taker.index()).map_or(5, |p| p.sheet.attribute(Attribute::Body) as i32) * 2;
    let hurt = if soc.health.get(taker.index()).is_some_and(|&h| h < 50) { 15 } else { 0 };
    let roll = draw_below(seed, stream::TALK, with.0 as u64, TERMS, sim.now().0 ^ (taker.0 as u64) << 40, 20) as i32;
    Some(rel.trust as i32 + rel.liking as i32 / 2 + soc.standing_of(taker) as i32 / 4 + armed + body - hurt + roll - 5)
}

/// The answer to an offer to do a request for `ask` coins: decline while
/// another has agreed to do it, or a taker weighed below 0; agree at the
/// posted reward when no more is asked; agree to more when weighed at
/// least 10 plus twice the raise and the one asked can add it from half
/// their purse; else counter with half the raise, as far as half their purse goes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn decide(requests: &[Request], seed: u64, sim: &sim::Sim, soc: &overmind::Society, with: PersonId, taker: PersonId, id: u32, ask: u16) -> (Answer, u16) {
    let Some(r) = requests.iter().find(|r| r.id == id) else { return (Answer::Decline, 0) };
    let total = r.reward();
    if r.terms.iter().any(|t| t.answer == Answer::Agree && t.taker != taker) {
        return (Answer::Decline, total);
    }
    let Some(score) = weigh(seed, sim, soc, with, taker).filter(|&s| s >= 0) else { return (Answer::Decline, total) };
    if ask <= total {
        return (Answer::Agree, total);
    }
    let raise = ask - total;
    let purse = (soc.goods.get(with.index()).map_or(0, |h| h.coins) / 2).min(u16::MAX as u32) as u16;
    if score >= 10 + 2 * raise as i32 && raise <= purse {
        return (Answer::Agree, ask);
    }
    (Answer::Counter, total + (raise / 2).min(purse))
}

impl Life {
    /// Every request posted in this run, oldest first.
    pub fn requests(&self) -> &[Request] {
        &self.requests
    }

    /// A request by its id.
    pub fn request(&self, id: u32) -> Option<&Request> {
        self.requests.iter().find(|r| r.id == id)
    }

    /// The open requests a person wrote or backs.
    pub fn requests_of(&self, who: PersonId) -> Vec<u32> {
        self.requests.iter().filter(|r| r.open() && r.backs(who)).map(|r| r.id).collect()
    }

    /// The words of a request on the board: the wish, who backs it, the
    /// reward and who posted it.
    pub(crate) fn request_text(&self, r: &Request, sim: &sim::Sim) -> String {
        let names = SpeechNames { world: sim.world() };
        let today = sim.now().day() as u32;
        let said = phrase::notice(&phrase::Notice::fact(&r.want), today, &names, self.seed ^ (r.mark as u64) << 8);
        let others: Vec<String> = r.backers.iter().skip(1).map(|b| names.person(b.0)).collect();
        let with = match others.len() {
            0 => String::new(),
            1 => format!(" Backed by {}.", others[0]),
            n => format!(" Backed by {} and {}.", others[..n - 1].join(", "), others[n - 1]),
        };
        format!("{said}{with} Reward: {} coins. Ask {}.", r.reward(), names.person(r.author))
    }

    /// The entries of the open requests whose cause still stands.
    pub(crate) fn request_drafts(&self, sim: &sim::Sim) -> Vec<Draft> {
        self.requests
            .iter()
            .filter(|r| r.open() && (!r.beast_gone(sim) || r.terms.iter().any(|t| t.answer == Answer::Agree)))
            .map(|r| Draft {
                section: Section::Requests,
                source: Source::Request(r.id),
                claim: Some(r.want.clone()),
                text: self.request_text(r, sim),
                author: Some(r.author),
                backers: r.backers.iter().skip(1).map(|b| b.0).collect(),
                reward: r.reward(),
                cause: [Cause::Mark(r.mark), Cause::None],
            })
            .collect()
    }

    /// A person at the board with a wish and coins for it: when the same wish
    /// is up, they back it and are listed on it; else it goes up as a new request.
    pub(crate) fn post_request(&mut self, who: PersonId, want: Claim, coins: u16, mark: u32, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        let place = self.place_of(who, cx.sim);
        let same = self.requests.iter().position(|r| r.open() && same_wish_claim(&r.want, &want));
        let Some(k) = same else {
            let id = self.requests.last().map_or(1, |r| r.id + 1);
            let r = Request { id, want, author: who, backers: vec![(who, coins)], day, mark, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None };
            self.requests.push(r);
            self.know_posting(who, id, cx);
            if let Some(d) = self.request_drafts(cx.sim).into_iter().find(|d| d.source == Source::Request(id)) {
                self.put_up(d, cx);
            }
            return;
        };
        if self.requests[k].backs(who) {
            return;
        }
        self.requests[k].backers.push((who, coins));
        let id = self.requests[k].id;
        self.know_posting(who, id, cx);
        let r = &self.requests[k];
        let (id, author, total) = (r.id, r.author, r.reward());
        let entry = cx.board.notes.iter().find(|n| n.source == Source::Request(id)).map_or(Cause::Mark(r.mark), |n| Cause::Board(n.id));
        self.note(place, What::Act(Act::Back { who, author, request: id, coins, total }), [Cause::Mark(mark), entry]);
        self.rewrite(id, cx);
    }

    /// The one who posted or backed a request knows they did: a memory of the notice and the belief of the
    /// wish, as their own (only with `intent` on; off, nothing is written).
    fn know_posting(&mut self, who: PersonId, id: u32, cx: &mut Ctx) {
        if !self.chat.organic().intent || who.index() >= cx.soc.people.len() {
            return;
        }
        let now = cx.sim.now();
        self.chat.remember_post(who, now, cx.sim.world());
        if let Some(r) = self.requests.iter().find(|r| r.id == id) {
            cx.soc.minds.learn_held(who, Held { claim: r.want.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        }
    }

    /// Writes a request's entry again in place, after its backers changed.
    fn rewrite(&mut self, id: u32, cx: &mut Ctx) {
        let Some(d) = self.request_drafts(cx.sim).into_iter().find(|d| d.source == Source::Request(id)) else { return };
        if let Some(n) = cx.board.notes.iter_mut().find(|n| n.source == Source::Request(id)) {
            (n.text, n.reward, n.backers) = (d.text, d.reward, d.backers);
        }
    }

    /// How the one asked weighs a taker (see `weigh`).
    pub fn weigh_taker(&self, with: PersonId, taker: PersonId, cx: &Ctx) -> Option<i32> {
        weigh(self.seed, cx.sim, cx.soc, with, taker)
    }

    /// The answer to an offer to do a request (see `decide`).
    pub fn answer(&self, with: PersonId, taker: PersonId, id: u32, ask: u16, cx: &Ctx) -> (Answer, u16) {
        decide(&self.requests, self.seed, cx.sim, cx.soc, with, taker, id, ask)
    }

    /// `taker` offers `with` (the author or a backer) to do a request for
    /// `ask` coins; `with` answers, and the terms are kept on both sides: in
    /// the request, and in each one's memory as the offer made. Gives the
    /// answer and the reward it names.
    pub fn take_up(&mut self, taker: PersonId, with: PersonId, id: u32, ask: u16, cause: Cause, cx: &mut Ctx) -> (Answer, u16) {
        // One who has turned away from the taker hands out no job.
        if self.shuns(with, taker, cx.sim.now()) {
            return (Answer::Decline, 0);
        }
        if !self.requests.iter().any(|r| r.id == id && r.open() && r.backs(with)) {
            return (Answer::Decline, 0);
        }
        let (answer, reward) = self.answer(with, taker, id, ask, cx);
        self.record_terms(taker, with, id, ask, answer, reward, cause, cx);
        (answer, reward)
    }

    /// Writes the terms of an offer already answered: the offer and the answer as reports, the terms in the
    /// request, and, when agreed, the agreement in both memories. Draws nothing: the answer is the one given.
    /// False when the request is not open or `with` does not back it: nothing was written.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn record_terms(&mut self, taker: PersonId, with: PersonId, id: u32, ask: u16, answer: Answer, reward: u16, cause: Cause, cx: &mut Ctx) -> bool {
        let Some(k) = self.requests.iter().position(|r| r.id == id && r.open() && r.backs(with)) else { return false };
        let place = self.place_of(with, cx.sim);
        let entry = cx.board.notes.iter().find(|n| n.source == Source::Request(id)).map_or(Cause::Mark(self.requests[k].mark), |n| Cause::Board(n.id));
        let offer = self.note(place, What::Act(Act::TakeUp { who: taker, with, request: id, ask }), [cause, entry]);
        let mark = self.note(place, What::Act(Act::Answer { who: with, to: taker, request: id, answer, reward }), [Cause::Mark(offer), Cause::None]);
        let day = cx.sim.now().day() as u32;
        self.requests[k].terms.push(Terms { taker, with, reward, day, mark, answer });
        if answer == Answer::Agree {
            self.remember_terms(taker, with, k, mark, cx);
        }
        true
    }

    /// The taker accepts the sum the other side countered with.
    pub fn accept(&mut self, taker: PersonId, id: u32, cause: Cause, cx: &mut Ctx) -> bool {
        self.accept_from(taker, None, id, cause, cx)
    }

    pub(crate) fn accept_from(&mut self, taker: PersonId, partner: Option<PersonId>, id: u32, cause: Cause, cx: &mut Ctx) -> bool {
        let Some(k) = self.requests.iter().position(|r| r.id == id && r.open()) else { return false };
        let Some(i) = self.requests[k].terms.iter().rposition(|t| t.taker == taker && partner.is_none_or(|p| t.with == p)) else { return false };
        let t = &mut self.requests[k].terms[i];
        if t.answer != Answer::Counter { return false; }
        t.answer = Answer::Agree;
        let (with, reward, countered) = (t.with, t.reward, t.mark);
        let place = self.place_of(with, cx.sim);
        let mark = self.note(place, What::Act(Act::Accept { who: taker, with, request: id, reward }), [cause, Cause::Mark(countered)]);
        self.requests[k].terms[i].mark = mark;
        self.remember_terms(taker, with, k, mark, cx);
        true
    }

    /// The terms a taker agreed lapse: they gave the request up. The duties that came of them follow at the next settling
    /// (`settle_duties` sees the terms voided).
    pub(crate) fn void_terms(&mut self, id: u32, taker: PersonId) {
        if let Some(r) = self.requests.iter_mut().find(|r| r.id == id) {
            for t in r.terms.iter_mut().filter(|t| t.taker == taker && t.answer == Answer::Agree) {
                t.answer = Answer::Void;
            }
        }
    }

    /// The taker gives back a request they agreed to do: the terms lapse as for any request given up (`void_terms`), and
    /// the request stays up for others (and for the taker from the next day, `may_offer`). False when they had agreed to
    /// nothing open there. Writes no report: the board says so to the player.
    pub fn withdraw(&mut self, request: u32, who: PersonId) -> bool {
        let agreed = self.requests.iter().any(|r| r.id == request && r.open() && r.terms.iter().any(|t| t.taker == who && t.answer == Answer::Agree));
        if agreed {
            self.void_terms(request, who);
        }
        agreed
    }

    /// With `norms`, terms agreed in talk bind both sides: the taker to the deed, and the one agreed with to pay the reward
    /// once the deed is done (`condition`). Writes no terms and draws nothing: `record_terms` or `accept` did that.
    pub(crate) fn bind_terms(&mut self, taker: PersonId, with: PersonId, id: u32, cx: &Ctx) {
        if !self.chat.norms_on() {
            return;
        }
        let Some(r) = self.requests.iter().find(|r| r.id == id) else { return };
        let Some(reward) = r.terms_of(taker).filter(|t| t.answer == Answer::Agree && t.with == with).map(|t| t.reward) else { return };
        let deed = r.deed_by(taker).message().clone();
        let now = cx.sim.now();
        let pay = Message::parse(&format!(
            "mcl1 Promise sp:speaker ad:addressee c:Sure s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 t:fut | n1 En P{} | n2 En P{} | n3 Nu {}c",
            with.0, taker.0, reward
        )).ok().filter(|_| reward > 0);
        let duties = self.chat.duties_mut();
        duties.owe(taker, with, deed.clone(), None, None, Some(id), now);
        if let Some(pay) = pay {
            duties.owe(with, taker, pay, Some(deed), None, Some(id), now);
        }
    }

    /// With `norms`, the duties are settled: by what the creditor holds, and, for those that belong to a request, by the
    /// request book. A request done closes the doer's duty and the payment as `Done` and every other taker's as `Void`; one
    /// that lapsed, or whose terms were voided, closes them `Void`.
    fn settle_duties(&mut self, cx: &Ctx) {
        if !self.chat.norms_on() || self.chat.duties().is_empty() {
            return;
        }
        let today = cx.sim.now().day() as u32;
        self.chat.duties_mut().settle(&cx.soc.minds, today);
        let requests = &self.requests;
        self.chat.duties_mut().follow(|d| {
            let id = d.request?;
            let Some(r) = requests.iter().find(|r| r.id == id) else { return Some(DutyStatus::Void) };
            // The taker is the debtor of the deed and the creditor of the payment that waits on it.
            let taker = if d.condition.is_some() { d.creditor } else { d.debtor };
            if r.done.is_some() {
                return Some(if r.by.as_ref().is_some_and(|(by, _)| *by == taker) { DutyStatus::Done } else { DutyStatus::Void });
            }
            if r.lapsed || r.terms_of(taker).is_some_and(|t| matches!(t.answer, Answer::Void | Answer::Decline)) {
                return Some(DutyStatus::Void);
            }
            None
        });
    }

    /// Both sides keep the agreement in memory: the taker offered help to
    /// the one asked, on this day.
    fn remember_terms(&mut self, taker: PersonId, with: PersonId, k: usize, mark: u32, cx: &mut Ctx) {
        let now = cx.sim.now();
        let r = &self.requests[k];
        let thing = if matches!(r.want.gist().verb, "Kill" | "Hunt") { world::Stuff::Help } else { r.want.gist().thing };
        let claim = offered_on(taker, with, thing, now.day() as u32);
        for who in [with, taker] {
            if who.index() < cx.soc.people.len() {
                cx.soc.minds.learn_held(who, Held { claim: claim.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
                let place = self.place_of(who, cx.sim);
                self.note(place, What::Op { op: Op::remember(who, &claim), before: 0, after: 0 }, [Cause::Mark(mark), Cause::None]);
            }
        }
    }

    /// Ends every request that is done and known to be: for each taker who
    /// agreed, when the one they agreed with, the author or a backer holds
    /// that the taker did the deed, it is done. A request whose beast is dead
    /// with nobody who agreed lapses; with takers it waits three days for one
    /// of them to be known, then lapses. Cheap; called every tick.
    pub fn settle(&mut self, cx: &mut Ctx) -> Vec<crate::Report> {
        self.one_purse(cx.soc);
        self.review(cx);
        self.settle_inner(cx);
        self.one_purse_because(cx.soc, crate::purse::WHY_REWARD);
        self.take()
    }

    pub(crate) fn settle_inner(&mut self, cx: &mut Ctx) {
        let today = cx.sim.now().day() as u32;
        for k in 0..self.requests.len() {
            if !self.requests[k].open() {
                continue;
            }
            if let Some((by, known, held)) = self.known_done(k, cx) {
                self.done(k, by, known, &held, cx);
                continue;
            }
            let r = &mut self.requests[k];
            let agreed = r.terms.iter().any(|t| t.answer == Answer::Agree);
            if !r.beast_gone(cx.sim) {
                continue;
            }
            let since = *r.gone.get_or_insert(today);
            if !agreed || today > since + OWED_DAYS {
                r.lapsed = true;
                for t in r.terms.iter_mut().filter(|t| t.answer == Answer::Agree) {
                    t.answer = Answer::Void;
                }
            }
        }
        self.settle_duties(cx);
    }

    /// A taker who agreed and is held by one who backs the request to have
    /// done it: the taker, who knows, and the frame they hold.
    /// With `norms` a telling held at less than even odds settles nothing: a kill told without proof (`plausible.rs`).
    fn known_done(&self, k: usize, cx: &Ctx) -> Option<(PersonId, PersonId, Claim)> {
        let r = &self.requests[k];
        let enough = if self.chat.norms_on() { Unit::from_percent(50) } else { Unit(0) };
        for t in r.terms.iter().filter(|t| t.answer == Answer::Agree) {
            let deed = r.deed_by(t.taker);
            for &(who, _) in r.backers.iter().filter(|b| b.0 != t.taker) {
                // Reject on the views first; convert only the beliefs that pass.
                let found = cx.soc.minds.held_of(who).iter().filter(|b| b.confidence.0 >= enough.0 && b.evidence != world::Evidence::Opinion && b.claim.gist().verb == deed.gist().verb && b.claim.gist().mode == Stance::Fact)
                    .map(|b| b.claim.clone()).find(|c| does(c, &deed));
                if let Some(claim) = found {
                    return Some((t.taker, who, claim));
                }
            }
        }
        None
    }

    /// A request done and known: reported, each backer pays their share and
    /// the one agreed with any raise, each backer warms to the doer, the
    /// other terms lapse. When the deed was not so, it is marked to be found out.
    fn done(&mut self, k: usize, by: PersonId, known: PersonId, held: &Claim, cx: &mut Ctx) {
        let id = self.requests[k].id;
        let place = self.place_of(known, cx.sim);
        let mark = self.note(place, What::Act(Act::Done { request: id, by, known }), [Cause::Source(known, Box::new(held.clone())), Cause::Mark(self.requests[k].terms_of(by).map_or(0, |t| t.mark))]);
        let r = self.requests[k].clone();
        let terms = r.terms_of(by).copied();
        for &(who, share) in &r.backers {
            self.pay(who, by, share as u32, mark, cx);
        }
        if let Some(t) = terms.filter(|t| t.reward > r.reward()) {
            self.pay(t.with, by, (t.reward - r.reward()) as u32, mark, cx);
        }
        // Those who hunted with the doer, under the same mark, have an equal part.
        if let Some(t) = terms {
            let party: Vec<PersonId> = r.terms.iter().filter(|o| o.mark == t.mark && o.taker != by).map(|o| o.taker).collect();
            let share = u32::from(t.reward.max(r.reward())) / (party.len() as u32 + 1);
            for p in party {
                self.pay(by, p, share, mark, cx);
            }
        }
        for &(who, _) in &r.backers {
            self.relate(who, by, Bond::Liking, THANKS.0, mark, cx);
            self.relate(who, by, Bond::Trust, THANKS.1, mark, cx);
        }
        let truly = cx.sim.trouble().is_none();
        let r = &mut self.requests[k];
        r.done = Some(mark);
        r.by = Some((by, held.clone()));
        r.false_claim = !truly;
        for t in r.terms.iter_mut().filter(|t| t.answer == Answer::Agree) {
            t.answer = if t.taker == by { Answer::Paid } else { Answer::Void };
        }
    }

    /// Coins move from one purse to another, as much as the payer holds; reported as `PAY`.
    pub(crate) fn pay(&mut self, from: PersonId, to: PersonId, n: u32, cause: u32, cx: &mut Ctx) {
        let n = n.min(cx.soc.goods[from.index()].coins);
        if n == 0 || from == to {
            return;
        }
        let before = cx.soc.goods[from.index()].coins as i32;
        cx.soc.goods[from.index()].coins -= n;
        cx.soc.goods[to.index()].coins += n;
        self.one_purse_because(cx.soc, crate::purse::WHY_REWARD);
        let place = self.place_of(from, cx.sim);
        self.note(place, What::Op { op: Op::Pay { from, to, n }, before, after: before - n as i32 }, [Cause::Mark(cause), Cause::None]);
    }

    /// One part of how `from` stands toward `to` moves; reported as `REL`.
    pub(crate) fn relate(&mut self, from: PersonId, to: PersonId, bond: Bond, by: i8, cause: u32, cx: &mut Ctx) {
        let read = |cx: &Ctx| {
            let r = cx.soc.minds.relation(from, to);
            if bond == Bond::Liking { r.liking as i32 } else { r.trust as i32 }
        };
        let before = read(cx);
        let (liking, trust) = if bond == Bond::Liking { (by as i16, 0) } else { (0, by as i16) };
        cx.soc.minds.adjust(from, to, 0, liking, trust);
        let after = read(cx);
        let place = self.place_of(from, cx.sim);
        self.note(place, What::Op { op: Op::Relate { from, to, bond, by }, before, after }, [Cause::Mark(cause), Cause::None]);
    }

    /// A request paid on a claim that was not so is found out when one who
    /// backs it holds what belies the claim, as the boar seen at the fields
    /// after the day of the claimed kill: they lose liking and trust in the
    /// one who claimed it, as for any lie, remember the lie, and the request
    /// goes up again. Called each morning after the fields are seen.
    pub(crate) fn find_out(&mut self, cx: &mut Ctx) {
        for k in 0..self.requests.len() {
            let r = &self.requests[k];
            let Some((liar, claim)) = r.by.clone().filter(|_| r.false_claim) else { continue };
            let backers: Vec<PersonId> = r.backers.iter().map(|b| b.0).collect();
            let seen = backers.iter().find_map(|&who| cx.soc.minds.held_of(who).iter().filter(|b| b.evidence >= Evidence::Witnessed).map(|b| b.claim.clone()).find(|c| belies_kill(c, &claim)).map(|c| (who, c)));
            let Some((who, belied)) = seen else { continue };
            self.found_out(k, who, liar, belied, &backers, cx);
        }
    }

    fn found_out(&mut self, k: usize, who: PersonId, liar: PersonId, belied: Claim, backers: &[PersonId], cx: &mut Ctx) {
        let id = self.requests[k].id;
        let place = self.place_of(who, cx.sim);
        let mark = self.note(place, What::Act(Act::FoundOut { who, liar, request: id }), [Cause::Source(who, Box::new(belied)), Cause::Mark(self.requests[k].done.unwrap_or(0))]);
        let now = cx.sim.now();
        for &p in backers {
            self.relate(p, liar, Bond::Liking, LIE.0, mark, cx);
            self.relate(p, liar, Bond::Trust, LIE.1, mark, cx);
            // What was held on the liar's word alone loses half of its confidence (`Minds::discredit`).
            if self.chat.organic().canon {
                cx.soc.minds.discredit(p, liar, 500, now);
            }
            let lie = lie_of(liar, p, now.day() as u32);
            cx.soc.minds.learn_held(p, Held { claim: lie.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
            self.note(place, What::Op { op: Op::remember(p, &lie), before: 0, after: 0 }, [Cause::Mark(mark), Cause::None]);
        }
        let r = &mut self.requests[k];
        r.done = None;
        r.by = None;
        r.false_claim = false;
        for t in r.terms.iter_mut().filter(|t| t.taker == liar && t.answer == Answer::Paid) {
            t.answer = Answer::Lied;
        }
    }
}

#[test]
fn a_blurred_kill_cannot_collect_a_named_bounty() {
    use overmind::claim_of;
    use world::{Gist, Who};
    let claim = Gist::new("Kill").agent(Who::Person(PersonId(1))).patient(Who::Beast(world::beast::BOAR));
    assert!(does(&claim_of(&claim), &claim_of(&claim)));
    for vague in [Who::Unknown, Who::SomeBeast, Who::Unspecified, Who::Someone] {
        assert!(!does(&claim_of(&claim.patient(vague)), &claim_of(&claim)));
    }
}

/// The beast a request names, for the hunt.
pub(crate) fn beast(r: &Request) -> u8 {
    beast_of(&r.want)
}
