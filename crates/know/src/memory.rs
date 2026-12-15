//! The belief store: each person's memories, the sources they are built from and the
//! view each one gives (FOUNDATION 7.1, 7.4).

use super::*;
use crate::claim::Claim;

#[derive(Clone, Debug)]
pub(crate) struct Memory {
    pub(crate) id: AccountId,
    pub(crate) account: Option<AccountId>,
    pub(crate) sources: Vec<Source>,
    pub(crate) view: Belief,
    /// Always `Claim::from_frame(&view.claim)`; set by `new` and `refresh`.
    pub(crate) claim: Claim,
}

fn strength(b: &Belief) -> (Evidence, Unit) {
    (b.evidence, b.confidence)
}

fn same_source(a: &Belief, b: &Belief) -> bool {
    a.claim == b.claim && a.evidence == b.evidence && a.teller == b.teller && a.via == b.via && a.hops == b.hops
}

impl Memory {
    pub(crate) fn new(id: AccountId, account: Option<AccountId>, source: Source) -> Self {
        Self { id, account, view: source.belief, claim: source.claim.clone(), sources: vec![source] }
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
        let (view, claim, _) = self.summarize();
        self.view = view;
        self.claim = claim;
    }

    /// The best source for each role counts toward the view of the whole.
    /// The view can only be as certain as the least certain role it includes.
    fn summarize(&self) -> (Belief, Claim, usize) {
        if self.sources.len() == 1 {
            return (self.sources[0].belief, self.sources[0].claim.clone(), 0);
        }
        let whole = self.sources.iter().skip(1).fold(self.sources[0].claim.clone(), |f, b| {
            f.merge(&b.claim).expect("sources of a memory agree")
        });
        let roles = Role::ALL.map(|role| {
            let (source, b) = self.support(&whole, role);
            (role, source, b, b.role_confidence(role))
        });
        let stated = || roles.into_iter().filter(|(role, _, _, _)| role_is_stated(&whole, *role));
        let (_, source, base, _) = stated().min_by_key(|(_, _, b, conf)| (b.evidence, *conf)).unwrap_or(roles[0]);
        let confidence = stated().map(|(_, _, _, conf)| conf).min().unwrap_or(base.confidence);
        (Belief { claim: *whole.view(), confidence, ..base.belief }, whole, source)
    }

    pub(crate) fn support(&self, claim: &Claim, role: Role) -> (usize, &Source) {
        let claim = claim.view();
        self.sources.iter().enumerate()
            .filter(|(_, b)| with_role_frame(*claim, b.claim.view(), role) == *claim)
            .max_by_key(|(_, b)| (b.evidence, b.role_confidence(role))).expect("the role comes from a source")
    }

    /// Evidence for a factual disagreement with this combined view. Only a
    /// role whose differing value would cause the clash can supply evidence.
    fn dispute(&self, other: &Claim) -> (usize, Belief) {
        let claim = self.view.claim;
        let other = other.view();
        if claim.mode == other.mode && claim.verb == other.verb {
            let roles = Role::ALL.into_iter().filter(|&r| contradicts(&claim, &with_role_frame(claim, other, r)));
            if let Some((i, b, confidence)) = roles.map(|r| {
                let (i, b) = self.support(&self.claim, r);
                (i, b, b.role_confidence(r))
            }).max_by_key(|(_, b, conf)| (b.evidence, *conf)) {
                return (i, Belief { claim, confidence, ..b.belief });
            }
        }
        (self.summarize().2, self.view)
    }
}

/// The role as a frame; for what is only compared.
pub(crate) fn with_role_frame(mut f: Frame, from: &Frame, role: Role) -> Frame {
    match role {
        Role::Agent => f.agent = from.agent,
        Role::Patient => f.patient = from.patient,
        Role::Thing => f.thing = from.thing,
        Role::Place => f.place = from.place,
        Role::Time => f.time = from.time,
    }
    f
}

