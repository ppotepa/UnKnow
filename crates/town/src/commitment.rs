//! Checked reservations and settlement for town agreements.
//!
//! Contributions leave spendable holdings when an offer is accepted. They
//! remain in the ledger until fulfilled, breached, or expired; all transfers
//! are checked before either holdings or pact state changes.

use kernel::{CommitmentId, GameTime, Hash64, PersonId, PlaceId};
use world::items::{Holdings, Item};

/// A reserved kind of value. Only coins and the household goods used by HOME
/// are transferable here; ordinary trade remains in the exchange system.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asset {
    Coins(u32),
    Goods { item: Item, count: u16 },
}

/// One contribution to an agreement. The payer may be the guest or a sponsor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Contribution {
    pub payer: PersonId,
    pub asset: Asset,
}

/// The later term the parties agreed to meet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Condition {
    StayThrough(GameTime),
    Deliver { payer: PersonId, item: Item, count: u16, by: GameTime },
}

impl Condition {
    fn deadline(self) -> GameTime {
        match self {
            Condition::StayThrough(at) => at,
            Condition::Deliver { by, .. } => by,
        }
    }
}

/// Terms proposed for a bed or another reserved household place.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Offer {
    pub id: CommitmentId,
    pub guest: PersonId,
    pub host: PersonId,
    pub home: PlaceId,
    pub condition: Condition,
    /// Rent or in-kind support, possibly provided by a sponsor.
    pub contributions: Vec<Contribution>,
}

/// How an accepted agreement ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resolution {
    Fulfilled,
    Breached,
}

/// State of an accepted agreement.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Accepted,
    Fulfilled,
    Breached,
    Expired,
}

/// One agreement and its held assets.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pact {
    pub offer: Offer,
    pub status: Status,
    escrow: Vec<Contribution>,
}

impl Pact {
    pub fn is_active(&self) -> bool {
        self.status == Status::Accepted
    }
}

/// Errors leave holdings and the ledger unchanged.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    InvalidParticipant,
    InvalidAsset,
    InvalidCondition,
    NoContribution,
    DuplicateId,
    SlotTaken,
    MissingPact,
    NotActive,
    TooEarly,
    TooLate,
    Insufficient,
    Overflow,
}

/// Ordered agreements. IDs are never reused, including after settlement.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Ledger {
    pacts: Vec<Pact>,
}

impl Ledger {
    /// Holds every contribution and reserves the home's unique active slot.
    pub fn accept(&mut self, holdings: &mut [Holdings], offer: Offer) -> Result<(), Error> {
        if offer.guest.index() >= holdings.len() || offer.host.index() >= holdings.len()
            || offer.guest == offer.host
        {
            return Err(Error::InvalidParticipant);
        }
        if self.pacts.iter().any(|p| p.offer.id == offer.id) {
            return Err(Error::DuplicateId);
        }
        if self.occupied(offer.home) {
            return Err(Error::SlotTaken);
        }
        if offer.contributions.is_empty() && !matches!(offer.condition, Condition::Deliver { .. }) {
            return Err(Error::NoContribution);
        }
        for contribution in &offer.contributions {
            if contribution.payer.index() >= holdings.len() || contribution.payer == offer.host {
                return Err(Error::InvalidParticipant);
            }
            validate_asset(contribution.asset)?;
        }
        if let Condition::Deliver { payer, item, count, .. } = offer.condition {
            if payer.index() >= holdings.len() || payer == offer.host || count == 0 || !household_item(item) {
                return Err(Error::InvalidCondition);
            }
        }

        let mut next = holdings.to_vec();
        for contribution in &offer.contributions {
            debit(&mut next[contribution.payer.index()], contribution.asset)?;
        }
        holdings.copy_from_slice(&next);
        self.pacts.push(Pact { escrow: offer.contributions.clone(), offer, status: Status::Accepted });
        Ok(())
    }

