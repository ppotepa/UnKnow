//! Tastes: what each resident likes and dislikes, and how a gift is read through what the
//! receiver believes about the giver's motive.
//!
//! Off by default: `Tastes::off()` has no state, appraises nothing and adds nothing to a
//! hash, so a town without tastes is unchanged. `Tastes::on(seed)` enables them (organic
//! mode). Tastes are a pure function of the seed, the person and a role number; only the
//! receiving ledger (events seen, gifts per kind and day) is stored, bounded per person.
//!
//! A gift is appraised only from the receiver's own view: its relation values toward the
//! giver and what it has seen (a pending request, a recent refusal, how big the gift is
//! against the usual). The giver's real intent is never an input.

use crate::affect::Relation;
use kernel::fx::Fx;
use kernel::hash::Hash64;
use kernel::id::PersonId;
use kernel::rng::{draw, stream};
use std::collections::BTreeMap;
use world::items::Item;

/// Kinds of things a person can like or dislike. There is no "sweets" item in the world, so
/// `Sweets` is a taste category only; items map through [`kind_of`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
#[repr(u8)]
pub enum TasteKind {
    Sweets,
    Ale,
    Bread,
    Meat,
    Tonic,
    Flowers,
    Gossip,
    Praise,
}

pub const KINDS: usize = 8;
const ALL: [TasteKind; KINDS] = [
    TasteKind::Sweets,
    TasteKind::Ale,
    TasteKind::Bread,
    TasteKind::Meat,
    TasteKind::Tonic,
    TasteKind::Flowers,
    TasteKind::Gossip,
    TasteKind::Praise,
];

/// At most this many tastes per person.
pub const MAX_TASTES: usize = 4;
const SEEN: usize = 16;
const KIND_SLOTS: usize = 8;
const MAX_LEDGERS: usize = 1024;

/// The taste kind an item belongs to, if any. Bread counts as sweet-adjacent only for itself.
pub fn kind_of(item: Item) -> Option<TasteKind> {
    match item {
        Item::Bread => Some(TasteKind::Bread),
        Item::Meat => Some(TasteKind::Meat),
        Item::Draught => Some(TasteKind::Ale),
        Item::Tonic => Some(TasteKind::Tonic),
        _ => None,
    }
}

/// Why an appraisal came out as it did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reason {
    Off,
    Greeting,
    Duplicate,
    Indifferent,
    Warm,
    Disliked,
    SuspectedMotive,
}

/// The result of reading a gift.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GiftAppraisal {
    pub liking_delta: Fx,
    pub suspicion_delta: Fx,
    pub reason: Reason,
}

impl GiftAppraisal {
    const NONE: fn(Reason) -> GiftAppraisal =
        |reason| GiftAppraisal { liking_delta: Fx::ZERO, suspicion_delta: Fx::ZERO, reason };
}

/// What the receiver knows about the moment, all from its own view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GiftContext {
    /// Unique id of the gift event; one effect per id.
    pub event: u64,
    pub day: u32,
    /// The receiver's relation toward the giver.
    pub relation: Relation,
    /// The receiver has seen the giver ask for something that is still open.
    pub pending_request: bool,
    /// The receiver recently refused the giver, or was refused.
    pub recent_refusal: bool,
    /// How big this gift is, and how big gifts usually are, in the same unit.
    pub size: u8,
    pub usual: u8,
}

const WARY: i32 = 40;

fn pct(p: i32) -> Fx {
    Fx(p * 65536 / 100)
}

/// How suspicious the receiver is of the giver's motive, 0..100, from its own view.
pub fn suspicion_score(c: &GiftContext) -> i32 {
    let mut s = 0;
    if c.pending_request {
        s += 40;
    }
    if c.recent_refusal {
        s += 25;
    }
    let trust = c.relation.trust.0 * 100 / 65536;
    if trust < 20 {
        s += 40;
    } else if trust < 50 {
        s += 10;
    }
    if c.size as u32 > 2 * c.usual.max(1) as u32 {
        s += 20;
    } else if c.size > c.usual {
        s += 10;
    }
    s.min(100)
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
struct Ledger {
    seen: Vec<u64>,
    /// (kind, day, count)
    kinds: Vec<(u8, u32, u8)>,
}

/// Everybody's tastes (derived) and the gift ledgers (stored, bounded).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Tastes {
    on: Option<u64>,
    ledgers: BTreeMap<u32, Ledger>,
}

impl Tastes {
    /// Tastes disabled: nothing is stored, appraised or hashed.
    pub fn off() -> Tastes {
        Tastes::default()
    }

    /// Tastes enabled for a world seed.
    pub fn on(seed: u64) -> Tastes {
        Tastes { on: Some(seed), ledgers: BTreeMap::new() }
    }

