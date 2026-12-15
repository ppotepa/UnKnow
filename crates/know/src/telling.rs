//! Seeing a deed, telling it on, finding a lie out and the belief a listener forms from
//! a telling (FOUNDATION 7.1, 7.4).

use super::*;

#[derive(Clone, Copy)]
struct ToldSource {
    belief: Belief,
    account: Option<AccountId>,
}


impl Minds {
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
}