    /// Releases escrow to the host on fulfillment, or refunds its owners on breach.
    pub fn settle(
        &mut self,
        holdings: &mut [Holdings],
        id: CommitmentId,
        now: GameTime,
        resolution: Resolution,
    ) -> Result<(), Error> {
        let index = self.index(id).ok_or(Error::MissingPact)?;
        let pact = &self.pacts[index];
        if !pact.is_active() {
            return Err(Error::NotActive);
        }
        if pact.offer.guest.index() >= holdings.len() || pact.offer.host.index() >= holdings.len()
            || pact.escrow.iter().any(|c| c.payer.index() >= holdings.len())
            || matches!(pact.offer.condition, Condition::Deliver { payer, .. } if payer.index() >= holdings.len())
        {
            return Err(Error::InvalidParticipant);
        }
        if resolution == Resolution::Fulfilled {
            match pact.offer.condition {
                Condition::StayThrough(at) if now < at => return Err(Error::TooEarly),
                Condition::StayThrough(at) if now > at => return Err(Error::TooLate),
                Condition::Deliver { by, .. } if now > by => return Err(Error::TooLate),
                _ => {}
            }
        }
        let mut next = holdings.to_vec();
        for contribution in &pact.escrow {
            let receiver = match resolution {
                Resolution::Fulfilled => pact.offer.host,
                Resolution::Breached => contribution.payer,
            };
            credit(&mut next[receiver.index()], contribution.asset)?;
        }
        if resolution == Resolution::Fulfilled {
            if let Condition::Deliver { payer, item, count, .. } = pact.offer.condition {
                debit(&mut next[payer.index()], Asset::Goods { item, count })?;
                credit(&mut next[pact.offer.host.index()], Asset::Goods { item, count })?;
            }
        }
        holdings.copy_from_slice(&next);
        self.pacts[index].status = match resolution {
            Resolution::Fulfilled => Status::Fulfilled,
            Resolution::Breached => Status::Breached,
        };
        Ok(())
    }

    /// Refunds all unresolved agreements past their deadline as one transaction.
    pub fn expire(&mut self, holdings: &mut [Holdings], now: GameTime) -> Result<Vec<CommitmentId>, Error> {
        let due: Vec<usize> = self.pacts.iter().enumerate()
            .filter(|(_, p)| p.is_active() && now > p.offer.condition.deadline())
            .map(|(i, _)| i)
            .collect();
        if due.iter().any(|&i| self.pacts[i].escrow.iter().any(|c| c.payer.index() >= holdings.len())) {
            return Err(Error::InvalidParticipant);
        }
        let mut next = holdings.to_vec();
        for &index in &due {
            for contribution in &self.pacts[index].escrow {
                credit(&mut next[contribution.payer.index()], contribution.asset)?;
            }
        }
        holdings.copy_from_slice(&next);
        let mut expired = Vec::with_capacity(due.len());
        for index in due {
            self.pacts[index].status = Status::Expired;
            expired.push(self.pacts[index].offer.id);
        }
        Ok(expired)
    }

    /// Moves an active reservation only if its replacement is available.
    pub fn reassign(
        &mut self,
        holdings: &[Holdings],
        id: CommitmentId,
        new_host: PersonId,
        new_home: PlaceId,
    ) -> Result<(), Error> {
        if new_host.index() >= holdings.len() {
            return Err(Error::InvalidParticipant);
        }
        let index = self.index(id).ok_or(Error::MissingPact)?;
        if !self.pacts[index].is_active() {
            return Err(Error::NotActive);
        }
        if new_host == self.pacts[index].offer.guest {
            return Err(Error::InvalidParticipant);
        }
        if matches!(self.pacts[index].offer.condition, Condition::Deliver { payer, .. } if payer == new_host) {
            return Err(Error::InvalidCondition);
        }
        if self.pacts[index].escrow.iter().any(|c| c.payer == new_host) {
            return Err(Error::InvalidParticipant);
        }
        if self.pacts.iter().enumerate().any(|(i, p)| i != index && p.is_active() && p.offer.home == new_home) {
            return Err(Error::SlotTaken);
        }
        self.pacts[index].offer.host = new_host;
        self.pacts[index].offer.home = new_home;
        Ok(())
    }

