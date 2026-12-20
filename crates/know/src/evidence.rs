//! Evidence carried by one contribution and changes to a holder's memory.

use super::Memory;
use crate::claim::Claim;
use kernel::{AccountId, Hash64, PersonId, SourceId, Unit};
use std::{collections::BTreeMap, ops::Deref};
use crate::held::Held;
use world::Facet;

const MAX_ORIGINS: usize = 4;
const ALL_ROLES: u8 = (1 << Facet::ALL.len()) - 1;

pub(super) fn role_bit(role: Facet) -> u8 { 1 << role as u8 }

pub(super) fn role_is_stated(claim: &Claim, role: Facet) -> bool {
    claim.role_stated(role)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Origin {
    Observed(SourceId, PersonId),
    External(SourceId),
    Asserted(PersonId),
    Unattributed,
}

impl Origin {
    fn overlaps(self, other: Self) -> bool {
        self == other || matches!((self, other), (Self::Observed(_, a), Self::Asserted(b)) | (Self::Asserted(a), Self::Observed(_, b)) if a == b)
    }

    fn hash_into(self, h: &mut Hash64) {
        match self {
            Self::Observed(id, who) => { h.u8(0).u32(id.0).u32(who.0); }
            Self::External(id) => { h.u8(3).u32(id.0); }
            Self::Asserted(who) => { h.u8(1).u32(who.0); }
            Self::Unattributed => { h.u8(2); }
        }
    }
}

/// A root may support several roles. Overflow makes the affected role
/// ineligible for further independence credit.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub(super) struct Origins {
    roots: Vec<(Origin, u8)>,
    overflow: u8,
}

impl Origins {
    pub(super) fn one(origin: Origin) -> Self {
        Self { roots: vec![(origin, ALL_ROLES)], overflow: 0 }
    }

    fn add(&mut self, origin: Origin, roles: u8) {
        let mut added = 0;
        for role in Facet::ALL {
            let bit = role_bit(role);
            if roles & bit == 0 { continue; }
            let sources = self.roots.iter().filter(|(_, seen)| seen & bit != 0);
            if sources.clone().any(|(old, _)| old.overlaps(origin)) { continue; }
            if sources.count() < MAX_ORIGINS { added |= bit; } else { self.overflow |= bit; }
        }
        if added != 0 {
            if let Some((_, roles)) = self.roots.iter_mut().find(|(old, _)| *old == origin) {
                *roles |= added;
            } else {
                self.roots.push((origin, added));
            }
        }
    }

    pub(super) fn join_role(&mut self, other: &Self, role: Facet) {
        let bit = role_bit(role);
        self.overflow |= other.overflow & bit;
        for &(origin, roles) in &other.roots {
            self.add(origin, roles & bit);
        }
    }

    pub(super) fn join(&mut self, other: &Self) {
        self.overflow |= other.overflow;
        for &(origin, roles) in &other.roots {
            self.add(origin, roles);
        }
    }

    pub(super) fn adds_independent(&self, known: &Self, role: Facet) -> bool {
        let bit = role_bit(role);
        if (self.overflow | known.overflow) & bit != 0 { return false; }
        let carried = |&(_, mask): &&(Origin, u8)| mask & bit != 0;
        let seen = known.roots.iter().filter(carried);
        if seen.clone().count() >= MAX_ORIGINS || seen.clone().any(|(origin, _)| *origin == Origin::Unattributed) {
            return false;
        }
        self.roots.iter().filter(carried).any(|(root, _)| {
            *root != Origin::Unattributed && !seen.clone().any(|(old, _)| old.overlaps(*root))
        })
    }

    /// Partial credit: nothing attributed to the same person or observation
    /// as what is known, but one side's root is unknown, so independence is
    /// neither shown nor refuted. Only the incoming side's unknown root can
    /// earn it, and only while the known side holds no unknown root yet.
    pub(super) fn adds_possible(&self, known: &Self, role: Facet) -> bool {
        let bit = role_bit(role);
        if (self.overflow | known.overflow) & bit != 0 { return false; }
        let carried = |&(_, mask): &&(Origin, u8)| mask & bit != 0;
        let seen = known.roots.iter().filter(carried);
        if seen.clone().count() >= MAX_ORIGINS || seen.clone().any(|(o, _)| *o == Origin::Unattributed) {
            return false;
        }
        let mine = || self.roots.iter().filter(carried);
        mine().any(|(o, _)| *o == Origin::Unattributed)
            && !mine().any(|(root, _)| *root != Origin::Unattributed && seen.clone().any(|(old, _)| old.overlaps(*root)))
    }

    /// How many distinct roots stand behind one role, whether one of them is unattributed (lineage
    /// incomplete: counted apart, never as a witness) and whether more were dropped at the cap.
    pub(super) fn count(&self, role: Facet) -> (usize, bool, bool) {
        let bit = role_bit(role);
        let carried = || self.roots.iter().filter(|&&(_, mask)| mask & bit != 0);
        let unknown = carried().any(|&(o, _)| o == Origin::Unattributed);
        (carried().filter(|&&(o, _)| o != Origin::Unattributed).count(), unknown, self.overflow & bit != 0)
    }

