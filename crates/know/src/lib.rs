//! Who knows what: the belief store, witnessing a deed, telling, finding a
//! lie out, and knowing less (FOUNDATION 7.1, 7.4; decision 35).
//!
//! What is believed is a `Frame`. A person who holds an exact frame also holds
//! every blurring of it. Two compatible fragments make a fuller view while
//! keeping their own sources. A bystander at the
//! edge of hearing, news worn down in the telling and a memory fading with age
//! all lower roles one step at a time.
#![forbid(unsafe_code)]

pub mod claim;
pub mod context;
pub mod episode;
pub mod other;
mod evidence;
mod standing;
pub mod state;

use evidence::{role_is_stated, Changes, Origin, Origins, Source};
pub use evidence::BeliefChange;
use kernel::{chance, draw_below, stream, AccountId, GameTime, Hash64, PersonId, SourceId, Unit};
use std::collections::BTreeMap;
use world::{About, Belief, Deed, Evidence, Frame, Mode, Ref, Relation, Role, Verb, When, Where};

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

/// Two frames that cannot both be so: what `Frame::contradicts` finds, and the
/// game's own rules beside it. Of one exact victim on one day, two exact doers
/// or two exact places of the same deed; two feelings of one person toward
/// another, one pleasant and one not; two different incidents at one place on
/// one day.
pub fn contradicts(a: &Frame, b: &Frame) -> bool {
    if a.contradicts(b) {
        return true;
    }
    if a.mode != Mode::Fact || b.mode != Mode::Fact {
        return false;
    }
    rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
}

fn rival_deeds(a: &Frame, b: &Frame) -> bool {
    let victim = a.patient.is_exact() || a.patient == Ref::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Ref::Person(x), Ref::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Where::At(x), Where::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
fn rival_feelings(a: &Frame, b: &Frame) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Frame) -> bool {
    matches!(f.verb, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin) && f.doer().is_none() && f.done_to().is_none()
}

fn rival_incidents(a: &Frame, b: &Frame) -> bool {
    let here = matches!(a.place, Where::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}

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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Told {
    /// How the listener took it.
    pub heard: Heard,
    /// True when the listener did not hold the frame before and holds it now.
    pub new_belief: bool,
    /// For `Doubted` and `Refuted`: the belief the listener already held that contradicts the frame.
    pub contradicted: Option<Belief>,
}

/// Who saw a deed, and which of them gained a belief by it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Witnessed {
    /// Everyone who noticed, in ascending id order.
    pub seen: Vec<PersonId>,
    /// Those of them who did not hold the frame before.
    pub newly: Vec<PersonId>,
    /// What each of them took in, in the order of `seen`: the whole deed, or
    /// less of it from the edge of sight.
    pub took: Vec<Frame>,
}

/// What `learn` or `absorb` did to the listener's store.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Learnt {
    /// A belief in a frame not held before.
    New,
    /// A belief replaced one with the same frame; this was the old one.
    Replaced { old: Belief },
    /// The frame merged with a fragment held before into one fuller belief;
    /// this was the fragment.
    Merged { old: Belief },
}

/// A memory that faded: the frame it was, and what is left (none when forgotten).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Faded {
    pub who: PersonId,
    pub was: Frame,
    pub now: Option<Frame>,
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
    memories: Vec<Vec<Memory>>,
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
}

#[derive(Clone, Debug)]
struct Memory {
    id: AccountId,
    account: Option<AccountId>,
    sources: Vec<Source>,
    view: Belief,
}

#[derive(Clone, Copy)]
struct ToldSource {
    belief: Belief,
    account: Option<AccountId>,
}

fn strength(b: &Belief) -> (Evidence, Unit) {
    (b.evidence, b.confidence)
}

fn same_source(a: &Belief, b: &Belief) -> bool {
    a.claim == b.claim && a.evidence == b.evidence && a.teller == b.teller && a.via == b.via && a.hops == b.hops
}

impl Memory {
    fn new(id: AccountId, account: Option<AccountId>, source: Source) -> Self {
        Self { id, account, view: source.belief, sources: vec![source] }
    }

    fn refresh(&mut self) {
        // Fading and corrections can bring separate contributions together.
        let mut i = 1;
        while i < self.sources.len() {
            if let Some(j) = self.sources[..i].iter().position(|old| same_source(old, &self.sources[i])) {
                let b = self.sources.remove(i);
                let first = &mut self.sources[j];
                if b.confidence > first.confidence { first.replace(b.belief); }
                first.combine(&b);
            } else {
                i += 1;
            }
        }
        self.view = self.summarize().0;
    }

    /// The best source for each role counts toward the view of the whole.
    /// The view can only be as certain as the least certain role it includes.
    fn summarize(&self) -> (Belief, usize) {
        if self.sources.len() == 1 {
            return (self.sources[0].belief, 0);
        }
        let whole = self.sources.iter().skip(1).fold(self.sources[0].claim, |f, b| {
            f.merge(&b.claim).expect("sources of a memory agree")
        });
        let roles = Role::ALL.map(|role| {
            let (source, b) = self.support(&whole, role);
            (role, source, b, b.role_confidence(role))
        });
        let stated = || roles.into_iter().filter(|(role, _, _, _)| role_is_stated(&whole, *role));
        let (_, source, base, _) = stated().min_by_key(|(_, _, b, conf)| (b.evidence, *conf)).unwrap_or(roles[0]);
        let confidence = stated().map(|(_, _, _, conf)| conf).min().unwrap_or(base.confidence);
        (Belief { claim: whole, confidence, ..base.belief }, source)
    }

    fn support(&self, claim: &Frame, role: Role) -> (usize, &Source) {
        self.sources.iter().enumerate()
            .filter(|(_, b)| with_role(*claim, &b.claim, role) == *claim)
            .max_by_key(|(_, b)| (b.evidence, b.role_confidence(role))).expect("the role comes from a source")
    }

    /// Evidence for a factual disagreement with this combined view. Only a
    /// role whose differing value would cause the clash can supply evidence.
    fn dispute(&self, other: &Frame) -> (usize, Belief) {
        let claim = self.view.claim;
        if claim.mode == other.mode && claim.verb == other.verb {
            let roles = Role::ALL.into_iter().filter(|&r| contradicts(&claim, &with_role(claim, other, r)));
            if let Some((i, b, confidence)) = roles.map(|r| {
                let (i, b) = self.support(&claim, r);
                (i, b, b.role_confidence(r))
            }).max_by_key(|(_, b, conf)| (b.evidence, *conf)) {
                return (i, Belief { claim, confidence, ..b.belief });
            }
        }
        (self.summarize().1, self.view)
    }
}

fn with_role(mut f: Frame, from: &Frame, role: Role) -> Frame {
    match role {
        Role::Agent => f.agent = from.agent,
        Role::Patient => f.patient = from.patient,
        Role::Thing => f.thing = from.thing,
        Role::Place => f.place = from.place,
        Role::Time => f.time = from.time,
    }
    f
}

fn one_role(f: &Frame, role: Role) -> Frame { with_role(Frame::new(f.verb).mode(f.mode), f, role) }