    pub fn get(&self, id: CommitmentId) -> Option<&Pact> {
        self.index(id).map(|i| &self.pacts[i])
    }

    pub fn pacts(&self) -> &[Pact] {
        &self.pacts
    }

    pub fn occupied(&self, home: PlaceId) -> bool {
        self.pacts.iter().any(|p| p.is_active() && p.offer.home == home)
    }

    /// Feeds all terms, states and escrow in stable insertion order.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.pacts.len() as u32);
        for pact in &self.pacts {
            let o = &pact.offer;
            h.u32(o.id.0).u32(o.guest.0).u32(o.host.0).u32(o.home.0);
            match o.condition {
                Condition::StayThrough(at) => { h.u8(0).u64(at.0); }
                Condition::Deliver { payer, item, count, by } => {
                    h.u8(1).u32(payer.0).u8(item as u8).u16(count).u64(by.0);
                }
            }
            h.u8(match pact.status { Status::Accepted => 0, Status::Fulfilled => 1, Status::Breached => 2, Status::Expired => 3 });
            h.u32(pact.escrow.len() as u32);
            for c in &pact.escrow {
                h.u32(c.payer.0);
                hash_asset(h, c.asset);
            }
        }
    }

    pub fn digest(&self) -> u64 {
        let mut h = Hash64::new();
        self.hash_into(&mut h);
        h.finish()
    }

    fn index(&self, id: CommitmentId) -> Option<usize> {
        self.pacts.iter().position(|p| p.offer.id == id)
    }
}

fn household_item(item: Item) -> bool {
    matches!(item, Item::Bread | Item::Hide)
}

fn validate_asset(asset: Asset) -> Result<(), Error> {
    match asset {
        Asset::Coins(0) => Err(Error::InvalidAsset),
        Asset::Coins(_) => Ok(()),
        Asset::Goods { item, count } if household_item(item) && count > 0 => Ok(()),
        Asset::Goods { .. } => Err(Error::InvalidAsset),
    }
}

fn debit(holding: &mut Holdings, asset: Asset) -> Result<(), Error> {
    match asset {
        Asset::Coins(n) => {
            holding.coins = holding.coins.checked_sub(n).ok_or(Error::Insufficient)?;
        }
        Asset::Goods { item, count } => {
            if !holding.take(item, count) {
                return Err(Error::Insufficient);
            }
        }
    }
    Ok(())
}

fn credit(holding: &mut Holdings, asset: Asset) -> Result<(), Error> {
    match asset {
        Asset::Coins(n) => holding.coins = holding.coins.checked_add(n).ok_or(Error::Overflow)?,
        Asset::Goods { item, count } => {
            let new_count = holding.count(item).checked_add(count).ok_or(Error::Overflow)?;
            holding.add(item, count);
            if holding.count(item) != new_count {
                return Err(Error::Overflow);
            }
        }
    }
    Ok(())
}

fn hash_asset(h: &mut Hash64, asset: Asset) {
    match asset {
        Asset::Coins(n) => { h.u8(0).u32(n); }
        Asset::Goods { item, count } => { h.u8(1).u8(item as u8).u16(count); }
    }
}

