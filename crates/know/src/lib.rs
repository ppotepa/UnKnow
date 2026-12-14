//! Who knows what: the belief store, witnessing a deed, telling, and finding
//! a lie out (FOUNDATION 7.1, 7.4).
#![forbid(unsafe_code)]

use kernel::{chance, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use std::collections::BTreeMap;
use world::{Belief, Claim, Deed, DeedKind, Evidence, Feeling, Relation};

/// Two claims that cannot both be true: the same deed with another doer or place,
/// the same feeling slot with another feeling, the same incident slot with another kind.
pub fn contradicts(a: &Claim, b: &Claim) -> bool {
    match (*a, *b) {
        (
            Claim::Did { who: w1, what: k1, to: t1, place: p1, day: d1 },
            Claim::Did { who: w2, what: k2, to: t2, place: p2, day: d2 },
        ) => k1 == k2 && t1 == t2 && d1 == d2 && (w1 != w2 || p1 != p2),
        (Claim::Feels { who: w1, feeling: f1, toward: t1 }, Claim::Feels { who: w2, feeling: f2, toward: t2 }) => {
            w1 == w2 && t1 == t2 && f1 != f2
        }
        (Claim::Happened { what: k1, place: p1, day: d1 }, Claim::Happened { what: k2, place: p2, day: d2 }) => {
            p1 == p2 && d1 == d2 && k1 != k2
        }
        _ => false,
    }
}

/// Someone near a deed, with how far away and how alert.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Onlooker {
    pub who: PersonId,
    pub steps: u32,
    pub senses: u8,
    pub busy: bool,
}

/// How a listener took a telling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    New,
    Known,
    Doubted,
    Refuted { liar: PersonId },
}

/// What a telling changed, for the game's record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Told {
    /// How the listener took it.
    pub heard: Heard,
    /// True when the listener did not hold the claim before and holds it now.
    pub new_belief: bool,
    /// For `Doubted` and `Refuted`: the belief the listener already held that contradicts the claim.
    pub contradicted: Option<Belief>,
}

/// Who saw a deed, and which of them gained a belief by it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Witnessed {
    /// Everyone who noticed, in ascending id order.
    pub seen: Vec<PersonId>,
    /// Those of them who did not hold the claim before.
    pub newly: Vec<PersonId>,
}

/// What `learn` did to the listener's store.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Learnt {
    /// A belief in a claim not held before.
    New,
    /// A belief replaced one with the same claim; this was the old one.
    Replaced { old: Belief },
}

/// Confidence in percent as raw `Unit` points.
fn pct(p: i32) -> i32 {
    Unit::from_percent(p as u8).0 as i32
}

fn unit(v: i32) -> Unit {
    Unit(v.clamp(0, 65535) as u16)
}

/// What everybody believes, and how everybody stands toward everybody.
#[derive(Clone, Debug)]
pub struct Minds {
    beliefs: Vec<Vec<Belief>>,
    relations: BTreeMap<(PersonId, PersonId), Relation>,
}

impl Minds {
    /// One mind for each id from 0 to `people - 1`. The player is a person like any other.
    pub fn new(people: usize) -> Minds {
        Minds { beliefs: vec![Vec::new(); people], relations: BTreeMap::new() }
    }

