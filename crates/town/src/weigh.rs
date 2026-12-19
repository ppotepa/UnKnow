//! Weighing a frame against the drives: how much what one learnt bears on
//! safety, food, belonging, regard and curiosity, and which intents fit it.
//!
//! The code is on the claims (docs/lingua.md 13.4, step 3S4c). Each function
//! that reads a frame by its meaning has a twin `..._claim` that takes the
//! `Claim` and reads its view; the frame form converts once at its door and
//! calls the twin. The view is read, the message is not changed here.

use kernel::PersonId;
use know::claim::Claim;
use overmind::Society;
use sim::Sim;
use world::items::stock_for;
use world::{About, Attribute, Character, Feeling, Stance, PlaceKind, Who, Stuff, Moment, Site};

use crate::claims::wish_to_kill;
use crate::drive::{friends, Drive, Vector};
use crate::intent::Intent;

/// How grave a threat a frame states, 0 to 100: an attack or a killing of a
/// person 100, a beast ruining things 70, a theft 60, a fright 50, an insult
/// or a quarrel 30. A guess counts half; a denial, a wish or a question nothing.
/// `threat` of a claim: the same, read from the view.
pub fn threat_claim(c: &Claim) -> u32 {
    let f = c.gist();
    let base = match f.verb {
        "Attack" => 100,
        "Kill" if matches!(f.patient, Who::Person(_) | Who::Kind(_) | Who::Someone) => 100,
        "Ruin" => 70,
        "Steal" => 60,
        "Frighten" => 50,
        "Insult" | "Quarrel" => 30,
        _ => 0,
    };
    match f.mode {
        Stance::Fact => base,
        Stance::Maybe => base / 2,
        _ => 0,
    }
}

/// How near a frame comes to a person, 0 to 100: done to them 100, to one of
/// their own 75, at their work or home 60, at or near another place 35,
/// outside or in town 30, anywhere else 20.
/// `nearness` of a claim: the same, read from the view.
pub fn nearness_claim(who: PersonId, c: &Claim, sim: &Sim, soc: &Society) -> u32 {
    let f = c.gist();
    let me = sim.world().person(who);
    if f.done_to() == Some(who) {
        100
    } else if soc.minds.kin_of(who).iter().any(|&k| f.done_to() == Some(k)) {
        75
    } else if f.spot().is_some_and(|p| p == me.work || p == me.home) {
        60
    } else if f.spot().is_some() {
        35
    } else if matches!(f.place, Site::Outside | Site::InTown | Site::Wild(_)) {
        30
    } else {
        20
    }
}

/// How many of the roles a curious mind would want are still vague: who did
/// it, where, and when.
fn vague(c: &Claim) -> u32 {
    let f = c.gist();
    let agent = !matches!(f.agent, Who::Person(_) | Who::Beast(_) | Who::Town);
    let place = !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_));
    let time = !matches!(f.time, Moment::Day(_));
    agent as u32 + place as u32 + time as u32
}

/// True when the person could do what a wish asks for: kill a beast with a
/// strong body (Body 6 or more) or as the warden; give an item their trade stocks.
/// `could_fill` of a claim: the same, read from the view.
pub fn could_fill_claim(who: PersonId, c: &Claim, soc: &Society) -> bool {
    let want = c.gist();
    let trade = soc.trades[who.index()].as_str();
    match want.verb {
        "Kill" | "Hunt" => soc.people[who.index()].sheet.attribute(Attribute::Body) >= 6 || trade == "warden",
        "Need" | "Borrow" | "Give" => match want.thing {
            Stuff::Item(i) => stock_for(trade).iter().any(|&(it, _)| it as u8 == i),
            Stuff::Help | Stuff::Work => true,
            _ => false,
        },
        _ => false,
    }
}

/// True for a threat to people rather than to things: an attack, a killing
/// of a person, a theft, a fright, an insult, a quarrel. A beast ruining the
/// fields is the board's own news and keeps nobody from a place.
fn to_people(c: &Claim) -> bool {
    let f = c.gist();
    f.verb != "Ruin" && !f.is_hunt()
}

