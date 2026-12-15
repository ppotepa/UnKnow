//! The town's talk: frames with a strength that grows as more people hold and
//! repeat them, and the view of a person that a stranger starts from.

use kernel::{Hash64, PersonId, Unit};
use know::claim::Claim;
use know::Minds;
use std::collections::BTreeMap;
use world::{About, Frame, Relation, Temperament};

/// A claim the town talks about, with a strength from 1 to 100.
#[derive(Clone, PartialEq, Eq, Debug)]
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
            for b in minds.held_of(PersonId(i as u32)) {
                *holders.entry(b.claim.clone()).or_insert(0) += 1;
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
    pub fn strength_of(&self, claim: &Claim) -> u8 {
        self.rumours.iter().find(|r| r.claim == *claim).map_or(0, |r| r.strength)
    }

    /// `strength_of` for a frame (a door for callers that still hold one).
    pub fn strength(&self, claim: &Frame) -> u8 {
        self.strength_of(&Claim::from_frame(claim))
    }

    /// `add_claim` for a frame (a door for callers that still hold one).
    pub fn add(&mut self, claim: Frame, by: i8) -> u8 {
        self.add_claim(&Claim::from_frame(&claim), by)
    }

    /// Moves a claim's strength, kept from 0 to 100. Returns the new strength.
    pub fn add_claim(&mut self, claim: &Claim, by: i8) -> u8 {
        let i = match self.rumours.binary_search_by(|r| r.claim.cmp(claim)) {
            Ok(i) => i,
            Err(i) => {
                self.rumours.insert(i, Rumour { claim: claim.clone(), strength: 0 });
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
            let c = r.claim.view();
            if c.is_deed() && c.doer() == Some(who) {
                let sign = if c.wrong() { -1 } else { 1 };
                sum += sign * c.gravity() as i32 * r.strength as i32 / 6;
            }
        }
        sum.clamp(-50, 50) as i8
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        for r in &self.rumours {
            r.claim.view().hash_into(&mut h);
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

#[cfg(test)]
mod twin_tests {
    use super::*;
    use kernel::draw_below;
    use world::{Frame, Ref, Verb, When};

    #[test]
    fn the_claim_twins_keep_the_frame_order() {
        let frame = |i: u32| Frame::new(Verb::Kill).agent(Ref::Person(PersonId(i % 5))).patient(Ref::Person(PersonId(i / 7 % 6))).on(When::Day(i % 9));
        let (mut a, mut b) = (Town::new(), Town::new());
        for n in 0..400u64 {
            let f = frame(draw_below(1, kernel::stream::TALK, 9, 0, n, 60));
            let by = draw_below(1, kernel::stream::TALK, 9, 1, n, 41) as i8 - 20;
            assert_eq!(a.add(f, by), b.add_claim(&Claim::from_frame(&f), by));
            assert_eq!(a.strength(&f), b.strength_of(&Claim::from_frame(&f)));
        }
        assert_eq!(a, b);
        assert!(a.rumours().windows(2).all(|w| w[0].claim.view() < w[1].claim.view()));
    }
}
