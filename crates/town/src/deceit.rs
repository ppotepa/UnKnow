//! Lying (docs/dialogs/organic.md, packet OG; switch `Organic.deceit`).
//!
//! A resident asked whether it has a thing, or for its price, may deny having it, say it has less, or put
//! the asker off. What decides: its honesty (a trait of `Character`), how it likes and trusts the asker,
//! how scarce the thing is, and whether the thing is another's, held in confidence. Chance goes through
//! `kernel::draw_below` with a salt of its own, once for each resident, asker, kind and day, so that asked
//! again the same day the answer is the same lie. Every lie is recorded in the chat's [`Log`] (in no hash)
//! so that a check can tell a lie from a defect: the answers say what the resident held, the log what it
//! said instead. A lie is found out when the asker is later in sight of the thing the resident denied
//! ([`find_out`]); trust then falls by the numbers of `know`'s `found_out` (liking 15, trust 40).
//!
//! The decision reads only the speaker's own ground; the lie is an intent of its own (`admit::Intent::Deceive`
//! names the same act for the audit), never an accident of a stale belief.

use std::cell::RefCell;

use kernel::{draw_below, stream, GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Concept, Det, Register, SpeechPlan, Time};
use world::things::{At, Kind, Owner};

use crate::handle;
use crate::speech::{Chat, Ground};

/// The salt of the draws of a lie.
const SALT: u64 = 0x4F47_4445;
/// The pressure that must be passed before a lie is likely.
const THRESHOLD: i32 = 60;
/// The most a lie is likely, in percent.
const CAP: i32 = 90;
/// Lies kept in the log.
const KEEP: usize = 256;
/// What found out costs the liar, as `know` charges it.
pub const FOUND_LIKING: i16 = -15;
pub const FOUND_TRUST: i16 = -40;

/// How a resident lied.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// "I don't have bread." with bread held.
    Deny,
    /// "I have one loaf." with more held.
    Understate,
    /// "I will sell you the notebook tomorrow." with the thing in hand.
    PutOff,
}

/// One lie: who, to whom, of what, what was true and what was said.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lied {
    pub at: GameTime,
    pub liar: PersonId,
    pub asker: PersonId,
    pub kind: Kind,
    pub how: How,
    /// What the liar held of the kind.
    pub held: u32,
    /// What it said (zero for a denial and a put-off).
    pub said: u32,
    /// When the asker saw the truth, if it has.
    pub found: Option<GameTime>,
}

/// The lies told, oldest first. In no hash.
#[derive(Clone, Default, Debug)]
pub struct Log {
    entries: Vec<Lied>,
}

impl Log {
    pub fn entries(&self) -> &[Lied] {
        &self.entries
    }

    pub(crate) fn push(&mut self, e: Lied) {
        self.entries.push(e);
        if self.entries.len() > KEEP {
            self.entries.remove(0);
        }
    }

    pub(crate) fn entries_mut(&mut self) -> &mut [Lied] {
        &mut self.entries
    }
}

/// What a reply may read of packet OG: the switches, the lies told before, what the asker overheard, and
/// where to put a lie told now (the turn carries it to the log; a reply is decided twice, said once).
#[derive(Clone, Copy, Debug)]
pub struct Og<'a> {
    pub deceit: bool,
    pub presume: bool,
    pub past: &'a [Lied],
    pub heard: &'a [crate::overhear::Entry],
    pub out: Option<&'a RefCell<Vec<Lied>>>,
}

impl Og<'_> {
    /// Both switches off: the old replies.
    pub const OFF: Og<'static> = Og { deceit: false, presume: false, past: &[], heard: &[], out: None };

    pub fn on(&self) -> bool {
        self.deceit || self.presume
    }

    fn note(&self, lie: Lied) {
        if let Some(out) = self.out {
            out.borrow_mut().push(lie);
        }
    }
}

impl<'a> Og<'a> {
    /// The state of packet OG a reply reads, from the chat's own fields (borrowed apart from the rest of the chat).
    pub(crate) fn of(o: crate::features::Organic, lies: &'a Log, heard: &'a crate::overhear::Log) -> Og<'a> {
        if !(o.deceit || o.presume) {
            return Og::OFF;
        }
        Og { deceit: o.deceit, presume: o.presume, past: lies.entries(), heard: heard.entries(), out: None }
    }
}

impl Chat {
    /// Lies told, for the probe, the lab and the tests.
    pub fn lies(&self) -> &[Lied] {
        self.lies.entries()
    }
}

/// The number of things of `kind` the asker could count, held by `me` or owned by another and kept by `me`.
fn entrusted(g: &Ground, mine: &[(world::things::ThingId, u16)], me: PersonId) -> bool {
    let Some(l) = g.living else { return false };
    mine.iter().filter_map(|m| l.things.get(m.0)).any(|t| matches!(t.owner, Owner::Person(p) if p != me) && t.at == At::Held(me))
}

