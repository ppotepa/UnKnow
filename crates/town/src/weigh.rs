//! Weighing a frame against the drives: how much what one learnt bears on
//! safety, food, belonging, regard and curiosity, and which intents fit it.

use kernel::PersonId;
use overmind::Society;
use sim::Sim;
use world::items::stock_for;
use world::{About, Attribute, Feeling, Frame, Mode, PlaceKind, Ref, Thing, Verb, When, Where};

use crate::drive::friends;
use crate::intent::Intent;

/// How grave a threat a frame states, 0 to 100: an attack or a killing of a
/// person 100, a beast ruining things 70, a theft 60, a fright 50, an insult
/// or a quarrel 30. A guess counts half; a denial, a wish or a question nothing.
pub fn threat(f: &Frame) -> u32 {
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
fn vague(f: &Frame) -> u32 {
    let agent = !matches!(f.agent, Ref::Person(_) | Ref::Beast(_) | Ref::Town);
    let place = !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_));
    let time = !matches!(f.time, When::Day(_));
    agent as u32 + place as u32 + time as u32
}

/// True when the person could do what a wish asks for: kill a beast with a
/// strong body (Body 6 or more) or as the warden; give an item their trade stocks.
pub fn could_fill(who: PersonId, want: &Frame, soc: &Society) -> bool {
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
fn to_people(f: &Frame) -> bool {
    f.verb != Verb::Ruin && !f.is_hunt()
}

/// What the frame wishes for and whose wish it is, if it is a wish.
fn wish(f: &Frame) -> Option<PersonId> {
    match f.mode {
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
    let threat = threat(f);
    let near = nearness(who, f, sim, soc);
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
    let fill = wish(f).is_some_and(|p| p != who && could_fill(who, f, soc));
    let regard = if fill { 50 } else if f.is_hunt() { 30 } else { threat / 4 };
    let curiosity = 10 + 15 * vague(f);
    [safety, food, belonging, regard, curiosity].map(|v| v.min(100) as u8)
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

    fn holds(&self, p: PersonId, f: &Frame) -> bool {
        self.soc.minds.holds(p, f).is_some()
    }

    /// Whom to tell: the one it was done to when they are a friend or one's
    /// own and do not know, else for a threat the one who speaks for the town.
    fn tell_whom(&self, who: PersonId, f: &Frame) -> Option<PersonId> {
        let close = |p: PersonId| self.soc.minds.kin_of(who).contains(&p) || friends(who, self.soc).contains(&p);
        let fresh = |p: PersonId| p != who && self.here(p) && !self.holds(p, f);
        if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
            return Some(p);
        }
        self.office.filter(|&p| threat(f) > 0 && fresh(p))
    }

    /// Whom to ask about a vague frame: whoever told it, when they are in the town.
    fn ask_whom(&self, who: PersonId, f: &Frame) -> Option<PersonId> {
        let b = self.soc.minds.holds(who, f)?;
        b.teller.filter(|&p| p != who && self.here(p))
    }

    /// The intents that fit a frame for a person, `Nothing` last.
    pub fn options(&self, who: PersonId, f: &Frame, today: u32) -> Vec<Intent> {
        let mut out = Vec::new();
        let threat = threat(f);
        let me = self.sim.world().person(who);
        if let Some(to) = self.tell_whom(who, f) {
            out.push(Intent::Tell { to, claim: *f });
        }
        let kin = self.soc.minds.kin_of(who).iter().any(|&k| self.here(k) && !self.holds(k, f));
        if threat > 0 && kin {
            out.push(Intent::Warn { claim: *f });
        }
        if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people(f) && p != me.home) {
            let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
            out.push(Intent::Avoid { place, until });
        }
        if vague(f) > 0 {
            if let Some(of) = self.ask_whom(who, f) {
                out.push(Intent::Ask { of, claim: *f });
            }
        }
        let on_board = self.posted.iter().any(|p| p.covers(f) || f.covers(p));
        if threat > 0 && to_people(f) && f.spot().is_some() && f.mode == Mode::Fact && !on_board {
            out.push(Intent::Post { claim: *f });
        }
        if let Some(r) = self.request(who, f, threat) {
            out.push(r);
        }
        if let Some(to) = wish(f).filter(|&p| p != who && self.here(p) && could_fill(who, f, self.soc)) {
            let thing = if matches!(f.verb, Verb::Kill | Verb::Hunt) { Thing::Help } else { f.thing };
            out.push(Intent::Offer { to, thing });
        }
        out.push(Intent::Nothing);
        out
    }

    /// A request for someone to kill the beast, when a beast threatens the
    /// person, their own or their work, and they have coins to offer: a third
    /// of their purse, 2 to 15 coins.
    fn request(&self, who: PersonId, f: &Frame, threat: u32) -> Option<Intent> {
        let Ref::Beast(b) = f.agent else { return None };
        let me = self.sim.world().person(who);
        let mine = f.done_to() == Some(who) || self.soc.minds.concerns(who, f) || f.spot() == Some(me.work);
        let coins = self.soc.goods[who.index()].coins / 3;
        if threat == 0 || !mine || coins < 2 {
            return None;
        }
        let want = Frame::new(Verb::Kill).agent(Ref::Someone).patient(Ref::Beast(b)).mode(Mode::Wants(Ref::Person(who)));
        if self.posted.contains(&want) {
            return None;
        }
        Some(Intent::Request { want, reward: coins.min(15) as u16 })
    }
}