/// What the claim wishes for and whose wish it is, if it is a wish.
fn wish(c: &Claim) -> Option<PersonId> {
    match c.gist().mode {
        Stance::Wants(Who::Person(p)) => Some(p),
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
/// `press` of a claim: the same, read from the view.
pub fn press_claim(who: PersonId, c: &Claim, sim: &Sim, soc: &Society) -> [u8; 5] {
    let f = c.gist();
    let threat = threat_claim(c);
    let near = nearness_claim(who, c, sim, soc);
    let safety = threat * near / 100;
    let farm = f.spot().is_some_and(|p| sim.world().place(p).kind == PlaceKind::Farm);
    let mine = sim.world().person(who).work;
    let ruin = f.verb == "Ruin" && matches!(f.thing, Stuff::Fields | Stuff::Stores) && f.mode == Stance::Fact;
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

/// The most one trait moves the lean of one kind of intent, in score points.
pub const TRAIT_LEAN: i32 = 6;
/// The most one trait moves the weight of one drive, in points of 0 to 100.
pub const TRAIT_WEIGHT: i32 = 12;
/// The most one trait can change the score of any option: its lean plus the
/// weight it gives a drive (a weight point moves a term by at most one point).
#[cfg(test)]
pub const TRAIT_BOUND: i32 = TRAIT_LEAN + TRAIT_WEIGHT;

/// A trait of 0 to 100 as a signed share of `max`: -max at 0, 0 at 50, +max at 100.
fn push(t: u8, max: i32) -> i32 {
    (t.min(100) as i32 - 50) * max / 50
}

/// The vector a person weighs with: their own vector (`drive.rs`) moved by the
/// eleven traits of their character (packet 5S5), each a little and none by
/// more than `TRAIT_LEAN` on a kind or `TRAIT_WEIGHT` on a drive. A trait of 50
/// moves nothing. The claim matters only to honesty (a guess is not told as
/// fact). The effects, by trait:
///
/// - curiosity: leans to Ask and weighs the drive of curiosity;
/// - patience: leans to Nothing (waiting) and away from Post (acting at once);
/// - risk: weighs safety less and leans away from Avoid;
/// - honesty: on a guess (`Maybe`), leans away from Tell and Post;
/// - empathy: leans to Warn and Offer;
/// - ambition: leans to Post, Request and Offer (half as much) and weighs regard;
/// - loyalty: weighs belonging and leans to Warn (half as much);
/// - suspicion: leans to Avoid and to Ask (half as much), away from Tell (half);
/// - independence: leans away from Request and Ask (half), weighs regard less;
/// - gossip: leans to Tell, and to Post (half as much);
/// - need for control: leans to Post (most of it) and away from Request.
pub fn shaped(mut v: Vector, ch: &Character, c: &Claim) -> Vector {
    use crate::intent::Kind::{Ask, Avoid, Nothing, Offer, Post, Request, Tell, Warn};
    let mut lean = [0i32; crate::intent::KINDS];
    let mut weight = [0i32; 5];
    let m = TRAIT_LEAN;
    let w = TRAIT_WEIGHT;
    lean[Ask as usize] += push(ch.curiosity, m) - push(ch.independence, m / 2) + push(ch.suspicion, m / 2);
    weight[Drive::Curiosity as usize] += push(ch.curiosity, w);
    lean[Nothing as usize] += push(ch.patience, m);
    lean[Post as usize] += -push(ch.patience, m * 2 / 3) + push(ch.ambition, m * 2 / 3) + push(ch.gossip, m / 2) + push(ch.control, m * 5 / 6);
    weight[Drive::Safety as usize] -= push(ch.risk, w);
    lean[Avoid as usize] += -push(ch.risk, m) + push(ch.suspicion, m);
    if c.gist().mode == Stance::Maybe {
        lean[Tell as usize] -= push(ch.honesty, m / 2);
        lean[Post as usize] -= push(ch.honesty, m);
    }
    lean[Warn as usize] += push(ch.empathy, m) + push(ch.loyalty, m * 2 / 3);
    lean[Offer as usize] += push(ch.empathy, m) + push(ch.ambition, m * 2 / 3);
    lean[Request as usize] += push(ch.ambition, m * 2 / 3) - push(ch.independence, m) - push(ch.control, m * 2 / 3);
    weight[Drive::Regard as usize] += push(ch.ambition, w) - push(ch.independence, w / 2);
    weight[Drive::Belonging as usize] += push(ch.loyalty, w);
    lean[Tell as usize] += push(ch.gossip, m) - push(ch.suspicion, m / 2);
    for (b, d) in v.bias.iter_mut().zip(lean) {
        *b = (*b as i32 + d).clamp(-30, 30) as i8;
    }
    for (x, d) in v.weight.iter_mut().zip(weight) {
        *x = (*x as i32 + d).clamp(0, 100) as u8;
    }
    v
}

/// The rungs of the ladder of danger a safety press climbs, 0 to 100.
pub const LADDER: [u8; 6] = [0, 30, 50, 60, 70, 100];

/// True when what a claim reports is of unclear cause: a guess, or a doer nobody can name.
pub fn unclear(c: &Claim) -> bool {
    let f = c.gist();
    f.mode == Stance::Maybe || !matches!(f.agent, Who::Person(_) | Who::Beast(_) | Who::Town)
}

/// How a person with neuroticism `neuro` (0 to 100) reads the press of a claim (packet 5S6):
/// an event of unclear cause that threatens something is read one step worse on the ladder of
/// danger, in proportion to how far neuroticism is above the middle (none at 50 or less, the
/// whole step at 100). The step is at most `TRAIT_WEIGHT` points, so with the lean of
/// `nervous` no score moves by more than `TRAIT_BOUND`. Only the safety press moves.
pub fn read_worse(mut press: [u8; 5], neuro: u8, c: &Claim) -> [u8; 5] {
    let share = (neuro.min(100) as i32 - 50).max(0) * 2;
    if press[0] == 0 || share == 0 || !unclear(c) {
        return press;
    }
    let now = press[0];
    let next = LADDER.iter().copied().find(|&r| r > now).unwrap_or(100);
    let step = ((next - now) as i32).min(TRAIT_WEIGHT) * share / 100;
    press[0] = (now as i32 + step).min(100) as u8;
    press
}

/// The lean neuroticism (0 to 100) gives a vector (packet 5S6): on an unclear claim it leans to
/// Ask (to confirm, up to `TRAIT_LEAN`), and on a guess it leans to Tell (to pass on what was
/// heard, half as much). A calm person leans the other way by the same amounts.
pub fn nervous(mut v: Vector, neuro: u8, c: &Claim) -> Vector {
    use crate::intent::Kind::{Ask, Tell};
    if !unclear(c) {
        return v;
    }
    let mut add = |k: usize, d: i32| v.bias[k] = (v.bias[k] as i32 + d).clamp(-30, 30) as i8;
    add(Ask as usize, push(neuro, TRAIT_LEAN));
    if c.gist().mode == Stance::Maybe {
        add(Tell as usize, push(neuro, TRAIT_LEAN / 2));
    }
    v
}

/// What a person needs to know about the town to see what fits.
pub struct Scene<'a> {
    pub sim: &'a Sim,
    pub soc: &'a Society,
    /// The person who holds the office and speaks for the town, if anyone.
    pub office: Option<PersonId>,
    /// Frames already on the board.
    pub posted: &'a [Claim],
}

impl Scene<'_> {
    /// True for a townsperson who can be sought: someone with a body in the town.
    fn here(&self, p: PersonId) -> bool {
        p.index() < self.sim.bodies().len()
    }

    fn holds(&self, p: PersonId, c: &Claim) -> bool {
        self.soc.minds.held(p, c).is_some()
    }

    /// Whom to tell: the one it was done to when they are a friend or one's
    /// own and do not know, else for a threat the one who speaks for the town.
    fn tell_whom(&self, who: PersonId, c: &Claim) -> Option<PersonId> {
        let f = c.gist();
        let close = |p: PersonId| self.soc.minds.kin_of(who).contains(&p) || friends(who, self.soc).contains(&p);
        let fresh = |p: PersonId| p != who && self.here(p) && !self.holds(p, c);
        if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
            return Some(p);
        }
        self.office.filter(|&p| threat_claim(c) > 0 && fresh(p))
    }

    /// Whom to ask about a vague claim: whoever told it, when they are in the town.
    fn ask_whom(&self, who: PersonId, c: &Claim) -> Option<PersonId> {
        let b = self.soc.minds.held(who, c)?;
        b.teller.filter(|&p| p != who && self.here(p))
    }

    /// The intents that fit a frame for a person, `Nothing` last.
    /// `options` of a claim: the same list in the same order, read from the view.
    pub fn options_claim(&self, who: PersonId, c: &Claim, today: u32) -> Vec<Intent> {
        let f = c.gist();
        let mut out = Vec::new();
        let threat = threat_claim(c);
        let me = self.sim.world().person(who);
        if let Some(to) = self.tell_whom(who, c) {
            out.push(Intent::tell(to, c));
        }
        let kin = self.soc.minds.kin_of(who).iter().any(|&k| self.here(k) && !self.holds(k, c));
        if threat > 0 && kin {
            out.push(Intent::warn(c));
        }
        if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people(c) && p != me.home) {
            let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
            out.push(Intent::Avoid { place, until });
        }
        if vague(c) > 0 {
            if let Some(of) = self.ask_whom(who, c) {
                out.push(Intent::ask(of, c));
            }
        }
        // A posted frame covers this one, or this one it, only when both have the
        // same verb and mode (`Claim::covers` checks that first), so only those
        // posted frames are converted.
        let on_board = self.posted.iter().filter(|p| p.gist().verb == f.verb && p.gist().mode == f.mode).any(|p| p.covers(c) || c.covers(p));
        if threat > 0 && to_people(c) && f.spot().is_some() && f.mode == Stance::Fact && !on_board {
            out.push(Intent::post(c));
        }
        if let Some(r) = self.request_claim(who, c, threat) {
            out.push(r);
        }
        if let Some(to) = wish(c).filter(|&p| p != who && self.here(p) && could_fill_claim(who, c, self.soc)) {
            let thing = if matches!(f.verb, "Kill" | "Hunt") { Stuff::Help } else { f.thing };
            out.push(Intent::Offer { to, thing });
        }
        out.push(Intent::Nothing);
        out
    }

    /// A request for someone to kill the beast, when a beast threatens the
    /// person, their own or their work, and they have coins to offer: a third
    /// of their purse, 2 to 15 coins.
    fn request_claim(&self, who: PersonId, c: &Claim, threat: u32) -> Option<Intent> {
        let f = c.gist();
        let Who::Beast(b) = f.agent else { return None };
        let me = self.sim.world().person(who);
        let mine = f.done_to() == Some(who) || self.soc.minds.concerns_claim(who, c) || f.spot() == Some(me.work);
        let coins = self.soc.goods[who.index()].coins / 3;
        if threat == 0 || !mine || coins < 2 {
            return None;
        }
        let want = wish_to_kill(b, who);
        if self.posted.contains(&want) {
            return None;
        }
        Some(Intent::request(&want, coins.min(15) as u16))
    }
}