    /// In a fixed order: sorted by claim.
    pub fn beliefs(&self, who: PersonId) -> &[Belief] {
        self.beliefs.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    pub fn holds(&self, who: PersonId, claim: &Claim) -> Option<&Belief> {
        self.beliefs(who).iter().find(|b| b.claim == *claim)
    }

    /// Stores a belief as it is, replacing one with the same claim. For genesis and tests.
    pub fn learn(&mut self, who: PersonId, belief: Belief) -> Learnt {
        let list = &mut self.beliefs[who.index()];
        match list.binary_search_by(|b| b.claim.cmp(&belief.claim)) {
            Ok(i) => {
                let old = list[i];
                list[i] = belief;
                Learnt::Replaced { old }
            }
            Err(i) => {
                list.insert(i, belief);
                Learnt::New
            }
        }
    }

    fn forget(&mut self, who: PersonId, claim: &Claim) {
        self.beliefs[who.index()].retain(|b| b.claim != *claim);
    }

    /// How `from` stands toward `to`. `Relation::STRANGER` until something changes it.
    pub fn relation(&self, from: PersonId, to: PersonId) -> Relation {
        self.relations.get(&(from, to)).copied().unwrap_or(Relation::STRANGER)
    }

    /// Adds to the three parts and clamps them to their ranges.
    pub fn adjust(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16) {
        let r = self.relation(from, to);
        let new = Relation {
            familiarity: (r.familiarity as i16 + familiarity).clamp(0, 100) as u8,
            liking: (r.liking as i16 + liking).clamp(-100, 100) as i8,
            trust: (r.trust as i16 + trust).clamp(-100, 100) as i8,
        };
        self.relations.insert((from, to), new);
    }

    fn own(claim: Claim, evidence: Evidence, confidence: Unit, now: GameTime) -> Belief {
        Belief { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired: now }
    }

    /// Step 2 of the chain. Returns the onlookers who noticed, in ascending id order.
    pub fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId> {
        self.witness_reported(deed, onlookers, dark, seed, now).seen
    }

    /// Like `witness`, and says who gained a belief by seeing it.
    pub fn witness_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        let claim = deed.claim();
        for p in std::iter::once(deed.who).chain(deed.to) {
            self.learn(p, Self::own(claim, Evidence::Own, Unit::ONE, now));
        }
        let mut seen = Vec::new();
        let mut newly = Vec::new();
        for o in onlookers {
            let mut reach = 2 + o.senses as u32;
            if dark {
                reach /= 2;
            }
            if o.busy {
                reach /= 2;
            }
            let noticed = o.steps <= reach
                || (o.steps <= reach + 3
                    && chance(seed, stream::TALK, o.who.0 as u64, 0, deed.day as u64, Unit::HALF));
            if noticed && !seen.contains(&o.who) {
                seen.push(o.who);
                if self.holds(o.who, &claim).is_none() {
                    self.learn(o.who, Self::own(claim, Evidence::Witnessed, Unit::from_percent(95), now));
                    newly.push(o.who);
                }
            }
        }
        seen.sort();
        newly.sort();
        Witnessed { seen, newly }
    }

    /// Like `tell`, and says what changed: whether the belief is new to the
    /// listener and, for `Doubted` and `Refuted`, which held belief clashed.
    pub fn tell_reported(&mut self, teller: PersonId, listener: PersonId, claim: Claim, now: GameTime) -> Told {
        let before = self.holds(listener, &claim).is_some();
        let clash = self.beliefs(listener).iter().find(|b| contradicts(&b.claim, &claim)).copied();
        let heard = self.tell(teller, listener, claim, now);
        let new_belief = !before && self.holds(listener, &claim).is_some();
        let contradicted = match heard {
            Heard::Doubted | Heard::Refuted { .. } => clash,
            _ => None,
        };
        Told { heard, new_belief, contradicted }
    }

