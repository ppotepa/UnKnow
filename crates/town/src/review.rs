//! Open restrictions have separate causes. A retraction can free a route
//! without reversing last night's losses or disturbing an unrelated errand.

use crate::{Act, Cause, Ctx, Life, What};
use kernel::{AccountId, Hash64, PersonId, PlaceId, Unit};
use know::claim::Claim;
use know::{contradicts_claims, BeliefChange};
#[cfg(test)]
use overmind::claim_of;
#[cfg(test)]
use world::Mode;
use world::Evidence;
#[cfg(test)]
use world::Frame;

#[derive(Clone)]
pub(super) struct Reason {
    who: PersonId,
    place: PlaceId,
    until: u32,
    mark: u32,
    claim: Claim,
    account: Option<AccountId>,
}

impl Reason {
    fn supported(&self, cx: &Ctx) -> bool {
        let minds = &cx.soc.minds;
        let held = |c: &Claim| match self.account {
            Some(id) => minds.held_account(self.who, c, id),
            None => minds.held(self.who, c),
        };
        let Some(old) = held(&self.claim) else { return false };
        if old.evidence >= Evidence::Witnessed {
            return true;
        }
        let denial = self.claim.denial();
        if held(&denial).is_some_and(|b| b.evidence >= Evidence::Told && b.confidence > old.confidence) {
            return false;
        }
        old.confidence >= Unit::from_percent(20) && crate::weigh::threat_claim(&old.claim) >= 50
    }
}

impl Life {
    #[cfg(test)]
    pub(super) fn stay_away(&mut self, who: PersonId, place: PlaceId, until: u32, mark: u32, claim: Frame, cx: &mut Ctx) {
        self.stay_away_claim(who, place, until, mark, &claim_of(&claim), cx);
    }

    /// `stay_away` for a claim: the code lives here.
    pub(super) fn stay_away_claim(&mut self, who: PersonId, place: PlaceId, until: u32, mark: u32, claim: &Claim, cx: &mut Ctx) {
        let account = cx.soc.minds.account_of_claim(who, claim);
        let same = |r: &Reason| r.who == who && r.place == place && r.claim == *claim && r.account == account;
        if self.reasons.iter().any(|r| same(r) && r.until >= until) { return; }
        self.reasons.retain(|r| !same(r));
        let at = self.place_of(who, cx.sim);
        let mark = self.note(at, What::Act(Act::Avoid { who, place, until }), [Cause::Mark(mark), Cause::None]);
        self.reasons.push(Reason { who, place, until, mark, claim: claim.clone(), account });
        self.reconcile_route(who, place, cx);
    }

    fn reconcile_route(&mut self, who: PersonId, place: PlaceId, cx: &mut Ctx) -> bool {
        self.avoids.retain(|a| (a.0, a.1) != (who, place));
        let left = self.reasons.iter().filter(|r| r.who == who && r.place == place);
        if let Some(longest) = left.max_by_key(|r| (r.until, r.mark)) {
            self.avoids.push((who, place, longest.until, longest.mark));
            cx.sim.avoid(who, place, u64::from(longest.until));
            true
        } else {
            cx.sim.clear_avoidance(who, place);
            false
        }
    }

    /// Consume a completed exchange once. Never start another conversation
    /// here. A fresh intent can still be chosen by the ordinary weighing.
    pub(super) fn review(&mut self, cx: &mut Ctx) {
        self.review_conflicts(cx);
        let changes = cx.soc.minds.take_changes();
        self.settle_reasons(&changes, cx);
    }