/// The frame forms as they stood before 3S4c, kept as the oracle that the
/// twins are tested against (docs/lingua.md 13.4: a function moved keeps its
/// old frame form as a test oracle until the end of its step). Test code only.
#[cfg(test)]
mod oracle {
    use know::fx::GistForms;
    use overmind::claim_of;
    use super::*;
    use world::Gist;

    pub fn threat_old(f: &Gist) -> u32 {
        let base = match f.verb {
            "Attack" => 100,
            "Kill" if matches!(f.patient, Who::Person(_) | Who::Kind(_) | Who::Someone) => 100,
            "Ruin" => 70,
            "Steal" => 60,
            "Frighten" => 50,
            "Insult" | "Quarrel" => 30,
            _ => 0,
        };
        match f.mode {
            Stance::Fact => base,
            Stance::Maybe => base / 2,
            _ => 0,
        }
    }

    pub fn nearness_old(who: PersonId, f: &Gist, sim: &Sim, soc: &Society) -> u32 {
        let me = sim.world().person(who);
        if f.done_to() == Some(who) {
            100
        } else if soc.minds.kin_of(who).iter().any(|&k| f.done_to() == Some(k)) {
            75
        } else if f.spot().is_some_and(|p| p == me.work || p == me.home) {
            60
        } else if f.spot().is_some() {
            35
        } else if matches!(f.place, Site::Outside | Site::InTown | Site::Wild(_)) {
            30
        } else {
            20
        }
    }

