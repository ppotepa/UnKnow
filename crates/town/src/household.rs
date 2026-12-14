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
        if next_ledger.accept(&mut next_goods, offer).is_err() {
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
mod tests {
    use super::*;
    use kernel::Unit;
    use overmind::{Persona, Society};
    use world::{Params, Sheet, Temperament};

    fn town(seed: u64) -> (World, Society) {
        let world = genesis::generate(&Params {
            seed,
            size: 44,
            people: 16,
            ..Params::default()
        });
        let half = Unit::HALF;
        let player = Persona {
            sheet: Sheet::new(
                [5; 7],
                [world::Skill::Speak, world::Skill::Read, world::Skill::Charm],
            ),
            temperament: Temperament {
                openness: half,
                discipline: half,
                sociability: half,
                warmth: half,
                neuroticism: half,
            },
        };
        let society = Society::from_world(&world, player, GameTime(60 * GameTime::DAY));
        (world, society)
    }

    fn player_goods(society: &Society) -> Vec<Holdings> {
        let mut goods = society.goods.clone();
        let player = goods.last_mut().unwrap();
        player.coins = 40;
        player.add(Item::Bread, 1);
        goods
    }

    fn bell() -> GameTime {
        GameTime(60 * GameTime::DAY + 8 * GameTime::HOUR)
    }

    #[test]
    fn ended_arrangements_are_felt_once_by_the_host_and_only_with_affect_on() {
        use overmind::affect::Channel;
        let (world, mut society) = town(1);
        let mut goods = player_goods(&society);
        let guest = PersonId(1);
        let host = PersonId(0);
        let mut winter = Winter::new(&world, &goods, PersonId(world.people.len() as u32), bell());
        winter.guest = guest;
        winter.hosts[Route::Bread.index()] = Some(host);
        winter.hosts[Route::Promise.index()] = Some(host);
        winter.homes[host.index()] = Some(world.people[0].home);
        goods[guest.index()].add(Item::Bread, 2);
        let now = GameTime(bell().0 - 100);
        let mut sim = sim::Sim::new(world);
        let mut board = crate::Board::on_square(sim.world());
        let before_hash = {
            let mut h = Hash64::new();
            winter.hash_into(&mut h);
            h.finish()
        };
        assert!(winter.accept(&mut goods, Route::Promise, true, now));
        assert!(winter.take_ended().is_empty());
        winter.close(&mut goods, bell());
        let mut off = winter.clone();
        {
            let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
            assert_eq!(off.feel_ended(&mut cx), 0, "affect off: nothing is felt");
        }
        assert_ne!(before_hash, 0);
        society.enable_affect();
        let view = society.relation_view(host, guest).unwrap();
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
        assert_eq!(winter.feel_ended(&mut cx), 1);
        let after = cx.soc.relation_view(host, guest).unwrap();
        assert!(after.trust < view.trust && after.reliability < view.reliability);
        assert!(cx.soc.affect_of(host, cx.sim.tension(host)).unwrap().percent(Channel::Sadness) > 0);
        assert_eq!(winter.feel_ended(&mut cx), 0, "each ending is felt once");
    }

    #[test]
    fn a_kept_stay_is_felt_as_a_kept_promise() {
        let (world, mut society) = town(1);
        let mut goods = player_goods(&society);
        let (host, guest) = (PersonId(0), PersonId(1));
        let mut winter = Winter::new(&world, &goods, PersonId(world.people.len() as u32), bell());
        winter.guest = guest;
        winter.hosts[Route::Bread.index()] = Some(host);
        winter.homes[host.index()] = Some(world.people[0].home);
        goods[guest.index()].add(Item::Bread, 2);
        assert!(winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 100)));
        winter.close(&mut goods, bell());
        let mut sim = sim::Sim::new(world);
        let mut board = crate::Board::on_square(sim.world());
        society.enable_affect();
        let view = society.relation_view(host, guest).unwrap();
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
        assert_eq!(winter.feel_ended(&mut cx), 1);
        let after = cx.soc.relation_view(host, guest).unwrap();
        assert!(after.trust > view.trust);
    }

    #[test]
    fn a_player_guests_broken_stay_is_felt_by_the_host_only() {
        use overmind::affect::Channel;
        let (world, mut society) = town(1);
        let mut goods = player_goods(&society);
        let guest = PersonId(world.people.len() as u32);
        let mut winter = Winter::new(&world, &goods, guest, bell());
        let host = winter.host(Route::Promise).unwrap();
        assert!(winter.accept(&mut goods, Route::Promise, true, GameTime(bell().0 - 100)));
        winter.close(&mut goods, bell());
        let mut sim = sim::Sim::new(world);
        let mut board = crate::Board::on_square(sim.world());
        let mut off = winter.clone();
        {
            let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
            assert_eq!(off.feel_ended(&mut cx), 0, "affect off: nothing is felt");
        }
        let off_hash = society.hash();
        society.enable_affect();
        let mut cx = crate::Ctx { sim: &mut sim, soc: &mut society, board: &mut board };
        assert_eq!(winter.feel_ended(&mut cx), 1);
        assert!(cx.soc.affect_of(host, cx.sim.tension(host)).unwrap().percent(Channel::Sadness) > 0);
        assert_ne!(off_hash, cx.soc.hash(), "the host's feelings changed the society");
    }

    #[test]
    fn four_funded_routes_exist_in_the_demo_seed_sweep() {
        for seed in 1..=128 {
            let (world, society) = town(seed);
            let goods = player_goods(&society);
            let guest = PersonId(world.people.len() as u32);
            let winter = Winter::new(&world, &goods, guest, bell());
            for route in [Route::Bread, Route::Rent, Route::Sponsor, Route::Promise] {
                assert!(winter.host(route).is_some(), "seed {seed}, {route:?}");
            }
            let bread_host = winter.host(Route::Bread).unwrap();
            let sponsor_host = winter.host(Route::Sponsor).unwrap();
            let sponsor = winter.sponsor().unwrap();
            assert_ne!(
                world.people[bread_host.index()].home,
                world.people[sponsor_host.index()].home,
                "seed {seed}"
            );
            assert_ne!(sponsor, bread_host, "seed {seed}");
            assert_ne!(sponsor, sponsor_host, "seed {seed}");
            assert_ne!(
                world.people[sponsor.index()].work,
                world.people[sponsor.index()].home,
                "seed {seed}"
            );
        }
    }

    #[test]
    fn promise_is_conditional_and_cannot_be_replaced_after_delivery() {
        let (world, society) = town(1);
        let mut goods = player_goods(&society);
        let guest = PersonId(world.people.len() as u32);
        let mut winter = Winter::new(&world, &goods, guest, bell());
        assert!(!winter.accept(&mut goods, Route::Promise, true, bell()));
        assert!(winter.accept(&mut goods, Route::Promise, true, GameTime(bell().0 - 1)));
        assert_eq!(winter.place(), None);
        assert!(winter.pledged());
        winter.close(&mut goods, GameTime(bell().0 - 1));
        assert!(winter.pledged());
        assert!(winter.deliver(&mut goods, bell()));
        assert!(winter.place().is_some());
        assert!(!winter.pledged());
        assert!(!winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 1)));
    }

    #[test]
    fn rent_reserves_host_bread_and_prepaid_bread_is_atomic() {
        let (world, society) = town(2);
        let mut goods = player_goods(&society);
        let guest = PersonId(world.people.len() as u32);
        let mut winter = Winter::new(&world, &goods, guest, bell());
        let rent_host = winter.host(Route::Rent).unwrap();
        let bread_before = goods[rent_host.index()].count(Item::Bread);
        assert!(winter.accept(&mut goods, Route::Rent, true, GameTime(bell().0 - 1)));
        assert_eq!(
            goods[rent_host.index()].count(Item::Bread),
            bread_before - 1
        );
        assert_eq!(goods[guest.index()].coins, 10);
        winter.close(&mut goods, GameTime(bell().0 - 1));
        assert_eq!(
            goods[rent_host.index()].count(Item::Bread),
            bread_before - 1
        );
        winter.close(&mut goods, bell());
        assert_eq!(
            goods[rent_host.index()].count(Item::Bread),
            bread_before - 1
        );
        assert_eq!(
            goods[rent_host.index()].coins,
            society.goods[rent_host.index()].coins + RENT
        );

        let mut winter = Winter::new(&world, &player_goods(&society), guest, bell());
        let mut goods = player_goods(&society);
        let bread_host = winter.host(Route::Bread).unwrap();
        let sponsor_host = winter.host(Route::Sponsor).unwrap();
        let sponsor = winter.sponsor().unwrap();
        let sponsor_bread = goods[sponsor.index()].count(Item::Bread);
        assert!(winter.accept(&mut goods, Route::Bread, true, GameTime(bell().0 - 1)));
        assert_eq!(goods[guest.index()].count(Item::Bread), 0);
        assert!(winter.accept(&mut goods, Route::Sponsor, true, GameTime(bell().0 - 1)));
        assert_eq!(goods[guest.index()].count(Item::Bread), 1);
        assert_eq!(goods[sponsor.index()].count(Item::Bread), sponsor_bread - 1);
        assert_eq!(winter.route(), Some(Route::Sponsor));
        assert_eq!(
            winter.place(),
            Some(world.people[sponsor_host.index()].home)
        );
        assert_ne!(
            world.people[bread_host.index()].home,
            world.people[sponsor_host.index()].home
        );
        winter.close(&mut goods, bell());
        assert_eq!(
            goods[sponsor_host.index()].count(Item::Bread),
            society.goods[sponsor_host.index()].count(Item::Bread) + 1
        );
    }
}
