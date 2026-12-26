//! The five drives of a person, how hard each presses now, and the person's
//! own small vector: how much each drive weighs with them and their lean
//! toward each intent.
//!
//! The vector is what a network would later learn per person; the rules
//! below only give it a start from temperament and the seed.

use kernel::{draw_below, stream, GameTime, Hash64, PersonId, Unit};
use overmind::Society;
use sim::{Sim, STORES_FULL};
use kernel::Season;
use world::{Activity, PlaceKind, Temperament, Tension};

use crate::intent::{Kind, KINDS};

/// Separates the draws of the vector from every other use of the talk stream.
const VECTOR: u64 = 0x5645_4354;

/// What a person wants for themselves.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Drive {
    /// Not to be hurt, nor their own.
    Safety,
    /// Enough to eat: the stores and the fields.
    Food,
    /// Being one of their people: kin and friends.
    Belonging,
    /// Being thought well of by the town.
    Regard,
    /// Knowing what goes on.
    Curiosity,
}

impl Drive {
    pub const ALL: [Drive; 5] = [Drive::Safety, Drive::Food, Drive::Belonging, Drive::Regard, Drive::Curiosity];

    /// The word in an `INTEND` line.
    pub fn word(self) -> &'static str {
        ["safety", "food", "belonging", "regard", "curiosity"][self as usize]
    }
}

/// A person's own small vector: the weight of each drive (0 to 100) and a
/// lean toward each kind of intent (-10 to 10), in the order of `Kind::ALL`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Vector {
    pub weight: [u8; 5],
    pub bias: [i8; KINDS],
}

/// A share of a unit in whole percent.
fn pc(u: Unit) -> u32 {
    u.0 as u32 * 100 / 65535
}

impl Vector {
    /// The start of a person's vector, from temperament and the seed:
    /// safety from neuroticism, food from discipline, belonging from warmth
    /// and sociability, regard from sociability, curiosity from openness,
    /// each with up to 20 points drawn; a lean of -10 to 10 drawn per intent.
    pub fn of(t: &Temperament, seed: u64, who: PersonId) -> Vector {
        let d = |k: u64, n: u32| draw_below(seed, stream::TALK, who.0 as u64, VECTOR, k, n);
        let w = |base: u32, k: u64| (base + d(k, 21)).min(100) as u8;
        let weight = [
            w(25 + pc(t.neuroticism) * 45 / 100, 0),
            w(25 + pc(t.discipline) * 35 / 100, 1),
            w(15 + pc(t.warmth) * 30 / 100 + pc(t.sociability) * 20 / 100, 2),
            w(20 + pc(t.sociability) * 35 / 100, 3),
            w(15 + pc(t.openness) * 55 / 100, 4),
        ];
        let mut bias = [0i8; KINDS];
        for (k, b) in bias.iter_mut().enumerate() {
            *b = d(10 + k as u64, 21) as i8 - 10;
        }
        Vector { weight, bias }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.bytes(&self.weight);
        for b in self.bias {
            h.u8(b as u8);
        }
    }
}

/// How hard each drive presses on a person now, 0 to 100, from their own
/// state and the town's:
///
/// - safety: two thirds of their anxiety, half of the health they lack, and 5
///   for each step of the town's trouble;
/// - food: how far the stores are below full (two thirds of the shortfall in
///   percent), and 15 more for a farm hand while the boar is about;
/// - belonging: 60 less 8 for each friend (liking and familiarity both at
///   least 20), never under 10;
/// - regard: 70 less six tenths of their standing, never under 10;
/// - curiosity: 60 less one for each belief held, never under 15.
pub fn pressure(who: PersonId, sim: &Sim, soc: &Society) -> [u8; 5] {
    let t = sim.tension(who);
    let health = soc.health[who.index()] as u32;
    let sev = sim.trouble().map_or(0, |t| t.severity as u32);
    let safety = pc(t.anxiety) * 2 / 3 + (100 - health.min(100)) / 2 + 5 * sev;
    let short = STORES_FULL.saturating_sub(sim.stores()) as u32 * 100 / STORES_FULL as u32;
    let farm = sim.world().place(sim.world().person(who).work).kind == PlaceKind::Farm;
    let food = short * 2 / 3 + if farm && sev > 0 { 15 } else { 0 };
    let friends = friends(who, soc).len() as u32;
    let belonging = 60u32.saturating_sub(8 * friends).max(10);
    let regard = 70u32.saturating_sub(soc.standing_of(who) as u32 * 6 / 10).max(10);
    let curiosity = 60u32.saturating_sub(soc.minds.held_of(who).len() as u32).max(15);
    [safety, food, belonging, regard, curiosity].map(|v| v.min(100) as u8)
}

