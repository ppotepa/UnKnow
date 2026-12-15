//! Open restrictions have separate causes. A retraction can free a route
//! without reversing last night's losses or disturbing an unrelated errand.

use crate::{Act, Cause, Ctx, Life, What};
use kernel::{AccountId, Hash64, PersonId, PlaceId, Unit};
use world::{Evidence, Frame, Mode};

#[derive(Clone, Copy)]
pub(super) struct Reason {
    who: PersonId,
    place: PlaceId,
    until: u32,
    mark: u32,
    claim: Frame,
    account: Option<AccountId>,
}

impl Reason {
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
        old.confidence >= Unit::from_percent(20) && crate::threat(&old.claim) >= 50
    }
}

impl Life {
    pub(super) fn stay_away(&mut self, who: PersonId, place: PlaceId, until: u32, mark: u32, claim: Frame, cx: &mut Ctx) {
        let account = cx.soc.minds.account_of(who, &claim);
        let same = |r: &Reason| r.who == who && r.place == place && r.claim == claim && r.account == account;
        if self.reasons.iter().any(|r| same(r) && r.until >= until) { return; }
        self.reasons.retain(|r| !same(r));
        let at = self.place_of(who, cx.sim);
        let mark = self.note(at, What::Act(Act::Avoid { who, place, until }), [Cause::Mark(mark), Cause::None]);
        self.reasons.push(Reason { who, place, until, mark, claim, account });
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
        if self.reasons.is_empty() { return; }
        let day = cx.sim.now().day() as u32;
        let mut changed = false;
        let mut i = 0;
        while i < self.reasons.len() {
            let r = self.reasons[i];
            let change = changes.iter().filter(|c| {
                c.who == r.who && c.account == r.account &&
                [c.before, c.after].into_iter().flatten().any(|b| {
                    b.claim.covers(&r.claim) || r.claim.covers(&b.claim) || know::contradicts(&b.claim, &r.claim)
                })
            }).max_by_key(|c| c.after.is_some_and(|b| know::contradicts(&b.claim, &r.claim)));
            if day <= r.until && (change.is_none() || r.supported(cx)) {
                i += 1;
                continue;
            }
            self.reasons.remove(i);
            let still = self.reconcile_route(r.who, r.place, cx);
            if day <= r.until {
                let because = change.and_then(|c| c.after).map_or(Cause::None, |b| Cause::Source(r.who, b.claim));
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
