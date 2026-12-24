//! The daily meal: who eats what, from their own hands or from a counter.

use super::*;

impl Living {
    /// Which places may spare goods for a hand to carry (packet 6S11): the stores of homes and
    /// farms. Never a store or shop (its stock is for sale), a tavern (its oven's inputs and its
    /// counter), a workshop (recipe inputs and tools) or any place with an oven.
    pub(super) fn may_spare(&self, world: &World, p: PlaceId) -> bool {
        !self.ovens.contains(&p) && world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm))
    }

    pub(super) fn mature(&self) -> u32 {
        self.terrain.trees().iter().filter(|t| t.size == MATURE).count() as u32
    }

    pub(super) fn meals(&mut self, world: &World, day: u32, rep: &mut LivingReport) {
        for p in &world.people {
            if !self.is_resident(p.id) {
                continue;
            }
            if self.hunger(p.id) < WANTS_MEAL {
                self.provision_home(world, p, day);
                continue;
            }
            let own = self.eat_own(world, p);
            if own.is_some() || self.buy_meal(world, p, day) {
                let h = &mut self.hunger[p.id.index()];
                *h = h.saturating_sub(MEAL);
                rep.eaten += 1;
                rep.eaten_home += u32::from(own == Some(true));
            } else if self.ledger.coins(Account::Person(p.id)) < PRICE {
                rep.broke += 1;
            }
            self.provision_home(world, p, day);
        }
    }

    /// The closed containers around a thing, innermost first; `None` when the chain is broken.
    pub(super) fn closed_around(&self, id: ThingId) -> Option<Vec<ThingId>> {
        let mut closed = Vec::new();
        let mut cur = self.things.get(id).map(|t| t.at);
        for _ in 0..16 {
            match cur {
                Some(At::In(p)) | Some(At::On(p)) => {
                    let t = self.things.get(p)?;
                    if t.kind.info().openable && !t.open {
                        closed.push(p);
                    }
                    cur = Some(t.at);
                }
                _ => return Some(closed),
            }
        }
        None
    }

    /// Takes one of a food stack into the hands of `who`.
    pub(super) fn take_one(&mut self, id: ThingId, who: PersonId) -> Option<ThingId> {
        let t = *self.things.get(id)?;
        if t.qty > 1 {
            self.things.split(id, 1, At::Held(who)).ok()
        } else {
            self.things.move_to(id, At::Held(who)).ok()?;
            Some(id)
        }
    }

    /// A person eats what they hold, or what lies at home or at work and is theirs to take. A
    /// closed container of their own home does not hide food from them: they open it, take one and
    /// close it again, as the shop's keeper does (packet W9: the bread bought for the household was
    /// shut in the home chest and nobody ate it). Gives `Some(true)` when the meal came from home.
    pub(super) fn eat_own(&mut self, world: &World, p: &world::Person) -> Option<bool> {
        let found = self.own_food(world, p)?;
        let at_home = lies_at(world, &self.things, found) == Some(p.home);
        let closed = self.closed_around(found).unwrap_or_default();
        for &c in &closed {
            let _ = self.things.set_open(c, true);
        }
        let one = self.take_one(found, p.id);
        for &c in &closed {
            let _ = self.things.set_open(c, false);
        }
        self.ledger.eat(world, &mut self.things, p.id, one?).ok().map(|_| at_home)
    }

    /// The food `p` holds, or what lies at home or at work and is theirs to take (a closed chest of their home does not
    /// hide it). A matter of the place: in the course of the day they go to it, in whatever room or cellar it lies.
    fn own_food(&self, world: &World, p: &world::Person) -> Option<ThingId> {
        let work = self.job[p.id.index()];
        self.things.ids().into_iter().find(|&id| {
            let Some(t) = self.things.get(id) else { return false };
            if !edible(t.kind) {
                return false;
            }
            let Some(closed) = self.closed_around(id) else { return false };
            if let At::Held(w) = self.things.root(id) {
                return w == p.id && closed.is_empty();
            }
            match lies_at(world, &self.things, id) {
                Some(pl) if pl == p.home || pl == work => {
                    (closed.is_empty() || pl == p.home)
                        && match t.owner {
                            Owner::Person(o) => o == p.id,
                            Owner::Place(o) => o == pl,
                            Owner::Nobody => true,
                        }
                }
                _ => false,
            }
        })
    }

    /// The food for sale to `p` on the nearest counter, with its seller; none without the price. `home` shops
    /// for the household, at the store or the stall before the inn.
    fn food_for_sale(&self, world: &World, p: &world::Person, home: bool) -> Option<(ThingId, PersonId)> {
        if self.ledger.coins(Account::Person(p.id)) < PRICE {
            return None;
        }
        let from = world.place(p.home).entry;
        let mut best: Option<((bool, u32), ThingId, PersonId)> = None;
        for id in self.things.ids() {
            let Some(t) = self.things.get(id) else { continue };
            let (Owner::Person(seller), At::On(_)) = (t.owner, t.at) else { continue };
            if !edible(t.kind) || seller == p.id {
                continue;
            }
            let Some(pl) = lies_at(world, &self.things, id) else { continue };
            let kind = world.place(pl).kind;
            if !matches!(kind, PlaceKind::Tavern | PlaceKind::Store | PlaceKind::Square) {
                continue;
            }
            let d = (home && kind == PlaceKind::Tavern, from.steps_to(world.place(pl).entry));
            if best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, id, seller));
            }
        }
        best.map(|(_, item, seller)| (item, seller))
    }

    /// What `p` can eat from: its own food, else what it can buy at a counter.
    pub(crate) fn meal_kind(&self, world: &World, p: &world::Person) -> Option<Kind> {
        let found = self.own_food(world, p).or_else(|| self.food_for_sale(world, p, false).map(|(item, _)| item))?;
        self.things.get(found).map(|t| t.kind)
    }

    pub(super) fn buy_meal(&mut self, world: &World, p: &world::Person, day: u32) -> bool {
        match self.buy_food(world, p, day, false) {
            Some(bought) => self.ledger.eat(world, &mut self.things, p.id, bought).is_ok(),
            None => false,
        }
    }

    /// Buys one food thing at a counter; it is then in the buyer's hands.
    pub(super) fn buy_food(&mut self, world: &World, p: &world::Person, day: u32, home: bool) -> Option<ThingId> {
        let (item, seller) = self.food_for_sale(world, p, home)?;
        self.ledger.sell(world, &mut self.things, item, 1, seller, p.id, PRICE, day).ok()?;
        self.things.held_by(p.id).into_iter().find(|&i| self.things.get(i).is_some_and(|t| edible(t.kind)))
    }

    /// A person who has eaten and has coins to spare buys one more meal at the counter and sets it
    /// in the chest at home, so that a household holds a meal for each of its members and the
    /// tavern is not the only kitchen (packet 2S9). Only the counter's surplus over a day's
    /// eating is sold this way, so that nobody goes hungry for it.
    pub(super) fn provision_home(&mut self, world: &World, p: &world::Person, day: u32) {
        if self.ledger.coins(Account::Person(p.id)) < PRICE * KEEP_COINS {
            return;
        }
        let residents = world.people.iter().filter(|q| q.home == p.home).count() as u32;
        let Some(chest) = self.find_at(world, Kind::Chest, p.home) else { return };
        let at_home = |l: &Living| l.total_at(world, Kind::Loaf, p.home) + l.total_at(world, Kind::Stew, p.home);
        let shops = self.shops(world);
        let on_sale = |l: &Living| l.ovens.iter().copied().chain(shops.iter().map(|s| s.0)).map(|t| l.for_sale(world, t)).sum::<u32>();
        if at_home(self) >= residents || on_sale(self) <= world.people.len() as u32 {
            return;
        }
        let Some(bought) = self.buy_food(world, p, day, true) else { return };
        let _ = self.things.set_open(chest, true);
        let kept = self.carry(bought, u16::MAX, At::In(chest), Owner::Place(p.home));
        let _ = self.things.set_open(chest, false);
        if !kept {
            // No room: it is eaten, as it would have been at the counter.
            let _ = self.ledger.eat(world, &mut self.things, p.id, bought);
        }
    }

    /// Folds a new stack into an equal one lying at the same spot, if there is one.
    pub(super) fn absorb(&mut self, id: ThingId) -> ThingId {
        let Some(t) = self.things.get(id).copied() else { return id };
        if !t.kind.info().stacks {
            return id;
        }
        let other = self.things.ids().into_iter().find(|&o| {
            o != id && self.things.get(o).is_some_and(|u| u.kind == t.kind && u.at == t.at && u.owner == t.owner && u.condition == t.condition)
        });
        match other {
            Some(o) if self.things.merge(id, o).is_ok() => o,
            _ => id,
        }
    }

    /// Moves `qty` of a stack to `to` under `owner`, joining a stack that is already there.
    pub(super) fn carry(&mut self, id: ThingId, qty: u16, to: At, owner: Owner) -> bool {
        let Some(t) = self.things.get(id).copied() else { return false };
        let moved = if qty < t.qty { self.things.split(id, qty, to).ok() } else { self.things.move_to(id, to).ok().map(|_| id) };
        let Some(m) = moved else { return false };
        if self.things.set_owner(m, owner).is_err() {
            return false;
        }
        self.absorb(m);
        true
    }

    pub(super) fn find_at(&self, world: &World, kind: Kind, place: PlaceId) -> Option<ThingId> {
        self.things.ids().into_iter().find(|&id| {
            self.things.get(id).is_some_and(|t| t.kind == kind) && lies_at(world, &self.things, id) == Some(place)
        })
    }

    pub(super) fn total_at(&self, world: &World, kind: Kind, place: PlaceId) -> u32 {
        self.things
            .ids()
            .into_iter()
            .filter_map(|id| self.things.get(id))
            .filter(|t| t.kind == kind && lies_at(world, &self.things, t.id) == Some(place))
            .map(|t| t.qty as u32)
            .sum()
    }

    /// Food lying on a surface of an inn or a shop: the only food that can be bought there (a loaf in the
    /// barrel is not for sale, packet W9), and owned by a person: `buy_food` buys only from one.
    pub(super) fn for_sale(&self, world: &World, tavern: PlaceId) -> u32 {
        self.things
            .ids()
            .into_iter()
            .filter_map(|id| self.things.get(id))
            .filter(|t| edible(t.kind) && matches!(t.owner, Owner::Person(_)) && matches!(t.at, At::On(_)) && lies_at(world, &self.things, t.id) == Some(tavern))
            .map(|t| u32::from(t.qty))
            .sum()
    }
}
