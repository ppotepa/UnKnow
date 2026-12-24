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

/// Which of the spare spots of a place the wood and the goods brought in lie on, and what is just made: two spots, so
/// that one pile does not hide the other.
pub(super) const LOOSE_WOOD: usize = 4;
pub(super) const LOOSE_MADE: usize = 3;

/// The kind of thing a fixture is to the game, when it is one: what other things lie on or in. A cupboard is a shelf.
const fn thing_of(kind: FixtureKind) -> Option<Kind> {
    match kind {
        FixtureKind::Table => Some(Kind::Table),
        FixtureKind::Counter => Some(Kind::Counter),
        FixtureKind::Shelf | FixtureKind::Cupboard => Some(Kind::Shelf),
        FixtureKind::Barrel => Some(Kind::Barrel),
        FixtureKind::Chest => Some(Kind::Chest),
        _ => None,
    }
}

/// Where goods lie that stand on no furniture: the `n`th spare spot (counted round) of the place's store room, else of
/// its cellar, else of the room its work is done in. On an open place a tile of its ground, the farthest from its
/// entry first.
pub(crate) fn loose(world: &World, place: PlaceId, n: usize) -> At {
    let p = world.place(place);
    let Some(b) = world.building(place) else {
        let mut ground: Vec<Pos> = (p.corner.y..p.corner.y + p.height).flat_map(|y| (p.corner.x..p.corner.x + p.width).map(move |x| Pos::new(x, y))).collect();
        ground.retain(|&t| world.map.walkable(t) && t != p.entry && place_at(world, At::Tile(t)) == Some(place));
        ground.sort_by_key(|&t| (std::cmp::Reverse(t.steps_to(p.entry)), t.y, t.x));
        return At::Tile(ground.get(n % ground.len().max(1)).copied().unwrap_or(p.entry));
    };
    let mut rooms: Vec<(bool, u8, i8, usize)> = Vec::new();
    for l in &b.levels {
        rooms.extend(l.rooms.iter().enumerate().map(|(i, r)| (r.purpose != RoomUse::Store, l.nr.unsigned_abs(), l.nr, i)));
    }
    rooms.sort_unstable();
    let spare = rooms.into_iter().map(|(_, _, nr, i)| (nr, b.spare_cells(nr, i, i32::from(world.params.tile_cm)))).find(|(_, cells)| !cells.is_empty());
    let (level, cell) = spare.map_or((0, b.door), |(nr, cells)| (nr, cells[n % cells.len()]));
    let (x, y) = cell.middle();
    At::Floor { place, level, x, y }
}

/// What stands in a place: every thing that is furniture, by its kind, in the order of the plan.
struct Furniture(Vec<(Kind, ThingId)>);

impl Furniture {
    fn of(&self, kind: Kind) -> impl Iterator<Item = ThingId> + '_ {
        self.0.iter().filter(move |f| f.0 == kind).map(|f| f.1)
    }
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

    /// A thing at each fixture of the place's building that other things lie on or in, at the middle of the floor it
    /// takes, owned by the place, in the order of the plan.
    fn stand(&mut self, world: &World, place: PlaceId) -> Furniture {
        let mut out = Vec::new();
        for level in world.building(place).iter().flat_map(|b| &b.levels) {
            for f in &level.fixtures {
                let Some(kind) = thing_of(f.kind) else { continue };
                let at = At::Floor { place, level: level.nr, x: (f.floor.x0 + f.floor.x1) / 2, y: (f.floor.y0 + f.floor.y1) / 2 };
                out.extend(self.put(kind, at, 1, Owner::Place(place)).map(|id| (kind, id)));
            }
        }
        Furniture(out)
    }

    /// The surfaces of one kind that goods are sold from (`surfaces`).
    fn tops(&self, world: &World, place: PlaceId, kind: Kind) -> Vec<ThingId> {
        self.surfaces(world, place).into_iter().filter(|&s| self.things.get(s).is_some_and(|t| t.kind == kind)).collect()
    }

    pub(super) fn furnish(&mut self, world: &World, seed: u64, id: PlaceId, kind: PlaceKind) {
        let place = Owner::Place(id);
        let stands = self.stand(world, id);
        match kind {
            PlaceKind::Tavern => {
                self.ovens.push(id);
                let seller = seller_of(world, &self.job, id).map_or(place, Owner::Person);
                // the tables of the taproom, not the cook's
                let tables = self.tops(world, id, Kind::Table);
                for _ in 0..2 {
                    if let Some(&t) = tables.first() {
                        self.put(Kind::Bowl, At::On(t), 1, place);
                    }
                    if let Some(&t) = tables.get(1) {
                        self.put(Kind::Cup, At::On(t), 1, place);
                    }
                }
                if let Some(c) = stands.of(Kind::Counter).next() {
                    self.put(Kind::Loaf, At::On(c), 8, seller);
                }
                let barrels: Vec<ThingId> = stands.of(Kind::Barrel).collect();
                if let Some(&b) = barrels.first() {
                    self.put(Kind::Grain, At::In(b), 10, place);
                }
                for &b in &barrels {
                    let _ = self.things.set_open(b, false);
                }
                self.put(Kind::Wood, loose(world, id, LOOSE_WOOD), 4, place);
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
                // The first table is the bench; a workshop with no room for one keeps its tools on the floor.
                let bench = stands.of(Kind::Table).next().map_or(loose(world, id, LOOSE_MADE), At::On);
                self.put(Kind::Saw, bench, 1, place);
                self.put(Kind::Hammer, bench, 1, place);
                self.put(Kind::Plank, bench, 3, place);
                self.put(Kind::Wood, loose(world, id, LOOSE_WOOD), 6, place);
            }
            PlaceKind::Store => {
                let owner = worker_of(world, &self.job, id, &["keeper", "clerk"]).map_or(place, Owner::Person);
                // The goods lie on the shelves of the shop by turns, and on its counter when it has none.
                let mut shelves = self.tops(world, id, Kind::Shelf);
                if shelves.is_empty() {
                    shelves = self.tops(world, id, Kind::Counter);
                }
                let goods = [(Kind::Lamp, 1), (Kind::Lamp, 1), (Kind::Cup, 1), (Kind::Cup, 1), (Kind::Basket, 1), (Kind::Seed, 4)];
                for (&(k, n), &shelf) in goods.iter().zip(shelves.iter().cycle()) {
                    self.put(k, At::On(shelf), n, owner);
                }
            }
            PlaceKind::Farm => {
                // The chest stands in a corner of the field.
                if let Some(chest) = self.put(Kind::Chest, loose(world, id, 0), 1, place) {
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
                // The household keeps its bread and its wares in the first of its chests; one whose plan had no room
                // for any keeps a chest on the floor.
                let own = stands.of(Kind::Chest).next().or_else(|| self.put(Kind::Chest, loose(world, id, 0), 1, place));
                if let Some(chest) = own {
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
                self.put(Kind::Counter, loose(world, id, 0), 1, place);
            }
            _ => {}
        }
    }
}