fn new_memory_id(next: &mut u32) -> AccountId {
    let id = AccountId(*next);
    *next = next.checked_add(1).expect("local memory id exhausted");
    id
}

fn original_source(who: PersonId, b: Belief, next: &mut u32) -> Origins {
    let origin = if b.evidence >= Evidence::Witnessed {
        let id = SourceId(*next);
        *next = next.checked_add(1).expect("observation id exhausted");
        Origin::Observed(id, who)
    } else {
        b.via.or(b.teller).map_or(Origin::Unattributed, Origin::Asserted)
    };
    Origins::one(origin)
}

/// A correction of one factual detail does not refute the other details
/// carried by that source. Keep them with their original age and provenance.
fn uncontested(mut old: Frame, correction: &Frame) -> Option<Frame> {
    if old.verb != correction.verb || old.mode != correction.mode {
        return None;
    }
    let before = old;
    for role in Role::ALL {
        if contradicts(&before, &with_role(before, correction, role)) {
            let absent = Frame::new(old.verb);
            old = with_role(old, &absent, role);
        }
    }
    (old != before && !contradicts(&old, correction)).then_some(old)
}

impl Minds {
    /// One mind for each id from 0 to `people - 1`. The player is a person like any other.
    pub fn new(people: usize) -> Minds {
        Minds { beliefs: vec![Vec::new(); people], memories: vec![Vec::new(); people], next_memory: 0, next_origin: 0, changes: None, relations: BTreeMap::new(), rows: Vec::new(), standing: std::cell::OnceCell::new(), kinds: vec![0; people], kin: vec![Vec::new(); people], states: BTreeMap::new(), others: other::Others::default() }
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

    /// True when a frame names the person or one of their own as doer or done to.
    pub fn concerns(&self, who: PersonId, f: &Frame) -> bool {
        f.involves(who) || self.kin_of(who).iter().any(|&k| f.involves(k))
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

    /// In a fixed order: sorted by frame.
    pub fn beliefs(&self, who: PersonId) -> &[Belief] {
        self.beliefs.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// True when `held` says what `f` says with equal or more detail, and every
    /// kind `f` names is the kind of the person `held` names there.
    pub fn fits(&self, held: &Frame, f: &Frame) -> bool {
        held.covers(f) && self.kinds_agree(held, f)
    }

    fn kinds_agree(&self, a: &Frame, b: &Frame) -> bool {
        let agree = |x: Ref, y: Ref| match (x, y) {
            (Ref::Person(p), Ref::Kind(k)) | (Ref::Kind(k), Ref::Person(p)) => self.kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }

    /// The belief by which `who` holds `f`. A source that covers the question
    /// can answer it with greater certainty than the whole combined view.
    pub fn holds(&self, who: PersonId, f: &Frame) -> Option<&Belief> {
        let i = self.held_index(who, f)?;
        Some(self.held_view(who, i, f))
    }

    /// The supported view attached to this occurrence alone.
    pub fn holds_account(&self, who: PersonId, f: &Frame, account: AccountId) -> Option<&Belief> {
        let i = self.held_in(who, f, |m| m.account == Some(account))?;
        Some(self.held_view(who, i, f))
    }

    /// The occurrence associated with the selected held view, when identified.
    pub fn account_of(&self, who: PersonId, f: &Frame) -> Option<AccountId> {
        self.held_index(who, f).and_then(|i| self.memories[who.index()][i].account)
    }

    fn held_view(&self, who: PersonId, i: usize, f: &Frame) -> &Belief {
        let memory = &self.memories[who.index()][i];
        let source = memory.sources.iter().filter(|b| self.fits(&b.claim, f)).max_by_key(|b| strength(b));
        source.filter(|b| strength(b) >= strength(&memory.view)).map_or(&memory.view, |b| &b.belief)
    }

    fn held_index(&self, who: PersonId, f: &Frame) -> Option<usize> {
        self.held_in(who, f, |_| true)
    }

    fn held_in(&self, who: PersonId, f: &Frame, accepts: impl Fn(&Memory) -> bool) -> Option<usize> {
        let list = self.memories.get(who.index())?;
        let start = list.partition_point(|m| m.view.claim < *f);
        list.iter().enumerate().skip(start).take_while(|(_, m)| m.view.claim == *f)
            .filter(|(_, m)| accepts(m)).max_by_key(|(_, m)| strength(&m.view)).map(|(i, _)| i)
            .or_else(|| list.iter().position(|m| accepts(m) && self.fits(&m.view.claim, f)))
    }

    /// A fuller memory may also contain details heard from a third party.
    /// Only a direct source covering all the requested details counts here.
    pub fn has_seen(&self, who: PersonId, claim: &Frame) -> bool {
        self.held_index(who, claim).is_some_and(|i| self.direct_source(who, i, claim))
    }

    fn direct_source(&self, who: PersonId, i: usize, claim: &Frame) -> bool {
        self.memories[who.index()][i].sources.iter().any(|b| {
            b.evidence >= Evidence::Witnessed && self.fits(&b.claim, claim)
        })
    }

    /// Stores a belief as it is, replacing the same source of the same frame.
    pub fn learn(&mut self, who: PersonId, belief: Belief) -> Learnt {
        self.store(who, belief, false, None, None)
    }

    /// Stores a belief alongside a compatible fragment already held, keeping
    /// each source while making a fuller frame available for questions.
    pub fn absorb(&mut self, who: PersonId, belief: Belief) -> Learnt {
        self.store(who, belief, true, None, None)
    }

    /// Store one contribution for a known occurrence. Reuse an origin ID when
    /// the contribution comes from the same observation or account source.
    pub fn absorb_account(&mut self, who: PersonId, belief: Belief, account: AccountId, origin: SourceId) -> Learnt {
        self.store(who, belief, true, Some(account), Some(Origins::one(Origin::External(origin))))
    }

    fn store(&mut self, who: PersonId, belief: Belief, merge: bool, account: Option<AccountId>, origins: Option<Origins>) -> Learnt {
        let f = belief.claim;
        let list = &self.memories[who.index()];
        let start = list.partition_point(|m| m.view.claim < f);
        let exact = list.iter().enumerate().skip(start).take_while(|(_, m)| m.view.claim == f)
            .find(|(_, m)| m.account == account).map(|(i, _)| i);
        let i = exact.or_else(|| {
            if !merge {
                return list.iter().position(|m| m.account == account && m.sources.iter().any(|b| same_source(b, &belief)));
            }
            self.held_in(who, &f, |m| m.account == account).or_else(|| {
                list.iter().position(|m| m.account == account && self.kinds_agree(&m.view.claim, &f) && m.view.claim.merge(&f).is_some())
            })
        });
        let memories = &mut self.memories[who.index()];
        let change = if let Some(i) = i {
            let m = &mut memories[i];
            let old = m.view;
            if let Some(source) = m.sources.iter_mut().find(|b| same_source(b, &belief)) {
                let old = source.belief;
                if origins.is_none() && (old == belief || merge && belief.confidence <= old.confidence) {
                    return Learnt::Replaced { old };
                }
                if !merge || belief.confidence > source.confidence {
                    source.replace(belief);
                }
                if let Some(origins) = origins { source.origins.join(&origins); }
                Learnt::Replaced { old }
            } else if !merge && same_source(&old, &belief) && old.acquired == belief.acquired && old.worn == belief.worn {
                let (_, source) = m.summarize();
                m.sources[source].set_confidence(belief.confidence);
                Learnt::Replaced { old }
            } else {
                let origins = origins.unwrap_or_else(|| original_source(who, belief, &mut self.next_origin));
                m.sources.push(Source::new(belief, origins));
                if old.claim == f { Learnt::Replaced { old } } else { Learnt::Merged { old } }
            }
        } else {
            let origins = origins.unwrap_or_else(|| original_source(who, belief, &mut self.next_origin));
            memories.push(Memory::new(new_memory_id(&mut self.next_memory), account, Source::new(belief, origins)));
            Learnt::New
        };
        self.refresh(who);
        change
    }

    fn refresh(&mut self, who: PersonId) {
        let memories = &mut self.memories[who.index()];
        for m in &mut *memories {
            m.refresh();
        }
        memories.sort_by_key(|m| (m.view.claim, m.account, m.id));
        memories.dedup_by(|later, first| {
            if later.view.claim != first.view.claim || later.account != first.account {
                return false;
            }
            first.sources.append(&mut later.sources);
            first.refresh();
            true
        });
        let view = &mut self.beliefs[who.index()];
        view.clear();
        view.extend(memories.iter().map(|m| m.view));
        if let Some(changes) = &mut self.changes { changes.refresh(who, memories); }
    }

    fn clash(&self, who: PersonId, claim: &Frame, account: Option<AccountId>) -> Option<(usize, usize, Belief)> {
        let memories = self.memories.get(who.index())?;
        let clashes = memories.iter().enumerate().filter(|(_, m)| m.account == account).filter_map(|(i, m)| {
            let direct = m.sources.iter().enumerate().filter(|(_, b)| contradicts(&b.claim, claim)).max_by_key(|(_, b)| strength(b));
            let disputed = if contradicts(&m.view.claim, claim) {
                let (j, disputed) = m.dispute(claim);
                Some((i, j, disputed))
            } else { None };
            match (direct, disputed) {
                (Some((_, b)), Some(d)) if strength(&d.2) > strength(b) => Some(d),
                (Some((j, b)), _) => Some((i, j, b.belief)),
                (None, d) => d,
            }
        });
        clashes.max_by_key(|(_, _, b)| strength(b))
    }

    fn revise(&mut self, who: PersonId, old: Belief, confidence: Unit, account: Option<AccountId>) {
        let Some(i) = self.held_in(who, &old.claim, |m| m.account == account) else { return };
        let m = &mut self.memories[who.index()][i];
        let source = m.sources.iter().position(|b| b.belief == old).unwrap_or_else(|| m.summarize().1);
        m.sources[source].set_confidence(confidence);
        self.refresh(who);
    }

    /// Each role uses only the roots of sources that support that role in
    /// the wording being passed on, even if the memory was combined.
    fn origins_for(&self, who: PersonId, i: usize, claim: &Frame) -> Origins {
        let mut origins = Origins::default();
        for role in Role::ALL.into_iter().filter(|&r| role_is_stated(claim, r)) {
            let part = one_role(claim, role);
            for source in &self.memories[who.index()][i].sources {
                if self.fits(&source.claim, &part) {
                    origins.join_role(&source.origins, role);
                    origins.join_role(&source.credited, role);
                }
            }
        }
        origins
    }

    /// Carry the source of the chosen version. Other information that raised
    /// the teller's confidence stays with the teller, as do omitted roles.
    fn carried_origins(&self, who: PersonId, i: usize, intact: &Frame, spoken: &Frame) -> Origins {
        let m = &self.memories[who.index()][i];
        let view = self.held_view(who, i, intact);
        let raw = m.sources.iter().find(|b| std::ptr::eq(&b.belief, view));
        let mut origins = Origins::default();
        for role in Role::ALL.into_iter().filter(|&r| role_is_stated(spoken, r)) {
            let source = raw.or_else(|| {
                let part = one_role(intact, role);
                m.sources.iter().filter(|b| self.fits(&b.claim, &part)).max_by_key(|b| (b.evidence, b.role_confidence(role)))
            });
            if let Some(source) = source { origins.join_role(&source.origins, role); }
        }
        origins
    }

    fn corroborate(&mut self, who: PersonId, i: usize, old: Belief, offered: &Frame, incoming: &Origins, known: &Origins) {
        let m = &self.memories[who.index()][i];
        let raw = m.sources.iter().position(|b| b.belief == old);
        let roles = Role::ALL.map(|role| {
            let helps = role_is_stated(&old.claim, role) && self.fits(offered, &one_role(&old.claim, role)) && incoming.adds_independent(known, role);
            helps.then(|| raw.unwrap_or_else(|| m.support(&old.claim, role).0))
        });
        for (role, source) in Role::ALL.into_iter().zip(roles) {
            if let Some(source) = source {
                self.memories[who.index()][i].sources[source].corroborate(role, incoming, Unit::from_percent(15), Unit::from_percent(95));
            }
        }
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

    fn own(claim: Frame, evidence: Evidence, confidence: Unit, now: GameTime) -> Belief {
        Belief { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
    }

    // ---- knowing less ----

    /// The frame with one role one step less exact, the role taken from
    /// `order` from position `start` on: the first whose blurring changes the
    /// frame. The frame itself when no role can lose more.
    fn lower_one(&self, f: &Frame, start: usize, order: &[Role; 5], today: u32) -> Frame {
        let kind_of = |p: PersonId| self.kind_of(p);
        (0..5).map(|i| f.blur(order[(start + i) % 5], &kind_of, today)).find(|g| g != f).unwrap_or(*f)
    }

    /// The frame with `steps` single steps of detail lost, each on a role drawn by `d`.
    pub fn lower(&self, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame {
        let mut g = *f;
        for k in 0..steps as u64 {
            let start = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR + k, d.salt, 5) as usize;
            g = self.lower_one(&g, start, &Role::ALL, today);
        }
        g
    }

    /// What reaches a person `over` steps beyond the distance at which they
    /// catch everything: some roles lowered, how many by a draw that grows
    /// with the distance and shrinks with sharp senses. Nothing is lost at 0.
    pub fn muffled(&self, f: &Frame, over: u32, senses: u8, d: Draw, today: u32) -> Frame {
        if over == 0 {
            return *f;
        }
        let drawn = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR, d.salt, over + 2);
        let steps = drawn.saturating_sub(senses as u32 / 4);
        self.lower(f, steps, d, today)
    }

    /// What a teller with these Wits passes on: now and then one step of one
    /// role lost, more often from a dull teller (from 40% at Wits 0 to 4% at 9).
    pub fn worn_in_telling(&self, f: &Frame, wits: u8, d: Draw, today: u32) -> Frame {
        let p = 40u8.saturating_sub(wits.min(9) * 4);
        if chance(d.seed, stream::TALK, d.who.0 as u64, BLUR + 0x10, d.salt, Unit::from_percent(p)) {
            self.lower(f, 1, d, today)
        } else {
            *f
        }
    }

    // ---- seeing and telling ----

    /// Step 2 of the chain. Returns the onlookers who noticed, in ascending id order.
    pub fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId> {
        self.witness_reported(deed, onlookers, dark, seed, now).seen
    }

    /// Like `witness`, and says who gained a belief by seeing it and what each
    /// took in. An onlooker within their reach sees the deed whole; one at the
    /// edge, who notices only by chance, takes in a blurred frame.
    pub fn witness_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        self.witness_inner(deed, onlookers, dark, seed, now, None)
    }

    /// Record one identified occurrence, with a separate root per witness.
    pub fn witness_account_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: AccountId) -> Witnessed {
        self.witness_inner(deed, onlookers, dark, seed, now, Some(account))
    }

    fn witness_inner(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: Option<AccountId>) -> Witnessed {
        let claim = deed.claim();
        for p in deed.parties() {
            self.store(p, Self::own(claim, Evidence::Own, Unit::ONE, now), false, account, None);
        }
        let today = now.day() as u32;
        let mut seen: Vec<(PersonId, Frame)> = Vec::new();
        let mut newly = Vec::new();
        for o in onlookers {
            let reach = reach(o.senses, dark, o.busy);
            let noticed = o.steps <= reach
                || (o.steps <= reach + 3
                    && chance(seed, stream::TALK, o.who.0 as u64, 0, deed.day() as u64, Unit::HALF));
            if !noticed || seen.iter().any(|s| s.0 == o.who) {
                continue;
            }
            let d = Draw { seed, who: o.who, salt: deed.day() as u64 };
            let took = self.muffled(&claim, o.steps.saturating_sub(reach), o.senses, d, today);
            seen.push((o.who, took));
            let held = self.held_in(o.who, &took, |m| m.account == account);
            if held.is_none_or(|i| !self.direct_source(o.who, i, &took)) {
                self.store(o.who, Self::own(took, Evidence::Witnessed, Unit::from_percent(95), now), true, account, None);
            }
            if held.is_none() {
                newly.push(o.who);
            }
        }
        seen.sort();
        newly.sort();
        Witnessed { seen: seen.iter().map(|s| s.0).collect(), newly, took: seen.iter().map(|s| s.1).collect() }
    }

    /// Like `tell`, and says what changed: whether the belief is new to the
    /// listener and, for `Doubted` and `Refuted`, which held belief clashed.
    pub fn tell_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Told {
        self.retell_reported(teller, listener, claim, claim, now)
    }

    /// Retell the selected intact version with the spoken amount of detail.
    /// Select the source before simplification, which can hide the difference
    /// between two occurrences or incompatible accounts.
    pub fn retell_reported(&mut self, teller: PersonId, listener: PersonId, intact: Frame, spoken: Frame, now: GameTime) -> Told {
        let source = self.held_index(teller, &intact).filter(|_| self.fits(&intact, &spoken));
        let account = source.and_then(|i| self.memories[teller.index()][i].account);
        self.tell_reported_inner(teller, listener, spoken, now, account, source.map(|i| (i, intact)))
    }

    /// Pass on one identified occurrence without transferring support from a
    /// different occurrence with the same wording.
    pub fn tell_account_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime, account: AccountId) -> Told {
        let source = self.held_in(teller, &claim, |m| m.account == Some(account)).map(|i| (i, claim));
        self.tell_reported_inner(teller, listener, claim, now, Some(account), source)
    }

    fn tell_reported_inner(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime, account: Option<AccountId>, source: Option<(usize, Frame)>) -> Told {
        let before = self.held_in(listener, &claim, |m| m.account == account).is_some();
        let clash = self.clash(listener, &claim, account).map(|(_, _, b)| b);
        let heard = self.tell_inner(teller, listener, claim, now, account, source);
        let new_belief = !before && self.held_in(listener, &claim, |m| m.account == account).is_some();
        let contradicted = match heard {
            Heard::Doubted | Heard::Refuted { .. } => clash,
            _ => None,
        };
        Told { heard, new_belief, contradicted }
    }

    /// Step 3: `teller` states `claim` to `listener`.
    pub fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Heard {
        let held = self.held_index(teller, &claim);
        let account = held.and_then(|i| self.memories[teller.index()][i].account);
        self.tell_inner(teller, listener, claim, now, account, held.map(|i| (i, claim)))
    }

    fn tell_inner(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime, account: Option<AccountId>, source: Option<(usize, Frame)>) -> Heard {
        let t = source.map(|(i, intact)| *self.held_view(teller, i, &intact));
        let origins = source.map_or_else(|| Origins::one(Origin::Asserted(teller)), |(i, intact)| self.carried_origins(teller, i, &intact, &claim));
        let nb = self.version(t, teller, listener, claim, now);
        if let Some(i) = self.held_in(listener, &claim, |m| m.account == account) {
            let old = *self.held_view(listener, i, &claim);
            let known = self.origins_for(listener, i, &claim);
            let independent = Role::ALL.into_iter().any(|r| role_is_stated(&claim, r) && origins.adds_independent(&known, r));
            let shorter = nb.evidence > old.evidence || nb.hops < old.hops;
            if independent {
                self.corroborate(listener, i, old, &claim, &origins, &known);
            }
            if independent || shorter {
                self.store(listener, nb, true, account, Some(origins));
            }
            return Heard::Known;
        }
        let Some((memory, source, e)) = self.clash(listener, &claim, account) else {
            self.store(listener, nb, true, account, Some(origins));
            return Heard::New;
        };
        let told_source = t.map(|belief| ToldSource { belief, account });
        let carrier = t.filter(|t| t.evidence < Evidence::Witnessed).and_then(|t| t.teller);
        if e.evidence >= Evidence::Witnessed {
            let liar = carrier.unwrap_or(teller);
            return self.found_out(teller, listener, liar, told_source, claim, now);
        }
        if let (Some(tb), Some(liar)) = (t, e.teller) {
            if tb.evidence >= Evidence::Witnessed {
                let memories = &mut self.memories[listener.index()];
                let old = &mut memories[memory].sources[source];
                if let Some(retained) = uncontested(old.claim, &claim) {
                    old.belief.claim = retained;
                    old.recompute_confidence();
                } else {
                    memories[memory].sources.remove(source);
                }
                memories.retain(|m| !m.sources.is_empty());
                self.refresh(listener);
                self.store(listener, nb, true, account, Some(origins));
                return self.found_out(teller, listener, liar, told_source, claim, now);
            }
        }
        let mine = [e.teller, e.via];
        let mut theirs = vec![t.and_then(|t| t.teller), t.and_then(|t| t.via)];
        if t.is_none_or(|t| t.teller.is_none()) {
            theirs.push(Some(teller));
        }
        if let Some(liar) = mine.iter().flatten().find(|p| theirs.contains(&Some(**p))).copied() {
            self.memories[listener.index()][memory].sources[source].set_confidence(Unit(e.confidence.0 / 2));
            self.refresh(listener);
            return self.found_out(teller, listener, liar, told_source, claim, now);
        }
        self.memories[listener.index()][memory].sources[source].set_confidence(unit(e.confidence.0 as i32 * 6 / 10));
        self.refresh(listener);
        let mut new = nb;
        new.confidence = unit(nb.confidence.0 as i32 * 6 / 10);
        self.store(listener, new, true, account, Some(origins));
        Heard::Doubted
    }

    /// The listener's new belief in what the teller said.
    fn version(&self, t: Option<Belief>, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Belief {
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
            worn: 0,
        }
    }

    /// Every `Refuted`: the listener loses trust in the culprit and remembers the lie.
    fn found_out(&mut self, teller: PersonId, listener: PersonId, liar: PersonId, source: Option<ToldSource>, claim: Frame, now: GameTime) -> Heard {
        self.adjust(listener, liar, 0, -15, -40);
        let place = claim.spot().map_or(Where::Unknown, Where::At);
        let lie = Frame::new(Verb::Lie).agent(Ref::Person(liar)).patient(Ref::Person(listener)).at(place).on(When::Day(now.day() as u32));
        self.learn(listener, Self::own(lie, Evidence::Own, Unit::from_percent(95), now));
        if teller != liar {
            if let Some(ToldSource { belief, account }) = source.filter(|s| s.belief.evidence < Evidence::Witnessed) {
                self.revise(teller, belief, Unit(belief.confidence.0 / 2), account);
            }
            self.adjust(teller, liar, 0, 0, -25);
        }
        Heard::Refuted { liar }
    }

    // ---- forgetting ----

    /// Forgetting. What was only heard blurs by steps as it ages, from the
    /// fourth day one step every two days (the day first, then the place, then
    /// who), and is dropped after twelve days, or after three when held
    /// weakly. What was heard of oneself or one's own people wears far more
    /// slowly: from the twelfth day one step every six, dropped after forty.
    /// What was seen or done stays. Calling it twice at the same `now`
    /// changes nothing more. Returns every memory that changed.
    pub fn fade(&mut self, now: GameTime) -> Vec<Faded> {
        let mut out = Vec::new();
        for i in 0..self.memories.len() {
            let who = PersonId(i as u32);
            let mut kept = Vec::new();
            for mut m in std::mem::take(&mut self.memories[i]) {
                let before = out.len();
                m.sources.retain_mut(|b| {
                    let aged = self.aged(who, b.belief, now);
                    let next = aged.map(|n| n.claim);
                    if next != Some(b.claim) {
                        out.push(Faded { who, was: b.claim, now: next });
                    }
                    if let Some(aged) = aged {
                        b.belief = aged;
                        b.recompute_confidence();
                    }
                    aged.is_some()
                });
                if m.sources.is_empty() {
                    continue;
                }
                if out.len() == before {
                    kept.push(m);
                    continue;
                }
                let mut groups: Vec<Memory> = Vec::new();
                for b in m.sources {
                    let group = groups.iter_mut().find_map(|g| {
                        if !self.kinds_agree(&g.view.claim, &b.claim) { return None; }
                        g.view.claim.merge(&b.claim).map(|combined| (g, combined))
                    });
                    if let Some((group, combined)) = group {
                        group.sources.push(b);
                        group.view.claim = combined;
                    } else {
                        let id = if groups.is_empty() { m.id } else { new_memory_id(&mut self.next_memory) };
                        groups.push(Memory::new(id, m.account, b));
                    }
                }
                kept.append(&mut groups);
            }
            self.memories[i] = kept;
            self.refresh(who);
        }
        out
    }

    /// A belief as it stands at `now`: worn down to its age, or none when forgotten.
    fn aged(&self, who: PersonId, mut b: Belief, now: GameTime) -> Option<Belief> {
        const DAY: u64 = GameTime::DAY;
        if b.evidence >= Evidence::Witnessed {
            return Some(b);
        }
        let near = self.concerns(who, &b.claim);
        let (from, every, drop) = if near { (NEAR_FROM, NEAR_EVERY, NEAR_DROP) } else { (FADE_FROM, FADE_EVERY, DROP_AFTER) };
        let age = now.since(b.acquired);
        let weak = !near && age > WEAK_DAYS * DAY && (b.confidence.0 as i32) < pct(30);
        if age > drop * DAY || weak {
            return None;
        }
        let due = if age > from * DAY { ((age - from * DAY) / (every * DAY) + 1) as u8 } else { 0 };
        const ORDER: [Role; 5] = [Role::Time, Role::Place, Role::Agent, Role::Patient, Role::Thing];
        while b.worn < due {
            b.claim = self.lower_one(&b.claim, b.worn as usize % 5, &ORDER, now.day() as u32);
            b.worn += 1;
        }
        Some(b)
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
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use world::Pos;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Frame {
        world::social::deed(Verb::Steal, p(who), Ref::Person(p(9)), world::Thing::Coins(5), PlaceId(1), 5)
    }
    fn looker(who: u32, steps: u32, busy: bool) -> Onlooker {
        Onlooker { who: p(who), steps, senses: 0, busy }
    }
    fn saw(claim: Frame) -> Belief {
        Minds::own(claim, Evidence::Witnessed, Unit::from_percent(95), NOW)
    }
    fn pc(m: &Minds, who: u32, c: &Frame) -> i32 {
        m.holds(p(who), c).unwrap().confidence.0 as i32
    }

    #[test]
    fn beating_in_an_alley() {
        let mut m = Minds::new(6);
        let deed = Deed { frame: world::social::deed(Verb::Attack, p(0), Ref::Person(p(1)), world::Thing::None, PlaceId(1), 5), at: Pos { x: 0, y: 0 } };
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
        let deed = Deed { frame: world::social::deed(Verb::Steal, p(0), Ref::Person(p(1)), world::Thing::Coins(5), PlaceId(1), 5), at: Pos { x: 0, y: 0 } };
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
        let lie = world::social::deed(Verb::Lie, p(0), Ref::Person(p(4)), world::Thing::None, PlaceId(1), 5);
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
        // A theft by someone else: hearsay of one's own deeds wears slowly.
        let mut weak = saw(theft(3));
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
    use kernel::PlaceId;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Frame {
        world::social::deed(Verb::Steal, p(who), Ref::Person(p(9)), world::Thing::Coins(5), PlaceId(1), 5)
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
        let seen = Belief { claim: truth, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 };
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
        let deed = Deed { frame: world::social::deed(Verb::Attack, p(0), Ref::Person(p(1)), world::Thing::None, PlaceId(1), 5), at: world::Pos { x: 0, y: 0 } };
        let on = |who, steps| Onlooker { who: p(who), steps, senses: 0, busy: false };
        m.learn(p(3), Belief { claim: deed.claim(), confidence: Unit::ONE, evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW, worn: 0 });
        let w = m.witness_reported(&deed, &[on(2, 1), on(3, 1), on(4, 30)], false, 7, NOW);
        assert_eq!(w.seen, vec![p(2), p(3)]);
        assert_eq!(w.newly, vec![p(2)]);
    }
}

#[cfg(test)]
mod less_tests {
    use super::*;
    use kernel::PlaceId;
    use world::{beast, Thing};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(9 * GameTime::DAY);
    const EDDA: PersonId = PersonId(2);
    const MILL: PlaceId = PlaceId(4);

    fn attack() -> Frame {
        Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Person(EDDA)).at(Where::At(MILL)).on(When::Day(9))
    }

    fn saw(f: Frame) -> Belief {
        Belief { claim: f, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
    }

    #[test]
    fn whoever_holds_the_whole_holds_its_blurrings() {
        let mut m = Minds::new(4);
        m.set_kinds(&[3, 9, 9, 3]);
        m.learn(p(0), saw(attack()));
        let vague = attack().blur(Role::Time, &|_| 0, 9).blur(Role::Place, &|_| 0, 9);
        assert!(m.holds(p(0), &vague).is_some());
        let farmer = attack().blur(Role::Patient, &|_| 9, 9);
        assert_eq!(farmer.patient, Ref::Kind(9));
        assert!(m.holds(p(0), &farmer).is_some());
        // Edda is a farmer, not a keeper.
        assert!(m.holds(p(0), &attack().patient(Ref::Kind(3))).is_none());
    }

    #[test]
    fn two_fragments_from_two_tellers_merge_into_one_belief() {
        let mut m = Minds::new(5);
        let a_beast_attacked_edda = Frame::new(Verb::Attack).agent(Ref::SomeBeast).patient(Ref::Person(EDDA));
        let a_boar_attacked_someone = Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Someone).at(Where::Near(MILL));
        m.learn(p(0), saw(a_beast_attacked_edda));
        m.learn(p(1), saw(a_boar_attacked_someone));
        assert_eq!(m.tell(p(0), p(3), a_beast_attacked_edda, NOW), Heard::New);
        assert_eq!(m.tell(p(1), p(3), a_boar_attacked_someone, NOW), Heard::New);
        let held = m.beliefs(p(3));
        assert_eq!(held.len(), 1, "{held:?}");
        let whole = Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Person(EDDA)).at(Where::Near(MILL));
        assert_eq!(held[0].claim, whole);
        assert_eq!(held[0].evidence, Evidence::Told);
        assert_eq!(m.holds(p(3), &a_beast_attacked_edda).unwrap().teller, Some(p(0)));
        assert_eq!(m.holds(p(3), &a_boar_attacked_someone).unwrap().teller, Some(p(1)));
    }

    #[test]
    fn circular_and_repeated_tellings_do_not_add_evidence() {
        let mut m = Minds::new(5);
        let claim = attack();
        m.learn(p(0), saw(claim));
        m.tell(p(0), p(1), claim, NOW);
        m.tell(p(1), p(2), claim, NOW);
        m.tell(p(2), p(3), claim, NOW);
        m.watch_changes(true);
        let hash = m.hash();
        for (teller, listener) in [(p(3), p(0)), (p(3), p(1)), (p(0), p(1))] {
            assert_eq!(m.tell(teller, listener, claim, NOW.plus(GameTime::DAY)), Heard::Known);
        }
        assert_eq!(m.hash(), hash);
        assert!(m.take_changes().is_empty());

        m.learn(p(4), saw(claim));
        let confidence = m.holds(p(1), &claim).unwrap().confidence;
        m.tell(p(4), p(1), claim, NOW);
        assert!(m.holds(p(1), &claim).unwrap().confidence > confidence);
        let hash = m.hash();
        m.tell(p(4), p(1), claim, NOW.plus(GameTime::DAY));
        assert_eq!(m.hash(), hash);
    }

    #[test]
    fn explicit_occurrences_keep_identical_claims_and_credited_roles_separate() {
        let (first, second) = (AccountId(101), AccountId(102));
        let full = attack().agent(Ref::Person(p(0)));
        let partial = full.agent(Ref::Someone);
        let mut m = Minds::new(8);
        m.absorb_account(p(1), saw(full), first, SourceId(11));
        m.absorb_account(p(2), saw(partial), first, SourceId(12));
        m.absorb_account(p(2), saw(full), second, SourceId(13));
        m.tell_account_reported(p(1), p(3), full, NOW, first);
        let originally = m.holds_account(p(3), &full, first).unwrap().confidence;
        m.tell_account_reported(p(2), p(3), partial, NOW, first);
        assert_eq!(m.holds_account(p(3), &full, first).unwrap().confidence, originally);
        m.tell_account_reported(p(2), p(3), full, NOW, second);
        assert_eq!(m.holds_account(p(3), &full, first).unwrap().confidence, originally);
        assert!(m.holds_account(p(3), &full, second).is_some());
        assert_eq!(m.beliefs(p(3)).len(), 2);

        m.absorb_account(p(4), saw(full), first, SourceId(14));
        m.tell_account_reported(p(4), p(3), full, NOW, first);
        assert!(m.holds_account(p(3), &full, first).unwrap().confidence > originally);
        assert_eq!(m.holds_account(p(3), &full, second).unwrap().confidence, originally);
        assert_eq!(m.account_of(p(3), &full), Some(first));
    }

    #[test]
    fn a_worn_retelling_keeps_the_selected_intact_account() {
        let (first, second) = (AccountId(101), AccountId(102));
        let left = attack().agent(Ref::Person(p(0)));
        let right = left.agent(Ref::Person(p(1)));
        let blurred = right.agent(Ref::Someone);
        let mut m = Minds::new(6);
        m.absorb_account(p(2), saw(left), first, SourceId(11));
        m.absorb_account(p(2), saw(right), second, SourceId(12));
        assert_eq!(m.account_of(p(2), &blurred), Some(first));
        assert!(m.retell_reported(p(2), p(3), right, blurred, NOW).new_belief);
        assert!(m.holds_account(p(3), &blurred, first).is_none());
        assert!(m.holds_account(p(3), &blurred, second).is_some());
        assert!(m.holds_account(p(3), &right, second).is_none());
    }

    #[test]
    fn corroboration_kept_by_the_teller_does_not_accompany_a_relay() {
        let claim = attack();
        let mut m = Minds::new(6);
        m.learn(p(0), saw(claim));
        m.learn(p(4), saw(claim));
        m.tell(p(0), p(1), claim, NOW);
        m.tell(p(0), p(2), claim, NOW);
        m.tell(p(4), p(1), claim, NOW);
        assert!(m.holds(p(1), &claim).unwrap().confidence > m.holds(p(2), &claim).unwrap().confidence);
        let hash = m.hash();
        assert_eq!(m.tell(p(1), p(2), claim, NOW), Heard::Known);
        assert_eq!(m.hash(), hash);
        m.tell(p(4), p(2), claim, NOW);
        assert_eq!(m.holds(p(1), &claim).unwrap().confidence, m.holds(p(2), &claim).unwrap().confidence);
    }

    #[test]
    fn changes_coalesce_evidence_and_support_without_affecting_hash() {
        let claim = attack();
        let account = AccountId(3);
        let mut m = Minds::new(6);
        let mut unwatched = m.clone();
        m.watch_changes(true);
        let reported = Belief { evidence: Evidence::Told, confidence: Unit::from_percent(70), ..saw(claim) };
        for minds in [&mut m, &mut unwatched] {
            minds.absorb_account(p(3), reported, account, SourceId(1));
            minds.absorb_account(p(3), saw(claim), account, SourceId(2));
        }
        assert_eq!(m.hash(), unwatched.hash());
        assert!(unwatched.take_changes().is_empty());
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: None, after: Some(saw(claim)) }]);

