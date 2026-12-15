//! Cultural variants (docs/organic-speech-implementation.md, packet K1, wave O10).
//!
//! A variant is a way of saying or doing something: a greeting form, a word for a thing, a
//! price custom, a saying. Each person holds sparse, bounded preferences (fixed point).
//! Variants pass between residents only through speech the listener understood, are
//! strengthened by coordination that worked and weakened by coordination that failed, and a
//! traveller carries the preferences of its origin, not of the town it arrives in.
//! Organic speech only: `Variants::off()` is inert and writes nothing into the hash.

use kernel::hash::Hash64;
use kernel::{draw, stream, PersonId};

/// What a variant is a variant of.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Domain {
    Greeting,
    ItemWord,
    PriceCustom,
    Saying,
}

pub const DOMAINS: [Domain; 4] = [Domain::Greeting, Domain::ItemWord, Domain::PriceCustom, Domain::Saying];

/// Variants known per domain.
pub const PER_DOMAIN: u8 = 4;
/// Most entries one person keeps.
pub const MAX_PREFS: usize = 12;
/// Largest preference weight.
pub const CAP: i32 = 1000;
/// Step of exposure to an understood variant.
pub const EXPOSE_STEP: i32 = 40;
/// Pull of exposure against the other variants of the domain.
pub const EXPOSE_DECAY: i32 = 10;
/// Step of reinforcement (up on success, down on failure).
pub const REINFORCE_STEP: i32 = 30;

const SALT: u64 = 0x4B31;

impl Domain {
    fn index(self) -> u64 {
        self as u64
    }
}

/// One way of saying or doing a thing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Variant {
    pub domain: Domain,
    pub id: u8,
}

/// Everyone's preferences, sorted by variant within each person.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Variants {
    on: bool,
    seed: u64,
    prefs: Vec<Vec<(Variant, i32)>>,
}

impl Variants {
    /// No variants: every call does nothing, nothing is hashed.
    pub fn off() -> Variants {
        Variants { on: false, seed: 0, prefs: Vec::new() }
    }

