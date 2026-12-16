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

// ---- spoken commitments (wave O06, packet L5) ----

/// How long after a commitment ended people may still come to see how it ended.
pub const GRACE: u64 = 12 * GameTime::HOUR;
/// Commitments kept; the oldest ended one goes first.
pub const SPOKEN_MAX: usize = 64;

/// What was said: a promise to hand something over, or a loan to be handed back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpokenKind {
    /// A thing of this kind (any, when `None`) goes from the promiser to the promisee.
    Promise(Option<world::things::Kind>),
    /// The thing is lent: the promiser is the borrower and promises it back to the lender.
    Loan(world::things::ThingId),
}

/// How a spoken commitment ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fate {
    Open,
    Kept(GameTime),
    Broken(GameTime),
}

/// One promise, or one loan with its promise of return, said in speech and admitted.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Spoken {
    pub id: u32,
    pub kind: SpokenKind,
    /// Whoever owes: the one who promised, or the borrower.
    pub promiser: PersonId,
    /// Whoever is owed: the one promised to, or the lender.
    pub promisee: PersonId,
    pub made_at: GameTime,
    /// The last moment at which it is still kept.
    pub deadline: GameTime,
    /// Where the ledger stood when it was said.
    pub mark: usize,
    /// Residents who heard it said, in id order.
    pub witnesses: Vec<PersonId>,
    pub fate: Fate,
    /// Who saw how it ended, in the order they did.
    pub seen_by: Vec<PersonId>,
    fresh: bool,
}

/// One person saw how a commitment ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Notice {
    pub id: u32,
    pub observer: PersonId,
    /// Whose word it was.
    pub about: PersonId,
    pub kept: bool,
}

/// The commitments said in speech. Kept by the chat's motives; in the organic hash only while any exists.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Promises {
    list: Vec<Spoken>,
    next: u32,
}

impl Promises {
    /// An admitted promise to hand over a thing of `thing` by the end of `due_day`. Returns its id.
    #[allow(clippy::too_many_arguments)]
    pub fn open_promise(&mut self, promiser: PersonId, promisee: PersonId, thing: Option<world::things::Kind>, now: GameTime, due_day: u32, mark: usize, witnesses: &[PersonId]) -> u32 {
        self.open(SpokenKind::Promise(thing), promiser, promisee, now, due_day, mark, witnesses)
    }

    /// A tool lent: the borrower promises it back to the lender by the end of `due_day`.
    #[allow(clippy::too_many_arguments)]
    pub fn open_loan(&mut self, lender: PersonId, borrower: PersonId, thing: world::things::ThingId, now: GameTime, due_day: u32, mark: usize, witnesses: &[PersonId]) -> u32 {
        self.open(SpokenKind::Loan(thing), borrower, lender, now, due_day, mark, witnesses)
    }

    #[allow(clippy::too_many_arguments)]
    fn open(&mut self, kind: SpokenKind, promiser: PersonId, promisee: PersonId, now: GameTime, due_day: u32, mark: usize, witnesses: &[PersonId]) -> u32 {
        self.next += 1;
        let mut w: Vec<PersonId> = witnesses.iter().copied().filter(|&p| p != promiser && p != promisee).collect();
        w.sort();
        w.dedup();
        let deadline = GameTime((u64::from(due_day) + 1) * GameTime::DAY - 1).max(now);
        if self.list.len() >= SPOKEN_MAX {
            let at = self.list.iter().position(|c| c.fate != Fate::Open).unwrap_or(0);
            self.list.remove(at);
        }
        self.list.push(Spoken { id: self.next, kind, promiser, promisee, made_at: now, deadline, mark, witnesses: w, fate: Fate::Open, seen_by: Vec::new(), fresh: true });
        self.next
    }

    pub fn all(&self) -> &[Spoken] {
        &self.list
    }