    /// Step 3: `teller` states `claim` to `listener`.
    pub fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Claim, now: GameTime) -> Heard {
        let t = self.holds(teller, &claim).copied();
        let nb = self.version(t, teller, listener, claim, now);
        if let Some(old) = self.holds(listener, &claim).copied() {
            let mut kept = old;
            if old.teller != Some(teller) {
                let up = (old.confidence.0 as i32 + pct(15)).min(pct(95)).max(old.confidence.0 as i32);
                kept.confidence = unit(up);
            }
            self.learn(listener, kept);
            return Heard::Known;
        }
        let clash = self.beliefs(listener).iter().find(|b| contradicts(&b.claim, &claim)).copied();
        let Some(e) = clash else {
            self.learn(listener, nb);
            return Heard::New;
        };
        let carrier = t.filter(|t| t.evidence < Evidence::Witnessed).and_then(|t| t.teller);
        if e.evidence >= Evidence::Witnessed {
            let liar = carrier.unwrap_or(teller);
            return self.found_out(teller, listener, liar, t, claim, now);
        }
        if let (Some(tb), Some(liar)) = (t, e.teller) {
            if tb.evidence >= Evidence::Witnessed {
                self.forget(listener, &e.claim);
                self.learn(listener, nb);
                return self.found_out(teller, listener, liar, t, claim, now);
            }
        }
        let mine = [e.teller, e.via];
        let mut theirs = vec![t.and_then(|t| t.teller), t.and_then(|t| t.via)];
        if t.is_none_or(|t| t.teller.is_none()) {
            theirs.push(Some(teller));
        }
        if let Some(liar) = mine.iter().flatten().find(|p| theirs.contains(&Some(**p))).copied() {
            let mut weak = e;
            weak.confidence = Unit(e.confidence.0 / 2);
            self.learn(listener, weak);
            return self.found_out(teller, listener, liar, t, claim, now);
        }
        let mut old = e;
        old.confidence = unit(e.confidence.0 as i32 * 6 / 10);
        self.learn(listener, old);
        let mut new = nb;
        new.confidence = unit(nb.confidence.0 as i32 * 6 / 10);
        self.learn(listener, new);
        Heard::Doubted
    }

    /// The listener's new belief in what the teller said.
    fn version(&self, t: Option<Belief>, teller: PersonId, listener: PersonId, claim: Claim, now: GameTime) -> Belief {
        let strong = t.is_none_or(|t| t.evidence >= Evidence::Witnessed);
        let hops = t.map_or(1, |t| t.hops.saturating_add(1));
        let base = if strong { pct(70) } else { pct(45) };
        let trust = self.relation(listener, teller).trust as i32;
        let factor = if trust >= 0 { 100 + 30 * trust / 100 } else { 100 + 50 * trust / 100 };
        let conf = base * factor / 100 - pct(8) * (hops as i32 - 1);
        Belief {
            claim,
            confidence: unit(conf.clamp(pct(5), pct(95))),
            evidence: if strong { Evidence::Told } else { Evidence::Hearsay },
            teller: Some(teller),
            via: t.and_then(|t| t.teller),
            hops,
            acquired: now,
        }
    }

    /// Every `Refuted`: the listener loses trust in the culprit and remembers the lie.
    fn found_out(&mut self, teller: PersonId, listener: PersonId, liar: PersonId, t: Option<Belief>, claim: Claim, now: GameTime) -> Heard {
        self.adjust(listener, liar, 0, -15, -40);
        let place = match claim {
            Claim::Did { place, .. } | Claim::Happened { place, .. } => place,
            _ => PlaceId(0),
        };
        let lie = Claim::Did { who: liar, what: DeedKind::Lie, to: Some(listener), place, day: now.day() as u32 };
        self.learn(listener, Self::own(lie, Evidence::Own, Unit::from_percent(95), now));
        if teller != liar {
            if let Some(mut tb) = t.filter(|t| t.evidence < Evidence::Witnessed) {
                tb.confidence = Unit(tb.confidence.0 / 2);
                self.learn(teller, tb);
            }
            self.adjust(teller, liar, 0, 0, -25);
        }
        Heard::Refuted { liar }
    }

    /// Forgetting. Calling it twice at the same `now` changes nothing more.
    pub fn fade(&mut self, now: GameTime) {
        const DAY: u64 = GameTime::DAY;
        for list in &mut self.beliefs {
            list.retain(|b| {
                if b.evidence >= Evidence::Witnessed {
                    return true;
                }
                let age = now.since(b.acquired);
                !(age > 12 * DAY || (age > 3 * DAY && (b.confidence.0 as i32) < pct(30)))
            });
        }
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        for list in &self.beliefs {
            h.u32(list.len() as u32);
            for b in list {
                hash_claim(&mut h, &b.claim);
                h.u16(b.confidence.0).u8(b.evidence as u8).u8(b.hops).u64(b.acquired.0);
                h.u32(b.teller.map_or(u32::MAX, |p| p.0)).u32(b.via.map_or(u32::MAX, |p| p.0));
            }
        }
        for ((a, b), r) in &self.relations {
            h.u32(a.0).u32(b.0).u8(r.familiarity).u8(r.liking as u8).u8(r.trust as u8);
        }
        h.finish()
    }
}