    /// Variants for `origins.len()` people; `origins[i]` is person i's settlement of origin.
    pub fn new(seed: u64, origins: &[u8]) -> Variants {
        let prefs = origins.iter().map(|&o| initial(seed, o)).collect();
        Variants { on: true, seed, prefs }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The seed the preferences were drawn from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Whether the person has preferences of their own yet.
    pub fn has(&self, person: PersonId) -> bool {
        self.prefs.get(person.0 as usize).is_some_and(|p| !p.is_empty())
    }

    /// A newcomer (or a changed origin): the preferences come from `origin`, not the town.
    pub fn set_origin(&mut self, person: PersonId, origin: u8) {
        if !self.on {
            return;
        }
        let i = person.0 as usize;
        if i >= self.prefs.len() {
            self.prefs.resize(i + 1, Vec::new());
        }
        self.prefs[i] = initial(self.seed, origin);
    }

    /// The weight of a variant for a person.
    pub fn weight(&self, person: PersonId, v: Variant) -> i32 {
        self.prefs.get(person.0 as usize).and_then(|p| p.iter().find(|e| e.0 == v)).map_or(0, |e| e.1)
    }

    /// The listener heard `variant`; only understood speech counts.
    pub fn expose(&mut self, listener: PersonId, variant: Variant, understood: bool) {
        if !self.on || !understood {
            return;
        }
        let Some(p) = self.prefs.get_mut(listener.0 as usize) else { return };
        for e in p.iter_mut() {
            if e.0.domain == variant.domain && e.0 != variant {
                e.1 = (e.1 - EXPOSE_DECAY).max(0);
            }
        }
        bump(p, variant, EXPOSE_STEP);
    }

    /// A coordination using `variant` worked (a greeting returned, a sale made) or did not.
    pub fn reinforce(&mut self, person: PersonId, variant: Variant, success: bool) {
        if !self.on {
            return;
        }
        let Some(p) = self.prefs.get_mut(person.0 as usize) else { return };
        bump(p, variant, if success { REINFORCE_STEP } else { -REINFORCE_STEP });
    }

    /// Picks a variant of `domain` by preference; `rng` is any deterministic draw.
    pub fn choose(&self, person: PersonId, domain: Domain, rng: u64) -> Variant {
        let none = Variant { domain, id: 0 };
        let Some(p) = self.prefs.get(person.0 as usize) else { return none };
        let total: i64 = p.iter().filter(|e| e.0.domain == domain).map(|e| e.1 as i64).sum();
        if total <= 0 {
            return none;
        }
        let mut pick = (rng >> 16) as i64 % total;
        for e in p.iter().filter(|e| e.0.domain == domain) {
            if pick < e.1 as i64 {
                return e.0;
            }
            pick -= e.1 as i64;
        }
        none
    }

    /// Hashed only when on, so old mode hashes as before.
    pub fn hash_into(&self, h: &mut Hash64) {
        if !self.on {
            return;
        }
        h.u8(0xCB).u64(self.seed).u64(self.prefs.len() as u64);
        for p in &self.prefs {
            h.u64(p.len() as u64);
            for (v, w) in p {
                h.u8(v.domain as u8).u8(v.id).i32(*w);
            }
        }
    }
}

fn bump(p: &mut Vec<(Variant, i32)>, v: Variant, by: i32) {
    match p.binary_search_by(|e| e.0.cmp(&v)) {
        Ok(i) => {
            p[i].1 = (p[i].1 + by).clamp(0, CAP);
            if p[i].1 == 0 {
                p.remove(i);
            }
        }
        Err(i) => {
            if by <= 0 {
                return;
            }
            p.insert(i, (v, by.min(CAP)));
            if p.len() > MAX_PREFS {
                // Forget the weakest (the first of equals, in sorted order).
                let weakest = (0..p.len()).min_by_key(|&k| p[k].1).unwrap_or(0);
                p.remove(weakest);
            }
        }
    }
}

/// A settlement's customs: per domain a leading variant and a weaker second.
fn initial(seed: u64, origin: u8) -> Vec<(Variant, i32)> {
    let mut out = Vec::new();
    for d in DOMAINS {
        let r = draw(seed, stream::TALK, origin as u64, SALT, d.index());
        let first = ((r >> 32) % PER_DOMAIN as u64) as u8;
        let second = (first + 1 + ((r >> 8) % (PER_DOMAIN as u64 - 1)) as u8) % PER_DOMAIN;
        out.push((Variant { domain: d, id: first }, 700));
        out.push((Variant { domain: d, id: second }, 150));
    }
    out.sort_by_key(|e| e.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: u8) -> Variant {
        Variant { domain: Domain::Greeting, id }
    }
    fn lead(x: &Variants, p: PersonId, d: Domain) -> Variant {
        x.prefs[p.0 as usize].iter().filter(|e| e.0.domain == d).max_by_key(|e| e.1).unwrap().0
    }

    #[test]
    fn exposure_needs_understanding() {
        let mut x = Variants::new(7, &[0, 0]);
        let p = PersonId(0);
        let other = (0..PER_DOMAIN).map(v).find(|c| x.weight(p, *c) == 0).unwrap();
        x.expose(p, other, false);
        assert_eq!(x.weight(p, other), 0);
        x.expose(p, other, true);
        assert_eq!(x.weight(p, other), EXPOSE_STEP);
    }

    #[test]
    fn reinforcement_follows_success() {
        let mut x = Variants::new(7, &[0]);
        let p = PersonId(0);
        let c = lead(&x, p, Domain::Greeting);
        let w = x.weight(p, c);
        x.reinforce(p, c, true);
        assert_eq!(x.weight(p, c), w + REINFORCE_STEP);
        x.reinforce(p, c, false);
        x.reinforce(p, c, false);
        assert_eq!(x.weight(p, c), w - REINFORCE_STEP);
    }

    #[test]
    fn traveller_carries_own_variants() {
        let seed = (1..200u64).find(|&s| lead(&Variants::new(s, &[0, 1]), PersonId(0), Domain::ItemWord) != lead(&Variants::new(s, &[0, 1]), PersonId(1), Domain::ItemWord)).unwrap();
        let mut x = Variants::new(seed, &[0, 1]);
        let town = Variants::new(seed, &[0, 0]);
        x.set_origin(PersonId(1), 1);
        for d in DOMAINS {
            assert_eq!(lead(&x, PersonId(1), d), lead(&Variants::new(seed, &[1]), PersonId(0), d));
        }
        assert_ne!(lead(&x, PersonId(1), Domain::ItemWord), lead(&town, PersonId(1), Domain::ItemWord));
    }

    #[test]
    fn bounded_and_deterministic() {
        let run = || {
            let mut x = Variants::new(3, &[0, 1, 2]);
            for i in 0..500u64 {
                let p = PersonId((i % 3) as u32);
                let var = Variant { domain: DOMAINS[(i % 4) as usize], id: (i / 4 % PER_DOMAIN as u64) as u8 };
                if i % 3 == 0 {
                    x.reinforce(p, var, i % 2 == 0);
                } else {
                    x.expose(p, var, true);
                }
            }
            x
        };
        let (a, b) = (run(), run());
        assert_eq!(a, b);
        for p in &a.prefs {
            assert!(p.len() <= MAX_PREFS);
            assert!(p.iter().all(|e| e.1 > 0 && e.1 <= CAP));
        }
        let c = a.choose(PersonId(0), Domain::Saying, 99);
        assert_eq!(c, b.choose(PersonId(0), Domain::Saying, 99));
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        a.hash_into(&mut h1);
        b.hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
    }

    #[test]
    fn old_mode_unchanged() {
        let mut x = Variants::off();
        x.expose(PersonId(0), v(1), true);
        x.reinforce(PersonId(0), v(1), true);
        x.set_origin(PersonId(0), 2);
        assert_eq!(x, Variants::off());
        let (mut h, fresh) = (Hash64::new(), Hash64::new());
        x.hash_into(&mut h);
        assert_eq!(h.finish(), fresh.finish());
    }
}
