//! Local culture as slowly learned social expectations (packets R2 and R3 of
//! docs/overmind.md).
//!
//! **What this is, and is not.** These are simulated cultural dynamics in a
//! made-up town, not a model of any real society. Nothing here describes real
//! peoples, places or groups, and nothing in it is meant to be read as a claim
//! about them. It is a small mechanism, with its limits stated, to see whether
//! different histories can leave different habits behind.
//!
//! **The mechanism.** Each person holds five expectations, each from -100 to
//! 100: how far strangers are helped, how far a favour is repaid, how polite
//! one is to others, how much a stranger's word or a loan to them is risked, and
//! how willing one is to work together. They start from the person's
//! temperament and a small draw (never from where they live). From then on they
//! move only by what the person lives through in interactions: being helped or
//! refused, a loan coming back, a promise kept or broken, being addressed
//! politely or curtly, joining shared work or being left in it. Each day a
//! norm moves toward the average of what the person lived that day by at most
//! `STEP` points, and every `DECAY_DAYS` days it drifts one point back toward
//! the person's start. A locality's culture is never stored: it is the
//! distribution (`spread`) of its people's own values, and no person's value is
//! ever overwritten by a locality value. Travellers carry their own values with
//! them, because the values belong to the person. Localities are fixed once, by
//! single-link clustering of home doors by walking distance on the first
//! terrain (`LINK_STEPS`).
//!
//! **What it changes** (only when switched on): the weight of a pledge to a
//! shared project, whether a tool is lent, how a request to borrow weighs trust
//! in a stranger or a debt of help, which register a reply is spoken in, and
//! whether a person backs a project in talk. `Norms` is the read-only copy of
//! the values, handed to the code that decides; it is renewed each morning, so
//! a change in habit is always a day late.
//!
//! **What is lived, and by whom** (each event goes to the one who experienced it,
//! and to no one else; "stranger" means that the experiencer's familiarity with
//! the other was below `KNOWN` at the last morning):
//!
//! | what the town reports or happens                    | lived by            | as                          |
//! |-----------------------------------------------------|---------------------|-----------------------------|
//! | `OFFER` of help, work or goods                      | the one offered to  | Helped by the offerer       |
//! | a request done and known (`DONE`)                   | the one who came to know | Helped by the doer     |
//! | `ASKED` and a fuller frame got                      | the asker           | Helped by the one asked     |
//! | `BACK`, coins added to someone's request            | the request's author| Helped by the backer        |
//! | a tool lent (project event)                         | the borrower        | Helped by the owner         |
//! | `DECLINE` of an offer to take up a request          | the one declined    | Refused by the decliner     |
//! | a request for pledges or a loan refused (project)   | the proposer        | Refused by the refuser      |
//! | `AGREE` or `ACCEPT` of the terms of a request       | both sides          | Joined                      |
//! | a pledge taken up (project)                         | the pledger         | Joined                      |
//! | a pledger breaks off (project)                      | each other member   | Deserted                    |
//! | a payment for a request (`PAY`)                     | the one paid        | Kept                        |
//! | a claimed deed found false (`FOUNDOUT`)             | the one who found out | Broken                    |
//! | a loan came back (project)                          | the owner           | Returned                    |
//! | a word between two residents, not heated            | both                | PoliteTo                    |
//! | a quarrel (heated word) between two residents       | both                | CurtTo                      |
//! | the chat with a visitor: replies, deeds, promises   | the one addressed   | as in `feed_chat`           |
//!
//! Not mapped, for want of a report that names both sides: a taker who gives up
//! an agreed request (the asker's `Broken`) and an intent given up (`GAVEUP`).

use kernel::hash::Hash64;
use kernel::{draw, stream, PersonId};
use overmind::Op;
pub use lingua::acts::Act as SpeechAct;
pub use lingua::english::Register;
use world::terrain::Terrain;
use world::{Pos, World};

use crate::project::{Event, Projects};
use crate::report::{Act, Answer, What};
use crate::speech::{Counters, Spoken};

