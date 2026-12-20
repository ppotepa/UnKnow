//! A teller who takes back what it said: the one rule for a correction against a lie,
//! the withdrawal of a claim, and a read-only view of who a claim rests on.
//!
//! Withdrawals are kept in a list of their own beside the memories, not in `Source`, so no
//! record of a memory changes shape. The list is never written to a save (`Minds` has no
//! save format); it enters `Minds::hash` only when it holds something, so a state with no
//! withdrawal hashes as before.

use super::*;
use crate::claim::Claim;
use crate::held::Held;

/// The most withdrawals one listener keeps; the oldest go first.
const KEPT: usize = 64;

/// A claim a teller gave and then took back: told once, withdrawn by that teller.
#[derive(Clone, Debug)]
pub(crate) struct Withdrawn {
    pub(crate) teller: PersonId,
    pub(crate) held: Held,
}

/// What `withdraw_held` and `withdraw_last` did.
#[derive(Clone, Debug)]
pub enum Retraction {
    /// The claim is withdrawn by its teller, without blame. `heard` is how the new claim
    /// that came with it was taken, when there was one.
    Withdrawn { claim: Claim, heard: Option<Heard> },
    /// It was not a correction (the listener has seen otherwise, another independent origin
    /// denied the claim first, or the teller has changed it before), so the ordinary rule
    /// ran on the new claim: `Heard` is that result, a lie found out or a doubt.
    Lie(Heard),
    /// Nothing the teller gave that this could mean.
    Nothing,
}

/// One source of a claim, as the listener holds it, for reading only.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct SourceView {
    /// A live source sorts before a withdrawn one.
    pub withdrawn: bool,
    pub teller: Option<PersonId>,
    pub via: Option<PersonId>,
    pub hops: u8,
    pub evidence: Evidence,
}

impl Minds {
    /// THE RULE. A change by a teller is a correction, not a lie, when all of these hold:
    /// the source it changes is its own and only told (not seen); that source rests on the
    /// teller alone (no other independent origin was credited to it); nobody else has given
    /// the listener a source that contradicts it; and this teller has not already withdrawn
    /// a claim of the same kind to this listener (the second change of one claim is treated
    /// as a lie). Otherwise `found_out` runs as before.
    pub(crate) fn is_correction(&self, listener: PersonId, teller: PersonId, memory: usize, source: usize) -> bool {
        let list = &self.memories[listener.index()];
        let b = &list[memory].sources[source];
        if b.teller != Some(teller) || b.evidence >= Evidence::Witnessed {
            return false;
        }
        if !Self::rests_on_teller(b, teller) {
            return false;
        }
        let denied = list.iter().enumerate().any(|(i, m)| m.sources.iter().enumerate().any(|(j, o)| {
            (i, j) != (memory, source) && o.teller != Some(teller) && contradicts_claims(&o.held.claim, &b.held.claim)
        }));
        let again = self.withdrawn.get(listener.index()).is_some_and(|w| {
            w.iter().any(|w| w.teller == teller && w.held.claim.same_kind_as(&b.held.claim))
        });
        !denied && !again
    }

    /// Whether a source rests on its teller alone: on its own word and the one it had the claim from (a retelling),
    /// with no other independent origin behind it or credited to it.
    fn rests_on_teller(b: &Source, teller: PersonId) -> bool {
        let mut mine = Origins::one(Origin::Asserted(teller));
        if let Some(from) = b.via {
            mine.join(&Origins::one(Origin::Asserted(from)));
        }
        Facet::ALL.into_iter().filter(|&r| role_is_stated(&b.held.claim, r))
            .all(|r| !b.origins.adds_independent(&mine, r) && !b.credited.adds_independent(&mine, r))
    }

