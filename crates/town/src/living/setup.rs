//! Seeding a living town: its things, its furniture and its first coins.

use super::*;

/// Coins a person of a trade starts with when no holdings are known.
pub(super) fn default_coins(trade: &str) -> u32 {
    match trade {
        "host" | "keeper" => 40,
        "cook" => 30,
        "smith" | "carpenter" => 25,
        "farmer" | "clerk" => 20,
        "warden" => 15,
        _ => 10,
    }
}

/// The tiles of one kind of furniture in a place's room, in the order the room draws them.
pub(super) fn furniture(world: &World, place: PlaceId, f: Furn) -> Vec<Pos> {
    rooms::lay(world, place).furniture.into_iter().filter(|t| t.0 == f).map(|t| t.1).collect()
}

/// A free floor tile of a place's room, by number: where goods lie that stand on no furniture.
pub(super) fn spot(world: &World, place: PlaceId, n: i32) -> Pos {
    let spots = rooms::lay(world, place).spots;
    spots[n as usize % spots.len().max(1)]
}

impl Living {
    /// Furnishes the town from the generated world. Everything spawned is logged as an
    /// import, so `reconcile` holds from the first moment.
    pub fn seed(world: &World, seed: u64) -> Living {
        // a pack's recipe that names a kind the code lacks is a mistake of the pack: stop before the first day
        if let Err(e) = Recipe::check_table() {
            panic!("the recipes of the pack cannot be run: {e}");
        }
        let n = world.people.len();
        let mut l = Living {
            things: Things::new(),
            terrain: Terrain::new(world.map.clone()),
            ledger: Ledger::new(),
            last: None,
            hunger: vec![0; n],
            job: world.people.iter().map(|p| p.work).collect(),
            ovens: Vec::new(),
            seen_rev: 0,
            start: Vec::new(),
            wage_mark: 0,
            adopted: false,
            seen: Vec::new(),
            last_report: LivingReport::default(),
            gone: Vec::new(),
        };
        for p in &world.people {
            l.ledger.open(Account::Person(p.id), default_coins(&p.trade));
            l.hunger[p.id.index()] = 10 + draw_below(seed, STREAM, p.id.0 as u64, 0, 0, 20) as u8;
        }
        for place in &world.places {
            l.furnish(world, seed, place.id, place.kind);
        }
        for p in &world.people {
            let held = match p.trade.as_str() {
                "carpenter" => vec![Kind::Saw, Kind::Hammer],
                "smith" => vec![Kind::Hammer],
                "farmer" => vec![Kind::Spade],
                _ => Vec::new(),
            };
            for k in held {
                l.put(k, At::Held(p.id), 1, Owner::Person(p.id));
            }
        }
        if let Some(who) = axe_holder(world) {
            l.put(Kind::Axe, At::Held(who), 1, Owner::Person(who));
        }
        l
    }

    pub(super) fn put(&mut self, kind: Kind, at: At, qty: u16, owner: Owner) -> Option<ThingId> {
        self.ledger.import(&mut self.things, kind, qty, at, owner).ok()
    }

    /// Seeds one piece of furniture of kind `kind` at each place of the room's `f` furniture, owned
    /// by the place, and returns the things in the order the room draws them.
    pub(super) fn stand(&mut self, world: &World, id: PlaceId, f: Furn, kind: Kind, limit: usize) -> Vec<ThingId> {
        let place = Owner::Place(id);
        furniture(world, id, f).into_iter().take(limit).filter_map(|p| self.put(kind, At::Room(id, p), 1, place)).collect()
    }