/// Most points a norm moves toward what was lived in one day.
pub const STEP: i32 = 2;
/// Days between the one-point drifts back toward each person's start.
pub const DECAY_DAYS: u32 = 30;
/// Walking steps within which two home doors belong to one locality (single link).
pub const LINK_STEPS: u32 = 30;
/// Most lived events kept for one day, and most pairs of help remembered.
const MOST_EVENTS: usize = 4096;
const MOST_OWED: usize = 1024;
/// Familiarity (0 to 100) from which one counts as known to another; below it, a stranger.
pub const KNOWN: u8 = 15;
/// Stream draw of this module.
const SALT: u64 = 0x4355_4C54;

/// What a person expects of the people around them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Norm {
    HelpStrangers,
    Reciprocity,
    Politeness,
    TrustCalibration,
    Cooperation,
}

/// The five norms in order.
pub const NORMS: [Norm; 5] = [Norm::HelpStrangers, Norm::Reciprocity, Norm::Politeness, Norm::TrustCalibration, Norm::Cooperation];

impl Norm {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Norm::HelpStrangers => "help-strangers",
            Norm::Reciprocity => "reciprocity",
            Norm::Politeness => "politeness",
            Norm::TrustCalibration => "trust",
            Norm::Cooperation => "cooperation",
        }
    }
}

/// One person's expectations, -100 to 100 per norm.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Expect {
    pub v: [i8; 5],
}

/// Something a person lived through in an interaction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lived {
    Helped { by: PersonId, stranger: bool },
    Refused { by: PersonId, stranger: bool },
    /// A loan came back.
    Returned,
    /// A promise made to them was kept.
    Kept,
    Broken,
    /// Addressed politely.
    PoliteTo,
    CurtTo,
    /// A pledge or joint work was taken up with them.
    Joined,
    /// Left in the lurch by someone who had pledged.
    Deserted,
}

/// Which norms an event speaks to, and the value (-100 to 100) it points at.
fn aims(e: &Lived) -> &'static [(Norm, i32)] {
    use Norm::*;
    match *e {
        Lived::Helped { stranger: true, .. } => &[(HelpStrangers, 70), (TrustCalibration, 40), (Cooperation, 30)],
        Lived::Helped { stranger: false, .. } => &[(Reciprocity, 50), (Cooperation, 40)],
        Lived::Refused { stranger: true, .. } => &[(HelpStrangers, -70), (TrustCalibration, -30)],
        Lived::Refused { stranger: false, .. } => &[(Reciprocity, -40), (Cooperation, -40)],
        Lived::Returned => &[(Reciprocity, 70), (TrustCalibration, 60)],
        Lived::Kept => &[(Reciprocity, 50), (TrustCalibration, 50)],
        Lived::Broken => &[(Reciprocity, -60), (TrustCalibration, -60)],
        Lived::PoliteTo => &[(Politeness, 60)],
        Lived::CurtTo => &[(Politeness, -60)],
        Lived::Joined => &[(Cooperation, 70)],
        Lived::Deserted => &[(Cooperation, -70), (Reciprocity, -20)],
    }
}

fn tag(e: &Lived) -> (u8, u32, u8) {
    match *e {
        Lived::Helped { by, stranger } => (0, by.0, stranger as u8),
        Lived::Refused { by, stranger } => (1, by.0, stranger as u8),
        Lived::Returned => (2, 0, 0),
        Lived::Kept => (3, 0, 0),
        Lived::Broken => (4, 0, 0),
        Lived::PoliteTo => (5, 0, 0),
        Lived::CurtTo => (6, 0, 0),
        Lived::Joined => (7, 0, 0),
        Lived::Deserted => (8, 0, 0),
    }
}

/// A read-only copy of everyone's values and of who was helped by whom, given
/// to the code that decides. Empty (the default) when the culture is off, and
/// then every function here returns the neutral answer, so nothing changes.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Norms {
    v: Vec<[i8; 5]>,
    /// (the one who was helped, the one who helped), sorted.
    owed: Vec<(u32, u32)>,
}

impl Norms {
    /// True when there is no culture behind these.
    pub fn is_off(&self) -> bool {
        self.v.is_empty()
    }

    /// One value, 0 when unknown (a visitor, or the culture is off).
    pub fn get(&self, who: PersonId, n: Norm) -> i32 {
        self.v.get(who.index()).map_or(0, |e| e[n.index()] as i32)
    }

    /// True when `me` was helped by `by`.
    pub fn owes(&self, me: PersonId, by: PersonId) -> bool {
        self.owed.binary_search(&(me.0, by.0)).is_ok()
    }