    pub fn get(&self, id: u32) -> Option<&Spoken> {
        self.list.iter().find(|c| c.id == id)
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The commitments said since the last call, once each.
    pub fn take_fresh(&mut self) -> Vec<Spoken> {
        let mut out = Vec::new();
        for c in &mut self.list {
            if c.fresh {
                c.fresh = false;
                out.push(c.clone());
            }
        }
        out
    }

    /// Looks at what became of each open commitment and who saw it. A promise is kept when the thing
    /// went from the promiser to the promisee since it was said; a loan, when the lender holds the
    /// thing again; both are broken once the deadline passes with neither. Whoever took part sees a
    /// kept one; a witness sees it only if `near` the promisee. A broken one is seen only by the
    /// parties who are `awake` to notice it, until the grace runs out. Returns each new sighting.
    pub fn settle(
        &mut self,
        now: GameTime,
        living: &crate::living::Living,
        awake: &dyn Fn(PersonId) -> bool,
        near: &dyn Fn(PersonId, PersonId) -> bool,
    ) -> Vec<Notice> {
        use world::things::{At, Owner};
        let mut out = Vec::new();
        for c in &mut self.list {
            if c.fate == Fate::Open {
                let kept = match c.kind {
                    SpokenKind::Promise(kind) => living.ledger.entries().iter().skip(c.mark).any(|e| match e {
                        crate::ledger::Entry::Moved { id, from: Owner::Person(f), to: Owner::Person(t), .. } => {
                            *f == c.promiser && *t == c.promisee && living.things.get(*id).is_some_and(|x| kind.is_none_or(|k| x.kind == k))
                        }
                        _ => false,
                    }),
                    SpokenKind::Loan(thing) => living.things.get(thing).is_some_and(|t| t.at == At::Held(c.promisee)),
                };
                if kept && now <= c.deadline {
                    c.fate = Fate::Kept(now);
                } else if now > c.deadline {
                    c.fate = Fate::Broken(now);
                }
            }
            let (kept, at) = match c.fate {
                Fate::Open => continue,
                Fate::Kept(at) => (true, at),
                Fate::Broken(at) => (false, at),
            };
            if now.0 > at.0 + GRACE {
                continue;
            }
            let mut who = vec![c.promiser, c.promisee];
            if kept {
                who.extend(c.witnesses.iter().copied().filter(|&w| near(w, c.promisee)));
            }
            for p in who {
                let sees = kept || awake(p);
                if sees && !c.seen_by.contains(&p) {
                    c.seen_by.push(p);
                    out.push(Notice { id: c.id, observer: p, about: c.promiser, kept });
                }
            }
        }
        out
    }

    /// Feeds every commitment into a hasher, in order. Nothing for none.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.list.is_empty() {
            return;
        }
        h.u8(0x5C).u32(self.next).u32(self.list.len() as u32);
        for c in &self.list {
            h.u32(c.id).u32(c.promiser.0).u32(c.promisee.0).u64(c.made_at.0).u64(c.deadline.0).u64(c.mark as u64);
            match c.kind {
                SpokenKind::Promise(k) => { h.u8(0).u16(k.map_or(u16::MAX, |k| k as u16)); }
                SpokenKind::Loan(t) => { h.u8(1).u32(t.0); }
            }
            match c.fate {
                Fate::Open => { h.u8(0); }
                Fate::Kept(at) => { h.u8(1).u64(at.0); }
                Fate::Broken(at) => { h.u8(2).u64(at.0); }
            }
            h.u32(c.witnesses.len() as u32);
            for w in &c.witnesses { h.u32(w.0); }
            h.u32(c.seen_by.len() as u32);
            for w in &c.seen_by { h.u32(w.0); }
        }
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
    cx.soc.set_clock(cx.sim.now());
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

#[cfg(test)]
mod spoken_tests {
    use super::*;
    use crate::handle::Stand;
    use crate::minds::{Config, Minds, Mode};
    use crate::organic::SpeechMode;
    use mind::predict::{Kind as PKind, Resolution as PRes};
    use world::things::{At, Kind, Owner};

    struct Fix {
        sim: sim::Sim,
        soc: overmind::Society,
        board: crate::Board,
        life: crate::Life,
        a: PersonId,
        b: PersonId,
        near: PersonId,
        far: PersonId,
    }

