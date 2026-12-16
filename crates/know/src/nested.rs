//! Belief about belief to any depth the holder's attention allows (packet 5S9).
//!
//! `note_chain(A, [B, C], K)` holds "A believes B believes C knows K". A chain
//! of one person is the first-order `believes_knows`; here chains run to
//! `MAX_DEPTH`. Like `other`, an entry comes only from what the holder
//! perceived or was told; it never reads another mind. Reading takes a
//! `limit`: a chain longer than the limit is not entered into a decision (a
//! busy or tired person keeps fewer levels in mind), though it stays held.
//!
//! Bounded (per holder `MAX_CHAINS`, the oldest goes), integer, ordered
//! by `BTreeMap`. Absent from the hash until first used, so old hashes stand.

use super::{state::StateKey, Minds};
use kernel::{GameTime, Hash64, PersonId};
use std::collections::BTreeMap;

/// Longest chain: "A believes B believes C believes D knows K" is three people after the holder, plus one.
pub const MAX_DEPTH: usize = 4;
/// Chains one holder keeps; the oldest goes first.
pub const MAX_CHAINS: usize = 32;

type Chain = ([u32; MAX_DEPTH], u8);

#[derive(Clone, Debug, Default)]
pub(crate) struct Nested {
    held: BTreeMap<(PersonId, Chain, StateKey), GameTime>,
}

impl Nested {
    pub(crate) fn is_empty(&self) -> bool { self.held.is_empty() }

    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        h.u64(0x4E45_5354).u64(self.held.len() as u64);
        for ((who, (c, n), k), t) in &self.held {
            h.u32(who.0).u8(*n);
            for p in &c[..usize::from(*n)] { h.u32(*p); }
            h.u16(k.kind).u32(k.subject).u64(t.0);
        }
    }
}

fn pack(chain: &[PersonId]) -> Chain {
    let mut c = [0u32; MAX_DEPTH];
    for (i, p) in chain.iter().enumerate() { c[i] = p.0; }
    (c, chain.len() as u8)
}

/// What a person's attention lets them hold of other people's thoughts: one
/// level at least, one more per 40 points of attention (0 to 100), half when busy.
pub fn depth_limit(attention: u8, busy: bool) -> usize {
    let mut d = 1 + usize::from(attention.min(100)) / 40;
    if busy { d = d.div_ceil(2); }
    d.clamp(1, MAX_DEPTH)
}

impl Minds {
    /// The holder believes `chain[0]` believes `chain[1]` believes ... `chain[last]` knows `key`.
    /// An empty chain, one over `MAX_DEPTH`, one naming the holder first, or one with
    /// neighbours the same, is ignored. Returns whether it was held.
    pub fn note_chain(&mut self, holder: PersonId, chain: &[PersonId], key: StateKey, now: GameTime) -> bool {
        if chain.is_empty() || chain.len() > MAX_DEPTH || chain[0] == holder || chain.windows(2).any(|w| w[0] == w[1]) { return false; }
        self.nested.held.insert((holder, pack(chain), key), now);
        let mine: Vec<_> = self.nested.held.range((holder, ([0; MAX_DEPTH], 0), StateKey { kind: 0, subject: 0 })..).take_while(|(k, _)| k.0 == holder).map(|(k, t)| (*t, *k)).collect();
        if mine.len() > MAX_CHAINS {
            if let Some(&(_, k)) = mine.iter().min() { self.nested.held.remove(&k); }
        }
        true
    }

    /// When the holder came to believe the chain, if held and no longer than `limit`.
    pub fn believes_chain(&self, holder: PersonId, chain: &[PersonId], key: StateKey, limit: usize) -> Option<GameTime> {
        if chain.is_empty() || chain.len() > limit.min(MAX_DEPTH) { return None; }
        self.nested.held.get(&(holder, pack(chain), key)).copied()
    }

    /// The people the holder believes `first` believes know `key` (chains of two), within `limit`.
    pub fn believed_referrals(&self, holder: PersonId, first: PersonId, key: StateKey, limit: usize) -> Vec<PersonId> {
        if limit < 2 { return Vec::new(); }
        self.nested.held.iter()
            .filter(|((h, (c, n), k), _)| *h == holder && *n == 2 && c[0] == first.0 && *k == key)
            .map(|((_, (c, _), _), _)| PersonId(c[1])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);
    const C: PersonId = PersonId(2);
    const K: StateKey = StateKey { kind: 1, subject: 7 };

    #[test]
    fn a_believes_b_believes_c_knows_is_held_and_limited() {
        let mut m = Minds::new(3);
        let before = m.hash();
        assert!(m.note_chain(A, &[B, C], K, GameTime(5)));
        assert_ne!(before, m.hash());
        assert_eq!(m.believes_chain(A, &[B, C], K, 2), Some(GameTime(5)));
        assert_eq!(m.believes_chain(A, &[B, C], K, 1), None);
        assert_eq!(m.believes_chain(B, &[B, C], K, 4), None);
        assert_eq!(m.believed_referrals(A, B, K, 2), vec![C]);
        assert!(m.believed_referrals(A, B, K, 1).is_empty());
        assert!(!m.note_chain(A, &[A, C], K, GameTime(5)));
        assert!(!m.note_chain(A, &[B, B], K, GameTime(5)));
    }

    #[test]
    fn depth_follows_attention() {
        assert_eq!((depth_limit(0, false), depth_limit(50, false), depth_limit(100, false)), (1, 2, 3));
        assert_eq!(depth_limit(100, true), 2);
        assert_eq!(depth_limit(0, true), 1);
    }

    #[test]
    fn bounded_and_deterministic() {
        let run = || { let mut m = Minds::new(3); for i in 0..100u32 { m.note_chain(A, &[B, C], StateKey { kind: 1, subject: i }, GameTime(u64::from(i))); } m };
        let (a, b) = (run(), run());
        assert_eq!(a.hash(), b.hash());
        assert_eq!(a.nested.held.len(), MAX_CHAINS);
        assert!(a.believes_chain(A, &[B, C], StateKey { kind: 1, subject: 99 }, 2).is_some());
        assert!(a.believes_chain(A, &[B, C], StateKey { kind: 1, subject: 0 }, 2).is_none());
    }

    #[test]
    fn unused_leaves_hash_alone() { assert!(Minds::new(3).nested.is_empty()); }
}
