//! Weighing a frame against the drives: how much what one learnt bears on
//! safety, food, belonging, regard and curiosity, and which intents fit it.
//!
//! The code is on the claims (docs/lingua.md 13.4, step 3S4c). Each function
//! that reads a frame by its meaning has a twin `..._claim` that takes the
//! `Claim` and reads its view; the frame form converts once at its door and
//! calls the twin. The view is read, the message is not changed here.

use kernel::PersonId;
use know::claim::Claim;
use overmind::{claim_of, Society};
use sim::Sim;
use world::items::stock_for;
use world::{About, Attribute, Feeling, Frame, Mode, PlaceKind, Ref, Thing, Verb, When, Where};

use crate::drive::friends;
use crate::intent::Intent;

/// How grave a threat a frame states, 0 to 100: an attack or a killing of a
/// person 100, a beast ruining things 70, a theft 60, a fright 50, an insult
/// or a quarrel 30. A guess counts half; a denial, a wish or a question nothing.
pub fn threat(f: &Frame) -> u32 {
    threat_claim(&claim_of(f))
}

/// `threat` of a claim: the same, read from the view.
pub fn threat_claim(c: &Claim) -> u32 {
    let f = c.view();
    let base = match f.verb {
        Verb::Attack => 100,
        Verb::Kill if matches!(f.patient, Ref::Person(_) | Ref::Kind(_) | Ref::Someone) => 100,
        Verb::Ruin => 70,
        Verb::Steal => 60,
        Verb::Fright => 50,
        Verb::Insult | Verb::Quarrel => 30,
        _ => 0,
    };
    match f.mode {
        Mode::Fact => base,
        Mode::Maybe => base / 2,
        _ => 0,
    }
}

/// How near a frame comes to a person, 0 to 100: done to them 100, to one of
/// their own 75, at their work or home 60, at or near another place 35,
/// outside or in town 30, anywhere else 20.
pub fn nearness(who: PersonId, f: &Frame, sim: &Sim, soc: &Society) -> u32 {
    nearness_claim(who, &claim_of(f), sim, soc)
}

/// `nearness` of a claim: the same, read from the view.
pub fn nearness_claim(who: PersonId, c: &Claim, sim: &Sim, soc: &Society) -> u32 {
    let f = c.view();
    let me = sim.world().person(who);
    if f.done_to() == Some(who) {
        100
    } else if soc.minds.kin_of(who).iter().any(|&k| f.done_to() == Some(k)) {
        75
    } else if f.spot().is_some_and(|p| p == me.work || p == me.home) {
        60
    } else if f.spot().is_some() {
        35
    } else if matches!(f.place, Where::Outside | Where::InTown | Where::Wild(_)) {
        30
    } else {
        20
    }
}

/// How many of the roles a curious mind would want are still vague: who did
/// it, where, and when.
fn vague(c: &Claim) -> u32 {
    let f = c.view();
    let agent = !matches!(f.agent, Ref::Person(_) | Ref::Beast(_) | Ref::Town);
    let place = !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_));
    let time = !matches!(f.time, When::Day(_));
    agent as u32 + place as u32 + time as u32
}

/// True when the person could do what a wish asks for: kill a beast with a
/// strong body (Body 6 or more) or as the warden; give an item their trade stocks.
pub fn could_fill(who: PersonId, want: &Frame, soc: &Society) -> bool {
    could_fill_claim(who, &claim_of(want), soc)
}

/// `could_fill` of a claim: the same, read from the view.
pub fn could_fill_claim(who: PersonId, c: &Claim, soc: &Society) -> bool {
    let want = c.view();
    let trade = soc.trades[who.index()].as_str();
    match want.verb {
        Verb::Kill | Verb::Hunt => soc.people[who.index()].sheet.attribute(Attribute::Body) >= 6 || trade == "warden",
        Verb::Need | Verb::Seek | Verb::Give => match want.thing {
            Thing::Item(i) => stock_for(trade).iter().any(|&(it, _)| it as u8 == i),
            Thing::Help | Thing::Work => true,
            _ => false,
        },
        _ => false,
    }
}

