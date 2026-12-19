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
mod tests {
    use super::*;
    use crate::claim::build::deed;
    use crate::claim::Claim;
    use kernel::PlaceId;
    use world::{Pos, Who, Stuff};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Claim {
        deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
    }
    fn looker(who: u32, steps: u32, busy: bool) -> Onlooker {
        Onlooker { who: p(who), steps, senses: 0, busy }
    }
    fn saw(claim: Claim) -> Held {
        Held::own(claim, Evidence::Witnessed, Unit::from_percent(95), NOW)
    }
    fn pc(m: &Minds, who: u32, c: &Claim) -> i32 {
        m.held(p(who), c).unwrap().confidence.0 as i32
    }
    /// The deed a witness saw, as the world holds it.
    fn deed_of(c: &Claim) -> Deed {
        Deed::new(c.message().clone(), Pos { x: 0, y: 0 })
    }
    fn tell(m: &mut Minds, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Heard {
        m.tell_held(teller, listener, c, now).heard
    }

    #[test]
    fn beating_in_an_alley() {
        let mut m = Minds::new(6);
        let c = deed("Attack", p(0), Who::Person(p(1)), Stuff::None, PlaceId(1), 5);
        let seen = m.witness_held(&deed_of(&c), &[looker(3, 1, false), looker(2, 2, false), looker(4, 10, true)], false, 7, NOW).seen;
        assert_eq!(seen, vec![p(2), p(3)]);
        assert_eq!(m.held(p(0), &c).unwrap().evidence, Evidence::Own);
        assert_eq!(m.held(p(1), &c).unwrap().confidence, Unit::ONE);
        assert_eq!(m.held(p(2), &c).unwrap().evidence, Evidence::Witnessed);
        assert!(m.held(p(4), &c).is_none() && m.held_of(p(5)).is_empty());
    }

    #[test]
    fn no_onlookers_only_the_involved() {
        let mut m = Minds::new(4);
        let c = deed("Steal", p(0), Who::Person(p(1)), Stuff::Coins(5), PlaceId(1), 5);
        assert!(m.witness_held(&deed_of(&c), &[], false, 1, NOW).seen.is_empty());
        let n = (0..4).filter(|&i| !m.held_of(p(i)).is_empty()).count();
        assert_eq!(n, 2);
    }

    #[test]
    fn chain_of_telling() {
        let mut m = Minds::new(3);
        let c = theft(0);
        m.learn_held(p(0), saw(c.clone()));
        assert_eq!(tell(&mut m, p(0), p(1), &c, NOW), Heard::New);
        assert_eq!(tell(&mut m, p(1), p(2), &c, NOW), Heard::New);
        let (b, cc) = (m.held(p(1), &c).unwrap(), m.held(p(2), &c).unwrap());
        assert_eq!((b.evidence, b.hops, b.via), (Evidence::Told, 1, None));
        assert_eq!((cc.evidence, cc.hops, cc.via, cc.teller), (Evidence::Hearsay, 2, Some(p(0)), Some(p(1))));
        assert!(cc.confidence < b.confidence);
    }

    #[test]
    fn a_lie_told_to_two_friends_is_found_out_through_them() {
        let mut m = Minds::new(5);
        let (x, y) = (theft(2), theft(3));
        assert_eq!(tell(&mut m, p(0), p(1), &x, NOW), Heard::New);
        assert_eq!(tell(&mut m, p(0), p(4), &y, NOW), Heard::New);
        let r = tell(&mut m, p(1), p(4), &x, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(4), p(0)).trust < 0 && m.relation(p(1), p(0)).trust < 0);
        let lie = deed("Lie", p(0), Who::Person(p(4)), Stuff::None, PlaceId(1), 5);
        assert!(m.held(p(4), &lie).is_some());
        assert!(m.held(p(4), &x).is_none());
    }

    #[test]
    fn a_lie_refuted_by_a_witness() {
        let mut m = Minds::new(4);
        let (truth, lie) = (theft(2), theft(3));
        m.learn_held(p(1), saw(truth.clone()));
        tell(&mut m, p(0), p(2), &lie, NOW);
        let r = tell(&mut m, p(1), p(2), &truth, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.held(p(2), &lie).is_none());
        assert_eq!(m.held(p(2), &truth).unwrap().evidence, Evidence::Told);
    }

