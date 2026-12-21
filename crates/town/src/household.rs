//! Deterministic winter bed offers over existing households and resources.

use std::collections::VecDeque;

use kernel::{CommitmentId, GameTime, Hash64, PersonId, PlaceId};
use world::items::{Holdings, Item};
use world::{PlaceKind, World};

use crate::commitment::{Asset, Condition, Contribution, Ledger, Offer, Resolution};

pub const RENT: u32 = 30;
const BED_BREAD: u16 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Route {
    Bread,
    Rent,
    Sponsor,
    Promise,
}

impl Route {
    const fn index(self) -> usize {
        match self {
            Route::Bread => 0,
            Route::Rent => 1,
            Route::Sponsor => 2,
            Route::Promise => 3,
        }
    }
}

/// Available beds and any active reservation for one guest.
#[derive(Clone, Debug)]
pub struct Winter {
    guest: PersonId,
    bell: GameTime,
    hosts: [Option<PersonId>; 4],
    homes: Vec<Option<PlaceId>>,
    sponsor: Option<PersonId>,
    route: Option<Route>,
    ledger: Ledger,
    pact: Option<CommitmentId>,
    next_id: u32,
    held_provision: Option<PersonId>,
    closed: bool,
    /// Ended pacts already handed to `take_ended`; never hashed.
    reported: Vec<CommitmentId>,
}

impl Winter {
    pub fn new(world: &World, goods: &[Holdings], guest: PersonId, bell: GameTime) -> Self {
        let mut winter = Self {
            guest,
            bell,
            hosts: [None; 4],
            homes: vec![None; world.people.len()],
            sponsor: None,
            route: None,
            ledger: Ledger::default(),
            pact: None,
            next_id: 0,
            held_provision: None,
            closed: false,
            reported: Vec::new(),
        };
        if guest.index() != world.people.len() || goods.len() <= world.people.len() {
            return winter;
        }
        for p in &world.people {
            if p.id.index() < winter.homes.len() {
                winter.homes[p.id.index()] = Some(p.home);
            }
        }
        let Some(square) = world.places.iter().find(|p| p.kind == PlaceKind::Square) else {
            return winter;
        };
        let start = square.entry;
        let reachable = reachable_tiles(world, start);
        let size = world.map.size() as usize;
        let can_reach = |p: world::Pos| {
            p.x >= 0
                && p.y >= 0
                && (p.x as usize) < size
                && (p.y as usize) < size
                && reachable[p.y as usize * size + p.x as usize]
        };
        let mut homes: Vec<(PlaceId, PersonId, usize)> = Vec::new();
        for place in &world.places {
            if place.kind != PlaceKind::Home || !can_reach(place.entry) {
                continue;
            }
            let members: Vec<_> = world.people.iter().filter(|p| p.home == place.id).collect();
            if members.is_empty() || members.len() >= 4 {
                continue;
            }
            homes.push((place.id, members[0].id, members.len()));
        }
        homes.sort_by_key(|h| h.0);

        let guest_bread = goods[guest.index()].count(Item::Bread) >= BED_BREAD;
        if let Some(home) = homes.first() {
            if guest_bread {
                winter.hosts[Route::Bread.index()] = Some(home.1);
            }
            winter.hosts[Route::Promise.index()] = Some(home.1);
        }
        if homes.len() > 1 {
            winter.hosts[Route::Sponsor.index()] = Some(homes[1].1);
        }
        if goods[guest.index()].coins >= RENT {
            winter.hosts[Route::Rent.index()] = homes
                .iter()
                .find(|h| goods[h.1.index()].count(Item::Bread) >= BED_BREAD)
                .map(|h| h.1);
        }
        let sponsor = world
            .people
            .iter()
            .find(|p| {
                p.work != p.home
                    && Some(p.id) != winter.hosts[Route::Bread.index()]
                    && Some(p.id) != winter.hosts[Route::Sponsor.index()]
                    && Some(p.id) != winter.hosts[Route::Rent.index()]
                    && goods[p.id.index()].count(Item::Bread) >= BED_BREAD
            })
            .map(|p| p.id);
        winter.sponsor = sponsor;
        winter
    }

    pub fn host(&self, route: Route) -> Option<PersonId> {
        self.hosts[route.index()]
    }

    pub fn sponsor(&self) -> Option<PersonId> {
        self.sponsor
    }