/// True for a threat to people rather than to things: an attack, a killing
/// of a person, a theft, a fright, an insult, a quarrel. A beast ruining the
/// fields is the board's own news and keeps nobody from a place.
fn to_people(c: &Claim) -> bool {
    let f = c.view();
    f.verb != Verb::Ruin && !f.is_hunt()
}

/// What the claim wishes for and whose wish it is, if it is a wish.
fn wish(c: &Claim) -> Option<PersonId> {
    match c.view().mode {
        Mode::Wants(Ref::Person(p)) => Some(p),
        _ => None,
    }
}

/// How much a frame bears on each drive of a person, 0 to 100 each:
///
/// - safety: the threat it states, times how near it comes to them;
/// - food: a beast ruining fields or stores (70 at their own farm, 45
///   elsewhere), and 30 for any threat at or near a farm;
/// - belonging: a threat to a friend or one of their own other than
///   themselves, 60; contempt for one of their own, 50; a deed of a friend, 20;
/// - regard: a wish of another that they could fill, 50; a hunt, 30; a
///   quarter of the threat of anything that threatens the town;
/// - curiosity: 10, and 15 for each of doer, place and time still vague.
pub fn press(who: PersonId, f: &Frame, sim: &Sim, soc: &Society) -> [u8; 5] {
    press_claim(who, &claim_of(f), sim, soc)
}

/// `press` of a claim: the same, read from the view.
pub fn press_claim(who: PersonId, c: &Claim, sim: &Sim, soc: &Society) -> [u8; 5] {
    let f = c.view();
    let threat = threat_claim(c);
    let near = nearness_claim(who, c, sim, soc);
    let safety = threat * near / 100;
    let farm = f.spot().is_some_and(|p| sim.world().place(p).kind == PlaceKind::Farm);
    let mine = sim.world().person(who).work;
    let ruin = f.verb == Verb::Ruin && matches!(f.thing, Thing::Fields | Thing::Stores) && f.mode == Mode::Fact;
    let food = if ruin && f.spot() == Some(mine) {
        70
    } else if ruin {
        45
    } else if threat > 0 && farm {
        30
    } else {
        0
    };
    let close: Vec<PersonId> = friends(who, soc).into_iter().chain(soc.minds.kin_of(who).iter().copied()).collect();
    let victim = f.done_to().filter(|&p| p != who && close.contains(&p));
    let belonging = if victim.is_some() && threat > 0 {
        60
    } else if f.feeling() == Some(Feeling::Contempt) && f.done_to().is_some_and(|p| soc.minds.kin_of(who).contains(&p)) {
        50
    } else if f.is_deed() && f.doer().is_some_and(|p| close.contains(&p)) {
        20
    } else {
        0
    };
    let fill = wish(c).is_some_and(|p| p != who && could_fill_claim(who, c, soc));
    let regard = if fill { 50 } else if f.is_hunt() { 30 } else { threat / 4 };
    let curiosity = 10 + 15 * vague(c);
    [safety, food, belonging, regard, curiosity].map(|v| v.min(100) as u8)
}

/// The wish that someone kill a beast, asked by a person (a `Kill` of someone
/// with the beast as patient, wanted by `by`). Built at its door here until
/// the constructor `wish_to_kill` of `claims.rs` (3S4a) is merged.
fn wish_to_kill(beast: u8, by: PersonId) -> Claim {
    claim_of(&Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(beast)).mode(Mode::Wants(Ref::Person(by))))
}

/// What a person needs to know about the town to see what fits.
pub struct Scene<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    /// The person who holds the office and speaks for the town, if anyone.
    pub office: Option<PersonId>,
    /// Frames already on the board.
    pub posted: &'a [Frame],
}

