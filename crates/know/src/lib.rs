//! Who knows what: the belief store, witnessing a deed, telling, finding a
//! lie out, and knowing less (FOUNDATION 7.1, 7.4; decision 35).
//!
//! What is believed is a claim (a message). A person who holds an exact claim also holds
//! every blurring of it. Two compatible fragments make a fuller view while
//! keeping their own sources. A bystander at the
//! edge of hearing, news worn down in the telling and a memory fading with age
//! all lower roles one step at a time.
#![forbid(unsafe_code)]

pub mod claim;
pub mod context;
pub mod episode;
pub mod lore;
pub mod other;
pub mod nested;
pub mod recall;
mod evidence;
mod standing;
pub mod state;

use evidence::{role_is_stated, Changes, Origin, Origins, Source};
pub use evidence::BeliefChange;
use kernel::{chance, draw_below, stream, AccountId, GameTime, Hash64, PersonId, SourceId, Unit};
use std::collections::BTreeMap;
use crate::claim::Claim;
use world::{Deed, Evidence, Facet, Relation};

mod fading;
pub mod fx;
mod held;
mod memory;
mod rules;
mod telling;
mod withdraw;

pub use held::Held;
pub use withdraw::{Retraction, SourceView};
use withdraw::Withdrawn;

pub use rules::contradicts_claims;
use memory::{new_memory_id, one_role, uncontested, Memory};

/// Separates the draws of knowing less from every other use of the talk stream.
const BLUR: u64 = 0x424C_5552;
/// A memory starts to blur after this many days, and loses one step every `FADE_EVERY` days.
const FADE_FROM: u64 = 4;
const FADE_EVERY: u64 = 2;
/// Heard news is dropped after this many days, or after `WEAK_DAYS` when held weakly.
const DROP_AFTER: u64 = 12;
const WEAK_DAYS: u64 = 3;
/// What concerns oneself or one's kin wears far more slowly: it starts to blur
/// after this many days, loses a step every `NEAR_EVERY` days, and is dropped
/// after `NEAR_DROP` days, never for being held weakly.
const NEAR_FROM: u64 = 12;
const NEAR_EVERY: u64 = 6;
const NEAR_DROP: u64 = 40;

/// How many steps away a person with these Senses sees all of a deed: half
/// as far in the dark, and half again when busy.
pub fn reach(senses: u8, dark: bool, busy: bool) -> u32 {
    let mut r = 2 + senses as u32;
    if dark {
        r /= 2;
    }
    if busy {
        r /= 2;
    }
    r
}

/// Whose draw it is: the world's seed, the person, and a salt that tells
/// this occasion from others.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Draw {
    pub seed: u64,
    pub who: PersonId,
    pub salt: u64,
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

/// The origins behind one facet of a held claim (`Minds::witnesses`): trust in a source,
/// confidence in a claim and the count of those who really know are three different things.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Witnesses {
    /// Distinct root observers or asserters; echoes and forwarded copies add none.
    pub independent: u8,
    /// Some report of unknown lineage stands behind the facet; it is never counted as a witness.
    pub unknown: bool,
    /// More origins were met than the store keeps, so no further independence is credited.
    pub capped: bool,
}

/// What a telling changed, for the game's record.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Told {
    /// How the listener took it.
    pub heard: Heard,
    /// True when the listener did not hold the frame before and holds it now.
    pub new_belief: bool,
    /// For `Doubted` and `Refuted`: the belief the listener already held that contradicts the frame.
    pub contradicted: Option<Held>,
}

/// Who saw a deed, and which of them gained a belief by it.
#[derive(Clone, PartialEq, Eq)]
pub struct Witnessed {
    pub event: Option<kernel::EventId>,
    /// Everyone who noticed, in ascending id order.
    pub seen: Vec<PersonId>,
    /// Those of them who did not hold the frame before.
    pub newly: Vec<PersonId>,
    /// What each of them took in, in the order of `seen`: the whole deed, or
    /// less of it from the edge of sight.
    pub took: Vec<Claim>,
}

impl std::fmt::Debug for Witnessed {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut result = formatter.debug_struct("Witnessed");
        if let Some(event) = self.event {
            result.field("event", &event);
        }
        result.field("seen", &self.seen).field("newly", &self.newly).field("took", &self.took).finish()
    }
}

/// What `learn_held` or `absorb_held` did to the listener's store.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Learnt {
    /// A belief in a frame not held before.
    New,
    /// A belief replaced one with the same frame; this was the old one.
    Replaced { old: Held },
    /// The frame merged with a fragment held before into one fuller belief;
    /// this was the fragment.
    Merged { old: Held },
}