    pub(super) fn hash_into(&self, h: &mut Hash64) {
        h.u8(self.overflow).u32(self.roots.len() as u32);
        for &(origin, roles) in &self.roots {
            origin.hash_into(h);
            h.u8(roles);
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) struct Source {
    pub(super) held: Held,
    pub(super) origins: Origins,
    pub(super) credited: Origins,
    confidence: [Unit; Facet::ALL.len()],
    /// Set once the source lost confidence because its teller was found false (`Minds::discredit`);
    /// a second finding about the same source costs it nothing more. Hashed only when set.
    pub(super) discredited: bool,
}

impl Deref for Source {
    type Target = Held;
    fn deref(&self) -> &Held { &self.held }
}

impl Source {
    pub(super) fn new(held: Held, origins: Origins) -> Self {
        let confidence = [held.confidence; Facet::ALL.len()];
        Self { held, origins, credited: Origins::default(), confidence, discredited: false }
    }

    pub(super) fn role_confidence(&self, role: Facet) -> Unit { self.confidence[role as usize] }

    pub(super) fn set_confidence(&mut self, confidence: Unit) {
        self.held.confidence = confidence;
        self.confidence.fill(confidence);
    }

    pub(super) fn replace(&mut self, held: Held) {
        if self.held.confidence != held.confidence {
            self.confidence.fill(held.confidence);
        }
        self.held = held;
    }

    pub(super) fn set_claim(&mut self, claim: Claim) {
        self.held.claim = claim;
    }

    pub(super) fn combine(&mut self, other: &Self) {
        self.origins.join(&other.origins);
        self.credited.join(&other.credited);
        self.discredited |= other.discredited;
        for (a, &b) in self.confidence.iter_mut().zip(&other.confidence) { *a = (*a).max(b); }
        self.recompute_confidence();
    }

    pub(super) fn corroborate(&mut self, role: Facet, origins: &Origins, boost: Unit, cap: Unit) {
        self.credited.join_role(origins, role);
        let confidence = &mut self.confidence[role as usize];
        *confidence = (*confidence).max(confidence.saturating_add(boost).min(cap));
        self.recompute_confidence();
    }

    pub(super) fn recompute_confidence(&mut self) {
        if let Some(value) = Facet::ALL.into_iter().filter(|&r| role_is_stated(&self.held.claim, r)).map(|r| self.role_confidence(r)).min() {
            self.held.confidence = value;
        }
    }

    pub(super) fn hash_into(&self, h: &mut Hash64) {
        self.held.claim.hash_into(h);
        h.u16(self.held.confidence.0).u8(self.evidence as u8).u8(self.hops).u64(self.acquired.0).u8(self.worn);
        h.u64(self.teller.map_or(u64::MAX, |p| u64::from(p.0))).u64(self.via.map_or(u64::MAX, |p| u64::from(p.0)));
        for confidence in self.confidence { h.u16(confidence.0); }
        self.origins.hash_into(h);
        self.credited.hash_into(h);
        if self.discredited { h.u8(0xD1); }
    }
}

/// A net change to one holder's supported memory since the last drain.
/// Equal visible beliefs can carry different sources or role confidence.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BeliefChange {
    pub who: PersonId,
    pub account: Option<AccountId>,
    pub before: Option<Held>,
    pub after: Option<Held>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Snapshot {
    view: Held,
    support: u64,
    account: Option<AccountId>,
}

type PendingChanges = BTreeMap<(PersonId, AccountId), (Option<Snapshot>, Option<Snapshot>)>;

#[derive(Clone, Default, Debug)]
pub(super) struct Changes {
    current: BTreeMap<PersonId, BTreeMap<AccountId, Snapshot>>,
    pending: PendingChanges,
}

impl Changes {
    fn snapshot(who: usize, list: &[Memory]) -> (PersonId, BTreeMap<AccountId, Snapshot>) {
        let memory = list.iter().map(|m| {
            let mut h = Hash64::new();
            for source in &m.sources { source.hash_into(&mut h); }
            (m.id, Snapshot { view: m.view.clone(), support: h.finish(), account: m.account })
        }).collect();
        (PersonId(who as u32), memory)
    }

    pub(super) fn new(memories: &[Vec<Memory>]) -> Self {
        Self { current: memories.iter().enumerate().map(|(who, list)| Self::snapshot(who, list)).collect(), pending: BTreeMap::new() }
    }

    pub(super) fn refresh(&mut self, who: PersonId, list: &[Memory]) {
        let (_, new) = Self::snapshot(who.index(), list);
        let old = self.current.insert(who, new).unwrap_or_default();
        let new = &self.current[&who];
        for (&account, before) in &old {
            Self::note(&mut self.pending, (who, account), Some(before.clone()), new.get(&account).cloned());
        }
        for (&account, after) in new {
            if !old.contains_key(&account) {
                Self::note(&mut self.pending, (who, account), None, Some(after.clone()));
            }
        }
    }

    fn note(pending: &mut PendingChanges, key: (PersonId, AccountId), before: Option<Snapshot>, after: Option<Snapshot>) {
        if before == after { return; }
        let first = pending.get(&key).map_or(before, |entry| entry.0.clone());
        if first == after { pending.remove(&key); } else { pending.insert(key, (first, after)); }
    }

    pub(super) fn take(&mut self) -> Vec<BeliefChange> {
        std::mem::take(&mut self.pending).into_iter().map(|((who, _), (before, after))| {
            let account = after.as_ref().or(before.as_ref()).and_then(|b| b.account);
            BeliefChange { who, account, before: before.map(|b| b.view), after: after.map(|b| b.view) }
        }).collect()
    }
}
