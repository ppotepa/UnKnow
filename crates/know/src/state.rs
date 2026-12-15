//! Time-scoped beliefs about states of the world (wave O01).
//!
//! A state is a value under a key: how many loaves a baker has, where
//! someone is, what mood. A holder's belief about it carries `held_at` (the
//! game time the observed state held) and `learnt_at` (when the holder saw or
//! was told it). Nothing here knows the truth: a belief that the world has
//! since changed is stale but honest, and stays until the holder observes
//! again. All arithmetic is integer; nothing reads a clock.
//!
//! Rules, in one place:
//! - A first-hand observation at or after every held account replaces them;
//!   the old values move to a bounded history (`MAX_HISTORY`).
//! - A report agreeing with a held account is support. Full credit
//!   (`FULL_CREDIT` percent) only when its root witness differs from every
//!   root already behind the account; the same witness retold gives none;
//!   a report from nobody in particular (unknown root) gives partial credit
//!   (`PARTIAL_CREDIT` percent), once. Past `MAX_ROOTS` roots or on overflow
//!   no further credit is given (conservative).
//! - A report that disagrees and is not older than what is held is kept as a
//!   rival account with its own support (at most `MAX_ACCOUNTS`); the stronger
//!   leads and the conflict is reported. An older disagreeing report goes to
//!   history only.
//! - A retelling states only what the teller says: an omitted value stays
//!   unknown and is never filled in from the root witness.
//! - Mutable states lose confidence with the age of `held_at`:
//!   `DECAY_PERMILLE` per whole day down to `DECAY_FLOOR` permille of the
//!   support. Stable states do not decay. Decay is computed on reading; the
//!   evidence itself is kept until the bounds drop it.

use super::{Minds, Origin, Origins};
use kernel::{GameTime, Hash64, PersonId, Unit};
use std::collections::BTreeMap;
use world::{Evidence, Facet};

/// Rival accounts kept per state.
pub const MAX_ACCOUNTS: usize = 4;
/// Replaced or older accounts kept per state.
pub const MAX_HISTORY: usize = 4;
/// States kept per holder; the one learnt longest ago goes first.
pub const MAX_STATES: usize = 128;
/// Support added by an independent report, and by one of unknown root, percent.
pub const FULL_CREDIT: u8 = 15;
pub const PARTIAL_CREDIT: u8 = 5;
const CAP: u8 = 95;
/// Mutable states: permille of support lost per whole day since `held_at`, and the floor.
pub const DECAY_PERMILLE: u64 = 30;
pub const DECAY_FLOOR: u64 = 250;
const ROLE: Facet = Facet::Thing;

/// What a state is about: a kind chosen by the caller (stock, whereabouts,
/// mood) and a subject (a person, a building).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct StateKey { pub kind: u16, pub subject: u32 }

/// A state as an MCL fact (docs/lingua.md 13.1, packet 3S5): "the subject has the kind, in the
/// amount of the value". The root is `Have` with an agent (the subject, as a thing id), a theme
/// (the kind, as a thing id) and, when the value is said, an amount (the value as a number whose
/// bits are the `i32`'s). It is said as a sure assertion now. Converted at the door: the state
/// types, their order and their hashes are the same as before.
pub fn to_message(key: StateKey, value: Option<i32>) -> lingua::mcl::Message {
    use lingua::mcl::{legend, Act, Attrs, Aspect, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Role as MRole, Source, Tense};
    let have = legend::concept("Have").unwrap_or(Concept(1));
    let mut roles = vec![(MRole::Agent, NodeId(1)), (MRole::Theme, NodeId(2))];
    let mut nodes = vec![
        Node::Ev { concept: have, roles: Vec::new(), attrs: Attrs { tense: Some((Tense::Now, None)), aspect: Some(Aspect::State), negative: false, modality: Modality::None } },
        Node::En(Ent::Thing(key.subject)),
        Node::En(Ent::Thing(u32::from(key.kind))),
    ];
    if let Some(v) = value {
        roles.push((MRole::Amount, NodeId(3)));
        nodes.push(Node::Nu { n: v as u32, coins: false });
    }
    if let Node::Ev { roles: r, .. } = &mut nodes[0] { *r = roles; }
    Message { act: Act::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: Certainty::Sure, source: Source::None, nodes, names: Vec::new() }
}