    /// Close the reasons that the changes of the beliefs end or undo.
    fn settle_reasons(&mut self, changes: &[BeliefChange], cx: &mut Ctx) {
        if self.reasons.is_empty() { return; }
        let day = cx.sim.now().day() as u32;
        // Only a change to a holder some reason is about is turned into claims.
        let seen: Vec<(Option<Claim>, Option<Claim>)> = changes.iter().map(|c| {
            if self.reasons.iter().any(|r| r.who == c.who && r.account == c.account) {
                (c.before.as_ref().map(|b| b.claim.clone()), c.after.as_ref().map(|b| b.claim.clone()))
            } else {
                (None, None)
            }
        }).collect();
        let mut changed = false;
        let mut i = 0;
        while i < self.reasons.len() {
            let r = &self.reasons[i];
            let change = changes.iter().zip(&seen).filter(|(c, (before, after))| {
                c.who == r.who && c.account == r.account &&
                [before, after].into_iter().flatten().any(|b| {
                    b.covers(&r.claim) || r.claim.covers(b) || contradicts_claims(b, &r.claim)
                })
            }).map(|(c, (_, after))| (c, after)).max_by_key(|(_, after)| after.as_ref().is_some_and(|b| contradicts_claims(b, &r.claim))).map(|(c, _)| c);
            if day <= r.until && (change.is_none() || r.supported(cx)) {
                i += 1;
                continue;
            }
            let r = self.reasons.remove(i);
            let still = self.reconcile_route(r.who, r.place, cx);
            if day <= r.until {
                let because = change.and_then(|c| c.after.as_ref()).map_or(Cause::None, |b| Cause::Source(r.who, Box::new(b.claim.clone())));
                let at = self.place_of(r.who, cx.sim);
                let mark = self.note(at, What::Act(Act::Review { who: r.who, place: r.place, still }), [Cause::Mark(r.mark), because]);
                if !still {
                    self.close_absence(r.who, r.place, mark, cx);
                }
            }
            changed = true;
        }
        if changed { self.check_board(cx); }
    }

    pub(super) fn hash_reasons(&self, h: &mut Hash64) {
        h.u64(self.reasons.len() as u64);
        for r in &self.reasons {
            h.u32(r.who.0).u32(r.place.0).u32(r.until).u32(r.mark);
            r.claim.hash_into(h);
            h.u8(r.account.is_some() as u8);
            if let Some(id) = r.account { h.u32(id.0); }
        }
    }
}

#[cfg(test)]
mod tests {
    use know::fx::FrameForms;
    use super::*;
    use crate::{Board, Life};
    use kernel::{draw_below, stream};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::social::{deed, feels, Feeling};
    use know::fx::Belief;
    use world::{Params, Ref, Thing, Verb};

    /// The reason as it was before 3S4d, with the frame it held.
    #[derive(Clone, Copy)]
    struct OldReason {
        who: PersonId,
        place: PlaceId,
        until: u32,
        mark: u32,
        claim: Frame,
        account: Option<AccountId>,
    }

    impl OldReason {
        fn supported(self, cx: &Ctx) -> bool {
            let minds = &cx.soc.minds;
            let held = |f: &Frame| match self.account {
                Some(id) => minds.holds_account(self.who, f, id),
                None => minds.holds(self.who, f),
            };
            let Some(old) = held(&self.claim) else { return false };
            if old.evidence >= Evidence::Witnessed {
                return true;
            }
            let denial = self.claim.mode(Mode::Not);
            if held(&denial).is_some_and(|b| b.evidence >= Evidence::Told && b.confidence > old.confidence) {
                return false;
            }
            old.confidence >= Unit::from_percent(20) && crate::threat_claim(&know::claim::Claim::from_frame(&old.claim)) >= 50
        }
    }

    fn old_hash(rs: &[OldReason], h: &mut Hash64) {
        h.u64(rs.len() as u64);
        for r in rs {
            h.u32(r.who.0).u32(r.place.0).u32(r.until).u32(r.mark);
            know::claim::Claim::from_frame(&r.claim).hash_into(h); // 4L1a: a claim hashes as its message
            h.u8(r.account.is_some() as u8);
            if let Some(id) = r.account { h.u32(id.0); }
        }
    }

