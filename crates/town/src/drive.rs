//! The five drives of a person, how hard each presses now, and the person's
//! own small vector: how much each drive weighs with them and their lean
//! toward each intent.
//!
//! The vector is what a network would later learn per person; the rules
//! below only give it a start from temperament and the seed.

use kernel::{draw_below, stream, Hash64, PersonId, Unit};
use overmind::Society;
use sim::{Sim, STORES_FULL};
use world::{PlaceKind, Temperament, Tension};

use crate::intent::KINDS;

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
    let curiosity = 60u32.saturating_sub(soc.minds.beliefs(who).len() as u32).max(15);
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
/// their own need. No caller in the town yet; a test in `motive.rs` uses it. The masterplan's
/// packet 2S8 (`docs/masterplan.md`) is the shortage this drive is meant to carry.
#[allow(dead_code)]
pub fn felt_food(base: u8, hunger: u8) -> u8 {
    base.max(hunger_need(hunger))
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
