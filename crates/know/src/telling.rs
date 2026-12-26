//! Seeing a deed, telling it on, finding a lie out and the belief a listener forms from
//! a telling (FOUNDATION 7.1, 7.4).

use super::*;
use crate::claim::Claim;
use crate::held::Held;

#[derive(Clone)]
struct ToldSource {
    held: Held,
    account: Option<AccountId>,
}


/// Evidence for one row of held_of. Its roots are private to the belief store.
#[derive(Clone)]
pub struct HeldSupport {
    account: Option<AccountId>,
    origins: Origins,
}

impl std::fmt::Debug for HeldSupport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HeldSupport")
    }
}

impl HeldSupport {
    pub fn same_occurrence(&self, other: &Self) -> bool {
        self.account == other.account
    }

    pub fn adds_witness(&self, known: &Self) -> bool {
        Facet::ALL.into_iter().any(|role| self.origins.adds_independent(&known.origins, role))
    }

    pub fn include(&mut self, other: &Self) {
        if self.same_occurrence(other) {
            self.origins.join(&other.origins);
        }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        match self.account {
            Some(id) => { h.u8(1).u32(id.0); }
            None => { h.u8(0); }
        }
        self.origins.hash_into(h);
    }
}

impl Minds {
    /// The index is from held_of(who) before filtering, never a search by claim.
    pub fn held_support(&self, who: PersonId, index: usize) -> Option<HeldSupport> {
        let memory = self.memories.get(who.index())?.get(index)?;
        let origins = self.origins_for(who, index, &memory.view.claim);
        Some(HeldSupport { account: memory.account, origins })
    }

    /// Each role uses only the roots of sources that support that role in
    /// the wording being passed on, even if the memory was combined.
    fn origins_for(&self, who: PersonId, i: usize, claim: &Claim) -> Origins {
        let mut origins = Origins::default();
        for role in Facet::ALL.into_iter().filter(|&r| role_is_stated(claim, r)) {
            let part = one_role(claim, role);
            for source in &self.memories[who.index()][i].sources {
                if self.fits_claims(&source.held.claim, &part) {
                    origins.join_role(&source.origins, role);
                    origins.join_role(&source.credited, role);
                }
            }
        }
        origins
    }

    /// True when `listener` already holds `lie` as its own memory (a finding out of it was made).
    fn lie_remembered(&self, listener: PersonId, lie: &Claim) -> bool {
        self.memories[listener.index()].iter().any(|m| m.account.is_none() && m.view.claim == *lie && m.sources.iter().any(|b| b.evidence == Evidence::Own))
    }

    /// How many independent origins stand behind one facet of a claim `who` holds: each root
    /// observer or asserter counts once, however many tellings carried it, and a copy passed
    /// on adds none. A root of unknown lineage is reported apart (`unknown`) and never counted;
    /// `capped` says more were met than the store keeps. `None` when `who` holds nothing of it.
    pub fn witnesses(&self, who: PersonId, claim: &Claim, role: Facet) -> Option<Witnesses> {
        let i = self.held_index(who, claim).filter(|_| role_is_stated(claim, role))?;
        let (independent, unknown, capped) = self.origins_for(who, i, &one_role(claim, role)).count(role);
        Some(Witnesses { independent: independent.min(usize::from(u8::MAX)) as u8, unknown, capped })
    }

    /// Carry the source of the chosen version. Other information that raised
    /// the teller's confidence stays with the teller, as do omitted roles.
    fn carried_origins(&self, who: PersonId, i: usize, intact: &Claim, spoken: &Claim) -> Origins {
        let m = &self.memories[who.index()][i];
        let view = self.held_view(who, i, intact);
        let raw = m.sources.iter().find(|b| std::ptr::eq(&b.held, view));
        let mut origins = Origins::default();
        for role in Facet::ALL.into_iter().filter(|&r| role_is_stated(spoken, r)) {
            let source = raw.or_else(|| {
                let part = one_role(intact, role);
                m.sources.iter().filter(|b| self.fits_claims(&b.held.claim, &part)).max_by_key(|b| (b.evidence, b.role_confidence(role)))
            });
            if let Some(source) = source { origins.join_role(&source.origins, role); }
        }
        origins
    }

    fn corroborate(&mut self, who: PersonId, i: usize, old: &Held, offered: &Claim, incoming: &Origins, known: &Origins) {
        let m = &self.memories[who.index()][i];
        let raw = m.sources.iter().position(|b| b.held == *old);
        let old_claim = raw.map_or_else(|| old.claim.clone(), |r| m.sources[r].held.claim.clone());
        let roles = Facet::ALL.map(|role| {
            let helps = role_is_stated(&old_claim, role) && self.fits_claims(offered, &one_role(&old_claim, role)) && incoming.adds_independent(known, role);
            helps.then(|| raw.unwrap_or_else(|| m.support(&old_claim, role).0))
        });
        for (role, source) in Facet::ALL.into_iter().zip(roles) {
            if let Some(source) = source {
                self.memories[who.index()][i].sources[source].corroborate(role, incoming, Unit::from_percent(15), Unit::from_percent(95));
            }
        }
    }

