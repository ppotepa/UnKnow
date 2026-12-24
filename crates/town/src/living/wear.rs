//! Things wear out and are bought anew from who makes them.
//!
//! `LIVES`: the days a household ware or a hammer lasts and the price of a new one. A saw, a spade
//! and an axe wear by their own work (the recipe, the digging, the felling); only their price is used.

use super::*;

/// Kind, days of life (0: worn by its work), price in coins.
pub(super) const LIVES: [(Kind, u16, u32); 7] = [
    (Kind::Cup, 50, 2),
    (Kind::Basket, 100, 3),
    (Kind::Lamp, 50, 3),
    (Kind::Hammer, 25, 6),
    (Kind::Axe, 0, 6),
    (Kind::Saw, 0, 6),
    (Kind::Spade, 0, 6),
];

/// The things every household keeps.
pub(super) const WARES: [Kind; 3] = [Kind::Cup, Kind::Basket, Kind::Lamp];

/// Stock of each ware the store keeper holds.
const WARE_STOCK: u32 = 3;

fn row(kind: Kind) -> Option<(Kind, u16, u32)> {
    LIVES.into_iter().find(|r| r.0 == kind)
}

pub(crate) fn price_of_new(kind: Kind) -> u32 {
    row(kind).map_or(2, |r| r.2)
}

/// The trades that make a kind, the first that somebody has.
fn makers(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Cup | Kind::Lamp => &["potter", "carpenter"],
        Kind::Basket => &["basketmaker", "carpenter"],
        _ => &["smith"],
    }
}

impl Living {
    fn maker_of(&self, world: &World, kind: Kind) -> Option<PersonId> {
        makers(kind).iter().find_map(|t| world.people.iter().find(|p| p.trade == *t && !self.gone.contains(&p.id)).map(|p| p.id))
    }

    /// One day of use, then what is used up is replaced.
    pub(super) fn upkeep(&mut self, world: &World, day: u32) {
        self.wear_day(world);
        self.replace_tools(world, day);
        self.restock_wares(world, day);
        self.replace_wares(world, day);
    }

    /// Hammers in hand and the wares of the homes lose a day of their life.
    fn wear_day(&mut self, world: &World) {
        for id in self.things.ids() {
            let Some(t) = self.things.get(id).copied() else { continue };
            let Some((_, life, _)) = row(t.kind).filter(|r| r.1 > 0) else { continue };
            let in_use = match (self.things.root(id), lies_at(world, &self.things, id)) {
                (At::Held(who), _) => t.kind == Kind::Hammer && t.owner == Owner::Person(who),
                (_, Some(pl)) => WARES.contains(&t.kind) && matches!(t.owner, Owner::Person(_)) && world.people.iter().any(|p| p.home == pl),
                _ => false,
            };
            if !in_use {
                continue;
            }
            self.things.wear(id, (100 / life).clamp(1, 100) as u8);
            if WARES.contains(&t.kind) && self.things.get(id).is_some_and(|t| t.condition == 0) && self.things.contents(id).is_empty() {
                let _ = self.ledger.discard(&mut self.things, id, t.qty);
            }
        }
    }

    /// A worn-out tool in hand: a new one from the maker, paid as far as the purse goes.
    fn replace_tools(&mut self, world: &World, day: u32) {
        for p in &world.people {
            if !self.is_resident(p.id) {
                continue;
            }
            let worn: Vec<(ThingId, Kind)> = self
                .things
                .held_by(p.id)
                .into_iter()
                .filter_map(|i| self.things.get(i).map(|t| (i, *t)))
                .filter(|(_, t)| t.kind.info().tool && t.condition == 0)
                .map(|(i, t)| (i, t.kind))
                .collect();
            for (old, kind) in worn {
                if self.ledger.discard(&mut self.things, old, 1).is_err() {
                    continue;
                }
                let at = At::Held(p.id);
                let owner = Owner::Person(p.id);
                // A town with no smith gets it from the passing traders.
                let Some(maker) = self.maker_of(world, kind) else {
                    let _ = self.ledger.import(&mut self.things, kind, 1, at, owner);
                    continue;
                };
                if self.craft(world, maker, kind, at, owner).is_some() && maker != p.id {
                    let coins = price_of_new(kind).min(self.ledger.coins(Account::Person(p.id)));
                    let _ = self.ledger.pay(Account::Person(p.id), Account::Person(maker), coins, day);
                }
            }
        }
    }

    /// The maker uses a piece of wood from their shop, when there is one (iron and clay are theirs).
    fn craft(&mut self, world: &World, maker: PersonId, kind: Kind, at: At, owner: Owner) -> Option<ThingId> {
        let shop = self.job.get(maker.index()).copied()?;
        let wood = self.things.ids().into_iter().find(|&i| {
            self.things.get(i).is_some_and(|t| t.kind == Kind::Wood && t.owner == Owner::Place(shop))
                && lies_at(world, &self.things, i) == Some(shop)
        });
        world.places.get(shop.index())?;
        self.ledger.craft(&mut self.things, maker, wood, kind, at, owner).ok()
    }

    /// The store keeper orders wares from their makers, at half the shelf price.
    fn restock_wares(&mut self, world: &World, day: u32) {
        let Some((store, keeper)) = self.shops(world).into_iter().find(|&(s, _)| world.place(s).kind == PlaceKind::Store) else { return };
        for kind in WARES {
            let have = self.total_at(world, kind, store);
            let Some(maker) = self.maker_of(world, kind) else { continue };
            let cost = price_of_new(kind) / 2;
            for _ in have..WARE_STOCK {
                if maker != keeper && self.ledger.coins(Account::Person(keeper)) < cost {
                    break;
                }
                let spots: Vec<At> = self.surfaces(world, store).into_iter().map(At::On).collect();
                let owner = Owner::Person(keeper);
                if !spots.into_iter().any(|at| self.craft(world, maker, kind, at, owner).is_some()) {
                    break;
                }
                if maker != keeper {
                    let _ = self.ledger.pay(Account::Person(keeper), Account::Person(maker), cost, day);
                }
            }
        }
    }

    /// A home that lacks a ware buys one at the store and keeps it in its chest.
    fn replace_wares(&mut self, world: &World, day: u32) {
        let Some((store, keeper)) = self.shops(world).into_iter().find(|&(s, _)| world.place(s).kind == PlaceKind::Store) else { return };
        for p in &world.people {
            // One of a household does the buying: the first of it.
            if !self.is_resident(p.id) || p.id == keeper || world.people.iter().find(|q| q.home == p.home && self.is_resident(q.id)).map(|q| q.id) != Some(p.id) {
                continue;
            }
            let Some(chest) = self.find_at(world, Kind::Chest, p.home) else { continue };
            for kind in WARES {
                if self.total_at(world, kind, p.home) > 0 || self.ledger.coins(Account::Person(p.id)) < price_of_new(kind) {
                    continue;
                }
                let found = self.things.ids().into_iter().find(|&i| {
                    self.things.get(i).is_some_and(|t| t.kind == kind && t.owner == Owner::Person(keeper))
                        && lies_at(world, &self.things, i) == Some(store)
                });
                let Some(item) = found else { continue };
                if self.ledger.sell(world, &mut self.things, item, 1, keeper, p.id, price_of_new(kind), day).is_err() {
                    continue;
                }
                let _ = self.things.set_open(chest, true);
                self.carry(item, u16::MAX, At::In(chest), Owner::Person(p.id));
                let _ = self.things.set_open(chest, false);
            }
        }
    }
}
