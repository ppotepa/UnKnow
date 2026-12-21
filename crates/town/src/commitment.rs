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
    /// The offer's term had already passed when it was accepted.
    Expired,
    /// The terms put to accept differ from the ones consented to: fresh consent is needed.
    Changed,
}

/// Ordered agreements. IDs are never reused, including after settlement.
#[derive(Clone, Default, PartialEq, Eq, Debug)]
pub struct Ledger {
    pacts: Vec<Pact>,
}

impl Ledger {
    /// `accept` for an answer given at `now` to the terms `agreed` to: an offer whose term has passed cannot be taken, and
    /// terms that differ from the ones consented to (price, assets, condition, parties) need fresh consent. Nothing changes
    /// on refusal.
    pub fn accept_at(&mut self, holdings: &mut [Holdings], offer: Offer, now: GameTime, agreed: &Offer) -> Result<(), Error> {
        if now > offer.condition.deadline() {
            return Err(Error::Expired);
        }
        if offer != *agreed {
            return Err(Error::Changed);
        }
        self.accept(holdings, offer)
    }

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
        use world::things::At;
        let mut out = Vec::new();
        for c in &mut self.list {
            if c.fate == Fate::Open {
                let kept = match c.kind {
                    SpokenKind::Promise(kind) => living.ledger.entries().iter().skip(c.mark).any(|e| {
                        e.delivery(c.promiser, c.promisee, &living.things).is_some_and(|item| kind.is_none_or(|k| item == k))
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
mod tests;

#[cfg(test)]
mod spoken_tests;