    #[test]
    fn a_witness_refutes_a_false_version() {
        let mut m = Minds::new(3);
        m.learn_held(p(1), saw(theft(2)));
        assert_eq!(tell(&mut m, p(0), p(1), &theft(0), NOW), Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(1), p(0)).trust < 0);
        assert!(m.held(p(1), &theft(0)).is_none());
    }

    #[test]
    fn unrelated_versions_are_doubted() {
        let mut m = Minds::new(4);
        tell(&mut m, p(0), p(3), &theft(1), NOW);
        let before = pc(&m, 3, &theft(1));
        assert_eq!(tell(&mut m, p(2), p(3), &theft(2), NOW), Heard::Doubted);
        assert!(pc(&m, 3, &theft(1)) < before && m.held(p(3), &theft(2)).is_some());
        assert_eq!((m.relation(p(3), p(0)).trust, m.relation(p(3), p(2)).trust), (0, 0));
    }

    #[test]
    fn a_second_teller_raises_confidence() {
        let mut m = Minds::new(3);
        let c = theft(0);
        tell(&mut m, p(0), p(2), &c, NOW);
        let before = pc(&m, 2, &c);
        assert_eq!(tell(&mut m, p(1), p(2), &c, NOW), Heard::Known);
        assert!(pc(&m, 2, &c) > before);
        tell(&mut m, p(0), p(2), &c, NOW);
        assert!(pc(&m, 2, &c) <= pct(95));
    }

    #[test]
    fn distrust_leaves_less_confidence() {
        let mut m = Minds::new(3);
        m.adjust(p(1), p(0), 0, 0, 80);
        m.adjust(p(2), p(0), 0, 0, -80);
        tell(&mut m, p(0), p(1), &theft(0), NOW);
        tell(&mut m, p(0), p(2), &theft(0), NOW);
        assert!(pc(&m, 1, &theft(0)) > pc(&m, 2, &theft(0)));
    }

    #[test]
    fn fade_drops_old_weak_hearsay() {
        let mut m = Minds::new(3);
        // A theft by someone else: hearsay of one's own deeds wears slowly.
        let mut weak = saw(theft(3));
        weak.evidence = Evidence::Hearsay;
        weak.confidence = Unit::from_percent(20);
        m.learn_held(p(0), weak.clone());
        m.learn_held(p(1), saw(theft(1)));
        let mut strong = weak;
        strong.claim = theft(2);
        strong.confidence = Unit::from_percent(60);
        m.learn_held(p(0), strong);
        let later = NOW.plus(4 * GameTime::DAY);
        m.fade(later);
        let once = m.hash();
        m.fade(later);
        assert_eq!(m.hash(), once);
        assert_eq!(m.held_of(p(0)).len(), 1);
        assert_eq!(m.held_of(p(1)).len(), 1);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.held_of(p(0)).is_empty() && m.held_of(p(1)).len() == 1);
    }

    #[test]
    fn hash_follows_the_sequence() {
        let run = |extra: bool| {
            let mut m = Minds::new(3);
            tell(&mut m, p(0), p(1), &theft(0), NOW);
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
    use crate::claim::build::deed;
    use crate::claim::Claim;
    use kernel::PlaceId;
    use world::{Pos, Who, Stuff};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Claim {
        deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
    }

    #[test]
    fn tell_reports_new_and_known() {
        let mut m = Minds::new(3);
        let t = m.tell_held(p(0), p(1), &theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::New, true, None));
        let t = m.tell_held(p(2), p(1), &theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::Known, false, None));
    }

    #[test]
    fn a_refutation_names_the_belief_that_clashed() {
        let mut m = Minds::new(3);
        let truth = theft(2);
        let seen = Held { claim: truth.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 };
        assert_eq!(m.learn_held(p(1), seen.clone()), Learnt::New);
        let t = m.tell_held(p(0), p(1), &theft(0), NOW);
        assert_eq!(t.heard, Heard::Refuted { liar: p(0) });
        assert!(!t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(truth.clone()));
        assert!(matches!(m.learn_held(p(1), seen), Learnt::Replaced { old } if old.claim == truth));
    }

    #[test]
    fn a_doubt_names_the_clashing_belief_too() {
        let mut m = Minds::new(4);
        m.tell_held(p(0), p(3), &theft(1), NOW);
        let t = m.tell_held(p(2), p(3), &theft(2), NOW);
        assert_eq!(t.heard, Heard::Doubted);
        assert!(t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(theft(1)));
    }

    #[test]
    fn witnessing_reports_who_gained_a_belief() {
        let mut m = Minds::new(5);
        let c = deed("Attack", p(0), Who::Person(p(1)), Stuff::None, PlaceId(1), 5);
        let d = Deed::new(c.message().clone(), Pos { x: 0, y: 0 });
        let on = |who, steps| Onlooker { who: p(who), steps, senses: 0, busy: false };
        m.learn_held(p(3), Held { claim: c, confidence: Unit::ONE, evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW, worn: 0 });
        let w = m.witness_held(&d, &[on(2, 1), on(3, 1), on(4, 30)], false, 7, NOW);
        assert_eq!(w.seen, vec![p(2), p(3)]);
        assert_eq!(w.newly, vec![p(2)]);
    }
}

