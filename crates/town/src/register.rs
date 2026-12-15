//! A signed stock count and a worker's report, both lodged at the square.
//! The signatures travel with the papers. Reading one does not put its
//! author at the reader's location, or give the player direct evidence.

use crate::claims::{gives_help, missing_bread};
use crate::{Cause, Ctx, Life, What};
use kernel::{AccountId, Hash64, PersonId, PlaceId, SourceId, Unit};
use know::claim::Claim;
use know::Held;
use overmind::claim_of;
use world::items::Item;
use world::{Evidence, Frame, Mode, When, Where};

// Reserved for this scenario's one opening inventory, outside live serials.
const STOCK: AccountId = AccountId(u32::MAX);
const RECEIPT: AccountId = AccountId(u32::MAX - 1);

#[derive(Clone, Copy, Debug)]
pub struct Dispute {
    pub worker: PersonId,
    pub witness: PersonId,
    pub work: PlaceId,
    pub loaves: u16,
    guest: PersonId,
    missing: Frame,
}

impl Dispute {
    pub fn hash_into(self, h: &mut Hash64) {
        h.u32(self.worker.0).u32(self.witness.0).u32(self.work.0).u16(self.loaves).u32(self.guest.0);
        self.missing.hash_into(h);
    }

    fn count(self) -> Claim { claim_of(&self.missing.mode(Mode::Not)) }

    pub fn has_count(self, minds: &know::Minds) -> bool {
        minds.held_account(self.guest, &self.count(), STOCK).is_some()
    }

    pub fn signed(self, minds: &know::Minds) -> bool {
        minds.held_account(self.witness, &self.count(), STOCK).is_some_and(|b| b.evidence >= Evidence::Witnessed)
    }

    pub fn persuaded(self, sim: &sim::Sim, minds: &know::Minds) -> bool {
        !sim.avoids(self.worker, self.work) &&
            minds.held_account(self.worker, &self.count(), STOCK).is_some_and(|b| b.evidence >= Evidence::Told)
    }

    fn help(self) -> Claim {
        gives_help(self.guest, self.worker)
    }

    /// The host can quote the signed reply while its authorship is known.
    pub fn can_credit(self, host: PersonId, minds: &know::Minds) -> bool {
        minds.held_account(host, &self.help(), RECEIPT).is_some_and(|b| b.teller == Some(self.worker) && b.confidence >= Unit::HALF)
    }

    fn send_receipt(self, life: &mut Life, cause: Cause, square: PlaceId, cx: &mut Ctx) {
        let now = cx.sim.now();
        let claim = claim_of(&self.help().view().on(When::Day(now.day() as u32)).at(Where::At(square)));
        if cx.soc.minds.held_account(self.worker, &self.help(), RECEIPT).is_some() { return; }
        let b = Held { claim: claim.clone(), evidence: Evidence::Own, confidence: Unit::ONE, teller: None,
            via: None, hops: 0, acquired: now, worn: 0 };
        cx.soc.minds.absorb_account(self.worker, b.belief(), RECEIPT, SourceId(self.worker.0));
        let mark = life.note(Some(square), What::Learnt { who: self.worker, claim: *claim.view(), whole: None, how: "signed-receipt".into() }, [cause, Cause::Source(self.worker, *self.count().view())]);
        let told = cx.soc.minds.tell_account_held(self.worker, self.witness, &claim, now, RECEIPT);
        life.note(Some(square), What::Paper { from: self.worker, to: self.witness, claim: *claim.view(), told }, [Cause::Mark(mark), Cause::None]);
    }

    /// The clerk forwards the signed statement itself. Repeating it can
    /// neither invent a second witness nor promote the player's evidence.
    pub fn read(self, life: &mut Life, submit: bool, cause: Cause, cx: &mut Ctx) -> bool {
        if !self.signed(&cx.soc.minds) || (submit && !self.has_count(&cx.soc.minds)) {
            return false;
        }
        let to = if submit { self.worker } else { self.guest };
        let claim = self.count();
        let told = cx.soc.minds.tell_account_held(self.witness, to, &claim, cx.sim.now(), STOCK);
        let square = crate::nearest_place(cx.sim.world(), cx.board.at, Some(world::PlaceKind::Square));
        life.note(Some(square), What::Paper { from: self.witness, to, claim: *claim.view(), told },
            [cause, Cause::Source(self.witness, *claim.view())]);
        life.review(cx);
        if submit && self.persuaded(cx.sim, &cx.soc.minds) {
            self.send_receipt(life, cause, square, cx);
            life.review(cx);
        }
        cx.soc.minds.held_account(to, &claim, STOCK).is_some()
    }
}

impl Life {
    /// At arrival the first absence is already in force. It uses the same
    /// restrictions, expiry, review and vacancy machinery as a new decision.
    pub fn open_dispute(&mut self, worker: PersonId, witness: PersonId, guest: PersonId, cause: Cause, cx: &mut Ctx) -> Option<Dispute> {
        if worker == witness || worker.index() >= self.folk || witness.index() >= self.folk || guest.index() >= cx.soc.people.len() {
            return None;
        }
        let now = cx.sim.now();
        let work = cx.sim.world().person(worker).work;
        let loaves = cx.soc.goods[worker.index()].count(Item::Bread);
        if loaves == 0 || cx.sim.world().person(worker).home == work { return None; }
        let missing_claim = missing_bread(worker, work, now.day() as u32);
        let missing = *missing_claim.view();
        let dispute = Dispute { worker, witness, guest, work, loaves, missing };
        for (who, claim, evidence, confidence, how) in [
            (witness, dispute.count(), Evidence::Witnessed, Unit::ONE, "signed-stock-count"),
            (worker, missing_claim.clone(), Evidence::Hearsay, Unit::from_percent(32), "reported-shortfall"),
        ] {
            let b = Held { claim: claim.clone(), evidence, confidence, teller: None, via: None,
                hops: if evidence == Evidence::Witnessed { 0 } else { 2 }, acquired: now, worn: 0 };
            cx.soc.minds.absorb_account(who, b.belief(), STOCK, SourceId(who.0));
            let mark = self.note(Some(work), What::Learnt { who, claim: *claim.view(), whole: None, how: how.into() }, [cause, Cause::Snap]);
            if who == worker {
                self.stay_away_claim(worker, work, now.day() as u32 + 1, mark, &missing_claim, cx);
            }
        }
        self.review(cx);
        self.publish_absence(worker, work, cx);
        Some(dispute)
    }
}