fn hash_claim(h: &mut Hash64, c: &Claim) {
    match *c {
        Claim::Did { who, what, to, place, day } => {
            h.u8(0).u32(who.0).u8(what as u8).u32(to.map_or(u32::MAX, |p| p.0)).u32(place.0).u32(day);
        }
        Claim::Feels { who, feeling, toward } => {
            let f = match feeling {
                Feeling::Liking => 0,
                Feeling::Trust => 1,
                Feeling::Contempt => 2,
                Feeling::Fear => 3,
            };
            h.u8(1).u32(who.0).u8(f).u32(toward.0);
        }
        Claim::Happened { what, place, day } => {
            h.u8(2).u8(what).u32(place.0).u32(day);
        }
        Claim::Owes { who, to } => {
            h.u8(3).u32(who.0).u32(to.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::Pos;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Claim {
        Claim::Did { who: p(who), what: DeedKind::Theft, to: Some(p(9)), place: PlaceId(1), day: 5 }
    }
    fn looker(who: u32, steps: u32, busy: bool) -> Onlooker {
        Onlooker { who: p(who), steps, senses: 0, busy }
    }
    fn saw(claim: Claim) -> Belief {
        Minds::own(claim, Evidence::Witnessed, Unit::from_percent(95), NOW)
    }
    fn pc(m: &Minds, who: u32, c: &Claim) -> i32 {
        m.holds(p(who), c).unwrap().confidence.0 as i32
    }

    #[test]
    fn beating_in_an_alley() {
        let mut m = Minds::new(6);
        let deed = Deed { who: p(0), what: DeedKind::Beating, to: Some(p(1)), place: PlaceId(1), at: Pos { x: 0, y: 0 }, day: 5 };
        let seen = m.witness(&deed, &[looker(3, 1, false), looker(2, 2, false), looker(4, 10, true)], false, 7, NOW);
        assert_eq!(seen, vec![p(2), p(3)]);
        let c = deed.claim();
        assert_eq!(m.holds(p(0), &c).unwrap().evidence, Evidence::Own);
        assert_eq!(m.holds(p(1), &c).unwrap().confidence, Unit::ONE);
        assert_eq!(m.holds(p(2), &c).unwrap().evidence, Evidence::Witnessed);
        assert!(m.holds(p(4), &c).is_none() && m.beliefs(p(5)).is_empty());
    }

    #[test]
    fn no_onlookers_only_the_involved() {
        let mut m = Minds::new(4);
        let deed = Deed { who: p(0), what: DeedKind::Theft, to: Some(p(1)), place: PlaceId(1), at: Pos { x: 0, y: 0 }, day: 5 };
        assert!(m.witness(&deed, &[], false, 1, NOW).is_empty());
        let n = (0..4).filter(|&i| !m.beliefs(p(i)).is_empty()).count();
        assert_eq!(n, 2);
    }

    #[test]
    fn chain_of_telling() {
        let mut m = Minds::new(3);
        let c = theft(0);
        m.learn(p(0), saw(c));
        assert_eq!(m.tell(p(0), p(1), c, NOW), Heard::New);
        assert_eq!(m.tell(p(1), p(2), c, NOW), Heard::New);
        let (b, cc) = (m.holds(p(1), &c).unwrap(), m.holds(p(2), &c).unwrap());
        assert_eq!((b.evidence, b.hops, b.via), (Evidence::Told, 1, None));
        assert_eq!((cc.evidence, cc.hops, cc.via, cc.teller), (Evidence::Hearsay, 2, Some(p(0)), Some(p(1))));
        assert!(cc.confidence < b.confidence);
    }

    #[test]
    fn a_lie_told_to_two_friends_is_found_out_through_them() {
        let mut m = Minds::new(5);
        let (x, y) = (theft(2), theft(3));
        assert_eq!(m.tell(p(0), p(1), x, NOW), Heard::New);
        assert_eq!(m.tell(p(0), p(4), y, NOW), Heard::New);
        let r = m.tell(p(1), p(4), x, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(4), p(0)).trust < 0 && m.relation(p(1), p(0)).trust < 0);
        let lie = Claim::Did { who: p(0), what: DeedKind::Lie, to: Some(p(4)), place: PlaceId(1), day: 5 };
        assert!(m.holds(p(4), &lie).is_some());
        assert!(m.holds(p(4), &x).is_none());
    }

    #[test]
    fn a_lie_refuted_by_a_witness() {
        let mut m = Minds::new(4);
        let (truth, lie) = (theft(2), theft(3));
        m.learn(p(1), saw(truth));
        m.tell(p(0), p(2), lie, NOW);
        let r = m.tell(p(1), p(2), truth, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.holds(p(2), &lie).is_none());
        assert_eq!(m.holds(p(2), &truth).unwrap().evidence, Evidence::Told);
    }

    #[test]
    fn a_witness_refutes_a_false_version() {
        let mut m = Minds::new(3);
        m.learn(p(1), saw(theft(2)));
        assert_eq!(m.tell(p(0), p(1), theft(0), NOW), Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(1), p(0)).trust < 0);
        assert!(m.holds(p(1), &theft(0)).is_none());
    }

    #[test]
    fn unrelated_versions_are_doubted() {
        let mut m = Minds::new(4);
        m.tell(p(0), p(3), theft(1), NOW);
        let before = pc(&m, 3, &theft(1));
        assert_eq!(m.tell(p(2), p(3), theft(2), NOW), Heard::Doubted);
        assert!(pc(&m, 3, &theft(1)) < before && m.holds(p(3), &theft(2)).is_some());
        assert_eq!((m.relation(p(3), p(0)).trust, m.relation(p(3), p(2)).trust), (0, 0));
    }

    #[test]
    fn a_second_teller_raises_confidence() {
        let mut m = Minds::new(3);
        let c = theft(0);
        m.tell(p(0), p(2), c, NOW);
        let before = pc(&m, 2, &c);
        assert_eq!(m.tell(p(1), p(2), c, NOW), Heard::Known);
        assert!(pc(&m, 2, &c) > before);
        m.tell(p(0), p(2), c, NOW);
        assert!(pc(&m, 2, &c) <= pct(95));
    }

    #[test]
    fn distrust_leaves_less_confidence() {
        let mut m = Minds::new(3);
        m.adjust(p(1), p(0), 0, 0, 80);
        m.adjust(p(2), p(0), 0, 0, -80);
        m.tell(p(0), p(1), theft(0), NOW);
        m.tell(p(0), p(2), theft(0), NOW);
        assert!(pc(&m, 1, &theft(0)) > pc(&m, 2, &theft(0)));
    }

    #[test]
    fn fade_drops_old_weak_hearsay() {
        let mut m = Minds::new(3);
        let mut weak = saw(theft(0));
        weak.evidence = Evidence::Hearsay;
        weak.confidence = Unit::from_percent(20);
        m.learn(p(0), weak);
        m.learn(p(1), saw(theft(1)));
        let mut strong = weak;
        strong.claim = theft(2);
        strong.confidence = Unit::from_percent(60);
        m.learn(p(0), strong);
        let later = NOW.plus(4 * GameTime::DAY);
        m.fade(later);
        let once = m.hash();
        m.fade(later);
        assert_eq!(m.hash(), once);
        assert_eq!(m.beliefs(p(0)).len(), 1);
        assert_eq!(m.beliefs(p(1)).len(), 1);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.beliefs(p(0)).is_empty() && m.beliefs(p(1)).len() == 1);
    }

    #[test]
    fn hash_follows_the_sequence() {
        let run = |extra: bool| {
            let mut m = Minds::new(3);
            m.tell(p(0), p(1), theft(0), NOW);
            if extra {
                m.adjust(p(1), p(2), 1, 0, 0);
            }
            m.hash()
        };
        assert_eq!(run(false), run(false));
        assert_ne!(run(false), run(true));
    }
}