    pub fn route(&self) -> Option<Route> {
        self.route
    }

    pub fn place(&self) -> Option<PlaceId> {
        let id = self.pact?;
        let pact = self.ledger.get(id)?;
        if pact.status == crate::commitment::Status::Fulfilled
            || (pact.is_active() && self.route != Some(Route::Promise))
        {
            Some(pact.offer.home)
        } else {
            None
        }
    }

    pub fn pledged(&self) -> bool {
        self.route == Some(Route::Promise)
            && self
                .pact
                .and_then(|id| self.ledger.get(id))
                .is_some_and(|p| p.is_active())
    }

    /// The pacts that ended (breached, expired, fulfilled) since the last call, once each.
    /// The caller that holds a `Ctx` feels them; see `feel_ended`.
    pub fn take_ended(&mut self) -> Vec<crate::commitment::Pact> {
        let mut out = Vec::new();
        for pact in self.ledger.pacts() {
            if !pact.is_active() && !self.reported.contains(&pact.offer.id) {
                out.push(pact.clone());
            }
        }
        for pact in &out {
            self.reported.push(pact.offer.id);
        }
        out
    }

    /// Lets the host feel every arrangement that ended since the last call, exactly as
    /// `commitment::feel_pact` does (nothing with affect off). Returns how many were felt.
    pub fn feel_ended(&mut self, cx: &mut crate::Ctx) -> usize {
        let ended = self.take_ended();
        ended.iter().filter(|p| crate::commitment::feel_pact(cx, p)).count()
    }

    /// Accepts or atomically switches to a route if the guest is willing.
    pub fn accept(
        &mut self,
        goods: &mut [Holdings],
        route: Route,
        willing: bool,
        now: GameTime,
    ) -> bool {
        if !willing || self.closed || now >= self.bell || self.guest.index() >= goods.len() {
            return false;
        }
        if self
            .pact
            .and_then(|id| self.ledger.get(id))
            .is_some_and(|p| !p.is_active())
        {
            return false;
        }
        let Some(host) = self.host(route) else {
            return false;
        };
        if host.index() >= goods.len() || host == self.guest {
            return false;
        }
        if self.route == Some(route)
            && self
                .pact
                .and_then(|id| self.ledger.get(id))
                .is_some_and(|p| p.is_active())
        {
            return true;
        }

        let mut next_goods = goods.to_vec();
        let mut next_ledger = self.ledger.clone();
        if let Some(old_id) = self.pact {
            if self.ledger.get(old_id).is_some_and(|p| p.is_active()) {
                if next_ledger
                    .settle(&mut next_goods, old_id, now, Resolution::Breached)
                    .is_err()
                {
                    return false;
                }
                if let Some(old_host) = self.held_provision {
                    let Some(old_goods) = next_goods.get_mut(old_host.index()) else {
                        return false;
                    };
                    if old_goods.count(Item::Bread) == u16::MAX {
                        return false;
                    }
                    old_goods.add(Item::Bread, BED_BREAD);
                }
            }
        }
        let id = CommitmentId(self.next_id);
        let mut contributions = Vec::new();
        let mut condition = Condition::StayThrough(self.bell);
        let mut held_provision = None;
        match route {
            Route::Bread => contributions.push(Contribution {
                payer: self.guest,
                asset: Asset::Goods {
                    item: Item::Bread,
                    count: BED_BREAD,
                },
            }),
            Route::Rent => {
                if next_goods[self.guest.index()].coins < RENT
                    || next_goods[host.index()].count(Item::Bread) < BED_BREAD
                {
                    return false;
                }
                contributions.push(Contribution {
                    payer: self.guest,
                    asset: Asset::Coins(RENT),
                });
                if !next_goods[host.index()].take(Item::Bread, BED_BREAD) {
                    return false;
                }
                held_provision = Some(host);
            }
            Route::Sponsor => {
                let Some(sponsor) = self.sponsor else {
                    return false;
                };
                if sponsor.index() >= next_goods.len()
                    || sponsor == host
                    || sponsor == self.guest
                    || next_goods[sponsor.index()].count(Item::Bread) < BED_BREAD
                {
                    return false;
                }
                contributions.push(Contribution {
                    payer: sponsor,
                    asset: Asset::Goods {
                        item: Item::Bread,
                        count: BED_BREAD,
                    },
                });
            }
            Route::Promise => {
                condition = Condition::Deliver {
                    payer: self.guest,
                    item: Item::Bread,
                    count: BED_BREAD,
                    by: self.bell,
                };
            }
        }
        let Some(home) = self.home_of(host) else {
            return false;
        };
        let offer = Offer {
            id,
            guest: self.guest,
            host,
            home,
            condition,
            contributions,
        };
        // The terms put are the ones the guest chose (`route`), taken at `now`: a term that has passed or terms that
        // differ from the consent are refused by the ledger itself (`accept_at`).
        let agreed = offer.clone();
        if next_ledger.accept_at(&mut next_goods, offer, now, &agreed).is_err() {
            return false;
        }
        goods.copy_from_slice(&next_goods);
        self.ledger = next_ledger;
        self.pact = Some(id);
        self.route = Some(route);
        self.held_provision = held_provision;
        self.next_id = self.next_id.wrapping_add(1);
        true
    }