    /// Added to the lean of a pledge: willingness to work together, and help to
    /// someone not known (`stranger`), each over eight.
    pub fn pledge_lean(&self, who: PersonId, stranger: bool) -> i32 {
        self.get(who, Norm::Cooperation) / 8 + if stranger { self.get(who, Norm::HelpStrangers) / 8 } else { 0 }
    }

    /// Added to the liking that a holder needs before lending a tool.
    pub fn lend_bonus(&self, who: PersonId) -> i32 {
        (self.get(who, Norm::HelpStrangers) + self.get(who, Norm::Cooperation)) / 10
    }

    /// Added to the trust that `me` has in `asker` when asked for a loan: for
    /// a stranger the help and trust expectations over eight; a quarter of
    /// the reciprocity expectation when `asker` once helped `me`.
    pub fn loan_trust(&self, me: PersonId, asker: PersonId, stranger: bool) -> i32 {
        let known = if stranger { (self.get(me, Norm::HelpStrangers) + self.get(me, Norm::TrustCalibration)) / 8 } else { 0 };
        let debt = if self.owes(me, asker) { self.get(me, Norm::Reciprocity).max(0) / 4 } else { 0 };
        known + debt
    }

    /// False when `me` is so unwilling to cooperate that they will not back a project in talk.
    pub fn cooperates(&self, me: PersonId) -> bool {
        self.is_off() || self.get(me, Norm::Cooperation) > -40
    }

    /// The register `me` speaks in, adjusted by how polite they expect to be.
    pub fn tune_register(&self, me: PersonId, reg: Register, willing: u8, familiarity: u8) -> Register {
        let pol = self.get(me, Norm::Politeness);
        match reg {
            Register::Curt if pol >= 40 && willing >= 30 => Register::Polite,
            Register::Plain if pol >= 40 && familiarity < 40 => Register::Polite,
            Register::Polite if pol <= -40 => Register::Plain,
            r => r,
        }
    }
}

/// The expectations of a town's people.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Culture {
    seed: u64,
    start: Vec<Expect>,
    now: Vec<Expect>,
    loc: Vec<u8>,
    places: u8,
    /// Lived events not yet taken into the day, in the order they came.
    pending: Vec<(PersonId, Lived)>,
    owed: Vec<(u32, u32)>,
    last: Option<u32>,
    /// Lived events counted since the start, for the record.
    lived: u32,
    /// Who awaits the keeping of a promise, and who awaits a loan's return, oldest first.
    promises: Vec<PersonId>,
    loans: Vec<PersonId>,
    /// (person, other) pairs where the person's familiarity with the other was
    /// at least `KNOWN` at the last morning, sorted; none before the first
    /// look, when the localities tell who is a stranger.
    known: Option<Vec<(u32, u32)>>,
}

fn centred(u: kernel::Unit) -> i32 {
    u.0 as i32 * 100 / 65_535 - 50
}

fn clamp(v: i32) -> i8 {
    v.clamp(-100, 100) as i8
}

impl Culture {
    /// Start expectations from each person's temperament and a small draw, and
    /// the localities by clustering of home doors on `terrain`.
    pub fn new(world: &World, terrain: &Terrain, seed: u64) -> Culture {
        let start: Vec<Expect> = world
            .people
            .iter()
            .map(|p| {
                let t = &p.temperament;
                let base = [
                    (centred(t.warmth) + centred(t.openness)) / 2,
                    centred(t.discipline),
                    (centred(t.discipline) + centred(t.sociability)) / 2,
                    (centred(t.openness) - centred(t.neuroticism)) / 2,
                    (centred(t.sociability) + centred(t.warmth)) / 2,
                ];
                let mut e = Expect::default();
                for (n, b) in base.iter().enumerate() {
                    let noise = (draw(seed, stream::TALK, p.id.0 as u64, SALT, n as u64) >> 40) as i32 % 21 - 10;
                    e.v[n] = clamp(b * 8 / 5 + noise);
                }
                e
            })
            .collect();
        let (loc, places) = localities(world, terrain);
        Culture { seed, now: start.clone(), start, loc, places, pending: Vec::new(), owed: Vec::new(), last: None, lived: 0, promises: Vec::new(), loans: Vec::new(), known: None }
    }