#[cfg(test)]
mod report_tests {
    use super::*;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Claim {
        Claim::Did { who: p(who), what: DeedKind::Theft, to: Some(p(9)), place: PlaceId(1), day: 5 }
    }

    #[test]
    fn tell_reports_new_and_known() {
        let mut m = Minds::new(3);
        let t = m.tell_reported(p(0), p(1), theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::New, true, None));
        let t = m.tell_reported(p(2), p(1), theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::Known, false, None));
    }

    #[test]
    fn a_refutation_names_the_belief_that_clashed() {
        let mut m = Minds::new(3);
        let truth = theft(2);
        let seen = Belief { claim: truth, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW };
        assert_eq!(m.learn(p(1), seen), Learnt::New);
        let t = m.tell_reported(p(0), p(1), theft(0), NOW);
        assert_eq!(t.heard, Heard::Refuted { liar: p(0) });
        assert!(!t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(truth));
        assert!(matches!(m.learn(p(1), seen), Learnt::Replaced { old } if old.claim == truth));
    }

    #[test]
    fn a_doubt_names_the_clashing_belief_too() {
        let mut m = Minds::new(4);
        m.tell(p(0), p(3), theft(1), NOW);
        let t = m.tell_reported(p(2), p(3), theft(2), NOW);
        assert_eq!(t.heard, Heard::Doubted);
        assert!(t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(theft(1)));
    }

    #[test]
    fn witnessing_reports_who_gained_a_belief() {
        let mut m = Minds::new(5);
        let deed = Deed { who: p(0), what: DeedKind::Beating, to: Some(p(1)), place: PlaceId(1), at: world::Pos { x: 0, y: 0 }, day: 5 };
        let on = |who, steps| Onlooker { who: p(who), steps, senses: 0, busy: false };
        m.learn(p(3), Belief { claim: deed.claim(), confidence: Unit::ONE, evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW });
        let w = m.witness_reported(&deed, &[on(2, 1), on(3, 1), on(4, 30)], false, 7, NOW);
        assert_eq!(w.seen, vec![p(2), p(3)]);
        assert_eq!(w.newly, vec![p(2)]);
    }
}