/// The people a person counts as friends: liking and familiarity both at least 20, by id.
pub fn friends(who: PersonId, soc: &Society) -> Vec<PersonId> {
    (0..soc.people.len() as u32)
        .map(PersonId)
        .filter(|&o| o != who)
        .filter(|&o| {
            let r = soc.minds.relation(who, o);
            r.liking >= 20 && r.familiarity >= 20
        })
        .collect()
}

/// Hunger (0 to 100, `Living::hunger`) from which a person counts as hungry: a meal was due and
/// missed for more than a day (packet 2S8).
pub const HUNGRY: u8 = 60;

/// How hard an empty stomach presses as a need, 0 to 100: nothing while a person is fed (under 25),
/// then the rest of the scale. `pressure` reads the town's stores, which do not know who ate; this
/// is the person's own side of the same drive.
pub fn hunger_need(hunger: u8) -> u8 {
    (u32::from(hunger.saturating_sub(25)) * 100 / 75) as u8
}

/// The food drive of a person who knows their own hunger: the larger of the stores' pressure and
/// their own need. `Needs::press` puts it into every weighing.
pub fn felt_food(base: u8, hunger: u8) -> u8 {
    base.max(hunger_need(hunger))
}

/// The eight needs of a person (`docs/overmind.md`, section 6): the five drives and three more, each
/// a level of 0 to 100 that presses harder the higher it stands.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Need {
    /// An empty stomach: the larger of the stores' pressure and the person's own hunger.
    Food,
    /// Tiredness: kept, rises while awake, falls in sleep.
    Rest,
    /// Cold: kept, rises outdoors in the cold seasons, falls indoors.
    Warmth,
    /// Not to be hurt (the drive), with the cold added.
    Safety,
    Belonging,
    Regard,
    Curiosity,
    /// Poverty: falls with every coin held, to nothing at twenty.
    Wealth,
}

impl Need {
    pub const ALL: [Need; 8] = [Need::Food, Need::Rest, Need::Warmth, Need::Safety, Need::Belonging, Need::Regard, Need::Curiosity, Need::Wealth];

    /// The word of the need in plain English.
    pub fn word(self) -> &'static str {
        ["food", "rest", "warmth", "safety", "belonging", "regard", "curiosity", "wealth"][self as usize]
    }
}

/// Level from which a need is felt as pressing: it then changes what a person weighs and says.
pub const PRESSING: u8 = 60;
/// A level is kept in hundredths of a point (0 to 10 000), so that an hourly rate below a point is exact.
const FULL: u16 = 10_000;
/// Tiredness gained each awake hour, and lost each hour asleep (hundredths of a point): 16 awake hours
/// from a rested start end near 65, 8 hours asleep take 80 off.
pub const REST_RISE: u16 = 400;
pub const REST_FALL: u16 = 1000;
/// Cold gained each hour outdoors by season (spring, summer, autumn, winter), and lost each hour indoors.
pub const COLD_RISE: [u16; 4] = [100, 0, 200, 500];
pub const COLD_FALL: u16 = 600;
/// Tiredness a person starts with, and the coins that leave none of the need of wealth.
const REST_START: u16 = 2000;
const COINS_ENOUGH: u32 = 20;

