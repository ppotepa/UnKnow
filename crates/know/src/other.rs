//! Trust in others and a first-order estimate of what they know (wave O07, S2).
//!
//! Trust is directed and domain-specific: `Trust { holder, about, domain }`
//! counts the successes and failures the holder has perceived. It moves only
//! on resolved evidence: a report the holder heard and later checked against
//! their own observation, or a promise seen kept or broken. A report never
//! checked changes nothing.
//!
//! Estimate: a Beta(1,1) prior, so with `s` successes and `f` failures the
//! mean is `(s+1)/(s+f+2)` and the uncertainty is `2/(s+f+2)` (1 with no
//! evidence, falling as evidence counts). Both are fixed point.
//!
//! `OtherView` is what the holder believes about another person's knowledge,
//! needs and tastes. Entries come only from what the holder perceived: seeing
//! the other observe something, hearing the other say it, or being told by a
//! third party. Nothing here takes or reads the other person's own beliefs.
//! Every entry has its own root and every list is bounded; the oldest goes.

use super::{state::{StateKey, Stability}, Minds};
use kernel::{Fx, GameTime, Hash64, PersonId};
use std::collections::BTreeMap;

/// Trust records per holder; the one with least evidence, then oldest, goes first.
pub const MAX_TRUST: usize = 64;
/// Counts are halved together when either reaches this, so old evidence fades.
pub const COUNT_CAP: u16 = 200;
/// Heard reports awaiting a check, per holder.
pub const MAX_PENDING: usize = 16;
/// People the holder keeps a view of.
pub const MAX_VIEWS: usize = 32;
/// Entries per list in one view.
pub const MAX_ENTRIES: usize = 24;
/// A report is resolved by an observation of the state within this many seconds of it.
pub const RESOLVE_WINDOW: u64 = GameTime::DAY;
/// A later look at a changeable state overtakes a report only when it came more than this long after it: a look within the
/// hour finds the stock the report spoke of, so a different count is a false report, not a change.
pub const CHANGE_SPAN: u64 = GameTime::HOUR;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum TrustDomain { StockReport, Promise, Price, Gossip, Directions }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trust {
    pub holder: PersonId,
    pub about: PersonId,
    pub domain: TrustDomain,
    pub successes: u16,
    pub failures: u16,
}

impl Trust {
    /// `(mean, uncertainty)`, both in `0..=1`.
    pub fn estimate(&self) -> (Fx, Fx) {
        let (s, f) = (i32::from(self.successes), i32::from(self.failures));
        (Fx::from_ratio(s + 1, s + f + 2), Fx::from_ratio(2, s + f + 2))
    }
}

/// How one heard report stood against the holder's own sight of the state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    /// The state was as reported: trust in the reporter rises.
    Confirmed,
    /// The holder saw the state as of the report's moment, and it was not so: trust falls.
    Contradicted,
    /// The state seen later differs, and it can change: no one is to blame, no trust moves.
    Superseded,
}

/// A heard report settled by the holder's own sight: who said it, and what came of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Verdict {
    pub reporter: PersonId,
    pub domain: TrustDomain,
    pub key: StateKey,
    pub reported: i32,
    pub seen: i32,
    pub outcome: Outcome,
}

/// How an entry reached the holder.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Via { Saw, Heard, Told(PersonId) }

/// How long a belief that another person was informed stands before it is only a memory.
pub const INFORMED_FOR: u64 = GameTime::DAY;

/// What the holder takes another person to know of one thing: the holder's picture only.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Awareness {
    /// Nothing in the holder's view says the other knows it.
    Unknown,
    /// The holder believes the other was informed within `INFORMED_FOR`.
    Informed { via: Via, learnt_at: GameTime },
    /// The holder believed it once, longer ago than that: a reminder, not news.
    Lapsed { via: Via, learnt_at: GameTime },
}

impl Awareness {
    /// Whether saying it would add anything: not while the other is believed informed.
    pub fn needs_telling(self) -> bool {
        !matches!(self, Awareness::Informed { .. })
    }