#[cfg(test)]
mod less_tests {
    use super::*;
    use crate::claim::build::{feels, incident};
    use crate::claim::Claim;
    use kernel::PlaceId;
    use world::{beast, social, Feeling, Pos, Who, Facet, Moment, Site};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(9 * GameTime::DAY);
    const EDDA: PersonId = PersonId(2);
    const MILL: PlaceId = PlaceId(4);

    fn tell(m: &mut Minds, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Heard {
        m.tell_held(teller, listener, c, now).heard
    }

    fn attack() -> Claim {
        Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(EDDA)).at(Site::At(MILL)).on(Moment::Day(9))
    }

    fn saw(c: Claim) -> Held {
        Held { claim: c, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
    }

    #[test]
    fn whoever_holds_the_whole_holds_its_blurrings() {
        let mut m = Minds::new(4);
        m.set_kinds(&[3, 9, 9, 3]);
        m.learn_held(p(0), saw(attack()));
        let vague = attack().blur(Facet::Time, &|_| 0, 9).blur(Facet::Place, &|_| 0, 9);
        assert!(m.held(p(0), &vague).is_some());
        let farmer = attack().blur(Facet::Patient, &|_| 9, 9);
        assert_eq!(farmer.gist().patient, Who::Kind(9));
        assert!(m.held(p(0), &farmer).is_some());
        // Edda is a farmer, not a keeper.
        assert!(m.held(p(0), &attack().patient(Who::Kind(3))).is_none());
    }

    #[test]
    fn two_fragments_from_two_tellers_merge_into_one_belief() {
        let mut m = Minds::new(5);
        let a_beast_attacked_edda = Claim::event("Attack").agent(Who::SomeBeast).patient(Who::Person(EDDA));
        let a_boar_attacked_someone = Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Someone).at(Site::Near(MILL));
        m.learn_held(p(0), saw(a_beast_attacked_edda.clone()));
        m.learn_held(p(1), saw(a_boar_attacked_someone.clone()));
        assert_eq!(tell(&mut m, p(0), p(3), &a_beast_attacked_edda, NOW), Heard::New);
        assert_eq!(tell(&mut m, p(1), p(3), &a_boar_attacked_someone, NOW), Heard::New);
        let held = m.all_held(p(3));
        assert_eq!(held.len(), 1, "{held:?}");
        let whole = Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(EDDA)).at(Site::Near(MILL));
        assert_eq!(held[0].claim, whole);
        assert_eq!(held[0].evidence, Evidence::Told);
        assert_eq!(m.held(p(3), &a_beast_attacked_edda).unwrap().teller, Some(p(0)));
        assert_eq!(m.held(p(3), &a_boar_attacked_someone).unwrap().teller, Some(p(1)));
    }

    #[test]
    fn circular_and_repeated_tellings_do_not_add_evidence() {
        let mut m = Minds::new(5);
        let claim = attack();
        m.learn_held(p(0), saw(claim.clone()));
        tell(&mut m, p(0), p(1), &claim, NOW);
        tell(&mut m, p(1), p(2), &claim, NOW);
        tell(&mut m, p(2), p(3), &claim, NOW);
        m.watch_changes(true);
        let hash = m.hash();
        for (teller, listener) in [(p(3), p(0)), (p(3), p(1)), (p(0), p(1))] {
            assert_eq!(tell(&mut m, teller, listener, &claim, NOW.plus(GameTime::DAY)), Heard::Known);
        }
        assert_eq!(m.hash(), hash);
        assert!(m.take_changes().is_empty());

        m.learn_held(p(4), saw(claim.clone()));
        let confidence = m.held(p(1), &claim).unwrap().confidence;
        tell(&mut m, p(4), p(1), &claim, NOW);
        assert!(m.held(p(1), &claim).unwrap().confidence > confidence);
        let hash = m.hash();
        tell(&mut m, p(4), p(1), &claim, NOW.plus(GameTime::DAY));
        assert_eq!(m.hash(), hash);
    }

    #[test]
    fn explicit_occurrences_keep_identical_claims_and_credited_roles_separate() {
        let (first, second) = (AccountId(101), AccountId(102));
        let full = attack().agent(Who::Person(p(0)));
        let partial = full.agent(Who::Someone);
        let mut m = Minds::new(8);
        m.absorb_account_held(p(1), saw(full.clone()), first, SourceId(11));
        m.absorb_account_held(p(2), saw(partial.clone()), first, SourceId(12));
        m.absorb_account_held(p(2), saw(full.clone()), second, SourceId(13));
        m.tell_account_held(p(1), p(3), &full, NOW, first);
        let originally = m.held_account(p(3), &full, first).unwrap().confidence;
        m.tell_account_held(p(2), p(3), &partial, NOW, first);
        assert_eq!(m.held_account(p(3), &full, first).unwrap().confidence, originally);
        m.tell_account_held(p(2), p(3), &full, NOW, second);
        assert_eq!(m.held_account(p(3), &full, first).unwrap().confidence, originally);
        assert!(m.held_account(p(3), &full, second).is_some());
        assert_eq!(m.held_of(p(3)).len(), 2);

        m.absorb_account_held(p(4), saw(full.clone()), first, SourceId(14));
        m.tell_account_held(p(4), p(3), &full, NOW, first);
        assert!(m.held_account(p(3), &full, first).unwrap().confidence > originally);
        assert_eq!(m.held_account(p(3), &full, second).unwrap().confidence, originally);
        assert_eq!(m.account_of_claim(p(3), &full), Some(first));
    }

    #[test]
    fn a_worn_retelling_keeps_the_selected_intact_account() {
        let (first, second) = (AccountId(101), AccountId(102));
        let left = attack().agent(Who::Person(p(0)));
        let right = left.agent(Who::Person(p(1)));
        let blurred = right.agent(Who::Someone);
        let mut m = Minds::new(6);
        m.absorb_account_held(p(2), saw(left), first, SourceId(11));
        m.absorb_account_held(p(2), saw(right.clone()), second, SourceId(12));
        assert_eq!(m.account_of_claim(p(2), &blurred), Some(first));
        assert!(m.retell_held(p(2), p(3), &right, &blurred, NOW).new_belief);
        assert!(m.held_account(p(3), &blurred, first).is_none());
        assert!(m.held_account(p(3), &blurred, second).is_some());
        assert!(m.held_account(p(3), &right, second).is_none());
    }

    #[test]
    fn corroboration_kept_by_the_teller_does_not_accompany_a_relay() {
        let claim = attack();
        let mut m = Minds::new(6);
        m.learn_held(p(0), saw(claim.clone()));
        m.learn_held(p(4), saw(claim.clone()));
        tell(&mut m, p(0), p(1), &claim, NOW);
        tell(&mut m, p(0), p(2), &claim, NOW);
        tell(&mut m, p(4), p(1), &claim, NOW);
        assert!(m.held(p(1), &claim).unwrap().confidence > m.held(p(2), &claim).unwrap().confidence);
        let hash = m.hash();
        assert_eq!(tell(&mut m, p(1), p(2), &claim, NOW), Heard::Known);
        assert_eq!(m.hash(), hash);
        tell(&mut m, p(4), p(2), &claim, NOW);
        assert_eq!(m.held(p(1), &claim).unwrap().confidence, m.held(p(2), &claim).unwrap().confidence);
    }

    #[test]
    fn changes_coalesce_evidence_and_support_without_affecting_hash() {
        let claim = attack();
        let account = AccountId(3);
        let mut m = Minds::new(6);
        let mut unwatched = m.clone();
        m.watch_changes(true);
        let reported = Held { evidence: Evidence::Told, confidence: Unit::from_percent(70), ..saw(claim.clone()) };
        for minds in [&mut m, &mut unwatched] {
            minds.absorb_account_held(p(3), reported.clone(), account, SourceId(1));
            minds.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(2));
        }
        assert_eq!(m.hash(), unwatched.hash());
        assert!(unwatched.take_changes().is_empty());
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: None, after: Some(saw(claim.clone())) }]);

        m.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(2));
        assert!(m.take_changes().is_empty());
        m.absorb_account_held(p(3), saw(claim.clone()), account, SourceId(3));
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: Some(saw(claim.clone())), after: Some(saw(claim.clone())) }]);
    }

    #[test]
    fn weak_belief_receives_credit_only_for_the_four_retained_origins() {
        let claim = attack();
        let mut m = Minds::new(10);
        let listener = p(0);
        for witness in (1..=9).map(p) {
            m.learn_held(witness, saw(claim.clone()));
            m.adjust(listener, witness, 1, 0, -100);
        }
        tell(&mut m, p(1), listener, &claim, NOW);
        for witness in (2..=4).map(p) {
            let before = m.held(listener, &claim).unwrap().confidence;
            tell(&mut m, witness, listener, &claim, NOW);
            assert!(m.held(listener, &claim).unwrap().confidence > before);
        }
        assert!(m.held(listener, &claim).unwrap().confidence < Unit::from_percent(95));
        m.watch_changes(true);
        let hash = m.hash();
        for witness in (1..=9).map(p) {
            assert_eq!(tell(&mut m, witness, listener, &claim, NOW), Heard::Known);
        }
        assert!(m.take_changes().is_empty());
        assert_eq!(m.hash(), hash);
    }

    #[test]
    fn scoped_observation_and_unscoped_report_do_not_merge_in_either_order() {
        let account = AccountId(42);
        let full = attack().agent(Who::Person(p(0)));
        let observed = full.agent(Who::Someone);
        let named = full.at(Site::Unknown);
        let report = Held { evidence: Evidence::Told, teller: Some(p(1)), hops: 1, ..saw(named.clone()) };
        for saw_first in [true, false] {
            let mut m = Minds::new(5);
            let listener = p(3);
            if saw_first {
                m.absorb_account_held(listener, saw(observed.clone()), account, SourceId(4));
            }
            assert_eq!(m.absorb_held(listener, report.clone()), Learnt::New);
            if !saw_first {
                m.absorb_account_held(listener, saw(observed.clone()), account, SourceId(4));
            }
            assert_eq!(m.held_of(listener).len(), 2);
            assert!(m.held(listener, &full).is_none());
            assert!(m.held_account(listener, &named, account).is_none());
            assert_eq!(m.held_account(listener, &observed, account).cloned(), Some(saw(observed.clone())));
            assert_eq!(m.account_of_claim(listener, &named), None);
        }
    }

    #[test]
    fn provenance_and_retention_inputs_change_the_state_hash() {
        let claim = attack();
        let learner = p(3);
        let account = AccountId(42);
        let mut a = Minds::new(5);
        let mut b = a.clone();
        a.absorb_account_held(learner, saw(claim.clone()), account, SourceId(11));
        b.absorb_account_held(learner, saw(claim.clone()), account, SourceId(12));
        assert_eq!(a.held_of(learner), b.held_of(learner));
        assert_ne!(a.hash(), b.hash());

        let original = a.hash();
        b = a.clone();
        b.set_kin(learner, vec![EDDA]);
        assert_ne!(original, b.hash());
        b = a.clone();
        b.set_kinds(&[1]);
        assert_ne!(original, b.hash());
        a.watch_changes(true);
        for _ in 0..100 {
            assert!(a.take_changes().is_empty());
        }
        assert_eq!(a.hash(), original);
    }

    #[test]
    fn fading_reports_blur_then_removal_for_the_same_memory() {
        let claim = attack();
        let mut m = Minds::new(6);
        tell(&mut m, p(0), p(3), &claim, NOW);
        let original = m.held(p(3), &claim).unwrap().clone();
        m.watch_changes(true);
        m.fade(NOW.plus(5 * GameTime::DAY));
        let aged = m.held_of(p(3))[0].clone();
        assert_ne!(aged.claim, claim);
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(original), after: Some(aged.clone()) }]);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(aged), after: None }]);
    }

    #[test]
    fn refuting_one_account_reports_what_changed_in_that_account() {
        let account = AccountId(18);
        let wrong = attack().agent(Who::Person(p(0)));
        let right = wrong.agent(Who::Person(p(4)));
        let mut m = Minds::new(6);
        m.absorb_account_held(p(1), saw(right.clone()), account, SourceId(11));
        m.tell_account_held(p(2), p(3), &wrong, NOW, account);
        m.watch_changes(true);
        let outcome = m.tell_account_held(p(1), p(3), &right, NOW, account);
        assert_eq!(outcome.heard, Heard::Refuted { liar: p(2) });
        let changes = m.take_changes();
        assert!(changes.iter().any(|change| {
            change.account == Some(account) && change.before.as_ref().is_some_and(|b| b.claim == wrong) && change.after.as_ref().is_some_and(|b| b.claim == right)
        }));
    }

    #[test]
    fn a_reported_name_stays_reported_beside_a_sighting_in_either_order() {
        let full = attack().agent(Who::Person(p(0)));
        let partial = full.agent(Who::Someone);
        let rival = full.agent(Who::Person(p(4)));
        for sight_first in [true, false] {
            let mut m = Minds::new(6);
            if sight_first {
                m.learn_held(p(3), saw(partial.clone()));
            }
            assert_eq!(tell(&mut m, p(1), p(3), &full, NOW), Heard::New);
            if !sight_first {
                m.absorb_held(p(3), saw(partial.clone()));
            }
            let name = m.held(p(3), &full).unwrap();
            assert_eq!((name.evidence, name.confidence, name.teller, name.hops), (Evidence::Told, Unit::from_percent(70), Some(p(1)), 1));
            assert_eq!(m.held(p(3), &partial).cloned(), Some(saw(partial.clone())));
            let told = m.tell_held(p(5), p(3), &rival, NOW);
            assert_eq!(told.heard, Heard::Doubted);
            assert_eq!(told.contradicted.map(|b| b.teller), Some(Some(p(1))));
            assert_eq!(m.relation(p(3), p(5)).trust, 0);
            m.fade(NOW.plus(13 * GameTime::DAY));
            assert!(m.held(p(3), &full).is_none());
            assert_eq!(m.held(p(3), &partial).cloned(), Some(saw(partial.clone())));
        }
    }

    #[test]
    fn a_later_direct_sighting_upgrades_a_reported_name() {
        let full = attack().agent(Who::Person(p(0)));
        let mut m = Minds::new(5);
        tell(&mut m, p(1), p(3), &full, NOW);
        let deed = Deed::new(full.message().clone(), Pos::default());
        let later = NOW.plus(GameTime::DAY);
        let report = m.witness_held(&deed, &[Onlooker { who: p(3), steps: 0, senses: 5, busy: false }], false, 1, later);
        assert!(report.newly.is_empty());
        let seen = Held { acquired: later, ..saw(full.clone()) };
        assert_eq!(m.held(p(3), &full).cloned(), Some(seen.clone()));
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.held(p(3), &full).cloned(), Some(seen));
    }

    #[test]
    fn correcting_an_actor_keeps_reported_location_with_its_source_and_age() {
        let wrong = attack().agent(Who::Person(p(0)));
        let right = wrong.agent(Who::Person(p(4))).at(Site::Unknown);
        let retained = wrong.agent(Who::Unknown);
        let mut m = Minds::new(6);
        tell(&mut m, p(1), p(3), &wrong, NOW);
        let original = m.held(p(3), &wrong).unwrap().clone();
        m.learn_held(p(5), saw(right.clone()));
        let later = NOW.plus(GameTime::DAY);
        assert_eq!(tell(&mut m, p(5), p(3), &right, later), Heard::Refuted { liar: p(1) });
        assert!(m.held(p(3), &wrong).is_none());
        let location = m.held(p(3), &retained).unwrap().clone();
        assert_eq!(location, Held { claim: retained.clone(), ..original });
        assert!(m.held(p(3), &right.at(Site::At(MILL))).is_some());
        let total: usize = m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum();
        for _ in 0..100 {
            tell(&mut m, p(5), p(3), &right, later);
        }
        assert_eq!(m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum::<usize>(), total);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.held(p(3), &retained).is_none(), "correction must not refresh reported location retention");
    }

    #[test]
    fn overlapping_deeds_keep_their_own_sources() {
        let yesterday = attack().agent(Who::Person(p(0))).on(Moment::Day(8));
        let today = attack().agent(Who::Person(p(1)));
        let earlier_seen = yesterday.agent(Who::Someone);
        let later_seen = today.agent(Who::Someone);
        let mut m = Minds::new(6);
        m.learn_held(p(3), saw(earlier_seen.clone()));
        m.absorb_held(p(3), saw(later_seen.clone()));
        tell(&mut m, p(4), p(3), &yesterday, NOW);
        tell(&mut m, p(5), p(3), &today, NOW);
        assert_eq!(m.held(p(3), &yesterday).unwrap().teller, Some(p(4)));
        assert_eq!(m.held(p(3), &today).unwrap().teller, Some(p(5)));
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.held_of(p(3)), &[saw(earlier_seen), saw(later_seen)]);
    }

    #[test]
    fn aging_can_split_compatible_time_descriptions() {
        let day = attack();
        let around = day.on(Moment::About(12));
        let mut m = Minds::new(6);
        m.learn_held(p(3), saw(around.clone()));
        tell(&mut m, p(4), p(3), &day, NOW);
        assert_eq!(m.held_of(p(3)).len(), 1);
        m.fade(NOW.plus(5 * GameTime::DAY));
        let faded = day.on(Moment::About(9));
        assert_eq!(m.held_of(p(3)).len(), 2);
        assert_eq!(m.held(p(3), &faded).unwrap().teller, Some(p(4)));
        assert_eq!(m.held(p(3), &around).cloned(), Some(saw(around.clone())));
    }

    #[test]
    fn the_edge_of_sight_gives_less_and_sharp_eyes_more() {
        let deed = Deed::new(attack().message().clone(), Pos::default());
        let mut lost = 0;
        for seed in 0..40 {
            let mut m = Minds::new(8);
            let far = Onlooker { who: p(5), steps: 6, senses: 1, busy: false };
            let near = Onlooker { who: p(6), steps: 2, senses: 1, busy: false };
            let w = m.witness_held(&deed, &[far, near], false, seed, NOW);
            for (who, took) in w.seen.iter().zip(&w.took) {
                assert!(attack().covers(took));
                if *who == p(6) {
                    assert_eq!(*took, attack());
                } else if *took != attack() {
                    lost += 1;
                }
            }
        }
        assert!(lost >= 5, "{lost}");
        let m = Minds::new(8);
        let sharp = (0..40).filter(|&s| m.muffled_claim(&attack(), 1, 9, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        let dull = (0..40).filter(|&s| m.muffled_claim(&attack(), 1, 0, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        assert!(sharp < dull, "{sharp} {dull}");
    }

    #[test]
    fn a_dull_teller_wears_news_down_more_often() {
        let m = Minds::new(4);
        let worn = |wits| (0..200).filter(|&s| m.worn_in_telling_claim(&attack(), wits, Draw { seed: s, who: p(1), salt: 3 }, 9) != attack()).count();
        let (dull, sharp) = (worn(1), worn(8));
        assert!(dull > sharp && sharp > 0, "{dull} {sharp}");
        let f = m.worn_in_telling_claim(&attack(), 0, Draw { seed: 1, who: p(1), salt: 3 }, 9);
        assert!(attack().covers(&f) && attack().specificity() - f.specificity() <= 1);
    }

    #[test]
    fn a_memory_blurs_by_steps_before_it_is_dropped() {
        let mut m = Minds::new(3);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(70);
        m.learn_held(p(1), heard);
        m.learn_held(p(2), saw(attack()));
        let mut last = attack().specificity();
        for day in [5, 7, 9, 11] {
            let at = NOW.plus(day * GameTime::DAY);
            m.fade(at);
            let b = m.held_of(p(1))[0].clone();
            assert!(b.claim.specificity() < last && attack().covers(&b.claim), "day {day}: {}", b.claim.spell_view());
            last = b.claim.specificity();
            let once = m.hash();
            m.fade(at);
            assert_eq!(m.hash(), once);
        }
        let gone = m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.held_of(p(1)).is_empty() && gone.iter().any(|f| f.who == p(1) && f.now.is_none()));
        assert_eq!(m.held_of(p(2))[0].claim, attack());
    }

    #[test]
    fn what_concerns_oneself_or_ones_kin_wears_far_more_slowly() {
        let mut m = Minds::new(6);
        m.set_kin(p(3), vec![EDDA]);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(25);
        for who in [1, 3, 2] {
            m.learn_held(p(who), heard.clone());
        }
        m.fade(NOW.plus(5 * GameTime::DAY));
        assert!(m.held_of(p(1)).is_empty(), "hearsay held weakly is gone");
        for who in [2, 3] {
            assert_eq!(m.held_of(p(who))[0].claim, attack(), "{who} still holds it whole");
        }
        m.fade(NOW.plus(15 * GameTime::DAY));
        let worn = m.held_of(p(3))[0].claim.clone();
        assert!(worn != attack() && attack().covers(&worn));
        m.fade(NOW.plus(41 * GameTime::DAY));
        assert!(m.held_of(p(2)).is_empty() && m.held_of(p(3)).is_empty());
    }

    #[test]
    fn the_game_rules_beside_the_frame() {
        let feel = |f| feels(p(1), f, p(2));
        assert!(contradicts_claims(&feel(Feeling::Liking), &feel(Feeling::Fear)));
        let fright = incident(social::incident::FRIGHT, MILL, 3);
        let quarrel = incident(social::incident::QUARREL, MILL, 3);
        assert!(contradicts_claims(&fright, &quarrel) && !contradicts_claims(&fright, &fright));
        let blurred = attack().agent(Who::Someone);
        assert!(!contradicts_claims(&attack(), &blurred));
        let not = attack().not();
        assert!(contradicts_claims(&attack(), &not));
    }

    #[test]
    fn a_far_id_allocates_nothing_much() {
        // A far id costs one row, and nothing else changes: no row is made for the ids below it.
        let mut m = Minds::new(3);
        let far = p(u32::MAX);
        m.adjust(far, p(1), 5, 7, -3);
        assert_eq!(m.relation(far, p(1)), Relation { familiarity: 5, liking: 7, trust: -3 });
        assert_eq!(m.relation(p(1), far), Relation::STRANGER);
        assert_eq!(m.relation(p(0), p(1)), Relation::STRANGER);
        assert_eq!(m.relation(far, p(2)), Relation::STRANGER);
        assert_eq!(m.rows.len(), 1, "one row, for the one holder with a relation");
    }

    #[test]
    fn a_feeling_held_as_so_and_as_not_so_still_contradicts() {
        let liking = feels(p(1), Feeling::Liking, p(2));
        assert!(contradicts_claims(&liking, &liking.not()));
        assert!(contradicts_claims(&liking.not(), &liking));
        let trust_not = feels(p(1), Feeling::Trust, p(2)).not();
        assert!(!contradicts_claims(&liking, &trust_not), "a denied trust does not deny liking");
    }
}