/// The state a message says, the exact inverse of [`to_message`]; `None` for any other message.
/// The act, certainty and source are the speaker's, not the state's, and are not read.
pub fn from_message(m: &lingua::mcl::Message) -> Option<(StateKey, Option<i32>)> {
    use lingua::mcl::{legend, Ent, Node, NodeId, Role as MRole};
    let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
    if Some(*concept) != legend::concept("Have") || attrs.negative { return None; }
    let at = |r: MRole| roles.iter().find(|(x, _)| *x == r).map(|(_, id)| *id);
    if roles.iter().any(|(r, _)| !matches!(r, MRole::Agent | MRole::Theme | MRole::Amount)) { return None; }
    let node = |id: NodeId| m.nodes.get(usize::from(id.0));
    let Some(Node::En(Ent::Thing(subject))) = node(at(MRole::Agent)?) else { return None };
    let Some(Node::En(Ent::Thing(kind))) = node(at(MRole::Theme)?) else { return None };
    let value = match at(MRole::Amount) {
        None => None,
        Some(id) => match node(id) { Some(Node::Nu { n, coins: false }) => Some(*n as i32), _ => return None },
    };
    Some((StateKey { kind: u16::try_from(*kind).ok()?, subject: *subject }, value))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stability { Stable, Mutable }

/// What storing a report did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StateLearnt {
    New,
    /// A first-hand observation replaced the current value (kept in history).
    Replaced { old: Option<i32> },
    /// The same value seen again: times refreshed.
    Refreshed,
    /// Agreeing report; `partial` when its independence is unknown.
    Support { partial: bool },
    /// Agreeing report from a root already counted: no credit.
    NoCredit,
    /// Disagreeing report kept beside the held one; the conflict is open.
    Rival,
    /// Older than what is held: kept in history only.
    Older,
}

/// One belief as it reads at a given time.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StateView {
    pub key: StateKey,
    /// `None` when whoever reported it did not say.
    pub value: Option<i32>,
    pub held_at: GameTime,
    pub learnt_at: GameTime,
    pub evidence: Evidence,
    pub teller: Option<PersonId>,
    pub hops: u8,
    pub stability: Stability,
    /// Support as stored.
    pub support: Unit,
    /// Support after the decay of its age.
    pub confidence: Unit,
    /// Seconds between `held_at` and the time asked about.
    pub age: u64,
    /// More than one account is held.
    pub conflict: bool,
}

/// How old a belief's evidence is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct EvidenceAge { pub since_held: u64, pub since_learnt: u64 }