    /// A bare retraction ("that isn't true"), which gives no new claim and so has no lie to judge: the source is the
    /// teller's own and only told. Another teller's contradicting account, an earlier withdrawal of a claim of the
    /// same kind and independent support credited to this source do not keep the teller's own word standing once the
    /// teller took it back: they only decide whether a changed claim is a correction or a lie (`is_correction`), and
    /// the independent origin has a source of its own, which stays.
    fn retracts(&self, listener: PersonId, teller: PersonId, memory: usize, source: usize) -> bool {
        let b = &self.memories[listener.index()][memory].sources[source];
        b.teller == Some(teller) && b.evidence < Evidence::Witnessed
    }

    /// Whether some live source of the listener still gives the whole claim.
    fn still_held(&self, listener: PersonId, claim: &Claim) -> bool {
        self.memories[listener.index()].iter().flat_map(|m| m.sources.iter()).any(|b| self.fits_claims(&b.held.claim, claim))
    }

    /// Take the teller's source out of the memory (or trim it to what the correction leaves
    /// uncontested) and record it as withdrawn by that teller. `new` is the claim given
    /// instead, stored by the ordinary rule for a claim of that teller.
    pub(crate) fn withdraw_source(&mut self, listener: PersonId, teller: PersonId, memory: usize, source: usize, new: Option<(&Claim, Held, Origins)>, account: Option<AccountId>) {
        let memories = &mut self.memories[listener.index()];
        let old = memories[memory].sources[source].held.clone();
        let retained = new.as_ref().and_then(|(claim, _, _)| uncontested(&old.claim, claim));
        if let Some(retained) = retained {
            let b = &mut memories[memory].sources[source];
            b.set_claim(retained);
            b.recompute_confidence();
        } else {
            memories[memory].sources.remove(source);
        }
        memories.retain(|m| !m.sources.is_empty());
        self.refresh(listener);
        let list = &mut self.withdrawn[listener.index()];
        let owed = old.claim.clone();
        list.push(Withdrawn { teller, held: old });
        if list.len() > KEPT { list.remove(0); }
        // Taking back one teller's word does not take the belief away from one who still has it from another
        // source: what that one passed on is then not a mistake it owes anyone a correction of.
        if !self.still_held(listener, &owed) {
            self.owe_correction(listener, &owed);
        }
        if let Some((_, held, origins)) = new {
            self.store(listener, held, true, account, Some(origins));
        }
    }

    /// The teller takes back `old`, and gives `new` instead, or nothing. A correction by the
    /// rule of `is_correction` costs the teller nothing: no lie is recorded, trust stays. If it
    /// is not a correction and a new claim came, the ordinary rule decides it (`Retraction::Lie`).
    pub fn withdraw_held(&mut self, listener: PersonId, teller: PersonId, old: &Claim, new: Option<Held>, now: GameTime) -> Retraction {
        let site = self.held_in(listener, old, |m| m.account.is_none()).and_then(|i| {
            let sources = &self.memories[listener.index()][i].sources;
            sources.iter().enumerate()
                .filter(|(_, b)| b.teller == Some(teller) && (self.fits_claims(&b.held.claim, old) || self.fits_claims(old, &b.held.claim)))
                .max_by_key(|(_, b)| (b.evidence, b.held.confidence)).map(|(j, _)| (i, j))
        });
        match (site, new) {
            (Some((i, j)), new) if self.is_correction(listener, teller, i, j) || (new.is_none() && self.retracts(listener, teller, i, j)) => {
                let claim = self.memories[listener.index()][i].sources[j].held.claim.clone();
                let given = new.map(|mut h| {
                    h.acquired = now;
                    (h.claim.clone(), h, Origins::one(Origin::Asserted(teller)))
                });
                let heard = given.is_some().then_some(Heard::New);
                self.withdraw_source(listener, teller, i, j, given.as_ref().map(|(c, h, o)| (c, h.clone(), o.clone())), None);
                Retraction::Withdrawn { claim, heard }
            }
            (_, Some(h)) => Retraction::Lie(self.hear_held(listener, h, now)),
            (_, None) => Retraction::Nothing,
        }
    }