    /// Renews who knows whom: the sorted (person, other) pairs with familiarity of at least `KNOWN`.
    pub fn set_known(&mut self, mut pairs: Vec<(u32, u32)>) {
        pairs.sort_unstable();
        self.known = Some(pairs);
    }

    /// True when `who` does not know `other`: familiarity below `KNOWN` at the last
    /// morning, or, before the first look, living in another locality.
    pub fn stranger(&self, who: PersonId, other: PersonId) -> bool {
        match &self.known {
            Some(k) => k.binary_search(&(who.0, other.0)).is_err(),
            None => self.strangers(who, other),
        }
    }

    /// Something a person lived, to be taken into the next `day`. Kept in order; a day holds a bounded number.
    pub fn live(&mut self, who: PersonId, e: Lived, day: u32) {
        let _ = day;
        if who.index() >= self.now.len() {
            return;
        }
        if let Lived::Helped { by, .. } = e {
            if by != who && by.index() < self.now.len() {
                let pair = (who.0, by.0);
                if let Err(at) = self.owed.binary_search(&pair) {
                    self.owed.insert(at, pair);
                    if self.owed.len() > MOST_OWED {
                        self.owed.remove(0);
                    }
                }
            }
        }
        if self.pending.len() < MOST_EVENTS {
            self.pending.push((who, e));
        }
        self.lived += 1;
    }

    /// One day: each person moves each norm toward the average of what they
    /// lived today, by at most `STEP` points; every `DECAY_DAYS` days one point
    /// back toward their start. Nobody's value is set from a locality's.
    pub fn day(&mut self, day: u32) {
        if self.last.is_some_and(|d| d >= day) {
            return;
        }
        let before = self.last.unwrap_or(0);
        self.last = Some(day);
        let n = self.now.len();
        let mut sum = vec![[0i32; 5]; n];
        let mut cnt = vec![[0i32; 5]; n];
        for (who, e) in std::mem::take(&mut self.pending) {
            for &(norm, aim) in aims(&e) {
                sum[who.index()][norm.index()] += aim;
                cnt[who.index()][norm.index()] += 1;
            }
        }
        for i in 0..n {
            for k in 0..5 {
                if cnt[i][k] > 0 {
                    let target = sum[i][k] / cnt[i][k];
                    let cur = self.now[i].v[k] as i32;
                    self.now[i].v[k] = clamp(cur + (target - cur).clamp(-STEP, STEP));
                }
            }
        }
        if day / DECAY_DAYS > before / DECAY_DAYS {
            for i in 0..n {
                for k in 0..5 {
                    let (cur, home) = (self.now[i].v[k] as i32, self.start[i].v[k] as i32);
                    self.now[i].v[k] = clamp(cur + (home - cur).signum());
                }
            }
        }
    }

    /// The locality a person belongs to (0 for someone unknown).
    pub fn locality(&self, who: PersonId) -> u8 {
        self.loc.get(who.index()).copied().unwrap_or(0)
    }

    /// How many localities there are.
    pub fn localities(&self) -> u8 {
        self.places
    }

    /// The people of a locality, in id order.
    pub fn members(&self, loc: u8) -> Vec<PersonId> {
        (0..self.loc.len()).filter(|&i| self.loc[i] == loc).map(|i| PersonId(i as u32)).collect()
    }

    /// True when two people live in different localities.
    pub fn strangers(&self, a: PersonId, b: PersonId) -> bool {
        self.locality(a) != self.locality(b)
    }

    /// A person's expectations now.
    pub fn expect(&self, who: PersonId) -> Expect {
        self.now.get(who.index()).copied().unwrap_or_default()
    }

    /// A person's expectations at the start.
    pub fn start_of(&self, who: PersonId) -> Expect {
        self.start.get(who.index()).copied().unwrap_or_default()
    }

    /// Lived events taken in since the start.
    pub fn lived(&self) -> u32 {
        self.lived
    }

    /// Minimum, quartiles and maximum of one norm over the people of a locality.
    pub fn spread(&self, loc: u8, n: Norm) -> (i8, i8, i8, i8, i8) {
        let mut v: Vec<i8> = self.members(loc).iter().map(|p| self.now[p.index()].v[n.index()]).collect();
        spread_of(&mut v)
    }