/// How a pact that ended is felt, when the affect model is on: a breach (or a promised
/// delivery that lapsed) is a broken promise by the guest to the host; a pact fulfilled is a
/// kept one. The host perceives it: they feel it and their view of the guest moves. The
/// guest's own feelings are not touched. A guest beyond the town's bodies (the player) is
/// not stored by the relation and feelings stores, so only the host's feelings move then. Call it once for each pact, when it ends; a pact
/// still accepted, or expired without a promised delivery, is nothing to feel. Returns true
/// when someone felt it.
pub fn feel_pact(cx: &mut crate::Ctx, pact: &Pact) -> bool {
    let o = &pact.offer;
    let promised = matches!(o.condition, Condition::Deliver { .. });
    let (social, percent) = match pact.status {
        Status::Breached => (overmind::affect::Social::BrokenPromise, 60),
        Status::Expired if promised => (overmind::affect::Social::BrokenPromise, 60),
        Status::Fulfilled => (overmind::affect::Social::KeptPromise, 40),
        _ => return false,
    };
    let folk = cx.sim.bodies().len();
    if !cx.soc.affect_on() || o.host.index() >= folk {
        return false;
    }
    let before = cx.sim.tension(o.host);
    let after = cx.soc.feel_social(o.host, social, Some(o.guest), kernel::Unit::from_percent(percent), before);
    cx.sim.set_tension(o.host, after);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn holdings() -> Vec<Holdings> {
        let mut h = vec![Holdings::default(); 4];
        h[0].coins = 20;
        h[1].coins = 2;
        h[0].add(Item::Bread, 2);
        h[2].add(Item::Hide, 1);
        h
    }

    fn offer(id: u32) -> Offer {
        Offer {
            id: CommitmentId(id), guest: PersonId(0), host: PersonId(1), home: PlaceId(7),
            condition: Condition::StayThrough(GameTime(100)),
            contributions: vec![Contribution { payer: PersonId(0), asset: Asset::Coins(10) }],
        }
    }

    #[test]
    fn rent_is_escrowed_and_paid_once_on_fulfillment() {
        let mut h = holdings();
        let mut ledger = Ledger::default();
        ledger.accept(&mut h, offer(1)).unwrap();
        assert_eq!((h[0].coins, h[1].coins), (10, 2));
        assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(99), Resolution::Fulfilled), Err(Error::TooEarly));
        assert_eq!((h[0].coins, h[1].coins), (10, 2));
        ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled).unwrap();
        assert_eq!((h[0].coins, h[1].coins), (10, 12));
        assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled), Err(Error::NotActive));
        assert_eq!((h[0].coins, h[1].coins), (10, 12));
    }

    #[test]
    fn sponsor_goods_are_held_and_conditional_bread_is_delivered_later() {
        let mut h = holdings();
        let mut o = offer(1);
        o.condition = Condition::Deliver { payer: PersonId(0), item: Item::Bread, count: 1, by: GameTime(50) };
        o.contributions.push(Contribution { payer: PersonId(2), asset: Asset::Goods { item: Item::Hide, count: 1 } });
        let mut ledger = Ledger::default();
        ledger.accept(&mut h, o).unwrap();
        assert_eq!((h[0].coins, h[0].count(Item::Bread), h[2].count(Item::Hide)), (10, 2, 0));
        ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Fulfilled).unwrap();
        assert_eq!((h[0].count(Item::Bread), h[1].coins, h[1].count(Item::Bread), h[1].count(Item::Hide)), (1, 12, 1, 1));
        assert_eq!(h[2].count(Item::Hide), 0);
    }

    #[test]
    fn conditional_delivery_needs_no_upfront_contribution_and_is_atomic() {
        let mut h = holdings();
        let mut o = offer(1);
        o.contributions.clear();
        o.condition = Condition::Deliver { payer: PersonId(0), item: Item::Bread, count: 1, by: GameTime(50) };
        let mut ledger = Ledger::default();
        ledger.accept(&mut h, o).unwrap();
        h[1].counts[Item::Bread as usize] = u16::MAX;
        let before = h.clone();
        assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Fulfilled), Err(Error::Overflow));
        assert_eq!(h, before);
        assert_eq!(ledger.get(CommitmentId(1)).unwrap().status, Status::Accepted);
    }

    #[test]
    fn breach_and_expiry_refund_once() {
        let mut h = holdings();
        let mut ledger = Ledger::default();
        ledger.accept(&mut h, offer(1)).unwrap();
        ledger.settle(&mut h, CommitmentId(1), GameTime(50), Resolution::Breached).unwrap();
        assert_eq!(h[0].coins, 20);
        assert_eq!(ledger.expire(&mut h, GameTime(101)).unwrap(), Vec::<CommitmentId>::new());

        let mut o = offer(2);
        o.home = PlaceId(8);
        ledger.accept(&mut h, o).unwrap();
        assert_eq!(ledger.expire(&mut h, GameTime(100)).unwrap(), Vec::<CommitmentId>::new());
        assert_eq!(ledger.expire(&mut h, GameTime(101)).unwrap(), vec![CommitmentId(2)]);
        assert_eq!(h[0].coins, 20);
        assert_eq!(ledger.expire(&mut h, GameTime(200)).unwrap(), Vec::<CommitmentId>::new());
    }

    #[test]
    fn failed_acceptance_is_atomic_and_slots_are_unique() {
        let mut h = holdings();
        let mut ledger = Ledger::default();
        let before = h.clone();
        let mut poor = offer(1);
        poor.contributions[0].asset = Asset::Coins(21);
        assert_eq!(ledger.accept(&mut h, poor), Err(Error::Insufficient));
        assert_eq!(h, before);
        ledger.accept(&mut h, offer(1)).unwrap();
        assert_eq!(ledger.accept(&mut h, offer(2)), Err(Error::SlotTaken));
        assert!(ledger.occupied(PlaceId(7)));
        assert!(!ledger.occupied(PlaceId(9)));
    }

    #[test]
    fn reassign_is_atomic_and_releases_old_slot_only_after_success() {
        let mut h = holdings();
        let mut ledger = Ledger::default();
        ledger.accept(&mut h, offer(1)).unwrap();
        let mut other = offer(2);
        other.home = PlaceId(8);
        ledger.accept(&mut h, other).unwrap();
        assert_eq!(ledger.reassign(&h, CommitmentId(1), PersonId(3), PlaceId(8)), Err(Error::SlotTaken));
        assert_eq!(ledger.get(CommitmentId(1)).unwrap().offer.host, PersonId(1));
        ledger.reassign(&h, CommitmentId(1), PersonId(3), PlaceId(9)).unwrap();
        assert!(!ledger.occupied(PlaceId(7)));
        assert!(ledger.occupied(PlaceId(9)));
    }

    #[test]
    fn payout_overflow_and_invalid_terms_do_not_change_state() {
        let mut h = holdings();
        let mut ledger = Ledger::default();
        let mut o = offer(1);
        o.contributions[0].payer = PersonId(3);
        o.contributions[0].asset = Asset::Coins(u32::MAX);
        h[3].coins = u32::MAX;
        ledger.accept(&mut h, o).unwrap();
        h[1].coins = u32::MAX;
        let before = h.clone();
        assert_eq!(ledger.settle(&mut h, CommitmentId(1), GameTime(100), Resolution::Fulfilled), Err(Error::Overflow));
        assert_eq!(h, before);
        assert_eq!(ledger.get(CommitmentId(1)).unwrap().status, Status::Accepted);

        let mut invalid = offer(2);
        invalid.home = PlaceId(8);
        invalid.condition = Condition::Deliver { payer: PersonId(2), item: Item::Tonic, count: 1, by: GameTime(100) };
        assert_eq!(ledger.accept(&mut h, invalid), Err(Error::InvalidCondition));
    }

    #[test]
    fn digest_covers_terms_status_and_escrow() {
        let h = holdings();
        let mut a = Ledger::default();
        let mut b = Ledger::default();
        a.accept(&mut h.clone(), offer(1)).unwrap();
        let mut different = offer(1);
        different.home = PlaceId(8);
        b.accept(&mut h.clone(), different).unwrap();
        assert_ne!(a.digest(), b.digest());
    }

    // ---- feeling a pact (packet E1) ----

    fn town() -> (sim::Sim, overmind::Society, crate::Board) {
        let world = genesis::generate(&world::Params { seed: 1, size: 44, people: 6, ..world::Params::default() });
        let board = crate::Board::on_square(&world);
        let sim = sim::Sim::new(world);
        let people: Vec<_> = sim.world().people.iter().map(|p| overmind::Persona { sheet: p.sheet, temperament: p.temperament }).collect();
        (sim, overmind::Society::new(people), board)
    }

    fn promise(guest: u32, host: u32) -> Offer {
        Offer {
            id: CommitmentId(1), guest: PersonId(guest), host: PersonId(host), home: PlaceId(3),
            condition: Condition::Deliver { payer: PersonId(guest), item: Item::Bread, count: 1, by: GameTime(1000) },
            contributions: Vec::new(),
        }
    }

    fn end(resolution: Resolution) -> (Pact, sim::Sim, overmind::Society, crate::Board) {
        let (sim, mut soc, board) = town();
        soc.goods[1].add(Item::Bread, 1);
        let mut ledger = Ledger::default();
        ledger.accept(&mut soc.goods, promise(1, 0)).unwrap();
        ledger.settle(&mut soc.goods, CommitmentId(1), GameTime(500), resolution).unwrap();
        (ledger.get(CommitmentId(1)).unwrap().clone(), sim, soc, board)
    }

    #[test]
    fn a_broken_promise_hurts_the_one_promised_and_not_the_breaker() {
        use overmind::affect::Channel;
        let (pact, mut sim, mut soc, mut board) = end(Resolution::Breached);
        soc.enable_affect();
        let (host, guest) = (PersonId(0), PersonId(1));
        let rest = soc.affect.as_ref().unwrap().feelings.clone();
        let (t_host, t_guest) = (sim.tension(host), sim.tension(guest));
        let view = soc.relation_view(host, guest).unwrap();
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        assert!(feel_pact(&mut cx, &pact));
        let after = cx.soc.relation_view(host, guest).unwrap();
        assert!(after.trust < view.trust && after.reliability < view.reliability);
        assert!(cx.soc.minds.relation(host, guest).trust < 0);
        let a = cx.soc.affect_of(host, cx.sim.tension(host)).unwrap();
        assert!(a.percent(Channel::Sadness) > 0, "sadness {}", a.percent(Channel::Sadness));
        assert!(cx.sim.tension(host).irritability > t_host.irritability, "frustration is the sim's irritability");
        // The breaker perceived nothing.
        assert_eq!(cx.soc.affect.as_ref().unwrap().feelings[guest.index()], rest[guest.index()]);
        assert_eq!(cx.sim.tension(guest), t_guest);
        assert_eq!(cx.soc.relation_view(guest, host).unwrap(), overmind::affect::assemble_relation(cx.soc.minds.relation(guest, host), &overmind::affect::Extra::NONE));
    }

    #[test]
    fn a_kept_promise_builds_trust_and_with_affect_off_nothing_happens() {
        let (pact, mut sim, mut soc, mut board) = end(Resolution::Fulfilled);
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        assert!(!feel_pact(&mut cx, &pact), "off: nothing is felt");
        assert_eq!(cx.soc.minds.relation(PersonId(0), PersonId(1)).trust, 0);
        cx.soc.enable_affect();
        assert!(feel_pact(&mut cx, &pact));
        let r = cx.soc.relation_view(PersonId(0), PersonId(1)).unwrap();
        assert!(r.trust > kernel::fx::Fx::ZERO && r.reliability > kernel::fx::Fx::ZERO);
        let active = Pact { status: Status::Accepted, ..pact };
        assert!(!feel_pact(&mut cx, &active), "a pact still running is nothing to feel");
    }
}