    /// A bare "that isn't true": the teller withdraws the last claim it gave this listener,
    /// when exactly one source it gave is the newest; otherwise nothing is withdrawn.
    pub fn withdraw_last(&mut self, listener: PersonId, teller: PersonId, now: GameTime) -> Retraction {
        let mut mine: Vec<(GameTime, usize, usize)> = Vec::new();
        for (i, m) in self.memories[listener.index()].iter().enumerate() {
            for (j, b) in m.sources.iter().enumerate() {
                if b.teller == Some(teller) && b.evidence < Evidence::Witnessed { mine.push((b.acquired, i, j)); }
            }
        }
        let Some(&(newest, i, j)) = mine.iter().max_by_key(|(at, _, _)| *at) else { return Retraction::Nothing };
        if mine.iter().filter(|(at, _, _)| *at == newest).count() != 1 {
            return Retraction::Nothing;
        }
        let claim = self.memories[listener.index()][i].sources[j].held.claim.clone();
        self.withdraw_held(listener, teller, &claim, None, now)
    }

    /// The sources one claim rests on, live first and then withdrawn, in a fixed order
    /// (the derived order of `SourceView`). Read-only.
    pub fn sources_of(&self, who: PersonId, claim: &Claim) -> Vec<SourceView> {
        let view = |b: &Held, withdrawn| SourceView { withdrawn, teller: b.teller, via: b.via, hops: b.hops, evidence: b.evidence };
        let mut out: Vec<SourceView> = self.memories.get(who.index()).into_iter().flatten()
            .flat_map(|m| m.sources.iter())
            .filter(|b| self.fits_claims(&b.held.claim, claim)).map(|b| view(&b.held, false)).collect();
        out.extend(self.withdrawn.get(who.index()).into_iter().flatten()
            .filter(|w| self.fits_claims(&w.held.claim, claim)).map(|w| view(&w.held, true)));
        out.sort();
        out
    }

    pub(crate) fn hash_withdrawn(&self, h: &mut Hash64) {
        for (who, list) in self.withdrawn.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
            h.u32(who as u32).u32(list.len() as u32);
            for w in list {
                h.u32(w.teller.0);
                h.u8(0xB7);
                h.u64(w.held.acquired.0).u8(w.held.hops);
                w.held.claim.hash_into(h);
            }
        }
    }
}

/// What each teller gave to whom, and the corrections it still owes (opt-in: `track_tellings`). Without the switch
/// nothing is recorded and nothing is hashed, so every state that never switches it on keeps its hash.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gave {
    /// By teller: the listener and the claim as told, oldest first.
    told: Vec<Vec<(PersonId, Claim)>>,
    /// By teller: the claims it withdrew after telling them, and to whom it must say so.
    due: Vec<Vec<(PersonId, Claim)>>,
}

/// The most tellings kept for one teller.
const GAVE: usize = 32;

impl Minds {
    /// Begin or stop keeping who was told what. Stopping drops the record.
    pub fn track_tellings(&mut self, on: bool) {
        if on && self.gave.is_none() {
            let n = self.memories.len();
            self.gave = Some(Gave { told: vec![Vec::new(); n], due: vec![Vec::new(); n] });
        } else if !on {
            self.gave = None;
        }
    }

    /// A telling that reached the listener: the teller remembers it gave this.
    pub(crate) fn note_given(&mut self, teller: PersonId, listener: PersonId, claim: &Claim) {
        let Some(g) = self.gave.as_mut() else { return };
        let Some(list) = g.told.get_mut(teller.index()) else { return };
        if list.iter().any(|(to, c)| *to == listener && c == claim) { return; }
        list.push((listener, claim.clone()));
        if list.len() > GAVE { list.remove(0); }
    }