    pub fn enabled(&self) -> bool {
        self.on.is_some()
    }

    /// The person's tastes: at most `MAX_TASTES` kinds with a valence in -2..=2, never 0.
    /// `role` is any stable small number for the person's trade or history.
    pub fn list(&self, who: PersonId, role: u32) -> Vec<(TasteKind, i8)> {
        let Some(seed) = self.on else { return Vec::new() };
        let mut out: Vec<(TasteKind, i8)> = Vec::new();
        let count = 2 + (draw(seed, stream::AFFECT, who.0 as u64, role as u64, 0x7a57) % 3) as usize;
        let mut t = 1u64;
        while out.len() < count.min(MAX_TASTES) && t < 64 {
            let r = draw(seed, stream::AFFECT, who.0 as u64, role as u64, 0x7a57 + t);
            t += 1;
            let kind = ALL[(r % KINDS as u64) as usize];
            if out.iter().any(|(k, _)| *k == kind) {
                continue;
            }
            // Likes are a little more common than dislikes: -2, -1, +1, +2, +1, +2.
            let v = [-2i8, -1, 1, 2, 1, 2][((r >> 8) % 6) as usize];
            out.push((kind, v));
        }
        out.sort();
        out
    }

    /// The valence of one kind for one person, 0 when they have no taste for it.
    pub fn valence(&self, who: PersonId, role: u32, kind: TasteKind) -> i8 {
        self.list(who, role).iter().find(|(k, _)| *k == kind).map_or(0, |(_, v)| *v)
    }

    /// Reads a gift of `kind` by the receiver's own view. Pure: no ledger is touched.
    pub fn appraise_gift(&self, receiver: PersonId, role: u32, kind: TasteKind, c: &GiftContext) -> GiftAppraisal {
        if self.on.is_none() {
            return GiftAppraisal::NONE(Reason::Off);
        }
        let v = self.valence(receiver, role, kind) as i32;
        let s = suspicion_score(c);
        let wary = s >= WARY;
        if wary {
            // A gift from someone who may want something: liked or not, it raises suspicion.
            let up = 3 + s / 10 + v.max(0) * 3;
            return GiftAppraisal { liking_delta: Fx::ZERO, suspicion_delta: pct(up), reason: Reason::SuspectedMotive };
        }
        match v {
            0 => GiftAppraisal::NONE(Reason::Indifferent),
            v if v > 0 => GiftAppraisal {
                liking_delta: pct(v * 6 * (100 - s) / 100),
                suspicion_delta: Fx::ZERO,
                reason: Reason::Warm,
            },
            v => GiftAppraisal { liking_delta: pct(v * 4), suspicion_delta: Fx::ZERO, reason: Reason::Disliked },
        }
    }

    /// A greeting: never a reward, never a penalty.
    pub fn appraise_greeting(&self) -> GiftAppraisal {
        GiftAppraisal::NONE(Reason::Greeting)
    }

    /// Appraises a gift once per event id, with diminishing returns: the k-th gift of the
    /// same kind on the same day counts 1/2^k (k from 0).
    pub fn receive_gift(&mut self, receiver: PersonId, role: u32, kind: TasteKind, c: &GiftContext) -> GiftAppraisal {
        if self.on.is_none() {
            return GiftAppraisal::NONE(Reason::Off);
        }
        if !self.ledgers.contains_key(&receiver.0) && self.ledgers.len() >= MAX_LEDGERS {
            return GiftAppraisal::NONE(Reason::Off);
        }
        let full = self.appraise_gift(receiver, role, kind, c);
        let led = self.ledgers.entry(receiver.0).or_default();
        if led.seen.contains(&c.event) {
            return GiftAppraisal::NONE(Reason::Duplicate);
        }
        if led.seen.len() >= SEEN {
            led.seen.remove(0);
        }
        led.seen.push(c.event);
        led.kinds.retain(|(_, d, _)| *d == c.day);
        let k = kind as u8;
        let n = match led.kinds.iter_mut().find(|(kk, _, _)| *kk == k) {
            Some(e) => {
                let n = e.2;
                e.2 = e.2.saturating_add(1);
                n
            }
            None => {
                if led.kinds.len() < KIND_SLOTS {
                    led.kinds.push((k, c.day, 1));
                }
                0
            }
        };
        let sh = n.min(30) as u32;
        GiftAppraisal {
            liking_delta: Fx(full.liking_delta.0 >> sh),
            suspicion_delta: Fx(full.suspicion_delta.0 >> sh),
            reason: full.reason,
        }
    }