/// Two accounts of one state held at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StateConflict {
    pub who: PersonId,
    pub key: StateKey,
    pub leading: StateView,
    pub rival: StateView,
    pub since: GameTime,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Account {
    value: Option<i32>,
    held_at: GameTime,
    learnt_at: GameTime,
    evidence: Evidence,
    teller: Option<PersonId>,
    hops: u8,
    support: Unit,
    origins: Origins,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Fluent {
    stability: Stability,
    accounts: Vec<Account>,
    history: Vec<Account>,
    conflict_since: GameTime,
    touched: GameTime,
}

fn compatible(a: Option<i32>, b: Option<i32>) -> bool { a.is_none() || b.is_none() || a == b }

fn decayed(a: &Account, stability: Stability, at: GameTime) -> Unit {
    if stability == Stability::Stable { return a.support; }
    let days = at.since(a.held_at) / GameTime::DAY;
    let factor = 1000u64.saturating_sub(days.saturating_mul(DECAY_PERMILLE)).max(DECAY_FLOOR);
    Unit((u64::from(a.support.0) * factor / 1000) as u16)
}

fn rank(a: &Account, stability: Stability, at: GameTime) -> (u16, Evidence, GameTime, GameTime) {
    (decayed(a, stability, at).0, a.evidence, a.held_at, a.learnt_at)
}

impl Fluent {
    fn leading(&self, at: GameTime) -> usize {
        (0..self.accounts.len()).max_by_key(|&i| (rank(&self.accounts[i], self.stability, at), std::cmp::Reverse(i))).unwrap_or(0)
    }

    fn view(&self, key: StateKey, a: &Account, at: GameTime) -> StateView {
        StateView {
            key, value: a.value, held_at: a.held_at, learnt_at: a.learnt_at, evidence: a.evidence,
            teller: a.teller, hops: a.hops, stability: self.stability, support: a.support,
            confidence: decayed(a, self.stability, at), age: at.since(a.held_at),
            conflict: self.accounts.len() > 1,
        }
    }

    fn archive(&mut self, a: Account) {
        self.history.push(a);
        if self.history.len() > MAX_HISTORY {
            let oldest = (0..self.history.len()).min_by_key(|&i| (self.history[i].held_at, self.history[i].learnt_at, i)).unwrap_or(0);
            self.history.remove(oldest);
        }
    }
}

fn raise(a: &mut Account, percent: u8) {
    a.support = a.support.max(a.support.saturating_add(Unit::from_percent(percent)).min(Unit::from_percent(CAP)));
}

pub(crate) fn hash_into(states: &BTreeMap<(PersonId, StateKey), Fluent>, h: &mut Hash64) {
    h.u64(0x5354_4154).u64(states.len() as u64);
    for ((who, key), f) in states {
        h.u32(who.0).u16(key.kind).u32(key.subject).u8(f.stability as u8).u64(f.conflict_since.0).u64(f.touched.0);
        for list in [&f.accounts, &f.history] {
            h.u32(list.len() as u32);
            for a in list {
                h.u8(u8::from(a.value.is_some())).u32(a.value.unwrap_or(0) as u32).u64(a.held_at.0).u64(a.learnt_at.0);
                h.u8(a.evidence as u8).u8(a.hops).u16(a.support.0).u64(a.teller.map_or(u64::MAX, |p| u64::from(p.0)));
                a.origins.hash_into(h);
            }
        }
    }
}

impl Minds {
    /// `who` sees the state with their own eyes: it held at `held_at`, and
    /// the holder learns it at `now`.
    pub fn observe_state(&mut self, who: PersonId, key: StateKey, value: i32, held_at: GameTime, now: GameTime, stability: Stability) -> StateLearnt {
        let id = kernel::SourceId(self.next_origin);
        let origins = Origins::one(Origin::Observed(id, who));
        let fresh = Account { value: Some(value), held_at, learnt_at: now, evidence: Evidence::Witnessed, teller: None, hops: 0, support: Unit::from_percent(CAP), origins };
        let Some(f) = self.states.get_mut(&(who, key)) else {
            self.next_origin += 1;
            self.insert_state(who, key, Fluent { stability, accounts: vec![fresh], history: Vec::new(), conflict_since: now, touched: now });
            return StateLearnt::New;
        };
        if f.accounts.iter().any(|a| a.held_at > held_at) {
            f.archive(fresh);
            f.touched = now;
            return StateLearnt::Older;
        }
        self.next_origin += 1;
        f.stability = stability;
        f.touched = now;
        let old = f.accounts[f.leading(now)].value;
        let (mut same, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut f.accounts).into_iter().partition(|a| compatible(a.value, Some(value)));
        for a in rest { f.archive(a); }
        let outcome = if same.is_empty() {
            f.accounts = vec![fresh];
            StateLearnt::Replaced { old }
        } else {
            let mut keep = same.remove(0);
            for other in same { keep.origins.join(&other.origins); }
            if keep.evidence < Evidence::Witnessed { keep.origins.join(&fresh.origins); }
            keep.value = Some(value);
            keep.held_at = held_at;
            keep.learnt_at = now;
            keep.evidence = keep.evidence.max(Evidence::Witnessed);
            keep.teller = None;
            keep.hops = 0;
            keep.support = keep.support.max(fresh.support);
            f.accounts = vec![keep];
            StateLearnt::Refreshed
        };
        f.conflict_since = now;
        outcome
    }

    /// `who` is told, or hears, that the state held at `held_at`. `teller`
    /// is `None` when nobody in particular is the source (root unknown).
    /// `value` is `None` when the report does not say.
    #[allow(clippy::too_many_arguments)]
    pub fn hear_state(&mut self, who: PersonId, teller: Option<PersonId>, key: StateKey, value: Option<i32>, held_at: GameTime, now: GameTime, stability: Stability) -> StateLearnt {
        let origin = teller.map_or(Origin::Unattributed, Origin::Asserted);
        self.take_account(who, key, stability, now, Account {
            value, held_at, learnt_at: now, evidence: Evidence::Told, teller, hops: 1,
            support: Unit::from_percent(70), origins: Origins::one(origin),
        })
    }

    /// `teller` passes on what they believe of the state. With `say_value`
    /// false the listener learns only that the teller has a belief, and the
    /// value stays unknown to them. `None` when the teller holds nothing.
    pub fn tell_state(&mut self, teller: PersonId, listener: PersonId, key: StateKey, say_value: bool, now: GameTime) -> Option<StateLearnt> {
        let f = self.states.get(&(teller, key))?;
        let a = &f.accounts[f.leading(now)];
        let strong = a.evidence >= Evidence::Witnessed;
        let hops = a.hops.saturating_add(1);
        let base: i32 = if strong { 70 } else { 45 };
        let percent = (base - 8 * (i32::from(hops) - 1)).clamp(5, CAP.into()) as u8;
        let told = Account {
            value: if say_value { a.value } else { None },
            held_at: a.held_at, learnt_at: now,
            evidence: if strong { Evidence::Told } else { Evidence::Hearsay },
            teller: Some(teller), hops, support: Unit::from_percent(percent), origins: a.origins.clone(),
        };
        let stability = f.stability;
        Some(self.take_account(listener, key, stability, now, told))
    }

    fn take_account(&mut self, who: PersonId, key: StateKey, stability: Stability, now: GameTime, mut incoming: Account) -> StateLearnt {
        let Some(f) = self.states.get_mut(&(who, key)) else {
            self.insert_state(who, key, Fluent { stability, accounts: vec![incoming], history: Vec::new(), conflict_since: now, touched: now });
            return StateLearnt::New;
        };
        f.touched = now;
        if let Some(i) = f.accounts.iter().position(|a| compatible(a.value, incoming.value)) {
            let held = &mut f.accounts[i];
            let outcome = if incoming.origins.adds_independent(&held.origins, ROLE) {
                raise(held, FULL_CREDIT);
                StateLearnt::Support { partial: false }
            } else if incoming.origins.adds_possible(&held.origins, ROLE) {
                raise(held, PARTIAL_CREDIT);
                StateLearnt::Support { partial: true }
            } else {
                StateLearnt::NoCredit
            };
            held.origins.join(&incoming.origins);
            if held.value.is_none() { held.value = incoming.value; }
            held.held_at = held.held_at.max(incoming.held_at);
            held.learnt_at = held.learnt_at.max(now);
            return outcome;
        }
        if f.accounts.iter().all(|a| incoming.held_at < a.held_at) {
            f.archive(incoming);
            return StateLearnt::Older;
        }
        incoming.learnt_at = now;
        f.accounts.push(incoming);
        if f.accounts.len() > MAX_ACCOUNTS {
            let weakest = (0..f.accounts.len()).min_by_key(|&i| (rank(&f.accounts[i], f.stability, now), std::cmp::Reverse(i))).unwrap_or(0);
            let gone = f.accounts.remove(weakest);
            f.archive(gone);
        }
        f.conflict_since = now;
        StateLearnt::Rival
    }

    fn insert_state(&mut self, who: PersonId, key: StateKey, f: Fluent) {
        let low = (who, StateKey { kind: 0, subject: 0 });
        let high = (who, StateKey { kind: u16::MAX, subject: u32::MAX });
        let held: Vec<_> = self.states.range(low..=high).map(|(k, v)| (v.touched, *k)).collect();
        if held.len() >= MAX_STATES {
            if let Some(&(_, oldest)) = held.iter().min() { self.states.remove(&oldest); }
        }
        self.states.insert((who, key), f);
    }

    /// What `who` believes of the state as of `now`: the stronger account
    /// after decay. Flags a conflict when rivals are held.
    pub fn state(&self, who: PersonId, key: StateKey, now: GameTime) -> Option<StateView> {
        let f = self.states.get(&(who, key))?;
        Some(f.view(key, &f.accounts[f.leading(now)], now))
    }

    /// Every account held, strongest first.
    pub fn state_accounts(&self, who: PersonId, key: StateKey, now: GameTime) -> Vec<StateView> {
        let Some(f) = self.states.get(&(who, key)) else { return Vec::new() };
        let mut all: Vec<_> = (0..f.accounts.len()).map(|i| (rank(&f.accounts[i], f.stability, now), std::cmp::Reverse(i))).collect();
        all.sort_by(|a, b| b.cmp(a));
        all.into_iter().map(|(_, std::cmp::Reverse(i))| f.view(key, &f.accounts[i], now)).collect()
    }

    /// What `who` believes held at `at`: the latest account, held or past,
    /// whose state held at or before `at`. A mutable state read a long time
    /// after its `held_at` has an `age` and a lower confidence.
    pub fn state_at(&self, who: PersonId, key: StateKey, at: GameTime) -> Option<StateView> {
        let f = self.states.get(&(who, key))?;
        let all = f.accounts.iter().chain(&f.history).filter(|a| a.held_at <= at);
        let best = all.max_by_key(|a| (a.held_at, a.learnt_at, decayed(a, f.stability, at).0))?;
        Some(f.view(key, best, at))
    }

    /// How old the leading evidence is at `now`.
    pub fn evidence_age(&self, who: PersonId, key: StateKey, now: GameTime) -> Option<EvidenceAge> {
        let v = self.state(who, key, now)?;
        Some(EvidenceAge { since_held: now.since(v.held_at), since_learnt: now.since(v.learnt_at) })
    }

    /// States of `who` whose accounts came into conflict at or after `since`
    /// and still conflict at `now`. For a plan to be reconsidered.
    pub fn conflicts_since(&self, who: PersonId, since: GameTime, now: GameTime) -> Vec<StateConflict> {
        let low = (who, StateKey { kind: 0, subject: 0 });
        let high = (who, StateKey { kind: u16::MAX, subject: u32::MAX });
        self.states.range(low..=high).filter(|(_, f)| f.accounts.len() > 1 && f.conflict_since >= since).map(|((_, key), f)| {
            let views = self.state_accounts(who, *key, now);
            StateConflict { who, key: *key, leading: views[0], rival: views[1], since: f.conflict_since }
        }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_round_trips() {
        let kinds = [0u16, 1, 0x0100, 0x0105, 0x7fff, 0x8000, u16::MAX];
        let subjects = [0u32, 1, 3, 255, 65_536, i32::MAX as u32, u32::MAX];
        let values = [None, Some(0), Some(1), Some(4), Some(-1), Some(1000), Some(i32::MAX), Some(i32::MIN)];
        let mut n = 0;
        for &kind in &kinds {
            for &subject in &subjects {
                for &v in &values {
                    let key = StateKey { kind, subject };
                    let m = to_message(key, v);
                    assert_eq!(m.validate(), Ok(()), "{}", m.spell());
                    assert_eq!(from_message(&m), Some((key, v)));
                    let again = lingua::mcl::Message::parse(&m.spell()).expect("spelled text reads");
                    assert_eq!(from_message(&again), Some((key, v)));
                    n += 1;
                }
            }
        }
        assert_eq!(n, 7 * 7 * 8);
        let other = lingua::mcl::Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Sleep agent:n1 | n1 En speaker").expect("reads");
        assert_eq!(from_message(&other), None);
    }
}