/// The kept levels of the two needs that build up over hours: tiredness and cold. The others are read
/// from the person's state when asked (`Needs::levels`). Stepped once each game hour by `step`.
#[derive(Clone, Debug)]
pub struct Needs {
    rest: Vec<u16>,
    cold: Vec<u16>,
    next: GameTime,
}

impl Needs {
    /// The levels of `n` people at `now`; the first step is at the next whole hour.
    pub fn new(n: usize, now: GameTime) -> Needs {
        Needs { rest: vec![REST_START; n], cold: vec![0; n], next: GameTime(now.0 / GameTime::HOUR * GameTime::HOUR + GameTime::HOUR) }
    }

    /// Lets every whole hour that has come pass: a person asleep rests, one awake tires; one outdoors
    /// chills at the rate of the season, one inside warms.
    pub fn step(&mut self, sim: &Sim) {
        let now = sim.now();
        if now < self.next {
            return;
        }
        let hours = (1 + now.since(self.next) / GameTime::HOUR).min(24) as u16;
        self.next = self.next.plus(u64::from(hours) * GameTime::HOUR);
        let season = match now.season() {
            Season::Spring => 0,
            Season::Summer => 1,
            Season::Autumn => 2,
            Season::Winter => 3,
        };
        for (i, b) in sim.bodies().iter().enumerate().take(self.rest.len()) {
            let r = &mut self.rest[i];
            *r = if b.activity == Activity::Sleep { r.saturating_sub(REST_FALL * hours) } else { (*r + REST_RISE * hours).min(FULL) };
            let c = &mut self.cold[i];
            *c = if b.inside().is_some() { c.saturating_sub(COLD_FALL * hours) } else { (*c + COLD_RISE[season] * hours).min(FULL) };
        }
    }

    /// Tiredness of a person, 0 to 100.
    pub fn rest(&self, who: PersonId) -> u8 {
        self.rest_sample(who).unwrap_or(0)
    }

    /// The respondent must distinguish a missing sample from a measured zero.
    pub(crate) fn rest_sample(&self, who: PersonId) -> Option<u8> {
        self.rest.get(who.index()).map(|&v| (v / 100) as u8)
    }

    /// Cold of a person, 0 to 100.
    pub fn cold(&self, who: PersonId) -> u8 {
        self.cold.get(who.index()).map_or(0, |&v| (v / 100) as u8)
    }

    /// The eight levels of a person in the order of `Need::ALL`, from the five drive pressures
    /// (`pressure`), their hunger and their coins. The cold adds to safety, as the stores' shortage does to food.
    pub fn levels(&self, who: PersonId, base: [u8; 5], hunger: u8, coins: u32) -> [u8; 8] {
        let cold = self.cold(who);
        let safety = (u32::from(base[Drive::Safety as usize]) + u32::from(cold) / 4).min(100) as u8;
        [felt_food(base[Drive::Food as usize], hunger), self.rest(who), cold, safety, base[2], base[3], base[4], wealth_need(coins)]
    }

    /// Lets the needs enter a weighing, as hunger does the food drive: the food drive carries the
    /// person's own hunger, cold adds to safety; and from `PRESSING` on a tired person leans toward
    /// doing nothing (20 to 40 points), a poor one toward asking for coin and away from giving.
    pub fn press(&self, who: PersonId, pressure: &mut [u8; 5], vector: &mut Vector, hunger: u8, coins: u32) {
        let lv = self.levels(who, *pressure, hunger, coins);
        pressure[Drive::Food as usize] = lv[Need::Food as usize];
        pressure[Drive::Safety as usize] = lv[Need::Safety as usize];
        let lean = |v: &mut Vector, k: Kind, by: i32| v.bias[k as usize] = (i32::from(v.bias[k as usize]) + by).clamp(-100, 100) as i8;
        let rest = lv[Need::Rest as usize];
        if rest >= PRESSING {
            lean(vector, Kind::Nothing, 20 + i32::from(rest - PRESSING) / 2);
        }
        if lv[Need::Wealth as usize] >= PRESSING {
            lean(vector, Kind::Request, 6);
            lean(vector, Kind::Offer, -6);
        }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u8(0x4E).u64(self.next.0).u32(self.rest.len() as u32);
        for (r, c) in self.rest.iter().zip(&self.cold) {
            h.u16(*r).u16(*c);
        }
    }