    /// The holder withdrew a claim it had from somebody: what it told on of it is now a correction it owes.
    pub(crate) fn owe_correction(&mut self, holder: PersonId, old: &Claim) {
        let Some(mut g) = self.gave.take() else { return };
        if let Some(told) = g.told.get_mut(holder.index()) {
            let (owed, kept): (Vec<_>, Vec<_>) = std::mem::take(told).into_iter()
                .partition(|(_, c)| self.fits_claims(old, c) || self.fits_claims(c, old));
            *told = kept;
            if let Some(due) = g.due.get_mut(holder.index()) { due.extend(owed); }
        }
        self.gave = Some(g);
    }

    /// The claim the teller owes `to` a correction of, if any. Read only: the speaker words the correction from this,
    /// and the debt stands until the line has reached `to` and `deliver_correction` is called.
    pub fn owed_correction(&self, teller: PersonId, to: PersonId) -> Option<&Claim> {
        self.gave.as_ref()?.due.get(teller.index())?.iter().find(|(who, _)| *who == to).map(|(_, claim)| claim)
    }

    /// The correction a teller owes `to` reached `to` (call it only for a line that did): the debt is cleared once, the
    /// listener's source from the teller is withdrawn without blame, and the claim is returned for the speaker to word
    /// ("I was wrong about that."). Only `to` changes: the teller's other listeners keep what they hold until their own
    /// delivery, and a listener who holds the claim from another source keeps that source. `None` when nothing is owed.
    pub fn deliver_correction(&mut self, teller: PersonId, to: PersonId, now: GameTime) -> Option<Claim> {
        let g = self.gave.as_mut()?;
        let due = g.due.get_mut(teller.index())?;
        let at = due.iter().position(|(who, _)| *who == to)?;
        let (_, claim) = due.remove(at);
        self.withdraw_held(to, teller, &claim, None, now);
        Some(claim)
    }

    pub(crate) fn hash_gave(&self, h: &mut Hash64) {
        let Some(g) = self.gave.as_ref() else { return };
        for (who, (told, due)) in g.told.iter().zip(&g.due).enumerate().filter(|(_, (t, d))| !t.is_empty() || !d.is_empty()) {
            h.u8(0xB8).u32(who as u32).u32(told.len() as u32);
            for (to, c) in told { h.u32(to.0); c.hash_into(h); }
            h.u32(due.len() as u32);
            for (to, c) in due { h.u32(to.0); c.hash_into(h); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::build::deed;
    use kernel::PlaceId;
    use world::{Stuff, Who};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    /// A theft by `who`: two thefts of one victim on one day by two people are rival accounts.
    fn theft(who: u32) -> Claim {
        deed("Steal", p(who), Who::Person(p(9)), Stuff::Coins(5), PlaceId(1), 5)
    }

    #[test]
    fn a_bare_retraction_takes_back_the_tellers_word_though_a_rival_account_and_an_earlier_withdrawal_stand() {
        let mut m = Minds::new(6);
        let (x, y, z) = (theft(4), theft(5), theft(6));
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(3), p(1), &y, NOW);
        let first = m.withdraw_held(p(1), p(0), &x, None, NOW);
        assert!(matches!(first, Retraction::Withdrawn { heard: None, .. }), "{first:?}");
        let views = m.sources_of(p(1), &x);
        assert_eq!(views.len(), 1, "{views:?}");
        assert!(views[0].withdrawn && views[0].teller == Some(p(0)), "the old report stays traceable: {views:?}");
        assert!(m.held(p(1), &x).is_none());
        assert!(m.held(p(1), &y).is_some(), "the rival account is kept");
        // The same teller takes back a second claim of the same kind: nothing is a lie here, the word goes too.
        m.tell_held(p(0), p(1), &z, NOW);
        let second = m.withdraw_held(p(1), p(0), &z, None, NOW);
        assert!(matches!(second, Retraction::Withdrawn { .. }), "{second:?}");
        let views = m.sources_of(p(1), &z);
        assert!(views.len() == 1 && views[0].withdrawn, "{views:?}");
    }

    #[test]
    fn a_bare_retraction_leaves_the_source_that_corroborated_the_word_standing() {
        let mut m = Minds::new(6);
        let x = theft(4);
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(3), p(1), &x, NOW);
        let r = m.withdraw_held(p(1), p(0), &x, None, NOW);
        assert!(matches!(r, Retraction::Withdrawn { .. }), "{r:?}");
        let views = m.sources_of(p(1), &x);
        assert!(views.iter().any(|s| s.withdrawn && s.teller == Some(p(0))), "{views:?}");
        assert!(views.iter().any(|s| !s.withdrawn && s.teller == Some(p(3))), "{views:?}");
        assert!(m.held(p(1), &x).is_some());
    }

    #[test]
    fn a_correction_is_owed_only_for_a_claim_no_other_source_still_gives() {
        let mut m = Minds::new(6);
        m.track_tellings(true);
        let x = theft(4);
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(3), p(1), &x, NOW);
        m.tell_held(p(1), p(2), &x, NOW);
        let r = m.withdraw_held(p(1), p(0), &x, None, NOW);
        assert!(matches!(r, Retraction::Withdrawn { .. }), "{r:?}");
        assert!(m.held(p(1), &x).is_some(), "the other teller still gives it");
        assert_eq!(m.owed_correction(p(1), p(2)), None);
        assert_eq!(m.deliver_correction(p(1), p(2), NOW), None);
    }