    fn fix() -> Fix {
        let world = genesis::generate(&world::Params { seed: 7, size: 44, people: 16, ..world::Params::default() });
        let board = crate::Board::on_square(&world);
        let sim = sim::Sim::new(world);
        let h = kernel::Unit::HALF;
        let persona = overmind::Persona {
            sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
            temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
        };
        let mut soc = overmind::Society::from_world(sim.world(), persona, sim.now());
        let mut life = crate::Life::new(&sim, &mut soc);
        let cfg = Config { mode: Mode::Net, profile: mind::Profile::P64, learner: mind::Learner::Bandit { rate: kernel::Fx(1 << 14) }, mask: mind::Mask::none(), net_max: 20, weights: None };
        life.set_minds(Minds::new(cfg, 7, sim.world().people.len()));
        life.set_living(&sim);
        life.set_speech_mode(SpeechMode::Organic);
        Fix { sim, soc, board, life, a: PersonId(0), b: PersonId(1), near: PersonId(2), far: PersonId(3) }
    }

    impl Fix {
        fn now(&self) -> GameTime {
            self.sim.now()
        }

        /// Stands with `near` beside the lender and `far` a street away.
        fn stands(&self) -> Vec<Stand> {
            let mut s = crate::speech::resident_stands(&self.sim);
            let at = s[self.a.index()];
            s[self.near.index()] = Stand { who: self.near, place: at.place, tile: at.tile };
            let mut away = at;
            away.tile.x += 40;
            s[self.far.index()] = Stand { who: self.far, place: at.place, tile: away.tile };
            s
        }

        fn look(&mut self) {
            let stands = self.stands();
            let mut cx = crate::Ctx { sim: &mut self.sim, soc: &mut self.soc, board: &mut self.board };
            self.life.settle_spoken(&stands, &mut cx);
            let now = cx.sim.now();
            for i in 0..4 {
                self.life.resolve_predictions(PersonId(i), now);
            }
        }

        /// `a` holds a tool; lends it to `b` and `b` promises it back by the end of `due_day`.
        fn lend(&mut self, due_day: u32) -> (world::things::ThingId, u32) {
            let (a, b, near, far) = (self.a, self.b, self.near, self.far);
            let world = self.sim.world();
            let l = self.life.living.as_mut().expect("living");
            let axe = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(a), Owner::Person(a)).unwrap();
            l.ledger.sell(world, &mut l.things, axe, 1, a, b, 0, 0).unwrap();
            let mark = l.ledger.entries().len();
            let now = self.now();
            let id = self.life.chat.motives_mut().spoken_mut().open_loan(a, b, axe, now, due_day, mark, &[near, far]);
            (axe, id)
        }

        fn give_back(&mut self, axe: world::things::ThingId) {
            let (a, b) = (self.a, self.b);
            let world = self.sim.world();
            let l = self.life.living.as_mut().expect("living");
            l.ledger.sell(world, &mut l.things, axe, 1, b, a, 0, 0).unwrap();
        }

        /// Runs the looks, every ten minutes, until `until`.
        fn run_to(&mut self, until: GameTime) {
            while self.now() < until {
                self.sim.advance(600);
                self.look();
            }
        }

        fn resolutions(&self, who: PersonId) -> Vec<(PKind, PRes)> {
            self.life.minds().unwrap().predictor(who).unwrap().log().iter().map(|r| (r.kind, r.resolution)).collect()
        }

        fn trust(&self, holder: PersonId, about: PersonId) -> (u16, u16) {
            let t = self.soc.minds.trust(holder, about, know::other::TrustDomain::Promise);
            (t.successes, t.failures)
        }

        fn day(&self) -> u32 {
            self.now().day() as u32
        }
    }

    #[test]
    fn promise_said_becomes_a_commitment_with_deadline() {
        let mut f = fix();
        let today = f.day();
        let (_, id) = f.lend(today + 1);
        let c = f.life.chat().motives().spoken().get(id).unwrap().clone();
        assert_eq!((c.promiser, c.promisee), (f.b, f.a), "the borrower owes the lender");
        assert_eq!(c.deadline, GameTime((u64::from(today) + 2) * GameTime::DAY - 1), "the end of the day named");
        assert_eq!(c.fate, Fate::Open);
        assert_eq!(c.witnesses, vec![f.near, f.far]);
        f.look();
        // Both who took part stated what they expected, once.
        let open = |f: &Fix, p: PersonId| f.life.minds().unwrap().predictor(p).unwrap().open_predictions().to_vec();
        let (pb, pa) = (open(&f, f.b), open(&f, f.a));
        assert_eq!((pb.len(), pa.len()), (1, 1));
        assert_eq!((pb[0].kind, pa[0].kind), (PKind::PromiseKept, PKind::LoanReturned));
        assert_eq!(pb[0].deadline, c.deadline.0 + GRACE + GameTime::HOUR);
        assert!(open(&f, f.near).is_empty() && open(&f, f.far).is_empty(), "a witness states nothing");
        f.look();
        assert_eq!(open(&f, f.a).len(), 1, "a second look opens nothing more");
    }