    #[cfg(test)]
    pub(crate) fn set(&mut self, who: PersonId, rest: u16, cold: u16) {
        self.rest[who.index()] = rest;
        self.cold[who.index()] = cold;
    }
}

impl Need {
    /// The need in plain words for the self page: the state when it is below `PRESSING`, and the
    /// pressing one from there on.
    pub fn plain(self, level: u8) -> &'static str {
        let (ease, press) = [
            ("fed", "hungry"),
            ("rested", "tired"),
            ("warm", "cold"),
            ("safe", "afraid"),
            ("among friends", "lonely"),
            ("well thought of", "overlooked"),
            ("up to date", "hungry for news"),
            ("comfortable in coins", "short of coins"),
        ][self as usize];
        if level >= PRESSING { press } else { ease }
    }
}

/// The eight levels of a person who is not in the town's kept state (the player): food from the
/// hunger given, rest from the hour (four points for each hour since six, from 20), warmth as warm,
/// safety from the anxiety (in percent) and the health, belonging, regard and curiosity as `pressure`
/// reads them from the number of friends, the standing and the beliefs held, wealth from the coins.
pub fn visitor_levels(hour: u32, hunger: u8, anxiety: u32, health: u8, friends: u32, standing: u8, beliefs: u32, coins: u32) -> [u8; 8] {
    let safety = anxiety * 2 / 3 + (100 - u32::from(health.min(100))) / 2;
    let belonging = 60u32.saturating_sub(8 * friends).max(10);
    let regard = 70u32.saturating_sub(u32::from(standing) * 6 / 10).max(10);
    let curiosity = 60u32.saturating_sub(beliefs).max(15);
    let rest = ((hour + 18) % 24 * 4 + 20).min(100);
    [hunger_need(hunger), rest as u8, 0, safety.min(100) as u8, belonging as u8, regard as u8, curiosity as u8, wealth_need(coins)]
}

/// A line for the self page: "you are fed, rested, ... and comfortable in coins."
pub fn needs_line(levels: [u8; 8]) -> String {
    let words: Vec<&str> = Need::ALL.iter().map(|&n| n.plain(levels[n as usize])).collect();
    format!("you are {}, and {}", words[..7].join(", "), words[7])
}

/// How hard poverty presses, 0 to 100: five for each coin short of twenty.
pub fn wealth_need(coins: u32) -> u8 {
    (COINS_ENOUGH.saturating_sub(coins) * 5) as u8
}

/// A person's tension after one day of a shortage felt (packet 2S8): a hungry person grows irritable
/// and anxious, the more so the hungrier (up to 5 and 3 points of 100 a day); one whose work lacks a
/// good it needs grows anxious by 2 points. A person who is neither is left as they are. The tension
/// then decays on its own, so a shortage that ends is forgotten.
pub fn shortage_tension(t: Tension, hunger: u8, lacking: bool) -> Tension {
    let need = u32::from(hunger_need(hunger)) * u32::from(hunger >= HUNGRY);
    let add = |u: kernel::Unit, points: u32| kernel::Unit((u32::from(u.0) + points * 65535 / 100).min(65535) as u16);
    Tension {
        anxiety: add(t.anxiety, need * 3 / 100 + if lacking { 2 } else { 0 }),
        irritability: add(t.irritability, need * 5 / 100),
        suspicion: t.suspicion,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn felt_food_is_the_larger_of_the_stores_and_the_own_hunger() {
        assert_eq!(felt_food(10, 25), 10, "fed: the stores' pressure stands");
        assert_eq!(felt_food(10, 80), hunger_need(80));
        assert_eq!(hunger_need(80), 73);
        assert_eq!(felt_food(90, 80), 90, "the stores' pressure, when it is the larger");
    }
}