impl Scene<'_> {
    /// True for a townsperson who can be sought: someone with a body in the town.
    fn here(&self, p: PersonId) -> bool {
        p.index() < self.sim.bodies().len()
    }

    fn holds(&self, p: PersonId, c: &Claim) -> bool {
        self.soc.minds.holds(p, c.view()).is_some()
    }

    /// Whom to tell: the one it was done to when they are a friend or one's
    /// own and do not know, else for a threat the one who speaks for the town.
    fn tell_whom(&self, who: PersonId, c: &Claim) -> Option<PersonId> {
        let f = c.view();
        let close = |p: PersonId| self.soc.minds.kin_of(who).contains(&p) || friends(who, self.soc).contains(&p);
        let fresh = |p: PersonId| p != who && self.here(p) && !self.holds(p, c);
        if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
            return Some(p);
        }
        self.office.filter(|&p| threat_claim(c) > 0 && fresh(p))
    }

    /// Whom to ask about a vague claim: whoever told it, when they are in the town.
    fn ask_whom(&self, who: PersonId, c: &Claim) -> Option<PersonId> {
        let b = self.soc.minds.holds(who, c.view())?;
        b.teller.filter(|&p| p != who && self.here(p))
    }

    /// The intents that fit a frame for a person, `Nothing` last.
    pub fn options(&self, who: PersonId, f: &Frame, today: u32) -> Vec<Intent> {
        self.options_claim(who, &claim_of(f), today)
    }

    /// `options` of a claim: the same list in the same order, read from the view.
    pub fn options_claim(&self, who: PersonId, c: &Claim, today: u32) -> Vec<Intent> {
        let f = c.view();
        let mut out = Vec::new();
        let threat = threat_claim(c);
        let me = self.sim.world().person(who);
        if let Some(to) = self.tell_whom(who, c) {
            out.push(Intent::Tell { to, claim: *f });
        }
        let kin = self.soc.minds.kin_of(who).iter().any(|&k| self.here(k) && !self.holds(k, c));
        if threat > 0 && kin {
            out.push(Intent::Warn { claim: *f });
        }
        if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people(c) && p != me.home) {
            let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
            out.push(Intent::Avoid { place, until });
        }
        if vague(c) > 0 {
            if let Some(of) = self.ask_whom(who, c) {
                out.push(Intent::Ask { of, claim: *f });
            }
        }
        // A posted frame covers this one, or this one it, only when both have the
        // same verb and mode (`Claim::covers` checks that first), so only those
        // posted frames are converted.
        let on_board = self.posted.iter().filter(|p| p.verb == f.verb && p.mode == f.mode).any(|p| {
            let pc = claim_of(p);
            pc.covers(c) || c.covers(&pc)
        });
        if threat > 0 && to_people(c) && f.spot().is_some() && f.mode == Mode::Fact && !on_board {
            out.push(Intent::Post { claim: *f });
        }
        if let Some(r) = self.request_claim(who, c, threat) {
            out.push(r);
        }
        if let Some(to) = wish(c).filter(|&p| p != who && self.here(p) && could_fill_claim(who, c, self.soc)) {
            let thing = if matches!(f.verb, Verb::Kill | Verb::Hunt) { Thing::Help } else { f.thing };
            out.push(Intent::Offer { to, thing });
        }
        out.push(Intent::Nothing);
        out
    }

    /// A request for someone to kill the beast, when a beast threatens the
    /// person, their own or their work, and they have coins to offer: a third
    /// of their purse, 2 to 15 coins.
    fn request_claim(&self, who: PersonId, c: &Claim, threat: u32) -> Option<Intent> {
        let f = c.view();
        let Ref::Beast(b) = f.agent else { return None };
        let me = self.sim.world().person(who);
        let mine = f.done_to() == Some(who) || self.soc.minds.concerns_claim(who, c) || f.spot() == Some(me.work);
        let coins = self.soc.goods[who.index()].coins / 3;
        if threat == 0 || !mine || coins < 2 {
            return None;
        }
        let want = wish_to_kill(b, who);
        if self.posted.contains(want.view()) {
            return None;
        }
        Some(Intent::Request { want: *want.view(), reward: coins.min(15) as u16 })
    }
}

/// The frame forms as they stood before 3S4c, kept as the oracle that the
/// twins are tested against (docs/lingua.md 13.4: a function moved keeps its
/// old frame form as a test oracle until the end of its step). Test code only.
#[cfg(test)]
mod oracle {
    use super::*;