/// A memory that faded: the frame it was, and what is left (none when forgotten).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Faded {
    pub who: PersonId,
    pub was: claim::Claim,
    pub now: Option<claim::Claim>,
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
    beliefs: Vec<Vec<Held>>,
    memories: Vec<Vec<Memory>>,
    /// Claims a teller gave and took back, by listener; see `withdraw`. Hashed only when not empty.
    withdrawn: Vec<Vec<Withdrawn>>,
    /// Who was told what, opt-in (`track_tellings`); see `withdraw`. Hashed only when on and not empty.
    gave: Option<withdraw::Gave>,
    next_memory: u32,
    next_origin: u32,
    changes: Option<Changes>,
    relations: BTreeMap<(PersonId, PersonId), Relation>,
    /// The same relations by holder: the holders sorted by id, each row sorted by the other person,
    /// so a lookup is two binary searches. Only holders with a relation have a row, so a far id
    /// costs one row, not every id below it. Derived from `relations`; never hashed.
    rows: Vec<(u32, Vec<(u32, Relation)>)>,
    /// Derived trust-graph scores; not simulation state and never hashed.
    standing: std::cell::OnceCell<Vec<u8>>,
    /// The kind code of each person, for blurring a person to their kind.
    kinds: Vec<u8>,
    /// Each person's own people (household and closest friends), whose
    /// affairs a person remembers as long as their own.
    kin: Vec<Vec<PersonId>>,
    /// Time-scoped beliefs about mutable or stable states (opt-in; see `state`).
    states: BTreeMap<(PersonId, state::StateKey), state::Fluent>,
    /// Trust in others and views of what they know (opt-in; see `other`).
    others: other::Others,
    /// Belief about belief to depth (opt-in; see `nested`).
    nested: nested::Nested,
    /// Recall counts and the keeping of rumours (opt-in; see `lore`).
    lore: Option<lore::Lore>,
}

impl Minds {
    /// One mind for each id from 0 to `people - 1`. The player is a person like any other.
    pub fn new(people: usize) -> Minds {
        Minds { beliefs: vec![Vec::new(); people], memories: vec![Vec::new(); people], withdrawn: vec![Vec::new(); people], gave: None, next_memory: 0, next_origin: 0, changes: None, relations: BTreeMap::new(), rows: Vec::new(), standing: std::cell::OnceCell::new(), kinds: vec![0; people], kin: vec![Vec::new(); people], states: BTreeMap::new(), others: other::Others::default(), nested: nested::Nested::default(), lore: None }
    }

    /// Begin watching from the current state, or discard pending changes and
    /// stop watching. Calling this again with the same setting has no effect.
    pub fn watch_changes(&mut self, enabled: bool) {
        if enabled && self.changes.is_none() {
            self.changes = Some(Changes::new(&self.memories));
        } else if !enabled {
            self.changes = None;
        }
    }

    /// Drain coalesced changes in holder and local memory order.
    pub fn take_changes(&mut self) -> Vec<BeliefChange> {
        self.changes.as_mut().map_or_else(Vec::new, Changes::take)
    }

    /// Sets a person's own people: those whose affairs they remember as their own.
    pub fn set_kin(&mut self, who: PersonId, kin: Vec<PersonId>) {
        if let Some(slot) = self.kin.get_mut(who.index()) {
            *slot = kin;
        }
    }