    /// Adds the state to a hash; adds nothing when tastes are off.
    pub fn hash_into(&self, h: &mut Hash64) {
        let Some(seed) = self.on else { return };
        h.u32(0x7a57).u64(seed).u64(self.ledgers.len() as u64);
        for (id, l) in &self.ledgers {
            h.u32(*id).u64(l.seen.len() as u64);
            for e in &l.seen {
                h.u64(*e);
            }
            for (k, d, n) in &l.kinds {
                h.u8(*k).u32(*d).u8(*n);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel(trust: i32) -> Relation {
        let mut r = Relation::stranger();
        r.trust = pct(trust);
        r
    }

    fn ctx(event: u64, trust: i32, request: bool) -> GiftContext {
        GiftContext { event, day: 1, relation: rel(trust), pending_request: request, recent_refusal: false, size: 1, usual: 1 }
    }

    /// A person who likes the kind, found by search so the test does not depend on one draw.
    fn fan(t: &Tastes) -> (PersonId, TasteKind) {
        for i in 0..64u32 {
            for (k, v) in t.list(PersonId(i), 0) {
                if v > 0 {
                    return (PersonId(i), k);
                }
            }
        }
        panic!("nobody likes anything");
    }

    #[test]
    fn t25_gift_is_appraised_by_the_receivers_belief() {
        let t = Tastes::on(7);
        let (me, kind) = fan(&t);
        let friend = t.appraise_gift(me, 0, kind, &ctx(1, 80, false));
        let asker = t.appraise_gift(me, 0, kind, &ctx(2, 80, true));
        assert_eq!(friend.reason, Reason::Warm);
        assert!(friend.liking_delta > Fx::ZERO && friend.suspicion_delta == Fx::ZERO);
        assert_eq!(asker.reason, Reason::SuspectedMotive);
        assert!(asker.suspicion_delta > Fx::ZERO && asker.liking_delta == Fx::ZERO);
        // Low trust alone also reads as a motive; an oversized gift tips a neutral one.
        assert_eq!(t.appraise_gift(me, 0, kind, &ctx(3, -10, false)).reason, Reason::SuspectedMotive);
    }

    #[test]
    fn t27_repeated_evidence_has_no_repeated_effect() {
        let mut t = Tastes::on(7);
        let (me, kind) = fan(&t);
        let first = t.receive_gift(me, 0, kind, &ctx(10, 80, false));
        assert!(first.liking_delta > Fx::ZERO);
        for _ in 0..20 {
            let again = t.receive_gift(me, 0, kind, &ctx(10, 80, false));
            assert_eq!(again.reason, Reason::Duplicate);
            assert_eq!(again.liking_delta, Fx::ZERO);
        }
        // New events of the same kind the same day halve each time.
        let second = t.receive_gift(me, 0, kind, &ctx(11, 80, false));
        let third = t.receive_gift(me, 0, kind, &ctx(12, 80, false));
        assert_eq!(second.liking_delta.0, first.liking_delta.0 / 2);
        assert_eq!(third.liking_delta.0, first.liking_delta.0 / 4);
        // A new day starts fresh.
        let mut c = ctx(13, 80, false);
        c.day = 2;
        assert_eq!(t.receive_gift(me, 0, kind, &c).liking_delta, first.liking_delta);
    }

    #[test]
    fn greetings_never_reward_trust() {
        let t = Tastes::on(7);
        let g = t.appraise_greeting();
        assert_eq!(g.reason, Reason::Greeting);
        assert_eq!(g.liking_delta, Fx::ZERO);
        assert_eq!(g.suspicion_delta, Fx::ZERO);
    }

    #[test]
    fn tastes_are_deterministic_and_bounded() {
        let a = Tastes::on(3);
        let b = Tastes::on(3);
        for i in 0..200u32 {
            let l = a.list(PersonId(i), i % 5);
            assert_eq!(l, b.list(PersonId(i), i % 5));
            assert!(l.len() >= 2 && l.len() <= MAX_TASTES);
            assert!(l.iter().all(|(_, v)| *v != 0 && v.abs() <= 2));
        }
        let mut t = Tastes::on(3);
        for i in 0..(MAX_LEDGERS as u32 + 50) {
            t.receive_gift(PersonId(i), 0, TasteKind::Ale, &ctx(i as u64, 80, false));
        }
        assert!(t.ledgers.len() <= MAX_LEDGERS);
    }

    #[test]
    fn old_mode_unchanged() {
        let t = Tastes::off();
        let mut h = Hash64::new();
        let before = h.clone();
        t.hash_into(&mut h);
        assert_eq!(h.finish(), before.finish());
        assert!(t.list(PersonId(1), 0).is_empty());
        assert_eq!(t.appraise_greeting().liking_delta, Fx::ZERO);
        let mut t = t;
        assert_eq!(t.receive_gift(PersonId(1), 0, TasteKind::Ale, &ctx(1, 80, false)).reason, Reason::Off);
    }
}