    pub fn threat_old(f: &Frame) -> u32 {
        let base = match f.verb {
            Verb::Attack => 100,
            Verb::Kill if matches!(f.patient, Ref::Person(_) | Ref::Kind(_) | Ref::Someone) => 100,
            Verb::Ruin => 70,
            Verb::Steal => 60,
            Verb::Fright => 50,
            Verb::Insult | Verb::Quarrel => 30,
            _ => 0,
        };
        match f.mode {
            Mode::Fact => base,
            Mode::Maybe => base / 2,
            _ => 0,
        }
    }

    pub fn nearness_old(who: PersonId, f: &Frame, sim: &Sim, soc: &Society) -> u32 {
        let me = sim.world().person(who);
        if f.done_to() == Some(who) {
            100
        } else if soc.minds.kin_of(who).iter().any(|&k| f.done_to() == Some(k)) {
            75
        } else if f.spot().is_some_and(|p| p == me.work || p == me.home) {
            60
        } else if f.spot().is_some() {
            35
        } else if matches!(f.place, Where::Outside | Where::InTown | Where::Wild(_)) {
            30
        } else {
            20
        }
    }

    fn vague_old(f: &Frame) -> u32 {
        let agent = !matches!(f.agent, Ref::Person(_) | Ref::Beast(_) | Ref::Town);
        let place = !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_));
        let time = !matches!(f.time, When::Day(_));
        agent as u32 + place as u32 + time as u32
    }

    pub fn could_fill_old(who: PersonId, want: &Frame, soc: &Society) -> bool {
        let trade = soc.trades[who.index()].as_str();
        match want.verb {
            Verb::Kill | Verb::Hunt => soc.people[who.index()].sheet.attribute(Attribute::Body) >= 6 || trade == "warden",
            Verb::Need | Verb::Seek | Verb::Give => match want.thing {
                Thing::Item(i) => stock_for(trade).iter().any(|&(it, _)| it as u8 == i),
                Thing::Help | Thing::Work => true,
                _ => false,
            },
            _ => false,
        }
    }

    fn to_people_old(f: &Frame) -> bool {
        f.verb != Verb::Ruin && !f.is_hunt()
    }

    fn wish_old(f: &Frame) -> Option<PersonId> {
        match f.mode {
            Mode::Wants(Ref::Person(p)) => Some(p),
            _ => None,
        }
    }

    pub fn press_old(who: PersonId, f: &Frame, sim: &Sim, soc: &Society) -> [u8; 5] {
        let threat = threat_old(f);
        let near = nearness_old(who, f, sim, soc);
        let safety = threat * near / 100;
        let farm = f.spot().is_some_and(|p| sim.world().place(p).kind == PlaceKind::Farm);
        let mine = sim.world().person(who).work;
        let ruin = f.verb == Verb::Ruin && matches!(f.thing, Thing::Fields | Thing::Stores) && f.mode == Mode::Fact;
        let food = if ruin && f.spot() == Some(mine) {
            70
        } else if ruin {
            45
        } else if threat > 0 && farm {
            30
        } else {
            0
        };
        let close: Vec<PersonId> = friends(who, soc).into_iter().chain(soc.minds.kin_of(who).iter().copied()).collect();
        let victim = f.done_to().filter(|&p| p != who && close.contains(&p));
        let belonging = if victim.is_some() && threat > 0 {
            60
        } else if f.feeling() == Some(Feeling::Contempt) && f.done_to().is_some_and(|p| soc.minds.kin_of(who).contains(&p)) {
            50
        } else if f.is_deed() && f.doer().is_some_and(|p| close.contains(&p)) {
            20
        } else {
            0
        };
        let fill = wish_old(f).is_some_and(|p| p != who && could_fill_old(who, f, soc));
        let regard = if fill { 50 } else if f.is_hunt() { 30 } else { threat / 4 };
        let curiosity = 10 + 15 * vague_old(f);
        [safety, food, belonging, regard, curiosity].map(|v| v.min(100) as u8)
    }

    fn tell_whom_old(sc: &Scene, who: PersonId, f: &Frame) -> Option<PersonId> {
        let close = |p: PersonId| sc.soc.minds.kin_of(who).contains(&p) || friends(who, sc.soc).contains(&p);
        let fresh = |p: PersonId| p != who && sc.here(p) && sc.soc.minds.holds(p, f).is_none();
        if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
            return Some(p);
        }
        sc.office.filter(|&p| threat_old(f) > 0 && fresh(p))
    }

    fn ask_whom_old(sc: &Scene, who: PersonId, f: &Frame) -> Option<PersonId> {
        let b = sc.soc.minds.holds(who, f)?;
        b.teller.filter(|&p| p != who && sc.here(p))
    }

    fn request_old(sc: &Scene, who: PersonId, f: &Frame, threat: u32) -> Option<Intent> {
        let Ref::Beast(b) = f.agent else { return None };
        let me = sc.sim.world().person(who);
        let mine = f.done_to() == Some(who) || sc.soc.minds.concerns(who, f) || f.spot() == Some(me.work);
        let coins = sc.soc.goods[who.index()].coins / 3;
        if threat == 0 || !mine || coins < 2 {
            return None;
        }
        let want = Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(b)).mode(Mode::Wants(Ref::Person(who)));
        if sc.posted.contains(&want) {
            return None;
        }
        Some(Intent::Request { want, reward: coins.min(15) as u16 })
    }

    pub fn options_old(sc: &Scene, who: PersonId, f: &Frame, today: u32) -> Vec<Intent> {
        let mut out = Vec::new();
        let threat = threat_old(f);
        let me = sc.sim.world().person(who);
        if let Some(to) = tell_whom_old(sc, who, f) {
            out.push(Intent::Tell { to, claim: *f });
        }
        let kin = sc.soc.minds.kin_of(who).iter().any(|&k| sc.here(k) && sc.soc.minds.holds(k, f).is_none());
        if threat > 0 && kin {
            out.push(Intent::Warn { claim: *f });
        }
        if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people_old(f) && p != me.home) {
            let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
            out.push(Intent::Avoid { place, until });
        }
        if vague_old(f) > 0 {
            if let Some(of) = ask_whom_old(sc, who, f) {
                out.push(Intent::Ask { of, claim: *f });
            }
        }
        let on_board = sc.posted.iter().any(|p| p.covers(f) || f.covers(p));
        if threat > 0 && to_people_old(f) && f.spot().is_some() && f.mode == Mode::Fact && !on_board {
            out.push(Intent::Post { claim: *f });
        }
        if let Some(r) = request_old(sc, who, f, threat) {
            out.push(r);
        }
        if let Some(to) = wish_old(f).filter(|&p| p != who && sc.here(p) && could_fill_old(who, f, sc.soc)) {
            let thing = if matches!(f.verb, Verb::Kill | Verb::Hunt) { Thing::Help } else { f.thing };
            out.push(Intent::Offer { to, thing });
        }
        out.push(Intent::Nothing);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::oracle::*;
    use super::*;
    use kernel::{PlaceId, Unit};
    use overmind::Persona;
    use world::{Role, Sheet, Skill, Temperament};

    const REFS: [Ref; 12] = [
        Ref::Unknown,
        Ref::Unspecified,
        Ref::Someone,
        Ref::SomeBeast,
        Ref::Kind(0),
        Ref::Kind(15),
        Ref::Kind(200),
        Ref::Person(PersonId(0)),
        Ref::Person(PersonId(u32::MAX / 8)),
        Ref::Beast(0),
        Ref::Beast(3),
        Ref::Town,
    ];
    const PLACES: [Where; 7] = [Where::Unknown, Where::Wild(7), Where::Outside, Where::InTown, Where::Near(PlaceId(5)), Where::At(PlaceId(4)), Where::At(PlaceId(0))];
    const TIMES: [When; 7] = [When::Unknown, When::LongAgo, When::Lately, When::About(40), When::About(61), When::Day(61), When::Day(0)];
    const THINGS: [Thing; 7] = [Thing::None, Thing::Item(1), Thing::Item(30), Thing::Coins(5), Thing::Fields, Thing::Help, Thing::Feeling(3)];

    fn modes() -> [Mode; 6] {
        [Mode::Fact, Mode::Not, Mode::Maybe, Mode::Wants(Ref::Person(PersonId(3))), Mode::Asks(Role::Agent), Mode::AsksIf]
    }

    /// The set of `know/tests/claim_diff.rs` (3S1a), copied: for each verb,
    /// every rung of every role in every mode, with the vague references.
    fn base(v: Verb) -> Frame {
        let mut f = Frame::new(v);
        if v.takes(Role::Agent) {
            f = f.agent(Ref::Beast(0));
        }
        if v.takes(Role::Patient) {
            f = f.patient(Ref::Person(PersonId(12)));
        }
        if v.takes(Role::Thing) {
            f = f.thing(Thing::Coins(5));
        }
        if v.takes(Role::Place) {
            f = f.at(Where::At(PlaceId(4)));
        }
        if v.takes(Role::Time) {
            f = f.on(When::Day(61));
        }
        f
    }

    fn frames(v: Verb) -> Vec<Frame> {
        let mut out = Vec::new();
        for start in [base(v), Frame::new(v)] {
            for r in REFS {
                if v.takes(Role::Agent) {
                    out.push(start.agent(r));
                }
                if v.takes(Role::Patient) {
                    out.push(start.patient(r));
                }
            }
            for w in PLACES {
                out.push(start.at(w));
            }
            for t in TIMES {
                out.push(start.on(t));
            }
            for t in THINGS {
                out.push(start.thing(t));
            }
        }
        let mut more = Vec::new();
        for f in &out {
            for m in modes() {
                more.push(f.mode(m));
            }
            for role in [Role::Agent, Role::Patient, Role::Thing, Role::Place, Role::Time] {
                more.push(f.mode(Mode::Asks(role)));
            }
        }
        out.extend(more);
        out.retain(|f| f.valid());
        out
    }

    fn set() -> Vec<Frame> {
        let mut v: Vec<Frame> = Verb::ALL.into_iter().flat_map(frames).collect();
        v.sort();
        v.dedup();
        v
    }

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// The town of a seed: 44 tiles to a side and 16 people, as `pin.rs` builds it.
    fn town(seed: u64) -> (Sim, Society) {
        let world = genesis::generate(&world::Params { seed, size: 44, people: 16, ..world::Params::default() });
        let sim = Sim::new(world);
        let soc = Society::from_world(sim.world(), persona(), sim.now());
        (sim, soc)
    }

    #[test]
    fn the_set_is_not_empty_and_each_claim_gives_its_frame_back() {
        let set = set();
        assert!(!set.is_empty());
        assert!(set.iter().all(|f| claim_of(f).view() == f));
    }

    #[test]
    fn threat_claim_is_threat_and_the_twins_are_the_old_frame_forms() {
        for seed in [1, 2, 3] {
            let (sim, soc) = town(seed);
            for f in set() {
                let c = claim_of(&f);
                assert_eq!(threat_claim(&c), threat_old(&f), "threat of {f:?}");
                assert_eq!(threat(&f), threat_old(&f));
                for who in (0..6u32).map(PersonId) {
                    assert_eq!(nearness_claim(who, &c, &sim, &soc), nearness_old(who, &f, &sim, &soc), "nearness of {f:?}");
                    assert_eq!(could_fill_claim(who, &c, &soc), could_fill_old(who, &f, &soc), "could_fill of {f:?}");
                    let old = press_old(who, &f, &sim, &soc);
                    assert_eq!(press_claim(who, &c, &sim, &soc), old, "press of {f:?} for {who:?}");
                    assert_eq!(press(who, &f, &sim, &soc), old);
                }
            }
        }
    }

    #[test]
    fn options_claim_is_the_old_options_in_list_and_order() {
        let set = set();
        let on_board: Vec<Frame> = set.iter().step_by(37).copied().collect();
        for seed in [1, 2, 3] {
            let (sim, soc) = town(seed);
            let none: &[Frame] = &[];
            for (posted, office) in [(none, None), (on_board.as_slice(), Some(PersonId(0)))] {
                let sc = Scene { sim: &sim, soc: &soc, office, posted };
                for f in &set {
                    let c = claim_of(f);
                    for who in (0..6u32).map(PersonId) {
                        let old = options_old(&sc, who, f, 8);
                        assert_eq!(sc.options_claim(who, &c, 8), old, "options of {f:?} for {who:?} on seed {seed}");
                        assert_eq!(sc.options(who, f, 8), old);
                    }
                }
            }
        }
    }
}