pub(crate) fn one_role(f: &Claim, role: Role) -> Claim {
    let f = f.view();
    Claim::from_frame(&with_role_frame(Frame::new(f.verb).mode(f.mode), f, role))
}

pub(crate) fn new_memory_id(next: &mut u32) -> AccountId {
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
pub(crate) fn uncontested(old: &Claim, correction: &Claim) -> Option<Claim> {
    let before = *old.view();
    let correction = correction.view();
    let mut old = before;
    if old.verb != correction.verb || old.mode != correction.mode {
        return None;
    }
    for role in Role::ALL {
        if contradicts(&before, &with_role_frame(before, correction, role)) {
            let absent = Frame::new(old.verb);
            old = with_role_frame(old, &absent, role);
        }
    }
    (old != before && !contradicts(&old, correction)).then(|| Claim::from_frame(&old))
}


impl Minds {
    /// True when `held` says what `f` says with equal or more detail, and every
    /// kind `f` names is the kind of the person `held` names there.
    pub fn fits(&self, held: &Frame, f: &Frame) -> bool {
        held.covers(f) && self.kinds_agree(&Claim::from_frame(held), &Claim::from_frame(f))
    }

    pub(crate) fn fits_claims(&self, held: &Claim, f: &Claim) -> bool {
        held.covers(f) && self.kinds_agree(held, f)
    }

    pub(crate) fn kinds_agree(&self, a: &Claim, b: &Claim) -> bool {
        let (a, b) = (a.view(), b.view());
        let agree = |x: Ref, y: Ref| match (x, y) {
            (Ref::Person(p), Ref::Kind(k)) | (Ref::Kind(k), Ref::Person(p)) => self.kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }

    /// The belief by which `who` holds `f`. A source that covers the question
    /// can answer it with greater certainty than the whole combined view.
    pub fn holds(&self, who: PersonId, f: &Frame) -> Option<&Belief> {
        let f = Claim::from_frame(f);
        let i = self.held_index(who, &f)?;
        Some(self.held_view(who, i, &f))
    }

    /// The supported view attached to this occurrence alone.
    pub fn holds_account(&self, who: PersonId, f: &Frame, account: AccountId) -> Option<&Belief> {
        let f = Claim::from_frame(f);
        let i = self.held_in(who, &f, |m| m.account == Some(account))?;
        Some(self.held_view(who, i, &f))
    }

    /// The occurrence associated with the selected held view, when identified.
    pub fn account_of(&self, who: PersonId, f: &Frame) -> Option<AccountId> {
        self.account_of_claim(who, &Claim::from_frame(f))
    }

    /// `account_of` for a claim.
    pub fn account_of_claim(&self, who: PersonId, c: &Claim) -> Option<AccountId> {
        self.held_index(who, c).and_then(|i| self.memories[who.index()][i].account)
    }

    pub(crate) fn held_view(&self, who: PersonId, i: usize, f: &Claim) -> &Belief {
        let memory = &self.memories[who.index()][i];
        let source = memory.sources.iter().filter(|b| self.fits_claims(&b.claim, f)).max_by_key(|b| strength(b));
        source.filter(|b| strength(b) >= strength(&memory.view)).map_or(&memory.view, |b| &b.belief)
    }

    pub(crate) fn held_index(&self, who: PersonId, f: &Claim) -> Option<usize> {
        self.held_in(who, f, |_| true)
    }

    pub(crate) fn held_in(&self, who: PersonId, f: &Claim, accepts: impl Fn(&Memory) -> bool) -> Option<usize> {
        let list = self.memories.get(who.index())?;
        let start = list.partition_point(|m| m.claim < *f);
        list.iter().enumerate().skip(start).take_while(|(_, m)| m.claim == *f)
            .filter(|(_, m)| accepts(m)).max_by_key(|(_, m)| strength(&m.view)).map(|(i, _)| i)
            .or_else(|| list.iter().position(|m| accepts(m) && self.fits_claims(&m.claim, f)))
    }

    /// A fuller memory may also contain details heard from a third party.
    /// Only a direct source covering all the requested details counts here.
    pub fn has_seen(&self, who: PersonId, claim: &Frame) -> bool {
        self.has_seen_claim(who, &Claim::from_frame(claim))
    }

    /// `has_seen` for a claim.
    pub fn has_seen_claim(&self, who: PersonId, claim: &Claim) -> bool {
        self.held_index(who, claim).is_some_and(|i| self.direct_source(who, i, claim))
    }

    pub(crate) fn direct_source(&self, who: PersonId, i: usize, claim: &Claim) -> bool {
        self.memories[who.index()][i].sources.iter().any(|b| {
            b.evidence >= Evidence::Witnessed && self.fits_claims(&b.claim, claim)
        })
    }

    pub(crate) fn store(&mut self, who: PersonId, belief: Belief, merge: bool, account: Option<AccountId>, origins: Option<Origins>) -> Learnt {
        let f = Claim::from_frame(&belief.claim);
        let list = &self.memories[who.index()];
        let start = list.partition_point(|m| m.claim < f);
        let exact = list.iter().enumerate().skip(start).take_while(|(_, m)| m.claim == f)
            .find(|(_, m)| m.account == account).map(|(i, _)| i);
        let i = exact.or_else(|| {
            if !merge {
                return list.iter().position(|m| m.account == account && m.sources.iter().any(|b| same_source(b, &belief)));
            }
            self.held_in(who, &f, |m| m.account == account).or_else(|| {
                list.iter().position(|m| m.account == account && self.kinds_agree(&m.claim, &f) && m.claim.merge(&f).is_some())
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
                let (_, _, source) = m.summarize();
                m.sources[source].set_confidence(belief.confidence);
                Learnt::Replaced { old }
            } else {
                let origins = origins.unwrap_or_else(|| original_source(who, belief, &mut self.next_origin));
                m.sources.push(Source::with_claim(belief, f.clone(), origins));
                if old.claim == *f.view() { Learnt::Replaced { old } } else { Learnt::Merged { old } }
            }
        } else {
            let origins = origins.unwrap_or_else(|| original_source(who, belief, &mut self.next_origin));
            memories.push(Memory::new(new_memory_id(&mut self.next_memory), account, Source::with_claim(belief, f, origins)));
            Learnt::New
        };
        self.refresh(who);
        change
    }

    pub(crate) fn refresh(&mut self, who: PersonId) {
        let memories = &mut self.memories[who.index()];
        for m in &mut *memories {
            m.refresh();
        }
        memories.sort_by(|a, b| a.claim.cmp(&b.claim).then(a.account.cmp(&b.account)).then(a.id.cmp(&b.id)));
        memories.dedup_by(|later, first| {
            if later.claim != first.claim || later.account != first.account {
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

    pub(crate) fn clash(&self, who: PersonId, claim: &Claim, account: Option<AccountId>) -> Option<(usize, usize, Belief)> {
        let memories = self.memories.get(who.index())?;
        let clashes = memories.iter().enumerate().filter(|(_, m)| m.account == account).filter_map(|(i, m)| {
            let direct = m.sources.iter().enumerate().filter(|(_, b)| contradicts(b.claim.view(), claim.view())).max_by_key(|(_, b)| strength(b));
            let disputed = if contradicts(m.claim.view(), claim.view()) {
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

    pub(crate) fn revise(&mut self, who: PersonId, old: Belief, confidence: Unit, account: Option<AccountId>) {
        let Some(i) = self.held_in(who, &Claim::from_frame(&old.claim), |m| m.account == account) else { return };
        let m = &mut self.memories[who.index()][i];
        let source = m.sources.iter().position(|b| b.belief == old).unwrap_or_else(|| m.summarize().2);
        m.sources[source].set_confidence(confidence);
        self.refresh(who);
    }
}

#[cfg(test)]
mod claim_tests {
    use super::*;
    use kernel::{draw_below, stream, PlaceId};
    use world::social::{deed, feels, Feeling};
    use world::{Deed, Pos, Thing, Verb};

    const PEOPLE: u32 = 6;

    fn p(n: u32) -> PersonId { PersonId(n) }

    fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 { draw_below(seed, stream::TALK, a, b, 0x3531_4701, n) }

    /// Every source's claim is the claim of its belief's frame; every memory's too,
    /// and the memories stand sorted by it.
    fn check(m: &Minds, what: &str) {
        for (who, list) in m.memories.iter().enumerate() {
            for mem in list {
                assert!(mem.claim == Claim::from_frame(&mem.view.claim) && mem.claim.exact() == Claim::from_frame(&mem.view.claim).exact(), "{what}: memory of {who}");
                for s in &mem.sources {
                    assert!(s.claim == Claim::from_frame(&s.belief.claim), "{what}: source of {who}");
                }
            }
            assert!(list.windows(2).all(|w| (&w[0].claim, w[0].account, w[0].id) <= (&w[1].claim, w[1].account, w[1].id)), "{what}: order of {who}");
            let view: Vec<_> = list.iter().map(|mem| mem.view).collect();
            assert_eq!(m.beliefs(p(who as u32)), &view[..], "{what}: beliefs of {who}");
        }
    }

    #[test]
    fn claims_follow_beliefs_through_every_call() {
        for seed in 1..=3u64 {
            let mut m = Minds::new(PEOPLE as usize);
            m.set_kinds(&[0, 1, 0, 1, 2, 2]);
            m.set_kin(p(0), vec![p(1)]);
            for call in 0..160u32 {
                let day = call / 8;
                let now = GameTime(u64::from(day) * GameTime::DAY + u64::from(call % 24) * GameTime::HOUR);
                let s = |slot: u64, n: u32| pick(seed, u64::from(call), slot, n);
                let actor = s(1, PEOPLE);
                let victim = (actor + 1 + s(2, PEOPLE - 1)) % PEOPLE;
                let place = PlaceId(1 + s(3, 3));
                let fresh = match s(4, 4) {
                    0 => deed(Verb::Attack, p(actor), Ref::Person(p(victim)), Thing::None, place, day),
                    1 => deed(Verb::Steal, p(actor), Ref::Person(p(victim)), Thing::Coins(1 + s(5, 9) as u16), place, day),
                    2 => feels(p(actor), Feeling::from_code(s(5, 4) as u8), p(victim)),
                    _ => deed(Verb::Attack, p(victim), Ref::Person(p(actor)), Thing::None, place, day),
                };
                let who = p(s(6, PEOPLE));
                let other = p((who.0 + 1 + s(7, PEOPLE - 1)) % PEOPLE);
                let held = m.beliefs(who).get(s(8, 8) as usize).map(|b| b.claim);
                match call % 7 {
                    0 | 1 => {
                        let ons = [Onlooker { who, steps: s(9, 4), senses: 2, busy: false }, Onlooker { who: other, steps: 0, senses: 3, busy: false }];
                        m.witness_reported(&Deed { frame: fresh, at: Pos { x: 0, y: 0 } }, &ons, false, seed, now);
                    }
                    2 | 3 => { m.tell_reported(who, other, held.unwrap_or(fresh), now); }
                    4 => {
                        let b = Belief { claim: fresh, confidence: Unit::from_percent(60), evidence: Evidence::Hearsay, teller: Some(other), via: None, hops: 2, acquired: now, worn: 0 };
                        m.absorb(who, b);
                    }
                    5 => { m.lower(&fresh, 2, Draw { seed, who, salt: u64::from(call) }, day); }
                    _ => { m.fade(GameTime(u64::from(day + 4) * GameTime::DAY)); }
                }
                check(&m, &format!("seed {seed} call {call}"));
            }
        }
    }
}