    fn vague_old(f: &Gist) -> u32 {
        let agent = !matches!(f.agent, Who::Person(_) | Who::Beast(_) | Who::Town);
        let place = !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_));
        let time = !matches!(f.time, Moment::Day(_));
        agent as u32 + place as u32 + time as u32
    }

    pub fn could_fill_old(who: PersonId, want: &Gist, soc: &Society) -> bool {
        let trade = soc.trades[who.index()].as_str();
        match want.verb {
            "Kill" | "Hunt" => soc.people[who.index()].sheet.attribute(Attribute::Body) >= 6 || trade == "warden",
            "Need" | "Borrow" | "Give" => match want.thing {
                Stuff::Item(i) => stock_for(trade).iter().any(|&(it, _)| it as u8 == i),
                Stuff::Help | Stuff::Work => true,
                _ => false,
            },
            _ => false,
        }
    }

    fn to_people_old(f: &Gist) -> bool {
        f.verb != "Ruin" && !f.is_hunt()
    }

    fn wish_old(f: &Gist) -> Option<PersonId> {
        match f.mode {
            Stance::Wants(Who::Person(p)) => Some(p),
            _ => None,
        }
    }

    pub fn press_old(who: PersonId, f: &Gist, sim: &Sim, soc: &Society) -> [u8; 5] {
        let threat = threat_old(f);
        let near = nearness_old(who, f, sim, soc);
        let safety = threat * near / 100;
        let farm = f.spot().is_some_and(|p| sim.world().place(p).kind == PlaceKind::Farm);
        let mine = sim.world().person(who).work;
        let ruin = f.verb == "Ruin" && matches!(f.thing, Stuff::Fields | Stuff::Stores) && f.mode == Stance::Fact;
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

    fn tell_whom_old(sc: &Scene, who: PersonId, f: &Gist) -> Option<PersonId> {
        let close = |p: PersonId| sc.soc.minds.kin_of(who).contains(&p) || friends(who, sc.soc).contains(&p);
        let fresh = |p: PersonId| p != who && sc.here(p) && sc.soc.minds.holds(p, f).is_none();
        if let Some(p) = f.done_to().filter(|&p| close(p) && fresh(p)) {
            return Some(p);
        }
        sc.office.filter(|&p| threat_old(f) > 0 && fresh(p))
    }

    fn ask_whom_old(sc: &Scene, who: PersonId, f: &Gist) -> Option<PersonId> {
        let b = sc.soc.minds.holds(who, f)?;
        b.teller.filter(|&p| p != who && sc.here(p))
    }

    fn request_old(sc: &Scene, posted: &[Gist], who: PersonId, f: &Gist, threat: u32) -> Option<Intent> {
        let Who::Beast(b) = f.agent else { return None };
        let me = sc.sim.world().person(who);
        let mine = f.done_to() == Some(who) || sc.soc.minds.concerns(who, f) || f.spot() == Some(me.work);
        let coins = sc.soc.goods[who.index()].coins / 3;
        if threat == 0 || !mine || coins < 2 {
            return None;
        }
        let want = Gist::new("Kill").agent(Who::Someone).patient(Who::Beast(b)).mode(Stance::Wants(Who::Person(who)));
        if posted.contains(&want) {
            return None;
        }
        Some(Intent::Request { want: claim_of(&want), reward: coins.min(15) as u16 })
    }

    pub fn options_old(sc: &Scene, posted: &[Gist], who: PersonId, f: &Gist, today: u32) -> Vec<Intent> {
        let mut out = Vec::new();
        let threat = threat_old(f);
        let me = sc.sim.world().person(who);
        if let Some(to) = tell_whom_old(sc, who, f) {
            out.push(Intent::Tell { to, claim: claim_of(f) });
        }
        let kin = sc.soc.minds.kin_of(who).iter().any(|&k| sc.here(k) && sc.soc.minds.holds(k, f).is_none());
        if threat > 0 && kin {
            out.push(Intent::Warn { claim: claim_of(f) });
        }
        if let Some(place) = f.spot().filter(|&p| threat >= 50 && to_people_old(f) && p != me.home) {
            let until = today + if f.done_to() == Some(who) { 4 } else { 2 };
            out.push(Intent::Avoid { place, until });
        }
        if vague_old(f) > 0 {
            if let Some(of) = ask_whom_old(sc, who, f) {
                out.push(Intent::Ask { of, claim: claim_of(f) });
            }
        }
        let on_board = posted.iter().any(|p| p.covers(f) || f.covers(p));
        if threat > 0 && to_people_old(f) && f.spot().is_some() && f.mode == Stance::Fact && !on_board {
            out.push(Intent::Post { claim: claim_of(f) });
        }
        if let Some(r) = request_old(sc, posted, who, f, threat) {
            out.push(r);
        }
        if let Some(to) = wish_old(f).filter(|&p| p != who && sc.here(p) && could_fill_old(who, f, sc.soc)) {
            let thing = if matches!(f.verb, "Kill" | "Hunt") { Stuff::Help } else { f.thing };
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
    use overmind::{claim_of, Persona};
    use world::{Gist, Facet, Sheet, Skill, Temperament};

    const REFS: [Who; 12] = [
        Who::Unknown,
        Who::Unspecified,
        Who::Someone,
        Who::SomeBeast,
        Who::Kind(0),
        Who::Kind(15),
        Who::Kind(200),
        Who::Person(PersonId(0)),
        Who::Person(PersonId(u32::MAX / 8)),
        Who::Beast(0),
        Who::Beast(3),
        Who::Town,
    ];
    const PLACES: [Site; 7] = [Site::Unknown, Site::Wild(7), Site::Outside, Site::InTown, Site::Near(PlaceId(5)), Site::At(PlaceId(4)), Site::At(PlaceId(0))];
    const TIMES: [Moment; 7] = [Moment::Unknown, Moment::LongAgo, Moment::Lately, Moment::About(40), Moment::About(61), Moment::Day(61), Moment::Day(0)];
    const THINGS: [Stuff; 7] = [Stuff::None, Stuff::Item(1), Stuff::Item(30), Stuff::Coins(5), Stuff::Fields, Stuff::Help, Stuff::Feeling(3)];

    fn modes() -> [Stance; 6] {
        [Stance::Fact, Stance::Not, Stance::Maybe, Stance::Wants(Who::Person(PersonId(3))), Stance::Asks(Facet::Agent), Stance::AsksIf]
    }

    /// The set of `know/tests/claim_diff.rs` (3S1a), copied: for each verb,
    /// every rung of every role in every mode, with the vague references.
    fn base(v: &'static str) -> Gist {
        let mut f = Gist::new(v);
        if world::takes(v, Facet::Agent) {
            f = f.agent(Who::Beast(0));
        }
        if world::takes(v, Facet::Patient) {
            f = f.patient(Who::Person(PersonId(12)));
        }
        if world::takes(v, Facet::Thing) {
            f = f.thing(Stuff::Coins(5));
        }
        if world::takes(v, Facet::Place) {
            f = f.at(Site::At(PlaceId(4)));
        }
        if world::takes(v, Facet::Time) {
            f = f.on(Moment::Day(61));
        }
        f
    }

    fn frames(v: &'static str) -> Vec<Gist> {
        let mut out = Vec::new();
        for start in [base(v), Gist::new(v)] {
            for r in REFS {
                if world::takes(v, Facet::Agent) {
                    out.push(start.agent(r));
                }
                if world::takes(v, Facet::Patient) {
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
            for role in [Facet::Agent, Facet::Patient, Facet::Thing, Facet::Place, Facet::Time] {
                more.push(f.mode(Stance::Asks(role)));
            }
        }
        out.extend(more);
        out.retain(|f| f.valid());
        out
    }

    fn set() -> Vec<Gist> {
        let mut v: Vec<Gist> = world::Gist::VERBS.into_iter().flat_map(frames).map(|g| Gist::of(&g.message()).unwrap_or(g)).collect();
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
        assert!(set.iter().all(|f| claim_of(f).gist() == f));
    }

    #[test]
    fn threat_claim_is_threat_and_the_twins_are_the_old_frame_forms() {
        for seed in [1, 2, 3] {
            let (sim, soc) = town(seed);
            for f in set() {
                let c = claim_of(&f);
                assert_eq!(threat_claim(&c), threat_old(&f), "threat of {f:?}");
                for who in (0..6u32).map(PersonId) {
                    assert_eq!(nearness_claim(who, &c, &sim, &soc), nearness_old(who, &f, &sim, &soc), "nearness of {f:?}");
                    assert_eq!(could_fill_claim(who, &c, &soc), could_fill_old(who, &f, &soc), "could_fill of {f:?}");
                    let old = press_old(who, &f, &sim, &soc);
                    assert_eq!(press_claim(who, &c, &sim, &soc), old, "press of {f:?} for {who:?}");
                }
            }
        }
    }

    #[test]
    fn options_claim_is_the_old_options_in_list_and_order() {
        let set = set();
        let on_board: Vec<Gist> = set.iter().step_by(37).copied().collect();
        let on_board_claims: Vec<Claim> = on_board.iter().map(claim_of).collect();
        for seed in [1, 2, 3] {
            let (sim, soc) = town(seed);
            let none: &[Gist] = &[];
            let no_claims: &[Claim] = &[];
            for (posted, claims, office) in [(none, no_claims, None), (on_board.as_slice(), on_board_claims.as_slice(), Some(PersonId(0)))] {
                let sc = Scene { sim: &sim, soc: &soc, office, posted: claims };
                for f in &set {
                    let c = claim_of(f);
                    for who in (0..6u32).map(PersonId) {
                        let old = options_old(&sc, posted, who, f, 8);
                        assert_eq!(sc.options_claim(who, &c, 8), old, "options of {f:?} for {who:?} on seed {seed}");
                    }
                }
            }
        }
    }
}

/// Packet 5S5: the eleven traits shape the vector a person weighs with.
#[cfg(test)]
mod character_tests {
    use super::*;
    use crate::intent::{Intent, Kind, Rules, Weighing, Will, KINDS};
    use kernel::PlaceId;
    use world::Gist;

    fn claim(maybe: bool) -> Claim {
        let g = Gist::new("Attack").agent(Who::Person(PersonId(9))).patient(Who::Person(PersonId(2))).at(Site::At(PlaceId(3)));
        Claim::from_gist(&if maybe { g.mode(Stance::Maybe) } else { g })
    }

    /// One situation with every kind of intent open.
    fn weighing(c: &Claim, press: [u8; 5], pressure: u8, roll: u64, v: Vector) -> Weighing {
        let options = vec![
            Intent::tell(PersonId(2), c),
            Intent::warn(c),
            Intent::Avoid { place: PlaceId(3), until: 5 },
            Intent::ask(PersonId(4), c),
            Intent::post(c),
            Intent::request(c, 5),
            Intent::Offer { to: PersonId(2), thing: Stuff::Help },
            Intent::Nothing,
        ];
        Weighing { who: PersonId(1), claim: c.clone(), press, pressure: [pressure; 5], vector: v, options, own: false, roll }
    }

    fn flat() -> Vector {
        Vector { weight: [50; 5], bias: [0; KINDS] }
    }

    /// The character with one trait (by index in `NAMES`) set and the rest in the middle.
    fn with(k: usize, value: u8) -> Character {
        let mut v = [50u8; 11];
        v[k] = value;
        Character::from_values(v)
    }

    const SITUATIONS: [[u8; 5]; 5] = [[60, 0, 40, 40, 40], [30, 0, 0, 30, 70], [90, 20, 60, 50, 20], [10, 10, 10, 10, 10], [50, 50, 0, 70, 0]];

    fn top(w: &Weighing) -> Kind {
        Rules.choose(w)[0].intent.kind()
    }

    #[test]
    fn a_middle_character_changes_nothing() {
        for maybe in [false, true] {
            let c = claim(maybe);
            let v = Vector { weight: [10, 20, 30, 40, 99], bias: [-10, -5, 0, 1, 5, 7, 10, 3] };
            assert_eq!(shaped(v, &Character::MID, &c), v);
        }
    }

    #[test]
    fn two_people_in_the_same_situation_choose_differently_by_each_trait() {
        for (k, name) in world::character::NAMES.iter().enumerate() {
            let mut differ = 0;
            for maybe in [false, true] {
                let c = claim(maybe);
                for press in SITUATIONS {
                    for pressure in [0u8, 50, 100] {
                        for roll in 0..60u64 {
                            let low = weighing(&c, press, pressure, roll * 0x9E37_79B9, shaped(flat(), &with(k, 0), &c));
                            let high = Weighing { vector: shaped(flat(), &with(k, 100), &c), ..low.clone() };
                            if top(&low) != top(&high) {
                                differ += 1;
                            }
                        }
                    }
                }
            }
            assert!(differ > 0, "{name} never changes what is chosen");
        }
    }

    /// (trait index, kind, sign): the kind scores higher with the trait high when the sign is
    /// positive and lower when negative, in the situation `c` of the test.
    #[test]
    fn each_trait_leans_the_documented_way() {
        use Kind::*;
        let table: [(usize, Kind, i32, bool); 14] = [
            (0, Ask, 1, false), (1, Nothing, 1, false), (1, Post, -1, false), (2, Avoid, -1, false), (3, Post, -1, true), (3, Tell, -1, true),
            (4, Warn, 1, false), (4, Offer, 1, false), (5, Post, 1, false), (6, Warn, 1, false), (7, Avoid, 1, false), (8, Request, -1, false), (9, Tell, 1, false), (10, Post, 1, false),
        ];
        for (k, kind, sign, maybe) in table {
            let c = claim(maybe);
            let w = weighing(&c, [60, 0, 40, 40, 40], 50, 0, flat());
            let at = |value: u8| {
                let v = shaped(flat(), &with(k, value), &c);
                let w = Weighing { vector: v, ..w.clone() };
                let i = w.options.iter().position(|o| o.kind() == kind).unwrap();
                Rules::score(&w, &w.options[i], i).0 as i32
            };
            assert!((at(100) - at(0)) * sign > 0, "{} should move {kind:?} by sign {sign}", world::character::NAMES[k]);
        }
    }

    #[test]
    fn no_trait_moves_any_score_by_more_than_its_bound() {
        for k in 0..11 {
            for maybe in [false, true] {
                let c = claim(maybe);
                for press in SITUATIONS {
                    for pressure in [0u8, 100] {
                        let w = weighing(&c, press, pressure, 3, flat());
                        for value in [0u8, 25, 75, 100] {
                            let w2 = Weighing { vector: shaped(flat(), &with(k, value), &c), ..w.clone() };
                            for (i, o) in w.options.iter().enumerate() {
                                let d = (Rules::score(&w, o, i).0 as i32 - Rules::score(&w2, o, i).0 as i32).abs();
                                assert!(d <= TRAIT_BOUND, "{} at {value} moved {:?} by {d}", world::character::NAMES[k], o.kind());
                            }
                        }
                    }
                }
            }
        }
    }

    /// A boar seen near the town by someone unnamed: unclear cause, a fright.
    fn boar() -> Claim {
        Claim::from_gist(&Gist::new("Frighten").agent(Who::Someone).patient(Who::Kind(0)).at(Site::InTown))
    }

    fn at_neuro(n: u8, c: &Claim, press: [u8; 5], pressure: u8, roll: u64) -> Weighing {
        weighing(c, read_worse(press, n, c), pressure, roll, nervous(flat(), n, c))
    }

    #[test]
    fn a_middle_neuroticism_changes_nothing() {
        for c in [boar(), claim(true), claim(false)] {
            assert_eq!(read_worse([60, 0, 40, 40, 40], 50, &c), [60, 0, 40, 40, 40]);
            assert_eq!(nervous(flat(), 50, &c), flat());
        }
    }

    #[test]
    fn only_an_unclear_threat_is_read_worse_and_by_one_step() {
        let c = boar();
        assert!(unclear(&c) && !unclear(&claim(false)) && unclear(&claim(true)));
        assert_eq!(read_worse([60, 0, 0, 0, 0], 100, &claim(false)), [60, 0, 0, 0, 0]);
        let mut last = 0;
        for n in 0..=100u8 {
            let p = read_worse([40, 9, 9, 9, 9], n, &c);
            assert!(p[0] >= last && p[0] <= 52 && p[1..] == [9, 9, 9, 9], "n {n}: {p:?}");
            last = p[0];
        }
        assert_eq!(read_worse([40, 0, 0, 0, 0], 100, &c)[0], 50);
        assert_eq!(read_worse([0, 5, 0, 0, 0], 100, &c)[0], 0, "no danger is not invented");
    }

    #[test]
    fn a_nervous_person_leans_to_ask_and_pass_on_what_was_heard() {
        let (calm, tense) = (nervous(flat(), 0, &claim(true)), nervous(flat(), 100, &claim(true)));
        assert!(tense.bias[Kind::Ask as usize] > calm.bias[Kind::Ask as usize]);
        assert!(tense.bias[Kind::Tell as usize] > calm.bias[Kind::Tell as usize]);
        assert_eq!(nervous(flat(), 100, &claim(false)), flat());
    }

    #[test]
    fn neuroticism_moves_no_score_by_more_than_the_bound() {
        for c in [boar(), claim(true), claim(false)] {
            for press in SITUATIONS {
                for pressure in [0u8, 100] {
                    let w = weighing(&c, press, pressure, 3, flat());
                    for n in [0u8, 25, 75, 100] {
                        let w2 = at_neuro(n, &c, press, pressure, 3);
                        for (i, o) in w.options.iter().enumerate() {
                            let d = (Rules::score(&w, o, i).0 as i32 - Rules::score(&w2, o, i).0 as i32).abs();
                            assert!(d <= TRAIT_BOUND, "neuroticism {n} moved {:?} by {d}", o.kind());
                        }
                    }
                }
            }
        }
    }

    /// The boar of the brief: five people from calm to anxious, one situation, five reactions.
    #[test]
    fn the_boar_brings_five_reactions_by_neuroticism() {
        let c = boar();
        let mut seen = Vec::new();
        let mut asks = Vec::new();
        for n in [0u8, 25, 50, 75, 100] {
            let w = at_neuro(n, &c, [40, 0, 0, 10, 40], 50, 7);
            let mut r = Rules;
            let ch = r.choose(&w);
            let ask = w.options.iter().enumerate().find(|(_, o)| o.kind() == Kind::Ask).map(|(i, o)| Rules::score(&w, o, i).0).unwrap();
            asks.push(ask);
            seen.push((w.press[0], ch.iter().map(|x| (x.intent.kind(), x.score)).collect::<Vec<_>>()));
        }
        assert!(seen.windows(2).all(|p| p[0].0 <= p[1].0), "the safety press grows with neuroticism");
        assert!(asks.windows(2).all(|p| p[0] <= p[1]) && asks[0] < asks[4]);
        assert!(asks.windows(2).all(|p| p[0] < p[1]), "each of the five asks a little more: {asks:?}");
        assert_eq!(seen[0].1[0].0, Kind::Avoid, "the calm one keeps away: {seen:?}");
        assert_eq!(seen[4].1[0].0, Kind::Ask, "the anxious one first seeks confirmation: {seen:?}");
    }
}