        m.absorb_account(p(3), saw(claim), account, SourceId(2));
        assert!(m.take_changes().is_empty());
        m.absorb_account(p(3), saw(claim), account, SourceId(3));
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: Some(account), before: Some(saw(claim)), after: Some(saw(claim)) }]);
    }

    #[test]
    fn weak_belief_receives_credit_only_for_the_four_retained_origins() {
        let claim = attack();
        let mut m = Minds::new(10);
        let listener = p(0);
        for witness in (1..=9).map(p) {
            m.learn(witness, saw(claim));
            m.adjust(listener, witness, 1, 0, -100);
        }
        m.tell(p(1), listener, claim, NOW);
        for witness in (2..=4).map(p) {
            let before = m.holds(listener, &claim).unwrap().confidence;
            m.tell(witness, listener, claim, NOW);
            assert!(m.holds(listener, &claim).unwrap().confidence > before);
        }
        assert!(m.holds(listener, &claim).unwrap().confidence < Unit::from_percent(95));
        m.watch_changes(true);
        let hash = m.hash();
        for witness in (1..=9).map(p) {
            assert_eq!(m.tell(witness, listener, claim, NOW), Heard::Known);
        }
        assert!(m.take_changes().is_empty());
        assert_eq!(m.hash(), hash);
    }

    #[test]
    fn scoped_observation_and_unscoped_report_do_not_merge_in_either_order() {
        let account = AccountId(42);
        let full = attack().agent(Ref::Person(p(0)));
        let observed = full.agent(Ref::Someone);
        let named = full.at(Where::Unknown);
        let report = Belief { evidence: Evidence::Told, teller: Some(p(1)), hops: 1, ..saw(named) };
        for saw_first in [true, false] {
            let mut m = Minds::new(5);
            let listener = p(3);
            if saw_first {
                m.absorb_account(listener, saw(observed), account, SourceId(4));
            }
            assert_eq!(m.absorb(listener, report), Learnt::New);
            if !saw_first {
                m.absorb_account(listener, saw(observed), account, SourceId(4));
            }
            assert_eq!(m.beliefs(listener).len(), 2);
            assert!(m.holds(listener, &full).is_none());
            assert!(m.holds_account(listener, &named, account).is_none());
            assert_eq!(m.holds_account(listener, &observed, account), Some(&saw(observed)));
            assert_eq!(m.account_of(listener, &named), None);
        }
    }

    #[test]
    fn provenance_and_retention_inputs_change_the_state_hash() {
        let claim = attack();
        let learner = p(3);
        let account = AccountId(42);
        let mut a = Minds::new(5);
        let mut b = a.clone();
        a.absorb_account(learner, saw(claim), account, SourceId(11));
        b.absorb_account(learner, saw(claim), account, SourceId(12));
        assert_eq!(a.beliefs(learner), b.beliefs(learner));
        assert_ne!(a.hash(), b.hash());

        let original = a.hash();
        b = a.clone();
        b.set_kin(learner, vec![EDDA]);
        assert_ne!(original, b.hash());
        b = a.clone();
        b.set_kinds(&[1]);
        assert_ne!(original, b.hash());
        a.watch_changes(true);
        for _ in 0..100 { assert!(a.take_changes().is_empty()); }
        assert_eq!(a.hash(), original);
    }

    #[test]
    fn fading_reports_blur_then_removal_for_the_same_memory() {
        let claim = attack();
        let mut m = Minds::new(6);
        m.tell(p(0), p(3), claim, NOW);
        let original = *m.holds(p(3), &claim).unwrap();
        m.watch_changes(true);
        m.fade(NOW.plus(5 * GameTime::DAY));
        let aged = m.beliefs(p(3))[0];
        assert_ne!(aged.claim, claim);
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(original), after: Some(aged) }]);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.take_changes(), vec![BeliefChange { who: p(3), account: None, before: Some(aged), after: None }]);
    }

    #[test]
    fn refuting_one_account_reports_what_changed_in_that_account() {
        let account = AccountId(18);
        let wrong = attack().agent(Ref::Person(p(0)));
        let right = wrong.agent(Ref::Person(p(4)));
        let mut m = Minds::new(6);
        m.absorb_account(p(1), saw(right), account, SourceId(11));
        m.tell_account_reported(p(2), p(3), wrong, NOW, account);
        m.watch_changes(true);
        let outcome = m.tell_account_reported(p(1), p(3), right, NOW, account);
        assert_eq!(outcome.heard, Heard::Refuted { liar: p(2) });
        let changes = m.take_changes();
        assert!(changes.iter().any(|change| {
            change.account == Some(account) && change.before.is_some_and(|b| b.claim == wrong)
                && change.after.is_some_and(|b| b.claim == right)
        }));
    }

    #[test]
    fn a_reported_name_stays_reported_beside_a_sighting_in_either_order() {
        let full = attack().agent(Ref::Person(p(0)));
        let partial = full.agent(Ref::Someone);
        let rival = full.agent(Ref::Person(p(4)));
        for sight_first in [true, false] {
            let mut m = Minds::new(6);
            if sight_first {
                m.learn(p(3), saw(partial));
            }
            assert_eq!(m.tell(p(1), p(3), full, NOW), Heard::New);
            if !sight_first {
                m.absorb(p(3), saw(partial));
            }
            let name = m.holds(p(3), &full).unwrap();
            assert_eq!((name.evidence, name.confidence, name.teller, name.hops), (Evidence::Told, Unit::from_percent(70), Some(p(1)), 1));
            assert_eq!(m.holds(p(3), &partial), Some(&saw(partial)));
            let told = m.tell_reported(p(5), p(3), rival, NOW);
            assert_eq!(told.heard, Heard::Doubted);
            assert_eq!(told.contradicted.map(|b| b.teller), Some(Some(p(1))));
            assert_eq!(m.relation(p(3), p(5)).trust, 0);
            m.fade(NOW.plus(13 * GameTime::DAY));
            assert!(m.holds(p(3), &full).is_none());
            assert_eq!(m.holds(p(3), &partial), Some(&saw(partial)));
        }
    }

    #[test]
    fn a_later_direct_sighting_upgrades_a_reported_name() {
        let full = attack().agent(Ref::Person(p(0)));
        let mut m = Minds::new(5);
        m.tell(p(1), p(3), full, NOW);
        let deed = Deed { frame: full, at: world::Pos::default() };
        let later = NOW.plus(GameTime::DAY);
        let report = m.witness_reported(&deed, &[Onlooker { who: p(3), steps: 0, senses: 5, busy: false }], false, 1, later);
        assert!(report.newly.is_empty());
        let seen = Belief { acquired: later, ..saw(full) };
        assert_eq!(m.holds(p(3), &full), Some(&seen));
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.holds(p(3), &full), Some(&seen));
    }

    #[test]
    fn correcting_an_actor_keeps_reported_location_with_its_source_and_age() {
        let wrong = attack().agent(Ref::Person(p(0)));
        let right = wrong.agent(Ref::Person(p(4))).at(Where::Unknown);
        let retained = wrong.agent(Ref::Unknown);
        let mut m = Minds::new(6);
        m.tell(p(1), p(3), wrong, NOW);
        let original = *m.holds(p(3), &wrong).unwrap();
        m.learn(p(5), saw(right));
        let later = NOW.plus(GameTime::DAY);
        assert_eq!(m.tell(p(5), p(3), right, later), Heard::Refuted { liar: p(1) });
        assert!(m.holds(p(3), &wrong).is_none());
        let location = *m.holds(p(3), &retained).unwrap();
        assert_eq!(location, Belief { claim: retained, ..original });
        assert!(m.holds(p(3), &right.at(Where::At(MILL))).is_some());
        let total: usize = m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum();
        for _ in 0..100 { m.tell(p(5), p(3), right, later); }
        assert_eq!(m.memories[p(3).index()].iter().map(|m| m.sources.len()).sum::<usize>(), total);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.holds(p(3), &retained).is_none(), "correction must not refresh reported location retention");
    }

    #[test]
    fn overlapping_deeds_keep_their_own_sources() {
        let yesterday = attack().agent(Ref::Person(p(0))).on(When::Day(8));
        let today = attack().agent(Ref::Person(p(1)));
        let earlier_seen = yesterday.agent(Ref::Someone);
        let later_seen = today.agent(Ref::Someone);
        let mut m = Minds::new(6);
        m.learn(p(3), saw(earlier_seen));
        m.absorb(p(3), saw(later_seen));
        m.tell(p(4), p(3), yesterday, NOW);
        m.tell(p(5), p(3), today, NOW);
        assert_eq!(m.holds(p(3), &yesterday).unwrap().teller, Some(p(4)));
        assert_eq!(m.holds(p(3), &today).unwrap().teller, Some(p(5)));
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert_eq!(m.beliefs(p(3)), &[saw(earlier_seen), saw(later_seen)]);
    }

    #[test]
    fn aging_can_split_compatible_time_descriptions() {
        let day = attack();
        let around = day.on(When::About(12));
        let mut m = Minds::new(6);
        m.learn(p(3), saw(around));
        m.tell(p(4), p(3), day, NOW);
        assert_eq!(m.beliefs(p(3)).len(), 1);
        m.fade(NOW.plus(5 * GameTime::DAY));
        let faded = day.on(When::About(9));
        assert_eq!(m.beliefs(p(3)).len(), 2);
        assert_eq!(m.holds(p(3), &faded).unwrap().teller, Some(p(4)));
        assert_eq!(m.holds(p(3), &around), Some(&saw(around)));
    }

    #[test]
    fn the_edge_of_sight_gives_less_and_sharp_eyes_more() {
        let deed = Deed { frame: attack(), at: world::Pos::default() };
        let mut lost = 0;
        for seed in 0..40 {
            let mut m = Minds::new(8);
            let far = Onlooker { who: p(5), steps: 6, senses: 1, busy: false };
            let near = Onlooker { who: p(6), steps: 2, senses: 1, busy: false };
            let w = m.witness_reported(&deed, &[far, near], false, seed, NOW);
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
        let sharp = (0..40).filter(|&s| m.muffled(&attack(), 1, 9, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        let dull = (0..40).filter(|&s| m.muffled(&attack(), 1, 0, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        assert!(sharp < dull, "{sharp} {dull}");
    }

    #[test]
    fn a_dull_teller_wears_news_down_more_often() {
        let m = Minds::new(4);
        let worn = |wits| (0..200).filter(|&s| m.worn_in_telling(&attack(), wits, Draw { seed: s, who: p(1), salt: 3 }, 9) != attack()).count();
        let (dull, sharp) = (worn(1), worn(8));
        assert!(dull > sharp && sharp > 0, "{dull} {sharp}");
        let f = m.worn_in_telling(&attack(), 0, Draw { seed: 1, who: p(1), salt: 3 }, 9);
        assert!(attack().covers(&f) && attack().specificity() - f.specificity() <= 1);
    }

    #[test]
    fn a_memory_blurs_by_steps_before_it_is_dropped() {
        let mut m = Minds::new(3);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(70);
        m.learn(p(1), heard);
        m.learn(p(2), saw(attack()));
        let mut last = attack().specificity();
        for day in [5, 7, 9, 11] {
            let at = NOW.plus(day * GameTime::DAY);
            m.fade(at);
            let b = m.beliefs(p(1))[0];
            assert!(b.claim.specificity() < last && attack().covers(&b.claim), "day {day}: {}", b.claim.spell());
            last = b.claim.specificity();
            let once = m.hash();
            m.fade(at);
            assert_eq!(m.hash(), once);
        }
        let gone = m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.beliefs(p(1)).is_empty() && gone.iter().any(|f| f.who == p(1) && f.now.is_none()));
        assert_eq!(m.beliefs(p(2))[0].claim, attack());
    }

    #[test]
    fn what_concerns_oneself_or_ones_kin_wears_far_more_slowly() {
        let mut m = Minds::new(6);
        m.set_kin(p(3), vec![EDDA]);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(25);
        for who in [1, 3, 2] {
            m.learn(p(who), heard);
        }
        m.fade(NOW.plus(5 * GameTime::DAY));
        assert!(m.beliefs(p(1)).is_empty(), "hearsay held weakly is gone");
        for who in [2, 3] {
            assert_eq!(m.beliefs(p(who))[0].claim, attack(), "{who} still holds it whole");
        }
        m.fade(NOW.plus(15 * GameTime::DAY));
        let worn = m.beliefs(p(3))[0].claim;
        assert!(worn != attack() && attack().covers(&worn));
        m.fade(NOW.plus(41 * GameTime::DAY));
        assert!(m.beliefs(p(2)).is_empty() && m.beliefs(p(3)).is_empty());
    }

    #[test]
    fn the_game_rules_beside_the_frame() {
        let feel = |f| world::social::feels(p(1), f, p(2));
        assert!(contradicts(&feel(world::Feeling::Liking), &feel(world::Feeling::Fear)));
        let fright = world::social::incident(world::social::incident::FRIGHT, MILL, 3);
        let quarrel = world::social::incident(world::social::incident::QUARREL, MILL, 3);
        assert!(contradicts(&fright, &quarrel) && !contradicts(&fright, &fright));
        let blurred = attack().agent(Ref::Someone);
        assert!(!contradicts(&attack(), &blurred));
        let not = attack().mode(Mode::Not);
        assert!(contradicts(&attack(), &not));
        let _ = Thing::None;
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
        let liking = world::social::feels(p(1), world::Feeling::Liking, p(2));
        assert!(contradicts(&liking, &liking.mode(Mode::Not)));
        assert!(contradicts(&liking.mode(Mode::Not), &liking));
        let trust_not = world::social::feels(p(1), world::Feeling::Trust, p(2)).mode(Mode::Not);
        assert!(!contradicts(&liking, &trust_not), "a denied trust does not deny liking");
    }
}