    pub(super) fn furnish(&mut self, world: &World, seed: u64, id: PlaceId, kind: PlaceKind) {
        let place = Owner::Place(id);
        match kind {
            PlaceKind::Tavern => {
                self.ovens.push(id);
                let seller = seller_of(world, &self.job, id).map_or(place, Owner::Person);
                let tables = self.stand(world, id, Furn::Table, Kind::Table, usize::MAX);
                for _ in 0..2 {
                    if let Some(&t) = tables.first() {
                        self.put(Kind::Bowl, At::On(t), 1, place);
                    }
                    if let Some(&t) = tables.get(1) {
                        self.put(Kind::Cup, At::On(t), 1, place);
                    }
                }
                let counters = self.stand(world, id, Furn::Counter, Kind::Counter, usize::MAX);
                if let Some(&c) = counters.first() {
                    self.put(Kind::Loaf, At::On(c), 8, seller);
                }
                let barrels = self.stand(world, id, Furn::Barrel, Kind::Barrel, usize::MAX);
                if let Some(&b) = barrels.first() {
                    self.put(Kind::Grain, At::In(b), 10, place);
                }
                for &b in &barrels {
                    let _ = self.things.set_open(b, false);
                }
                self.put(Kind::Wood, At::Room(id, spot(world, id, 4)), 4, place);
                // A notebook left on a table by one of the regulars.
                let regulars: Vec<PersonId> = world
                    .people
                    .iter()
                    .filter(|p| p.routine.iter().any(|s| s.place == id) || self.job[p.id.index()] == id)
                    .map(|p| p.id)
                    .collect();
                let pool = if regulars.is_empty() { world.people.iter().map(|p| p.id).collect() } else { regulars };
                if let (Some(&t), false) = (tables.first(), pool.is_empty()) {
                    let who = pool[draw_below(seed, STREAM, id.0 as u64, 1, 0, pool.len() as u32) as usize];
                    self.put(Kind::Notebook, At::On(t), 1, Owner::Person(who));
                }
            }
            PlaceKind::Workshop => {
                // The first bench of the room is the town's work table.
                if let Some(&bench) = self.stand(world, id, Furn::Bench, Kind::Table, 1).first() {
                    self.put(Kind::Saw, At::On(bench), 1, place);
                    self.put(Kind::Hammer, At::On(bench), 1, place);
                    self.put(Kind::Plank, At::On(bench), 3, place);
                }
                self.put(Kind::Wood, At::Room(id, spot(world, id, 4)), 6, place);
            }
            PlaceKind::Store => {
                let owner = worker_of(world, &self.job, id, &["keeper", "clerk"]).map_or(place, Owner::Person);
                // A shelf at every shelf of the room; the goods lie along it, one stack to a shelf.
                let shelves = self.stand(world, id, Furn::Shelf, Kind::Shelf, usize::MAX);
                let goods = [(Kind::Lamp, 1), (Kind::Lamp, 1), (Kind::Cup, 1), (Kind::Cup, 1), (Kind::Basket, 1), (Kind::Seed, 4)];
                for (&(k, n), &shelf) in goods.iter().zip(&shelves) {
                    self.put(k, At::On(shelf), n, owner);
                }
            }
            PlaceKind::Farm => {
                let at = Pos::new(rooms::lay(world, id).w - 2, 2);
                if let Some(chest) = self.put(Kind::Chest, At::Room(id, at), 1, place) {
                    // Last season's grain: the town's share of the twenty-four days to the first
                    // harvest (day 24), divided among the farms (packet 2S9: forty grain did not
                    // last fifteen days).
                    let farms = world.places.iter().filter(|p| p.kind == PlaceKind::Farm).count().max(1) as u32;
                    let grain = (world.people.len() as u32 * GRAIN_PER_PERSON * 24 / 30).div_ceil(farms);
                    self.put(Kind::Grain, At::In(chest), grain.clamp(1, u32::from(u16::MAX)) as u16, place);
                    self.put(Kind::Seed, At::In(chest), 6, place);
                }
            }
            PlaceKind::Home => {
                let residents = world.people.iter().filter(|p| p.home == id).count() as u16;
                if residents == 0 {
                    return;
                }
                self.stand(world, id, Furn::Table, Kind::Table, 1);
                // A chest by the hearth: the room draws none, but it lies on a free floor tile.
                let at = Pos::new(rooms::lay(world, id).w - 2, 2);
                if let Some(chest) = self.put(Kind::Chest, At::Room(id, at), 1, place) {
                    self.put(Kind::Loaf, At::In(chest), 3 * residents, place);
                    // The household's wares, each already used for a while.
                    if let Some(owner) = world.people.iter().find(|p| p.home == id) {
                        for (k, &kind) in super::wear::WARES.iter().enumerate() {
                            if let Some(ware) = self.put(kind, At::In(chest), 1, Owner::Person(owner.id)) {
                                self.things.wear(ware, draw_below(seed, STREAM, id.0 as u64, 2 + k as u64, 0, 60) as u8);
                            }
                        }
                    }
                }
            }
            PlaceKind::Square => {
                if let Some(&spot) = rooms::lay(world, id).spots.first() {
                    self.put(Kind::Counter, At::Room(id, spot), 1, place);
                }
            }
            _ => {}
        }
    }
}