    /// Whether it needs saying in full, with what it rests on: only to one believed ignorant of it.
    pub fn needs_explaining(self) -> bool {
        matches!(self, Awareness::Unknown)
    }
}

/// What a person is claimed to know, need or like.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Claim {
    Knows(StateKey),
    Needs(StateKey),
    /// A taste for `what` (a code chosen by the caller); `like` is -1, 0 or 1.
    Likes { what: u16, like: i8 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Entry {
    pub claim: Claim,
    pub learnt_at: GameTime,
    pub via: Via,
    /// Unique to this entry's origin; never shared.
    pub root: u32,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct OtherView {
    pub knows: Vec<Entry>,
    pub needs: Vec<Entry>,
    pub tastes: Vec<Entry>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Pending { reporter: PersonId, domain: TrustDomain, key: StateKey, value: i32, held_at: GameTime, heard_at: GameTime }

#[derive(Clone, Debug, Default)]
pub(crate) struct Others {
    trust: BTreeMap<(PersonId, PersonId, TrustDomain), (u16, u16, GameTime)>,
    pending: BTreeMap<PersonId, Vec<Pending>>,
    views: BTreeMap<(PersonId, PersonId), OtherView>,
    next_root: u32,
}

impl Others {
    /// Drops every trust record, pending report and view that has `who` as holder or as the other person.
    pub(crate) fn forget(&mut self, who: PersonId) {
        self.trust.retain(|&(a, b, _), _| a != who && b != who);
        self.views.retain(|&(a, b), _| a != who && b != who);
        self.pending.remove(&who);
        for list in self.pending.values_mut() { list.retain(|p| p.reporter != who); }
    }

    pub(crate) fn is_empty(&self) -> bool { self.trust.is_empty() && self.views.is_empty() && self.pending.is_empty() }

    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        h.u64(0x4F54_4852).u64(self.trust.len() as u64);
        for ((a, b, d), (s, f, t)) in &self.trust { h.u32(a.0).u32(b.0).u8(*d as u8).u16(*s).u16(*f).u64(t.0); }
        h.u64(self.pending.len() as u64);
        for (who, list) in &self.pending {
            h.u32(who.0).u32(list.len() as u32);
            for p in list { h.u32(p.reporter.0).u8(p.domain as u8).u16(p.key.kind).u32(p.key.subject).u32(p.value as u32).u64(p.held_at.0).u64(p.heard_at.0); }
        }
        h.u64(self.views.len() as u64).u32(self.next_root);
        for ((a, b), v) in &self.views {
            h.u32(a.0).u32(b.0);
            for list in [&v.knows, &v.needs, &v.tastes] {
                h.u32(list.len() as u32);
                for e in list {
                    match e.claim {
                        Claim::Knows(k) | Claim::Needs(k) => { h.u8(0).u16(k.kind).u32(k.subject); }
                        Claim::Likes { what, like } => { h.u8(1).u16(what).u8(like as u8); }
                    }
                    let (via, who) = match e.via { Via::Saw => (0, 0), Via::Heard => (1, 0), Via::Told(p) => (2, p.0) };
                    h.u64(e.learnt_at.0).u8(via).u32(who).u32(e.root);
                }
            }
        }
    }

    fn bump(&mut self, holder: PersonId, about: PersonId, domain: TrustDomain, success: bool, now: GameTime) {
        let e = self.trust.entry((holder, about, domain)).or_insert((0, 0, now));
        if success { e.0 += 1 } else { e.1 += 1 }
        if e.0 >= COUNT_CAP || e.1 >= COUNT_CAP { e.0 /= 2; e.1 /= 2; }
        e.2 = now;
        let mine: Vec<_> = self.trust.range((holder, PersonId(0), TrustDomain::StockReport)..=(holder, PersonId(u32::MAX), TrustDomain::Directions)).map(|(k, v)| (v.0 + v.1, v.2, *k)).collect();
        if mine.len() > MAX_TRUST {
            if let Some(&(_, _, k)) = mine.iter().min() { self.trust.remove(&k); }
        }
    }

    fn put(&mut self, holder: PersonId, about: PersonId, claim: Claim, via: Via, now: GameTime) {
        self.next_root = self.next_root.wrapping_add(1);
        let root = self.next_root;
        if !self.views.contains_key(&(holder, about)) {
            let mine: Vec<_> = self.views.range((holder, PersonId(0))..=(holder, PersonId(u32::MAX))).map(|(k, v)| (v.latest(), *k)).collect();
            if mine.len() >= MAX_VIEWS {
                if let Some(&(_, k)) = mine.iter().min() { self.views.remove(&k); }
            }
        }
        let v = self.views.entry((holder, about)).or_default();
        let list = match claim { Claim::Knows(_) => &mut v.knows, Claim::Needs(_) => &mut v.needs, Claim::Likes { .. } => &mut v.tastes };
        let same = |c: &Claim| match (c, &claim) {
            (Claim::Knows(a), Claim::Knows(b)) | (Claim::Needs(a), Claim::Needs(b)) => a == b,
            (Claim::Likes { what: a, .. }, Claim::Likes { what: b, .. }) => a == b,
            _ => false,
        };
        list.retain(|e| !same(&e.claim));
        list.push(Entry { claim, learnt_at: now, via, root });
        if list.len() > MAX_ENTRIES {
            let oldest = (0..list.len()).min_by_key(|&i| (list[i].learnt_at, list[i].root)).unwrap_or(0);
            list.remove(oldest);
        }
    }
}

impl OtherView {
    fn latest(&self) -> GameTime {
        [&self.knows, &self.needs, &self.tastes].iter().flat_map(|l| l.iter().map(|e| e.learnt_at)).max().unwrap_or_default()
    }
}

impl Minds {
    /// Trust of `holder` in `about` on `domain`; no evidence gives an empty record.
    pub fn trust(&self, holder: PersonId, about: PersonId, domain: TrustDomain) -> Trust {
        let (successes, failures, _) = self.others.trust.get(&(holder, about, domain)).copied().unwrap_or((0, 0, GameTime(0)));
        Trust { holder, about, domain, successes, failures }
    }

    /// The holder saw a promise of `about` kept or broken.
    pub fn note_promise(&mut self, holder: PersonId, about: PersonId, kept: bool, now: GameTime) {
        self.others.bump(holder, about, TrustDomain::Promise, kept, now);
    }

    /// The holder perceived an outcome of `about` on `domain` directly.
    pub fn note_outcome(&mut self, holder: PersonId, about: PersonId, domain: TrustDomain, success: bool, now: GameTime) {
        self.others.bump(holder, about, domain, success, now);
    }

    /// The holder heard `reporter` report that the state `key` held `value` at `held_at`.
    /// This changes no trust until the holder observes the state themselves.
    #[allow(clippy::too_many_arguments)]
    pub fn note_report_heard(&mut self, holder: PersonId, reporter: PersonId, domain: TrustDomain, key: StateKey, value: i32, held_at: GameTime, now: GameTime) {
        let list = self.others.pending.entry(holder).or_default();
        list.retain(|p| !(p.reporter == reporter && p.key == key));
        list.push(Pending { reporter, domain, key, value, held_at, heard_at: now });
        if list.len() > MAX_PENDING {
            let oldest = (0..list.len()).min_by_key(|&i| (list[i].heard_at, i)).unwrap_or(0);
            list.remove(oldest);
        }
    }

    /// After the holder observed `key` (`observe_state`): checks every heard
    /// report on it against the holder's own first-hand account. A report
    /// within `RESOLVE_WINDOW` of what the holder saw is confirmed or
    /// contradicted and moves trust; others stay unresolved. Returns how many resolved
    /// (`verify_reports` says how each one stood).
    pub fn resolve_reports(&mut self, holder: PersonId, key: StateKey, now: GameTime) -> usize {
        self.verify_reports(holder, key, now).len()
    }

    /// `resolve_reports`, naming each report settled and how it stood. A report that differs from
    /// what the holder saw is `Contradicted` (and costs its reporter trust) only when the holder
    /// saw the state as of the report's own moment, or the state does not change. A mutable state
    /// seen later than the report held may simply have changed: the report is `Superseded`, leaves
    /// the pending list and moves no trust. A report is settled once: it leaves the list, so a
    /// repeated check of the same sight finds nothing more to count.
    pub fn verify_reports(&mut self, holder: PersonId, key: StateKey, now: GameTime) -> Vec<Verdict> {
        let Some(own) = self.state_accounts(holder, key, now).into_iter().find(|v| v.teller.is_none() && v.evidence >= world::Evidence::Witnessed) else { return Vec::new() };
        let Some(seen) = own.value else { return Vec::new() };
        let Some(list) = self.others.pending.get_mut(&holder) else { return Vec::new() };
        let (due, rest): (Vec<_>, Vec<_>) = std::mem::take(list).into_iter().partition(|p| {
            p.key == key && own.held_at.0.abs_diff(p.held_at.0) <= RESOLVE_WINDOW && own.learnt_at >= p.heard_at
        });
        *list = rest;
        if list.is_empty() { self.others.pending.remove(&holder); }
        let mut verdicts = Vec::with_capacity(due.len());
        for p in &due {
            let outcome = if p.value == seen {
                Outcome::Confirmed
            } else if own.stability == Stability::Mutable && own.held_at.0.saturating_sub(p.held_at.0) > CHANGE_SPAN {
                Outcome::Superseded
            } else {
                Outcome::Contradicted
            };
            match outcome {
                Outcome::Confirmed => self.others.bump(holder, p.reporter, p.domain, true, now),
                Outcome::Contradicted => self.others.bump(holder, p.reporter, p.domain, false, now),
                Outcome::Superseded => {}
            }
            verdicts.push(Verdict { reporter: p.reporter, domain: p.domain, key, reported: p.value, seen, outcome });
        }
        verdicts
    }

    /// The holder believes `about` knows `key`, and since when. Reads only the holder's view.
    pub fn believes_knows(&self, holder: PersonId, about: PersonId, key: StateKey) -> Option<Entry> {
        self.others.views.get(&(holder, about))?.knows.iter().copied().find(|e| e.claim == Claim::Knows(key))
    }

    /// What the holder has reason to think `about` already knows of `key` at `now`. It reads only the
    /// holder's own view, as `believes_knows` does, so what `about` really knows changes nothing.
    pub fn awareness(&self, holder: PersonId, about: PersonId, key: StateKey, now: GameTime) -> Awareness {
        match self.believes_knows(holder, about, key) {
            None => Awareness::Unknown,
            Some(e) if now.since(e.learnt_at) <= INFORMED_FOR => Awareness::Informed { via: e.via, learnt_at: e.learnt_at },
            Some(e) => Awareness::Lapsed { via: e.via, learnt_at: e.learnt_at },
        }
    }

    /// Everything the holder believes of `about`.
    pub fn other_view(&self, holder: PersonId, about: PersonId) -> OtherView {
        self.others.views.get(&(holder, about)).cloned().unwrap_or_default()
    }

    /// The holder saw `about` observe `key` (both present when it happened).
    pub fn note_saw_observe(&mut self, holder: PersonId, about: PersonId, key: StateKey, now: GameTime) {
        if holder != about { self.others.put(holder, about, Claim::Knows(key), Via::Saw, now); }
    }

    /// The holder heard `about` say it themselves.
    pub fn note_heard_say(&mut self, holder: PersonId, about: PersonId, claim: Claim, now: GameTime) {
        if holder != about { self.others.put(holder, about, claim, Via::Heard, now); }
    }

    /// `source` told the holder about `about`'s knowledge, need or taste.
    pub fn note_told(&mut self, holder: PersonId, source: PersonId, about: PersonId, claim: Claim, now: GameTime) {
        if holder != about && holder != source { self.others.put(holder, about, claim, Via::Told(source), now); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::Stability;

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);
    const C: PersonId = PersonId(2);
    const K: StateKey = StateKey { kind: 1, subject: 7 };
    fn t(day: u64) -> GameTime { GameTime(day * GameTime::DAY) }

    /// B reports stock; A later looks and finds it right or wrong.
    fn report(m: &mut Minds, value: i32, seen: i32, day: u64) {
        m.note_report_heard(A, B, TrustDomain::StockReport, K, value, t(day), t(day));
        m.observe_state(A, K, seen, t(day), t(day), Stability::Mutable);
        assert_eq!(m.resolve_reports(A, K, t(day)), 1);
    }

    #[test]
    fn t29_trust_is_directed_and_domain_specific() {
        let mut m = Minds::new(3);
        for d in 1..=3 { report(&mut m, 5, 5, d); }
        m.note_promise(A, B, false, t(4));
        m.note_promise(A, B, false, t(5));
        let stock = m.trust(A, B, TrustDomain::StockReport).estimate();
        let promise = m.trust(A, B, TrustDomain::Promise).estimate();
        assert!(stock.0 > Fx::from_ratio(3, 4) && promise.0 < Fx::from_ratio(1, 3));
        assert!(stock.1 < Fx::ONE);
        let back = m.trust(B, A, TrustDomain::StockReport);
        assert_eq!((back.successes, back.failures), (0, 0));
        assert_eq!(back.estimate(), (Fx::from_ratio(1, 2), Fx::ONE));
        assert_eq!(m.trust(A, B, TrustDomain::Price).successes, 0);
    }

    #[test]
    fn contradicted_report_lowers_trust() {
        let mut m = Minds::new(3);
        report(&mut m, 5, 2, 1);
        let t = m.trust(A, B, TrustDomain::StockReport);
        assert_eq!((t.successes, t.failures), (0, 1));
    }

    #[test]
    fn unchecked_report_does_not_move_trust() {
        let mut m = Minds::new(3);
        let before = m.hash();
        m.note_report_heard(A, B, TrustDomain::StockReport, K, 5, t(1), t(1));
        assert_eq!(m.trust(A, B, TrustDomain::StockReport).successes + m.trust(A, B, TrustDomain::StockReport).failures, 0);
        // Seen far from the report's time: still unresolved.
        m.observe_state(A, K, 9, t(10), t(10), Stability::Mutable);
        assert_eq!(m.resolve_reports(A, K, t(10)), 0);
        let x = m.trust(A, B, TrustDomain::StockReport);
        assert_eq!((x.successes, x.failures), (0, 0));
        assert_ne!(before, m.hash());
    }

    #[test]
    fn t30_other_view_has_no_access_to_the_real_mind() {
        let mut m = Minds::new(3);
        m.observe_state(B, K, 5, t(1), t(1), Stability::Mutable);
        assert!(m.believes_knows(A, B, K).is_none());
        assert_eq!(m.other_view(A, B), OtherView::default());
        m.note_saw_observe(A, B, K, t(1));
        assert_eq!(m.believes_knows(A, B, K).unwrap().via, Via::Saw);
        let k2 = StateKey { kind: 2, subject: 1 };
        m.note_told(A, C, B, Claim::Knows(k2), t(2));
        assert_eq!(m.believes_knows(A, B, k2).unwrap().via, Via::Told(C));
        m.note_heard_say(A, B, Claim::Likes { what: 3, like: 1 }, t(3));
        assert_eq!(m.other_view(A, B).tastes.len(), 1);
        // The API is the whole surface: each call names holder and about but
        // never B's own beliefs; B's state is unchanged by any of it.
        assert_eq!(m.state(B, K, t(3)).unwrap().value, Some(5));
        assert!(m.believes_knows(B, A, K).is_none());
    }

    #[test]
    fn awareness_follows_the_holders_picture_alone() {
        let mut m = Minds::new(3);
        let now = t(1);
        assert_eq!(m.awareness(A, B, K, now), Awareness::Unknown);
        let before = m.awareness(A, B, K, now);
        // B's own beliefs, however they are toggled, are not read: the same answer each time.
        m.observe_state(B, K, 5, now, now, Stability::Mutable);
        assert_eq!(m.awareness(A, B, K, now), before);
        m.observe_state(B, K, 0, t(2), t(2), Stability::Mutable);
        assert_eq!(m.awareness(A, B, K, now), before);
        // What A saw B observe is A's own picture, and it changes the answer.
        m.note_saw_observe(A, B, K, now);
        assert_eq!(m.awareness(A, B, K, now), Awareness::Informed { via: Via::Saw, learnt_at: now });
        // The same picture is read the same whatever B holds afterwards.
        m.observe_state(B, K, 9, t(3), t(3), Stability::Mutable);
        assert_eq!(m.awareness(A, B, K, now), Awareness::Informed { via: Via::Saw, learnt_at: now });
        // Another thing, and another person, are not covered by it.
        assert_eq!(m.awareness(A, B, StateKey { kind: 2, subject: 1 }, now), Awareness::Unknown);
        assert_eq!(m.awareness(A, C, K, now), Awareness::Unknown);
        assert_eq!(m.awareness(B, A, K, now), Awareness::Unknown);
    }

    #[test]
    fn what_is_believed_informed_needs_no_telling_and_the_unknown_needs_explaining() {
        let mut m = Minds::new(3);
        let now = t(1);
        let unknown = m.awareness(A, B, K, now);
        assert!(unknown.needs_telling() && unknown.needs_explaining());
        m.note_heard_say(A, B, Claim::Knows(K), now);
        let informed = m.awareness(A, B, K, now);
        assert!(matches!(informed, Awareness::Informed { via: Via::Heard, .. }));
        assert!(!informed.needs_telling() && !informed.needs_explaining());
        // A day and a bit later the belief is a memory: a reminder may be given, without the explanation.
        let later = GameTime(now.0 + INFORMED_FOR + 1);
        let lapsed = m.awareness(A, B, K, later);
        assert!(matches!(lapsed, Awareness::Lapsed { via: Via::Heard, .. }));
        assert!(lapsed.needs_telling() && !lapsed.needs_explaining());
        // On the last second of the window it still stands.
        assert!(matches!(m.awareness(A, B, K, GameTime(now.0 + INFORMED_FOR)), Awareness::Informed { .. }));
        // Awareness never moves the holder's picture: reading it leaves the hash alone.
        let h = m.hash();
        let _ = m.awareness(A, B, K, later);
        assert_eq!(h, m.hash());
    }

    #[test]
    fn bounded_and_deterministic() {
        let run = || {
            let mut m = Minds::new(3);
            for i in 0..100u32 {
                m.note_saw_observe(A, B, StateKey { kind: 1, subject: i }, t(u64::from(i)));
                m.note_report_heard(A, B, TrustDomain::Gossip, StateKey { kind: 2, subject: i }, 1, t(1), t(u64::from(i)));
            }
            for _ in 0..500 { m.note_promise(A, B, true, t(1)); }
            m
        };
        let (a, b) = (run(), run());
        assert_eq!(a.hash(), b.hash());
        let v = a.other_view(A, B);
        assert_eq!(v.knows.len(), MAX_ENTRIES);
        assert!(v.knows.iter().all(|e| matches!(e.claim, Claim::Knows(k) if k.subject >= 100 - MAX_ENTRIES as u32)));
        assert!(a.others.pending[&A].len() <= MAX_PENDING);
        assert!(a.trust(A, B, TrustDomain::Promise).successes < COUNT_CAP);
        let roots: std::collections::BTreeSet<_> = v.knows.iter().map(|e| e.root).collect();
        assert_eq!(roots.len(), v.knows.len());
    }

    #[test]
    fn old_hash_unchanged_when_unused() {
        assert_eq!(Minds::new(3).hash(), Minds::new(3).hash());
        assert!(Minds::new(3).others.is_empty());
    }
}

#[cfg(test)]
mod verdict_tests {
    use super::*;

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);
    const C: PersonId = PersonId(2);
    const K: StateKey = StateKey { kind: 1, subject: 7 };
    fn t(day: u64) -> GameTime { GameTime(day * GameTime::DAY) }

    /// B tells A and C that the shelf held 5 at day 1; only A looks, `hours` later, and sees `seen`.
    fn heard_by_two_seen_by_one(seen: i32, hours: u64, stability: Stability) -> (Minds, Vec<Verdict>) {
        let mut m = Minds::new(3);
        for holder in [A, C] {
            m.note_report_heard(holder, B, TrustDomain::StockReport, K, 5, t(1), t(1));
        }
        let at = GameTime(t(1).0 + hours * GameTime::HOUR);
        m.observe_state(A, K, seen, at, at, stability);
        let verdicts = m.verify_reports(A, K, at);
        (m, verdicts)
    }

    fn record(m: &Minds, holder: PersonId) -> (u16, u16) {
        let x = m.trust(holder, B, TrustDomain::StockReport);
        (x.successes, x.failures)
    }

    #[test]
    fn a_false_report_costs_its_reporter_once_and_only_with_the_one_who_looked() {
        let (mut m, verdicts) = heard_by_two_seen_by_one(2, 0, Stability::Mutable);
        assert_eq!(verdicts, vec![Verdict { reporter: B, domain: TrustDomain::StockReport, key: K, reported: 5, seen: 2, outcome: Outcome::Contradicted }]);
        assert_eq!(record(&m, A), (0, 1));
        assert_eq!(record(&m, C), (0, 0), "C heard the same report and saw nothing: nothing moves");
        // The sight is checked again, and a report heard once is settled once.
        assert!(m.verify_reports(A, K, t(1)).is_empty());
        assert_eq!(m.resolve_reports(A, K, t(1)), 0);
        assert_eq!(record(&m, A), (0, 1));
        // C's report is still waiting for C's own look.
        assert!(m.others.pending.contains_key(&C));
    }

    #[test]
    fn a_report_overtaken_by_a_later_change_costs_its_reporter_nothing() {
        let (m, verdicts) = heard_by_two_seen_by_one(3, 5, Stability::Mutable);
        assert_eq!(verdicts.len(), 1);
        assert_eq!((verdicts[0].outcome, verdicts[0].reported, verdicts[0].seen), (Outcome::Superseded, 5, 3));
        assert_eq!(record(&m, A), (0, 0));
        assert!(!m.others.pending.contains_key(&A), "a superseded report leaves the list");
    }

    #[test]
    fn a_look_within_the_hour_finds_the_stock_the_report_spoke_of() {
        let mut m = Minds::new(3);
        m.note_report_heard(A, B, TrustDomain::StockReport, K, 9, t(1), t(1));
        let soon = GameTime(t(1).0 + 4 * 60);
        m.observe_state(A, K, 6, soon, soon, Stability::Mutable);
        let verdicts = m.verify_reports(A, K, soon);
        assert_eq!(verdicts.iter().map(|v| v.outcome).collect::<Vec<_>>(), vec![Outcome::Contradicted], "four minutes later is no change");
        assert_eq!(record(&m, A), (0, 1));
    }

    #[test]
    fn a_state_that_does_not_change_cannot_have_changed() {
        let (m, verdicts) = heard_by_two_seen_by_one(3, 5, Stability::Stable);
        assert_eq!(verdicts.iter().map(|v| v.outcome).collect::<Vec<_>>(), vec![Outcome::Contradicted]);
        assert_eq!(record(&m, A), (0, 1));
    }

    #[test]
    fn a_true_report_raises_trust_whenever_it_is_checked() {
        for hours in [0, 5] {
            let (m, verdicts) = heard_by_two_seen_by_one(5, hours, Stability::Mutable);
            assert_eq!(verdicts.iter().map(|v| v.outcome).collect::<Vec<_>>(), vec![Outcome::Confirmed], "after {hours} hours");
            assert_eq!(record(&m, A), (1, 0));
        }
    }
}