    #[test]
    fn kept_promise_resolves_success_for_observers_only() {
        let mut f = fix();
        let today = f.day();
        let (axe, id) = f.lend(today + 1);
        f.look();
        f.sim.advance(3600);
        f.give_back(axe);
        f.look();
        let c = f.life.chat().motives().spoken().get(id).unwrap();
        assert!(matches!(c.fate, Fate::Kept(_)));
        assert_eq!(c.seen_by, vec![f.b, f.a, f.near], "the parties and the witness who stood by; not the one far off");
        assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::ObservedSuccess)]);
        assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedSuccess)]);
        assert!(f.resolutions(f.far).is_empty() && f.resolutions(f.near).is_empty());
        // Said again later, nothing more happens.
        f.look();
        assert_eq!(f.resolutions(f.a).len(), 1);
    }

    #[test]
    fn broken_promise_after_deadline_resolves_failure() {
        let mut f = fix();
        let today = f.day();
        let (_, id) = f.lend(today);
        f.look();
        assert_eq!(f.life.chat().motives().spoken().get(id).unwrap().fate, Fate::Open, "not yet past the deadline");
        let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
        f.run_to(end);
        f.run_to(GameTime(end.0 + GRACE));
        let c = f.life.chat().motives().spoken().get(id).unwrap();
        assert!(matches!(c.fate, Fate::Broken(_)));
        assert!(c.seen_by.contains(&f.a) && c.seen_by.contains(&f.b), "both were awake at some look in the grace");
        assert!(!c.seen_by.contains(&f.near), "nobody who only heard it saw the lack");
        assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::ObservedFailure)]);
        assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)]);
    }

    #[test]
    fn unobserved_outcome_is_censored() {
        let mut f = fix();
        let today = f.day();
        let (_, id) = f.lend(today);
        f.look();
        let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
        // The lender sleeps through the whole grace: the look happens only while nobody can notice.
        let awake = |p: PersonId| p != PersonId(0);
        let sleeping = f.life.chat.motives_mut().spoken_mut().clone();
        let mut ledger_town = sleeping;
        let l = f.life.living.as_ref().unwrap();
        let first = ledger_town.settle(GameTime(end.0 + 60), l, &awake, &|_, _| false);
        assert_eq!(first, vec![Notice { id, observer: f.b, about: f.b, kept: false }], "only the one awake saw the lack");
        assert!(!ledger_town.get(id).unwrap().seen_by.contains(&f.a));
        let later = ledger_town.settle(GameTime(end.0 + 60 + GRACE + 1), l, &|_| true, &|_, _| false);
        assert!(later.is_empty(), "after the grace nobody comes to see it any more");
        // In the town: the lender is never seen to notice; its prediction is censored, with no label.
        *f.life.chat.motives_mut().spoken_mut() = ledger_town;
        let skip = end.0 + GRACE + 2 * GameTime::HOUR - f.now().0;
        f.sim.advance(skip as u32);
        f.look();
        assert_eq!(f.resolutions(f.a), vec![(PKind::LoanReturned, PRes::Censored)]);
        assert_eq!(f.resolutions(f.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)], "the borrower, awake, saw its own lapse");
        let stats = f.life.minds().unwrap().predictor(f.a).unwrap().stats();
        assert_eq!((stats.censored, stats.success, stats.failure, stats.trained), (1, 0, 0, 0));
        assert_eq!(f.trust(f.a, f.b), (0, 0), "no sighting, no trust");
    }

    #[test]
    fn trust_in_promises_moves_only_for_observers() {
        let mut kept = fix();
        let today = kept.day();
        let (axe, _) = kept.lend(today + 1);
        kept.look();
        kept.give_back(axe);
        kept.look();
        // The lender saw its tool come back; the witness beside saw too; the one far off did not.
        assert_eq!(kept.trust(kept.a, kept.b), (1, 0));
        assert_eq!(kept.trust(kept.near, kept.b), (1, 0));
        assert_eq!(kept.trust(kept.far, kept.b), (0, 0));
        assert_eq!(kept.trust(kept.b, kept.b), (0, 0), "no one weighs their own word");
        assert_eq!(kept.trust(kept.b, kept.a), (0, 0), "nor is the lender's word in question");

        let mut broken = fix();
        let today = broken.day();
        broken.lend(today);
        broken.look();
        let end = broken.life.chat().motives().spoken().all()[0].deadline;
        broken.run_to(GameTime(end.0 + GRACE));
        assert_eq!(broken.trust(broken.a, broken.b), (0, 1));
        assert_eq!((broken.trust(broken.near, broken.b), broken.trust(broken.far, broken.b)), ((0, 0), (0, 0)), "witnesses of the saying do not see the lack");
    }

    #[test]
    fn borrowed_tool_fixture() {
        // One town in which the tool comes back and one in which it does not.
        let run = |returned: bool| {
            let mut f = fix();
            let today = f.day();
            let (axe, id) = f.lend(today);
            f.look();
            if returned {
                f.sim.advance(2 * 3600);
                f.give_back(axe);
            }
            let end = f.life.chat().motives().spoken().get(id).unwrap().deadline;
            f.run_to(GameTime(end.0 + GRACE));
            f
        };
        let (kept, broken) = (run(true), run(false));
        let lender = kept.a;
        assert_eq!(kept.resolutions(lender), vec![(PKind::LoanReturned, PRes::ObservedSuccess)]);
        assert_eq!(broken.resolutions(lender), vec![(PKind::LoanReturned, PRes::ObservedFailure)]);
        assert_eq!(kept.resolutions(kept.b), vec![(PKind::PromiseKept, PRes::ObservedSuccess)]);
        assert_eq!(broken.resolutions(broken.b), vec![(PKind::PromiseKept, PRes::ObservedFailure)]);
        // The lender's own state differs: it learnt from a label, and not the same way.
        let (pk, pb) = (kept.life.minds().unwrap().predictor(lender).unwrap(), broken.life.minds().unwrap().predictor(lender).unwrap());
        assert_eq!((pk.stats().success, pk.stats().failure), (1, 0));
        assert_eq!((pb.stats().success, pb.stats().failure), (0, 1));
        let f = mind::heads::Feats::new().set(mind::heads::at::KIND_REPLY, kernel::Fx::ONE);
        assert!(pk.bonus(mind::heads::Head::Recipient, &f) > pb.bonus(mind::heads::Head::Recipient, &f));
        // Its trust in the borrower's word, and so its next willingness to lend.
        assert_eq!((kept.trust(lender, kept.b), broken.trust(lender, broken.b)), ((1, 0), (0, 1)));
        let (good, bad) = (crate::reply::promise_trust(&kept.soc, lender, kept.b), crate::reply::promise_trust(&broken.soc, lender, broken.b));
        assert!(good > 0 && bad < 0, "{good} {bad}");
        let base = 17; // short of the 20 that lending asks
        assert!(base + good >= 20 && base + bad < 20, "one who kept lends again, one who did not does not");
        let stranger = crate::reply::promise_trust(&kept.soc, lender, kept.far);
        assert_eq!(stranger, 0, "no evidence, no change");
    }

    #[test]
    fn the_same_town_twice_gives_the_same_commitments() {
        let run = || {
            let mut f = fix();
            let today = f.day();
            let (axe, id) = f.lend(today + 1);
            f.look();
            f.give_back(axe);
            f.look();
            let mut h = Hash64::new();
            f.life.chat().motives().spoken().hash_into(&mut h);
            (h.finish(), f.life.chat().motives().spoken().get(id).unwrap().clone(), f.life.minds().unwrap().predictor(f.a).unwrap().stats())
        };
        assert_eq!(run(), run());
    }
}