/// Whether `asker` can see one of the things now.
pub fn in_sight(g: &Ground, asker: PersonId, ids: &[world::things::ThingId]) -> bool {
    let (Some(l), Some(s)) = (g.living, g.stands.iter().find(|s| s.who == asker)) else { return false };
    let others: Vec<_> = g.stands.iter().filter(|o| o.who != asker).copied().collect();
    handle::visible(&l.things, s, &others).iter().any(|(id, _)| ids.contains(id))
}

/// How much a resident is tempted to lie, before the draw: from honesty, scarcity, a thing held for another,
/// how much the asker is liked and trusted.
pub fn pressure(honesty: u8, held: u32, entrusted: bool, liking: i8, trust: i8) -> i32 {
    let scarcity = match held {
        0 => 0,
        1 => 40,
        2 => 30,
        3 => 20,
        4..=6 => 10,
        _ => 0,
    };
    (100 - i32::from(honesty)) + scarcity + if entrusted { 30 } else { 0 } - i32::from(liking) / 2 - i32::from(trust) / 4
}

/// The chance of a lie, in percent.
pub fn chance(pressure: i32) -> u32 {
    (pressure - THRESHOLD).clamp(0, CAP) as u32
}

/// The lie `me` tells `asker` of the things of `kind` it holds (`mine`, with quantities), if it tells one:
/// the plan, recorded. `None` when the switch is off, nothing is held, a price is open, or the draw is for the truth.
#[allow(clippy::too_many_arguments)]
pub fn lie(me: PersonId, asker: PersonId, now: GameTime, g: &Ground, og: &Og, kind: Kind, concept: Concept, mine: &[(world::things::ThingId, u16)], reg: Register) -> Option<SpeechPlan> {
    if !og.deceit || mine.is_empty() || g.quote.is_some_and(|q| q.me == me && q.asker == asker) {
        return None;
    }
    // Found out once, a lie to the same asker about the same kind is not tried again.
    if og.past.iter().any(|p| p.liar == me && p.asker == asker && p.kind == kind && p.found.is_some()) {
        return None;
    }
    let held: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let person = g.sim.world().people.get(me.index())?;
    let rel = g.soc.minds.relation(me, asker);
    let p = chance(pressure(person.character.honesty, held, entrusted(g, mine, me), rel.liking, rel.trust));
    if p == 0 {
        return None;
    }
    let seed = g.sim.world().params.seed;
    let who = u64::from(me.0) | (u64::from(asker.0) << 24) | ((kind as u64) << 48);
    let day = now.day() as u64;
    if draw_below(seed, stream::TALK, who, SALT, day, 100) >= p {
        return None;
    }
    let ids: Vec<_> = mine.iter().map(|m| m.0).collect();
    let seen = in_sight(g, asker, &ids);
    let how = if seen {
        How::PutOff
    } else if held >= 2 && draw_below(seed, stream::TALK, who, SALT ^ 1, day, 2) == 0 {
        How::Understate
    } else {
        How::Deny
    };
    let said = if how == How::Understate { (held / 2).max(1) } else { 0 };
    og.note(Lied { at: now, liar: me, asker, kind, how, held, said, found: None });
    let reg = crate::reply::direct(reg);
    let say = match how {
        How::Deny => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).no(),
        How::Understate => Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Det(concept, Det::Bare, Some(mine[0].0 .0))).qty(said),
        How::PutOff => Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).patient(Np::Addressee).thing(Np::The(concept)).time(Time::Tomorrow),
    };
    Some(say.register(reg).plan())
}

/// The lies told that the asker has now seen through: it can see a thing of the kind the liar denied, or has
/// more of it than was said. Marks them found and returns the pairs `(asker, liar)` whose trust must fall.
pub fn find_out(log: &mut Log, g: &Ground, now: GameTime) -> Vec<(PersonId, PersonId)> {
    let mut found = Vec::new();
    for e in log.entries_mut().iter_mut().filter(|e| e.found.is_none() && (e.how != How::PutOff || now.day() > e.at.day())) {
        let ids: Vec<_> = crate::reply::own_things(g, e.liar, e.kind).into_iter().map(|m| m.0).collect();
        if !ids.is_empty() && in_sight(g, e.asker, &ids) {
            e.found = Some(now);
            found.push((e.asker, e.liar));
        }
    }
    found
}

impl Chat {
    /// Takes the lies a turn told, once the turn is said (a reply is decided when heard and again when said;
    /// only the saying counts).
    pub(crate) fn lies_told(&mut self, lies: Vec<Lied>) {
        for l in lies {
            self.lies.push(l);
        }
    }
}

impl Chat {
    pub(crate) fn lies_mut(&mut self) -> &mut Log {
        &mut self.lies
    }
}