    impl OldReason {
        /// The old `review`, run over the old reasons: the oracle. It leaves the reasons that stay.
        fn review_old(olds: &mut Vec<OldReason>, changes: &[BeliefChange], cx: &Ctx) {
            if olds.is_empty() { return; }
            let day = cx.sim.now().day() as u32;
            let mut i = 0;
            while i < olds.len() {
                let r = olds[i];
                let change = changes.iter().filter(|c| {
                    c.who == r.who && c.account == r.account &&
                    [c.before.as_ref(), c.after.as_ref()].into_iter().flatten().any(|b| {
                        let b = b.claim.view();
                        b.covers(&r.claim) || r.claim.covers(b) || know::contradicts(b, &r.claim)
                    })
                }).max_by_key(|c| c.after.as_ref().is_some_and(|b| know::contradicts(b.claim.view(), &r.claim)));
                if day <= r.until && (change.is_none() || r.supported(cx)) {
                    i += 1;
                    continue;
                }
                olds.remove(i);
            }
        }
    }

    fn pick(seed: u64, a: u64, n: u32) -> u32 {
        draw_below(seed, stream::TALK, a, 0x5245_5653, 0, n)
    }

    fn frame_of(seed: u64, k: u64) -> Frame {
        let actor = PersonId(2 + pick(seed, k * 8, 5));
        let victim = PersonId(8 + pick(seed, k * 8 + 1, 3));
        let place = PlaceId(pick(seed, k * 8 + 2, 3));
        let day = 60 + pick(seed, k * 8 + 3, 3);
        match pick(seed, k * 8 + 4, 4) {
            0 => deed(Verb::Attack, actor, Ref::Person(victim), Thing::None, place, day),
            1 => deed(Verb::Steal, actor, Ref::Person(victim), Thing::Coins(5), place, day),
            2 => deed(Verb::Insult, actor, Ref::Person(victim), Thing::None, place, day),
            _ => feels(actor, Feeling::from_code(pick(seed, k * 8 + 5, 4) as u8), victim),
        }
    }

    #[test]
    fn reasons_hash_and_review_equal_the_old_over_400_changes() {
        let mut kept = 0;
        for case in 0..400u64 {
            let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
            let mut soc = Society::new(world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect());
            let mut board = Board::on_square(&world);
            let mut sim = Sim::new(world);
            let mut life = Life::new(&sim, &mut soc);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            let worker = PersonId(pick(case, 90, 3));
            let place = PlaceId(pick(case, 91, 3));
            let claim = frame_of(case, 0);
            let until = 60 + pick(case, 92, 6);
            let mut olds = Vec::new();
            life.stay_away(worker, place, until, 1, claim, &mut cx);
            let account = cx.soc.minds.account_of(worker, &claim);
            let mark = life.reasons[0].mark;
            olds.push(OldReason { who: worker, place, until, mark, claim, account });
            let now = cx.sim.now();
            let mut extra = |f: Frame, ev: Evidence, pct: u8| {
                cx.soc.minds.learn(worker, Belief { claim: f, confidence: Unit::from_percent(pct), evidence: ev, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
            };
            let ev = [Evidence::Told, Evidence::Witnessed, Evidence::Hearsay][pick(case, 93, 3) as usize % 3];
            match pick(case, 94, 5) {
                0 => extra(claim, ev, 10 + pick(case, 95, 90) as u8),
                1 => extra(claim.mode(Mode::Not), ev, 10 + pick(case, 95, 90) as u8),
                2 => extra(frame_of(case, 1), ev, 70),
                3 => { extra(claim, Evidence::Told, 50); extra(claim.mode(Mode::Not), Evidence::Told, 80); }
                _ => {}
            }
            let mut h1 = Hash64::default();
            life.hash_reasons(&mut h1);
            let mut h2 = Hash64::default();
            old_hash(&olds, &mut h2);
            assert_eq!(h1.finish(), h2.finish(), "hash before, case {case}");
            let changes = cx.soc.minds.take_changes();
            OldReason::review_old(&mut olds, &changes, &cx);
            life.settle_reasons(&changes, &mut cx);
            let mut h1 = Hash64::default();
            life.hash_reasons(&mut h1);
            let mut h2 = Hash64::default();
            old_hash(&olds, &mut h2);
            assert_eq!(h1.finish(), h2.finish(), "hash after review, case {case}");
            kept += life.reasons.len();
        }
        assert!(kept > 20 && kept < 380, "the script both keeps and drops reasons: {kept}");
    }
}