    // ---- seeing and telling ----

    pub(crate) fn witness_inner(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: Option<AccountId>) -> Witnessed {
        // A deed with a thing or a kind the narrow form cannot hold is seen all the same.
        let claim = Claim::try_from_message_wide(deed.claim()).expect("a deed is a valid message");
        for p in deed.parties() {
            self.store(p, Held::own(claim.clone(), Evidence::Own, Unit::ONE, now), false, account, None);
        }
        let today = now.day() as u32;
        let mut seen: Vec<(PersonId, Claim)> = Vec::new();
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
            let took_claim = self.muffled_claim(&claim, o.steps.saturating_sub(reach), o.senses, d, today);
            seen.push((o.who, took_claim.clone()));
            let held = self.held_in(o.who, &took_claim, |m| m.account == account);
            if held.is_none_or(|i| !self.direct_source(o.who, i, &took_claim)) {
                self.store(o.who, Held::own(took_claim, Evidence::Witnessed, Unit::from_percent(95), now), true, account, None);
            }
            if held.is_none() {
                newly.push(o.who);
            }
        }
        seen.sort();
        newly.sort();
        Witnessed { event: deed.event, seen: seen.iter().map(|s| s.0).collect(), newly, took: seen.iter().map(|s| s.1.clone()).collect() }
    }

    /// Step 3, and says what changed: whether the belief is new to the listener and, for
    /// `Doubted` and `Refuted`, which held belief clashed.
    pub fn tell_held(&mut self, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Told {
        self.retell_held(teller, listener, c, c, now)
    }

    /// Retell the selected intact version with the spoken amount of detail.
    /// Select the source before simplification, which can hide the difference
    /// between two occurrences or incompatible accounts.
    pub fn retell_held(&mut self, teller: PersonId, listener: PersonId, intact: &Claim, spoken: &Claim, now: GameTime) -> Told {
        let source = self.held_index(teller, intact).filter(|_| self.fits_claims(intact, spoken));
        let account = source.and_then(|i| self.memories[teller.index()][i].account);
        self.tell_reported_inner(teller, listener, spoken, now, account, source.map(|i| (i, intact.clone())))
    }

    /// Pass on one identified occurrence without transferring support from a
    /// different occurrence with the same wording.
    pub fn tell_account_held(&mut self, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime, account: AccountId) -> Told {
        let source = self.held_in(teller, c, |m| m.account == Some(account)).map(|i| (i, c.clone()));
        self.tell_reported_inner(teller, listener, c, now, Some(account), source)
    }

    pub(crate) fn tell_reported_inner(&mut self, teller: PersonId, listener: PersonId, claim_c: &Claim, now: GameTime, account: Option<AccountId>, source: Option<(usize, Claim)>) -> Told {
        if self.lore.is_some() { self.recalled(teller, claim_c); }
        let before = self.held_in(listener, claim_c, |m| m.account == account).is_some();
        let clash = self.clash(listener, claim_c, account).map(|(_, _, b)| b);
        let heard = self.tell_inner(teller, listener, claim_c, now, account, source);
        if matches!(heard, Heard::New | Heard::Known | Heard::Doubted) {
            self.note_given(teller, listener, claim_c);
        }
        let new_belief = !before && self.held_in(listener, claim_c, |m| m.account == account).is_some();
        let contradicted = match heard {
            Heard::Doubted | Heard::Refuted { .. } => clash,
            _ => None,
        };
        Told { heard, new_belief, contradicted }
    }

    fn tell_inner(&mut self, teller: PersonId, listener: PersonId, claim_c: &Claim, now: GameTime, account: Option<AccountId>, source: Option<(usize, Claim)>) -> Heard {
        let t = source.as_ref().map(|(i, intact)| self.held_view(teller, *i, intact).clone());
        let origins = source.as_ref().map_or_else(|| Origins::one(Origin::Asserted(teller)), |(i, intact)| self.carried_origins(teller, *i, intact, claim_c));
        let nb = self.version(t.as_ref(), teller, listener, claim_c, now);
        self.take_in(teller, listener, claim_c, now, account, t, origins, nb)
    }

    /// What a listener does with the belief `nb` that a telling gave: corroborates, doubts,
    /// or finds the lie out, against what the listener holds. Shared by `tell_inner` and
    /// `hear_held` (which gives its own belief and origins, and no teller memory `t`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn take_in(&mut self, teller: PersonId, listener: PersonId, claim_c: &Claim, now: GameTime, account: Option<AccountId>, t: Option<Held>, origins: Origins, nb: Held) -> Heard {
        if let Some(i) = self.held_in(listener, claim_c, |m| m.account == account) {
            let old = self.held_view(listener, i, claim_c).clone();
            let known = self.origins_for(listener, i, claim_c);
            let independent = Facet::ALL.into_iter().any(|r| role_is_stated(claim_c, r) && origins.adds_independent(&known, r));
            let shorter = nb.evidence > old.evidence || nb.hops < old.hops;
            if independent {
                self.corroborate(listener, i, &old, claim_c, &origins, &known);
            }
            if independent || shorter {
                self.store(listener, nb, true, account, Some(origins));
            }
            return Heard::Known;
        }
        let Some((memory, source, e)) = self.clash(listener, claim_c, account) else {
            self.store(listener, nb, true, account, Some(origins));
            return Heard::New;
        };
        let told_source = t.clone().map(|held| ToldSource { held, account });
        let carrier = t.as_ref().filter(|t| t.evidence < Evidence::Witnessed).and_then(|t| t.teller);
        if e.evidence >= Evidence::Witnessed {
            let liar = carrier.unwrap_or(teller);
            return self.found_out(teller, listener, liar, told_source, claim_c, now);
        }
        if let (Some(tb), Some(liar)) = (t.as_ref(), e.teller) {
            if tb.evidence >= Evidence::Witnessed {
                let memories = &mut self.memories[listener.index()];
                let old = &mut memories[memory].sources[source];
                if let Some(retained) = uncontested(&old.held.claim, claim_c) {
                    old.set_claim(retained);
                    old.recompute_confidence();
                } else {
                    memories[memory].sources.remove(source);
                }
                memories.retain(|m| !m.sources.is_empty());
                self.refresh(listener);
                self.store(listener, nb, true, account, Some(origins));
                return self.found_out(teller, listener, liar, told_source, claim_c, now);
            }
        }
        let mine = [e.teller, e.via];
        let mut theirs = vec![t.as_ref().and_then(|t| t.teller), t.as_ref().and_then(|t| t.via)];
        if t.as_ref().is_none_or(|t| t.teller.is_none()) {
            theirs.push(Some(teller));
        }
        if let Some(liar) = mine.iter().flatten().find(|p| theirs.contains(&Some(**p))).copied() {
            self.memories[listener.index()][memory].sources[source].set_confidence(Unit(e.confidence.0 / 2));
            self.refresh(listener);
            return self.found_out(teller, listener, liar, told_source, claim_c, now);
        }
        self.memories[listener.index()][memory].sources[source].set_confidence(unit(e.confidence.0 as i32 * 6 / 10));
        self.refresh(listener);
        let mut new = nb;
        new.confidence = unit(new.confidence.0 as i32 * 6 / 10);
        self.store(listener, new, true, account, Some(origins));
        Heard::Doubted
    }

    /// The listener's new belief in what the teller said.
    fn version(&self, t: Option<&Held>, teller: PersonId, listener: PersonId, claim: &Claim, now: GameTime) -> Held {
        let strong = t.is_none_or(|t| t.evidence >= Evidence::Witnessed);
        let hops = t.map_or(1, |t| t.hops.saturating_add(1));
        let base = if strong { pct(70) } else { pct(45) };
        let trust = self.relation(listener, teller).trust as i32;
        let factor = if trust >= 0 { 100 + 30 * trust / 100 } else { 100 + 50 * trust / 100 };
        let conf = base * factor / 100 - pct(8) * (hops as i32 - 1);
        Held {
            claim: claim.clone(),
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
    fn found_out(&mut self, teller: PersonId, listener: PersonId, liar: PersonId, source: Option<ToldSource>, claim: &Claim, now: GameTime) -> Heard {
        let lie = claim.lie_told(liar, listener, now.day() as u32);
        // The same lie, found out again by the same listener on the same day, is one finding:
        // the lie already remembered is the record of it, and it costs the liar nothing more.
        if self.lie_remembered(listener, &lie) {
            return Heard::Refuted { liar };
        }
        self.adjust(listener, liar, 0, -15, -40);
        self.store(listener, Held::own(lie, Evidence::Own, Unit::from_percent(95), now), false, None, None);
        if teller != liar {
            if let Some(ToldSource { held, account }) = source.filter(|s| s.held.evidence < Evidence::Witnessed) {
                self.revise(teller, &held, Unit(held.confidence.0 / 2), account);
            }
            self.adjust(teller, liar, 0, 0, -25);
        }
        Heard::Refuted { liar }
    }
}
