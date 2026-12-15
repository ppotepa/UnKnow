//! The belief store: each person's memories, the sources they are built from and the
//! view each one gives (FOUNDATION 7.1, 7.4).

use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Memory {
    pub(crate) id: AccountId,
    pub(crate) account: Option<AccountId>,
    pub(crate) sources: Vec<Source>,
    pub(crate) view: Belief,
}

fn strength(b: &Belief) -> (Evidence, Unit) {
    (b.evidence, b.confidence)
}

fn same_source(a: &Belief, b: &Belief) -> bool {
    a.claim == b.claim && a.evidence == b.evidence && a.teller == b.teller && a.via == b.via && a.hops == b.hops
}

impl Memory {
    pub(crate) fn new(id: AccountId, account: Option<AccountId>, source: Source) -> Self {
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

    pub(crate) fn support(&self, claim: &Frame, role: Role) -> (usize, &Source) {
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

pub(crate) fn with_role(mut f: Frame, from: &Frame, role: Role) -> Frame {
    match role {
        Role::Agent => f.agent = from.agent,
        Role::Patient => f.patient = from.patient,
        Role::Thing => f.thing = from.thing,
        Role::Place => f.place = from.place,
        Role::Time => f.time = from.time,
    }
    f
}

pub(crate) fn one_role(f: &Frame, role: Role) -> Frame { with_role(Frame::new(f.verb).mode(f.mode), f, role) }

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
pub(crate) fn uncontested(mut old: Frame, correction: &Frame) -> Option<Frame> {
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
    /// True when `held` says what `f` says with equal or more detail, and every
    /// kind `f` names is the kind of the person `held` names there.
    pub fn fits(&self, held: &Frame, f: &Frame) -> bool {
        held.covers(f) && self.kinds_agree(held, f)
    }

    pub(crate) fn kinds_agree(&self, a: &Frame, b: &Frame) -> bool {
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

    pub(crate) fn held_view(&self, who: PersonId, i: usize, f: &Frame) -> &Belief {
        let memory = &self.memories[who.index()][i];
        let source = memory.sources.iter().filter(|b| self.fits(&b.claim, f)).max_by_key(|b| strength(b));
        source.filter(|b| strength(b) >= strength(&memory.view)).map_or(&memory.view, |b| &b.belief)
    }

    pub(crate) fn held_index(&self, who: PersonId, f: &Frame) -> Option<usize> {
        self.held_in(who, f, |_| true)
    }

    pub(crate) fn held_in(&self, who: PersonId, f: &Frame, accepts: impl Fn(&Memory) -> bool) -> Option<usize> {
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

    pub(crate) fn direct_source(&self, who: PersonId, i: usize, claim: &Frame) -> bool {
        self.memories[who.index()][i].sources.iter().any(|b| {
            b.evidence >= Evidence::Witnessed && self.fits(&b.claim, claim)
        })
    }

    pub(crate) fn store(&mut self, who: PersonId, belief: Belief, merge: bool, account: Option<AccountId>, origins: Option<Origins>) -> Learnt {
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

    pub(crate) fn refresh(&mut self, who: PersonId) {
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

    pub(crate) fn clash(&self, who: PersonId, claim: &Frame, account: Option<AccountId>) -> Option<(usize, usize, Belief)> {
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

    pub(crate) fn revise(&mut self, who: PersonId, old: Belief, confidence: Unit, account: Option<AccountId>) {
        let Some(i) = self.held_in(who, &old.claim, |m| m.account == account) else { return };
        let m = &mut self.memories[who.index()][i];
        let source = m.sources.iter().position(|b| b.belief == old).unwrap_or_else(|| m.summarize().1);
        m.sources[source].set_confidence(confidence);
        self.refresh(who);
    }
}