    /// The same over the start expectations.
    pub fn start_spread(&self, loc: u8, n: Norm) -> (i8, i8, i8, i8, i8) {
        let mut v: Vec<i8> = self.members(loc).iter().map(|p| self.start[p.index()].v[n.index()]).collect();
        spread_of(&mut v)
    }

    /// Swaps the start (and the present) expectations of the people of two
    /// localities, in id order, as far as both have people: for a counterfactual
    /// in which the same priors meet different places.
    pub fn swap_starts(&mut self, a: u8, b: u8) {
        let (ma, mb) = (self.members(a), self.members(b));
        for (x, y) in ma.iter().zip(mb.iter()) {
            self.start.swap(x.index(), y.index());
            self.now.swap(x.index(), y.index());
        }
    }

    /// The values and the debts of help, for the code that decides.
    pub fn view(&self) -> Norms {
        Norms { v: self.now.iter().map(|e| e.v).collect(), owed: self.owed.clone() }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u8(0xC7).u64(self.seed).u64(self.now.len() as u64).u8(self.places).u32(self.last.unwrap_or(u32::MAX)).u32(self.lived);
        for i in 0..self.now.len() {
            h.u8(self.loc[i]);
            for k in 0..5 {
                h.u8(self.now[i].v[k] as u8).u8(self.start[i].v[k] as u8);
            }
        }
        h.u64(self.pending.len() as u64);
        for (who, e) in &self.pending {
            let t = tag(e);
            h.u32(who.0).u8(t.0).u32(t.1).u8(t.2);
        }
        h.u64(self.owed.len() as u64);
        for &(a, b) in &self.owed {
            h.u32(a).u32(b);
        }
        h.u64(self.promises.len() as u64);
        for p in &self.promises {
            h.u32(p.0);
        }
        h.u64(self.loans.len() as u64);
        for p in &self.loans {
            h.u32(p.0);
        }
    }
}

mod feeds;
#[allow(unused_imports)]
use feeds::*;


fn spread_of(v: &mut [i8]) -> (i8, i8, i8, i8, i8) {
    if v.is_empty() {
        return (0, 0, 0, 0, 0);
    }
    v.sort_unstable();
    let at = |q: usize| v[(v.len() - 1) * q / 4];
    (at(0), at(1), at(2), at(3), at(4))
}

/// Single-link clusters of home doors by walking steps, each person's cluster
/// numbered by the lowest person id in it, in order of those ids.
fn localities(world: &World, terrain: &Terrain) -> (Vec<u8>, u8) {
    let map = terrain.map();
    let n = map.size();
    let doors: Vec<Option<Pos>> = world.people.iter().map(|p| world.places.get(p.home.index()).map(|x| x.entry)).collect();
    let count = doors.len();
    let mut parent: Vec<usize> = (0..count).collect();
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut done: Vec<Pos> = Vec::new();
    for i in 0..count {
        let Some(from) = doors[i] else { continue };
        if done.contains(&from) {
            continue;
        }
        done.push(from);
        let mut dist = vec![u32::MAX; (n * n) as usize];
        let at = |p: Pos| (p.y * n + p.x) as usize;
        if !map.contains(from) {
            continue;
        }
        let mut q = std::collections::VecDeque::new();
        dist[at(from)] = 0;
        q.push_back(from);
        while let Some(c) = q.pop_front() {
            let d = dist[at(c)];
            if d >= LINK_STEPS {
                continue;
            }
            for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
                let v = Pos::new(c.x + dx, c.y + dy);
                if map.walkable(v) && dist[at(v)] == u32::MAX {
                    dist[at(v)] = d + 1;
                    q.push_back(v);
                }
            }
        }
        for (j, door) in doors.iter().enumerate() {
            if let Some(to) = *door {
                if map.contains(to) && dist[at(to)] != u32::MAX {
                    let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                    if a != b {
                        parent[a.max(b)] = a.min(b);
                    }
                }
            }
        }
    }
    let mut roots: Vec<usize> = Vec::new();
    let mut loc = vec![0u8; count];
    for (i, slot) in loc.iter_mut().enumerate() {
        let r = find(&mut parent, i);
        let k = match roots.iter().position(|&x| x == r) {
            Some(k) => k,
            None => {
                roots.push(r);
                roots.len() - 1
            }
        };
        *slot = k.min(255) as u8;
    }
    (loc, roots.len().clamp(1, 255) as u8)
}

#[cfg(test)]
mod tests;