    #[test]
    fn a_correction_applies_to_one_listener_at_the_time_its_line_reaches_that_listener() {
        let mut m = Minds::new(6);
        m.track_tellings(true);
        let x = theft(4);
        m.tell_held(p(0), p(1), &x, NOW);
        m.tell_held(p(1), p(2), &x, NOW);
        m.tell_held(p(1), p(3), &x, NOW);
        assert_eq!(m.owed_correction(p(1), p(2)), None, "nothing is owed before a withdrawal");
        let r = m.withdraw_held(p(1), p(0), &x, None, NOW);
        assert!(matches!(r, Retraction::Withdrawn { .. }), "{r:?}");
        let before = m.hash();
        assert_eq!(m.owed_correction(p(1), p(2)), Some(&x));
        assert_eq!(m.owed_correction(p(1), p(3)), Some(&x));
        assert_eq!(m.hash(), before, "looking at the debt changes nothing");
        // The correction reaches the third person only: the fourth keeps what it holds until its own delivery.
        assert_eq!(m.deliver_correction(p(1), p(2), NOW), Some(x.clone()));
        let reached = m.sources_of(p(2), &x);
        assert!(!reached.is_empty() && reached.iter().all(|s| s.withdrawn), "{reached:?}");
        assert!(m.sources_of(p(3), &x).iter().any(|s| !s.withdrawn));
        assert_eq!(m.owed_correction(p(1), p(2)), None);
        assert_eq!(m.owed_correction(p(1), p(3)), Some(&x));
        assert_eq!(m.deliver_correction(p(1), p(2), NOW), None, "made once");
    }

    #[test]
    fn replaying_a_quotation_adds_no_source_and_no_sight() {
        let mut m = Minds::new(6);
        let x = theft(4);
        let said = Held { claim: x.clone(), confidence: Unit::from_percent(60), evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW, worn: 0 };
        assert_eq!(m.hear_held(p(1), said.clone(), NOW), Heard::New);
        let once = m.hash();
        assert_eq!(m.hear_held(p(1), said.clone(), NOW.plus(GameTime::HOUR)), Heard::Known);
        assert_eq!(m.tell_held(p(0), p(1), &x, NOW.plus(2 * GameTime::HOUR)).heard, Heard::Known);
        assert_eq!(m.hash(), once, "the replay leaves the store as it was");
        let views = m.sources_of(p(1), &x);
        assert!(views.len() == 1 && views[0].evidence == Evidence::Told && !views[0].withdrawn, "{views:?}");
        assert!(!m.has_seen_claim(p(1), &x), "a quotation is never a sight");
    }
}
