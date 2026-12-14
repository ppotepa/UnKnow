//! The town's talk: claims with a strength that grows as more people hold and
//! repeat them, and the view of a person that a stranger starts from.

use kernel::{Hash64, PersonId, Unit};
use know::Minds;
use std::collections::BTreeMap;
use world::{Claim, Relation, Temperament};

/// A claim the town talks about, with a strength from 1 to 100.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rumour {
    pub claim: Claim,
    pub strength: u8,
}

/// The Overmind's shared store of what people say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Town {
    /// Sorted by claim; no rumour has strength 0.
    rumours: Vec<Rumour>,
}

/// Strength a claim gets for each person who holds it.
const PER_HOLDER: u32 = 12;

impl Town {
    pub fn new() -> Town {
        Town::default()
    }

    /// The town as its people's minds make it. A claim one person holds is
    /// private and not yet talk; two or more holders make a rumour.
    pub fn gather(minds: &Minds, people: usize) -> Town {
        let mut holders: BTreeMap<Claim, u32> = BTreeMap::new();
        for i in 0..people {
            for b in minds.beliefs(PersonId(i as u32)) {
                *holders.entry(b.claim).or_insert(0) += 1;
            }
        }
        let rumours = holders
            .into_iter()
            .filter(|&(_, n)| n >= 2)
            .map(|(claim, n)| Rumour { claim, strength: (n * PER_HOLDER).min(100) as u8 })
            .collect();
        Town { rumours }
    }

    /// In a fixed order: sorted by claim.
    pub fn rumours(&self) -> &[Rumour] {
        &self.rumours
    }

    /// How strongly the town talks of a claim, 0 when it does not.
    pub fn strength(&self, claim: &Claim) -> u8 {
        self.rumours.iter().find(|r| r.claim == *claim).map_or(0, |r| r.strength)
    }

    /// Moves a claim's strength, kept from 0 to 100. Returns the new strength.
    pub fn add(&mut self, claim: Claim, by: i8) -> u8 {
        let i = match self.rumours.binary_search_by(|r| r.claim.cmp(&claim)) {
            Ok(i) => i,
            Err(i) => {
                self.rumours.insert(i, Rumour { claim, strength: 0 });
                i
            }
        };
        let strength = (self.rumours[i].strength as i32 + by as i32).clamp(0, 100) as u8;
        self.rumours[i].strength = strength;
        if strength == 0 {
            self.rumours.remove(i);
        }
        strength
    }

    /// The town's view of a person, from -50 to 50: what is said of their deeds,
    /// each weighed by its gravity and how strongly it is said.
    pub fn view(&self, who: PersonId) -> i8 {
        let mut sum = 0i32;
        for r in &self.rumours {
            if let Claim::Did { who: doer, what, .. } = r.claim {
                if doer == who {
                    let sign = if what.wrong() { -1 } else { 1 };
                    sum += sign * what.gravity() as i32 * r.strength as i32 / 6;
                }
            }
        }
        sum.clamp(-50, 50) as i8
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        for r in &self.rumours {
            hash_claim(&mut h, &r.claim);
            h.u8(r.strength);
        }
        h.finish()
    }
}

/// How a person who never met someone stands toward them: the town's view,
/// believed more by a closed mind than by an open one (40% to 90% of it).
pub fn impression(view: i8, t: &Temperament) -> Relation {
    let open = t.openness.0 as i32 * 100 / Unit::ONE.0 as i32;
    let credulity = 40 + (100 - open) / 2;
    let v = view as i32 * credulity / 100;
    Relation { familiarity: 0, liking: v as i8, trust: (v * 12 / 10) as i8 }
}

pub(crate) fn hash_claim(h: &mut Hash64, c: &Claim) {
    match *c {
        Claim::Did { who, what, to, place, day } => {
            h.u8(0).u32(who.0).u8(what as u8).u32(to.map_or(u32::MAX, |p| p.0)).u32(place.0).u32(day);
        }
        Claim::Feels { who, feeling, toward } => {
            h.u8(1).u32(who.0).u8(feeling as u8).u32(toward.0);
        }
        Claim::Happened { what, place, day } => {
            h.u8(2).u8(what).u32(place.0).u32(day);
        }
        Claim::Owes { who, to } => {
            h.u8(3).u32(who.0).u32(to.0);
        }
    }
}