    /// Delivers the promised bread by the bell and secures the chosen place.
    pub fn deliver(&mut self, goods: &mut [Holdings], now: GameTime) -> bool {
        let Some(id) = self.pact else { return false };
        if self.route != Some(Route::Promise) || self.guest.index() >= goods.len() {
            return false;
        }
        if now > self.bell {
            let _ = self.ledger.expire(goods, now);
            return false;
        }
        self.ledger
            .settle(goods, id, now, Resolution::Fulfilled)
            .is_ok()
    }

    /// Ends the arrangement once. Unfulfilled promises and early departures fail closed.
    pub fn close(&mut self, goods: &mut [Holdings], now: GameTime) {
        if self.closed {
            return;
        }
        if now < self.bell {
            return;
        }
        if let Some(id) = self.pact {
            if self.ledger.get(id).is_some_and(|p| p.is_active()) {
                let fulfilled = self.route != Some(Route::Promise) && now == self.bell;
                let mut next_goods = goods.to_vec();
                let mut next_ledger = self.ledger.clone();
                if now > self.bell {
                    if next_ledger.expire(&mut next_goods, now).is_err() {
                        return;
                    }
                } else if self.route == Some(Route::Promise) || now < self.bell {
                    if next_ledger
                        .settle(&mut next_goods, id, now, Resolution::Breached)
                        .is_err()
                    {
                        return;
                    }
                } else {
                    if next_ledger
                        .settle(&mut next_goods, id, now, Resolution::Fulfilled)
                        .is_err()
                    {
                        return;
                    }
                }
                if !fulfilled {
                    if let Some(host) = self.held_provision {
                        let Some(holding) = next_goods.get_mut(host.index()) else {
                            return;
                        };
                        if holding.count(Item::Bread) == u16::MAX {
                            return;
                        }
                        holding.add(Item::Bread, BED_BREAD);
                    }
                }
                goods.copy_from_slice(&next_goods);
                self.ledger = next_ledger;
                self.held_provision = None;
            }
        }
        self.closed = true;
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.guest.0)
            .u64(self.bell.0)
            .u8(self.closed as u8)
            .u32(self.next_id);
        for host in self.hosts {
            h.u32(host.map_or(u32::MAX, |p| p.0));
        }
        h.u32(self.sponsor.map_or(u32::MAX, |p| p.0));
        h.u8(self.route.map_or(255, |r| r.index() as u8));
        h.u32(self.pact.map_or(u32::MAX, |id| id.0));
        h.u32(self.held_provision.map_or(u32::MAX, |p| p.0));
        self.ledger.hash_into(h);
    }

    fn home_of(&self, host: PersonId) -> Option<PlaceId> {
        self.homes.get(host.index()).copied().flatten()
    }
}

fn reachable_tiles(world: &World, start: world::Pos) -> Vec<bool> {
    let size = world.map.size() as usize;
    let mut seen = vec![false; size * size];
    if !world.map.walkable(start) {
        return seen;
    }
    let mut queue = VecDeque::new();
    let index = |p: world::Pos| p.y as usize * size + p.x as usize;
    seen[index(start)] = true;
    queue.push_back(start);
    while let Some(p) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = world::Pos::new(p.x + dx, p.y + dy);
            if world.map.walkable(q) && !seen[index(q)] {
                seen[index(q)] = true;
                queue.push_back(q);
            }
        }
    }
    seen
}

#[cfg(test)]
mod tests;
