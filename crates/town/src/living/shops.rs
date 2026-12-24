//! Food at more than one counter: the store and the stall buy grain at the farms, have it baked at
//! the inn's oven and sell the bread.

use super::*;

/// Coins a farmer gets for a measure of grain.
const GRAIN_PRICE: u32 = 1;
/// Coins the inn gets for a stick of wood and the use of its oven.
const OVEN_PRICE: u32 = 1;
/// Most ovenfuls a shop orders in a day.
const SHOP_RUNS: u32 = 4;

impl Living {
    /// The store and the stall of the town with who sells there.
    pub(super) fn shops(&self, world: &World) -> Vec<(PlaceId, PersonId)> {
        world
            .places
            .iter()
            .filter_map(|pl| {
                let trades: &[&str] = match pl.kind {
                    PlaceKind::Store => &["keeper", "clerk"],
                    PlaceKind::Square => &["stallkeeper"],
                    _ => return None,
                };
                let who = trades.iter().find_map(|t| world.people.iter().find(|p| p.trade == *t && self.job.get(p.id.index()) == Some(&pl.id)));
                who.filter(|p| !self.gone.contains(&p.id)).map(|p| (pl.id, p.id))
            })
            .collect()
    }

    /// Bread on each shop's shelves, up to a quarter of a meal for every townsperson.
    pub(super) fn stock_shops(&mut self, world: &World, day: u32) {
        let wanted = (world.people.len() as u32 / 4).max(3);
        for (shop, keeper) in self.shops(world) {
            for _ in 0..SHOP_RUNS {
                if self.for_sale(world, shop) >= wanted || !self.bake_for(world, shop, keeper, day) {
                    break;
                }
            }
        }
    }

    /// One ovenful for a shop: two grain from a farm, a stick of the inn's wood, three loaves.
    fn bake_for(&mut self, world: &World, shop: PlaceId, keeper: PersonId, day: u32) -> bool {
        let mine = Account::Person(keeper);
        let Some(&tavern) = self.ovens.first() else { return false };
        let Some(host) = seller_of(world, &self.job, tavern) else { return false };
        if self.ledger.coins(mine) < 2 * GRAIN_PRICE + OVEN_PRICE || self.surfaces(world, shop).is_empty() {
            return false;
        }
        let wood = self.things.ids().into_iter().find(|&i| {
            self.things.get(i).is_some_and(|t| t.kind == Kind::Wood && t.owner == Owner::Place(tavern))
                && lies_at(world, &self.things, i) == Some(tavern)
        });
        let farm = world.people.iter().filter(|p| p.trade == "farmer" && !self.gone.contains(&p.id)).find_map(|p| {
            let farm = self.job[p.id.index()];
            let pile = self.things.ids().into_iter().find(|&i| {
                self.things.get(i).is_some_and(|t| t.kind == Kind::Grain && t.qty >= 2 && t.owner == Owner::Place(farm))
            })?;
            Some((p.id, farm, pile))
        });
        let (Some(wood), Some((farmer, farm, pile))) = (wood, farm) else { return false };
        let chest = self.find_at(world, Kind::Chest, farm);
        if let Some(c) = chest {
            let _ = self.things.set_open(c, true);
        }
        let grain = self.fetch(pile, 2, keeper, Owner::Place(farm));
        if let Some(c) = chest {
            let _ = self.things.set_open(c, false);
        }
        if !grain || !self.fetch(wood, 1, keeper, Owner::Place(tavern)) {
            return false;
        }
        if keeper != farmer {
            let _ = self.ledger.pay(mine, Account::Person(farmer), 2 * GRAIN_PRICE, day);
        }
        if keeper != host {
            let _ = self.ledger.pay(mine, Account::Person(host), OVEN_PRICE, day);
        }
        // Made in the keeper's own hands, so the inn's stores are not touched.
        let at = At::Held(keeper);
        if self.ledger.make(world, &mut self.things, Recipe::Mill, keeper, at, true).is_err() {
            return false;
        }
        let Ok(loaves) = self.ledger.make(world, &mut self.things, Recipe::Bake, keeper, at, true) else { return false };
        for id in loaves {
            self.serve(world, shop, id, keeper);
        }
        true
    }

    /// `qty` of a stack from a place's store into the buyer's hands, with its entry.
    fn fetch(&mut self, id: ThingId, qty: u16, who: PersonId, from: Owner) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        let to = At::Held(who);
        let moved = if qty < t.qty { self.things.split(id, qty, to).ok() } else { self.things.move_to(id, to).ok().map(|_| id) };
        let Some(m) = moved else { return false };
        if self.things.set_owner(m, Owner::Person(who)).is_err() {
            return false;
        }
        self.ledger.record_move(m, qty, from, Owner::Person(who));
        self.absorb(m);
        true
    }
}