    /// A person's own people, as set by `set_kin`.
    pub fn kin_of(&self, who: PersonId) -> &[PersonId] {
        self.kin.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// Sets the kind of each person, indexed by id.
    pub fn set_kinds(&mut self, kinds: &[u8]) {
        for (slot, k) in self.kinds.iter_mut().zip(kinds) {
            *slot = *k;
        }
    }

    /// The kind code of a person; 0 when not known.
    pub fn kind_of(&self, p: PersonId) -> u8 {
        self.kinds.get(p.index()).copied().unwrap_or(0)
    }

    /// What `who` holds, in a fixed order: sorted by claim. A borrow: nothing is copied.
    pub fn held_of(&self, who: PersonId) -> &[Held] {
        self.beliefs.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// Runs `f` on what `who` holds (the borrow of `held_of`, for a caller that wants the
    /// result of a read and not the slice).
    pub fn with_held<R>(&self, who: PersonId, f: impl FnOnce(&[Held]) -> R) -> R {
        f(self.held_of(who))
    }

    /// A copy of what `who` holds, for the callers that must keep the list. A clone of each
    /// claim allocates; a read that only looks uses `held_of`.
    pub fn all_held(&self, who: PersonId) -> Vec<Held> {
        self.held_of(who).to_vec()
    }

    /// How `from` stands toward `to`. `Relation::STRANGER` until something changes it.
    pub fn relation(&self, from: PersonId, to: PersonId) -> Relation {
        let Ok(h) = self.rows.binary_search_by_key(&from.0, |e| e.0) else { return Relation::STRANGER };
        let row = &self.rows[h].1;
        row.binary_search_by_key(&to.0, |e| e.0).map_or(Relation::STRANGER, |i| row[i].1)
    }

    /// Adds to the three parts and clamps them to their ranges.
    pub fn adjust(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16) {
        let r = self.relation(from, to);
        let new = Relation {
            familiarity: (r.familiarity as i16 + familiarity).clamp(0, 100) as u8,
            liking: (r.liking as i16 + liking).clamp(-100, 100) as i8,
            trust: (r.trust as i16 + trust).clamp(-100, 100) as i8,
        };
        if standing::effective_trust(r) != standing::effective_trust(new) {
            self.standing.take();
        }
        self.relations.insert((from, to), new);
        let h = match self.rows.binary_search_by_key(&from.0, |e| e.0) {
            Ok(h) => h,
            Err(h) => {
                self.rows.insert(h, (from.0, Vec::new()));
                h
            }
        };
        let row = &mut self.rows[h].1;
        match row.binary_search_by_key(&to.0, |e| e.0) { Ok(i) => row[i].1 = new, Err(i) => row.insert(i, (to.0, new)) }
    }

    /// Makes `who` a stranger to the town and the town strangers to them (E-14, a newcomer): every
    /// relation, belief, memory, trust record and view of what the other knows, that `who` holds or
    /// that others hold about them, is dropped. Time-scoped state beliefs and nested chains are kept.
    pub fn forget_person(&mut self, who: PersonId) {
        if let Some(list) = self.beliefs.get_mut(who.index()) { list.clear(); }
        if let Some(list) = self.memories.get_mut(who.index()) { list.clear(); }
        if let Some(list) = self.withdrawn.get_mut(who.index()) { list.clear(); }
        for list in &mut self.withdrawn { list.retain(|w| w.teller != who && !w.held.claim.involves(who)); }
        for list in &mut self.beliefs { list.retain(|h| !h.claim.involves(who)); }
        for i in 0..self.memories.len() {
            self.memories[i].retain(|m| !m.view.claim.involves(who));
            self.refresh(PersonId(i as u32));
        }
        self.relations.retain(|&(a, b), _| a != who && b != who);
        self.rows.retain(|r| r.0 != who.0);
        for r in &mut self.rows { r.1.retain(|e| e.0 != who.0); }
        self.rows.retain(|r| !r.1.is_empty());
        self.standing.take();
        self.others.forget(who);
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u32(self.next_memory).u32(self.next_origin).u64(self.memories.len() as u64);
        for list in &self.memories {
            h.u32(list.len() as u32);
            for m in list {
                h.u32(m.id.0).u8(u8::from(m.account.is_some())).u32(m.account.map_or(0, |id| id.0));
                h.u32(m.sources.len() as u32);
                for b in &m.sources {
                    b.hash_into(&mut h);
                }
            }
        }
        h.u64(self.relations.len() as u64);
        for ((a, b), r) in &self.relations {
            h.u32(a.0).u32(b.0).u8(r.familiarity).u8(r.liking as u8).u8(r.trust as u8);
        }
        h.u64(self.kinds.len() as u64).bytes(&self.kinds).u64(self.kin.len() as u64);
        for kin in &self.kin {
            h.u64(kin.len() as u64);
            for person in kin { h.u32(person.0); }
        }
        // Absent unless the opt-in state API was used, so old hashes stand.
        if !self.states.is_empty() { state::hash_into(&self.states, &mut h); }
        if !self.others.is_empty() { self.others.hash_into(&mut h); }
        if !self.nested.is_empty() { self.nested.hash_into(&mut h); }
        if let Some(l) = self.lore.as_ref().filter(|l| !l.is_empty()) { l.hash_into(&mut h); }
        self.hash_withdrawn(&mut h);
        self.hash_gave(&mut h);
        h.finish()
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod report_tests;

#[cfg(test)]
mod less_tests;

#[cfg(test)]
mod chain_tests;
