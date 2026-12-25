//! From the plan of the game to the plans of the solids: what is copied of the world, its measure, and a building as a
//! house (`scenery::plan::Plan`). The street and the inside both show the house that `house_of` gives, so that a window
//! seen from the street is the window in the room.

use crate::{Floor, Season, Spot};
use kernel::PlaceId;
use scenery::houses::{door_parts_with, house_with};
use scenery::plan::{house_plan, Chimney, Entry, Hearth, Plan, PlanHole, RoofPlan, Side as Face, SideStorey, Sides, Storey, Well};
use scenery::{plain_of, whole_of};
use solid::math::{fixed, RAD, V3};
use solid::{Draw, Kit, Mesh, Val};
use world::built::{Building, FixtureKind, Level, OpeningKind, Rect, Side, CELL, UNIT};
use world::{Map, Place, PlaceKind, Pos, World};

/// Between a ceiling and the floor over it, in metres, as the houses are built.
const FLOOR: f64 = 0.22;
/// A cellar from its floor to the underside of the house, in metres.
const CELLAR: f64 = 2.2;
/// A doorway in an outer wall, and the frame of a hatch round its opening, in metres.
const DOOR_HIGH: f64 = 2.02;
/// The frame of a hatch lies on the floor round its opening, so wide.
pub const HATCH_RIM: f64 = 0.09;

/// What is kept of the world: the map, the places, what is built on them and who works where.
#[derive(Clone, Debug)]
pub struct Town {
    pub seed: u64,
    /// The width of a tile in centimetres.
    pub tile_cm: i32,
    pub map: Map,
    /// Indexed by `PlaceId`.
    pub places: Vec<Place>,
    /// Sorted by place.
    pub built: Vec<Building>,
    /// Where the notice board stands, once the game has said it.
    pub board: Option<Pos>,
    /// The trades worked at the places, in the order of the people.
    pub(crate) trades: Vec<(PlaceId, String)>,
}
impl Town {
    pub fn of(world: &World) -> Town {
        let trades = world.people.iter().map(|p| (p.work, p.trade.clone())).collect();
        Town { seed: world.params.seed, tile_cm: i32::from(world.params.tile_cm), map: world.map.clone(), places: world.places.clone(), built: world.built.clone(), board: None, trades }
    }
    /// Whether the same houses stand in both, so that only tiles may differ.
    pub fn same_houses(&self, o: &Town) -> bool {
        (self.seed, self.tile_cm, self.map.size()) == (o.seed, o.tile_cm, o.map.size()) && self.places == o.places && self.built == o.built
    }
    /// The tiles that differ from those of a town with the same houses.
    pub fn changed(&self, o: &Town) -> Vec<Pos> {
        let n = self.map.size();
        let differ = |p: &Pos| self.map.get(*p) != o.map.get(*p) || (self.board == Some(*p)) != (o.board == Some(*p));
        (0..n * n).map(|i| Pos::new(i % n, i / n)).filter(differ).collect()
    }
    /// Metres to a unit of a position.
    pub fn m(&self) -> f64 {
        f64::from(self.tile_cm) / 100.0 / f64::from(UNIT)
    }
    pub fn place(&self, id: PlaceId) -> Option<&Place> {
        self.places.get(id.index())
    }
    pub fn building(&self, id: PlaceId) -> Option<&Building> {
        self.built.binary_search_by_key(&id, |b| b.place).ok().map(|i| &self.built[i])
    }
    pub fn level(&self, id: PlaceId, nr: i8) -> Option<&Level> {
        self.building(id)?.level(nr)
    }
    /// The first trade worked at a place that has a look of its own.
    pub fn trade(&self, id: PlaceId) -> Option<&str> {
        self.trades.iter().find(|(p, _)| *p == id).map(|(_, t)| t.as_str())
    }
    /// A number from 0 up to 1 that belongs to a place: the `n`-th, the same each time.
    pub fn roll(&self, id: PlaceId, n: u64) -> f64 {
        let mut z = self.seed ^ (u64::from(id.0) << 20 | n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        for (by, times) in [(30, 0xbf58_476d_1ce4_e5b9), (27, 0x94d0_49bb_1331_11eb)] {
            z = (z ^ (z >> by)).wrapping_mul(times);
        }
        (z >> 40) as f64 / (1_u64 << 24) as f64
    }
    /// World coordinates in metres of a spot.
    pub fn metres(&self, at: Spot) -> V3 {
        let up = match at.floor {
            Floor::Out => 0.0,
            Floor::In { place, level } => match (self.place(place), self.building(place)) {
                (Some(p), Some(b)) => floor_of(rich_of(self, p, b), stone(self, p, b), level),
                _ => 0.0,
            },
        };
        [f64::from(at.x) * self.m(), up, f64::from(at.y) * self.m()]
    }
    /// The position in units of a place of the world.
    pub fn units(&self, p: V3) -> (i32, i32) {
        ((p[0] / self.m()).round() as i32, (p[2] / self.m()).round() as i32)
    }
    /// A box of units in metres.
    pub fn span(&self, r: Rect) -> Span {
        let m = self.m();
        Span { x0: f64::from(r.x0) * m, x1: f64::from(r.x1) * m, z0: f64::from(r.y0) * m, z1: f64::from(r.y1) * m }
    }
}

/// A box on the floor in metres, `x` east and `z` south.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Span {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
}
impl Span {
    pub fn mid(&self) -> [f64; 2] {
        [(self.x0 + self.x1) / 2.0, (self.z0 + self.z1) / 2.0]
    }
    pub fn wide(&self) -> f64 {
        self.x1 - self.x0
    }
    pub fn deep(&self) -> f64 {
        self.z1 - self.z0
    }
    pub fn holds(&self, x: f64, z: f64) -> bool {
        x >= self.x0 && x <= self.x1 && z >= self.z0 && z <= self.z1
    }
    /// Smaller by `by` on every side.
    pub fn within(&self, by: f64) -> Span {
        Span { x0: self.x0 + by, x1: self.x1 - by, z0: self.z0 + by, z1: self.z1 - by }
    }
    /// The floor both boxes take, in square metres.
    pub fn shared(&self, o: &Span) -> f64 {
        (self.x1.min(o.x1) - self.x0.max(o.x0)).max(0.0) * (self.z1.min(o.z1) - self.z0.max(o.z0)).max(0.0)
    }
}

/// The turn in degrees of a thing whose front looks to a side of the map.
pub fn turn_of(side: Side) -> f64 {
    match side {
        Side::South => 0.0,
        Side::East => 90.0,
        Side::North => 180.0,
        Side::West => -90.0,
    }
}

/// The cellar under a house: the box between its walls, in metres of the world, and its floor and height.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cellar {
    pub inner: Span,
    pub y: f64,
    pub high: f64,
}

/// A building as a house: its description for the solids, its plan, and where it stands.
#[derive(Clone, Debug)]
pub struct House {
    pub place: PlaceId,
    /// The description the solids take their materials from.
    pub d: Val,
    /// The plan in the house's own metres: its middle at the origin, its door toward +z.
    pub plan: Plan,
    /// Its middle on the ground, and the degrees it is turned by.
    pub at: V3,
    pub turn: f64,
    pub cellar: Option<Cellar>,
    /// Which opening of level 0 is its door.
    pub door: usize,
    /// The leaf of its door hangs on the right, for who looks from outside.
    hung_right: bool,
}

impl House {
    /// The height of the floor of a level.
    pub fn floor(&self, level: i8) -> f64 {
        match usize::try_from(level) {
            Ok(n) => self.plan.storeys.get(n).map_or(0.0, |s| s.y),
            Err(_) => self.cellar.map_or(-CELLAR, |c| c.y),
        }
    }
    /// From the floor of a level to its ceiling.
    pub fn high(&self, level: i8) -> f64 {
        match usize::try_from(level) {
            Ok(n) => self.plan.storeys.get(n).map_or(0.0, |s| s.h),
            Err(_) => CELLAR,
        }
    }
    /// A place of the world in the house's own metres, `[x, z]` both.
    pub fn local(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let (s, c) = (self.turn * RAD).sin_cos();
        let (x, z) = (x - self.at[0], z - self.at[2]);
        [x * c - z * s, z * c + x * s]
    }
    /// A place in the house's own metres in the world.
    pub fn world(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let (s, c) = (self.turn * RAD).sin_cos();
        [x * c + z * s + self.at[0], z * c - x * s + self.at[2]]
    }
    /// A box of the world in the house's own metres.
    pub fn local_span(&self, s: &Span) -> Span {
        span_of(self.local([s.x0, s.z0]), self.local([s.x1, s.z1]))
    }
    /// A box in the house's own metres in the world.
    pub fn world_span(&self, s: &Span) -> Span {
        span_of(self.world([s.x0, s.z0]), self.world([s.x1, s.z1]))
    }
    /// The solid of the house as it looks in a season: walls, floors with their wells, windows, roof. Its front door is
    /// not in it (`leaves`).
    pub fn mesh(&self, season: Season) -> Mesh {
        let (mut d, mut plan) = (self.d.clone(), self.plan.clone());
        d.set("season", season.name());
        plan.season = season.name().to_string();
        let mut k = Kit::new();
        house_with(&mut k, &d, &plan, &mut Draw::new(d.n("seed")));
        k.mesh
    }
    /// The leaf of its front door, `open` from 0 to 1: a description with its place in the world and its turn.
    pub fn leaves(&self, open: f64) -> Vec<(Val, V3, f64)> {
        let place = |(v, [x, y, z], turn): (Val, V3, f64)| {
            let [wx, wz] = self.world([x, z]);
            (v, [wx, y, wz], self.turn + turn)
        };
        self.own_leaves(open).into_iter().map(place).collect()
    }
    /// The same in the house's own metres, where the front looks to +z.
    pub fn own_leaves(&self, open: f64) -> Vec<(Val, V3, f64)> {
        let place = |mut v: Val| {
            let [mut x, y, z]: V3 = v.remove("at").row();
            if self.hung_right {
                x = 2.0 * self.plan.door.x - x;
                v.set("hinge", "right");
            }
            let turn = v.n("turn");
            v.set("open", open);
            (v, [x, y, z], turn)
        };
        door_parts_with(&self.d, &self.plan).into_iter().map(place).collect()
    }
}
fn span_of(a: [f64; 2], b: [f64; 2]) -> Span {
    Span { x0: a[0].min(b[0]), x1: a[0].max(b[0]), z0: a[1].min(b[1]), z1: a[1].max(b[1]) }
}

/// How rich the people of a building are, 0 to 1: a home shows it by its furniture, other places by their kind.
fn rich_of(town: &Town, place: &Place, b: &Building) -> f64 {
    let has = |kinds: &[FixtureKind]| b.levels.iter().flat_map(|l| &l.fixtures).any(|f| kinds.contains(&f.kind));
    let (lo, hi) = match place.kind {
        PlaceKind::Home if has(&[FixtureKind::Rug]) => (52, 80),
        PlaceKind::Home if has(&[FixtureKind::Cupboard, FixtureKind::Chair]) => (36, 58),
        PlaceKind::Home => (14, 32),
        PlaceKind::Tavern => (55, 76),
        PlaceKind::Store => (48, 70),
        PlaceKind::Shrine => (50, 70),
        _ => (24, 44),
    };
    f64::from(lo + (town.roll(place.id, 1) * f64::from(hi - lo)) as i32) / 100.0
}
/// One of some words by weight, for a number from 0 to 1.
fn pick(roll: f64, all: &[(&'static str, f64)]) -> &'static str {
    let mut left = roll * all.iter().map(|a| a.1).sum::<f64>();
    all.iter().find(|a| {
        left -= a.1;
        left < 0.0
    })
    .unwrap_or(&all[0])
    .0
}
fn walls_of(town: &Town, place: &Place, rich: f64) -> &'static str {
    let roll = town.roll(place.id, 2);
    match place.kind {
        PlaceKind::Shrine => "stone",
        PlaceKind::Tavern => pick(roll, &[("timber", 7.0), ("brick", 2.0), ("stone", 2.0)]),
        PlaceKind::Store => pick(roll, &[("timber", 4.0), ("brick", 3.0), ("plaster", 3.0)]),
        PlaceKind::Home if rich > 0.5 => pick(roll, &[("timber", 5.0), ("brick", 2.0), ("stone", 2.0), ("plaster", 2.0)]),
        PlaceKind::Home if rich > 0.33 => pick(roll, &[("timber", 5.0), ("plaster", 4.0), ("stone", 2.0), ("log", 1.0)]),
        PlaceKind::Home => pick(roll, &[("log", 4.0), ("plaster", 4.0), ("timber", 2.0)]),
        _ => pick(roll, &[("plaster", 3.0), ("log", 3.0), ("stone", 3.0), ("timber", 1.0)]),
    }
}
fn stone(town: &Town, place: &Place, b: &Building) -> bool {
    walls_of(town, place, rich_of(town, place, b)) == "stone"
}
fn roof_of(town: &Town, place: &Place, rich: f64) -> &'static str {
    let roll = town.roll(place.id, 3);
    match place.kind {
        PlaceKind::Shrine => "slate",
        PlaceKind::Tavern | PlaceKind::Store => pick(roll, &[("tiles", 6.0), ("slate", 2.0), ("shingles", 2.0)]),
        _ if rich > 0.5 => pick(roll, &[("tiles", 6.0), ("slate", 3.0), ("shingles", 1.0)]),
        _ if rich > 0.33 => pick(roll, &[("tiles", 4.0), ("thatch", 3.0), ("shingles", 3.0)]),
        _ => pick(roll, &[("thatch", 6.0), ("shingles", 4.0)]),
    }
}
/// The heights a house is built to: the ground floor's over the ground, then from floor to ceiling on a storey.
fn base_of(rich: f64, stone: bool) -> f64 {
    0.18 + 0.3 * rich * if stone { 1.0 } else { 0.6 }
}
fn high_of(rich: f64, storey: usize) -> f64 {
    if storey > 0 {
        2.4 + 0.35 * rich
    } else {
        2.65 + 0.35 * rich
    }
}
/// The height of the floor of a level over the ground.
fn floor_of(rich: f64, stone: bool, level: i8) -> f64 {
    match usize::try_from(level) {
        Ok(n) => (0..n).fold(base_of(rich, stone), |y, i| y + high_of(rich, i) + FLOOR),
        Err(_) => -CELLAR,
    }
}

/// The side of the house's own frame that looks to a side of the map, for a house whose door looks to `door`.
fn face_of(side: Side, door: Side) -> Face {
    // a step from north to east to south is a step from the front to the left to the back
    match (side as usize + 4 - door as usize) % 4 {
        0 => Face::Front,
        1 => Face::Left,
        2 => Face::Back,
        _ => Face::Right,
    }
}

/// The building of a place as a house: the walls on its footprint, a storey for each level from the ground up, the door
/// and the windows where the plan has them, a well where stairs or a hatch pass through a floor. What it is built of
/// follows from the kind of place, its furniture and the seed. `None` where nothing is built.
pub fn house_of(town: &Town, id: PlaceId) -> Option<House> {
    let (place, b) = (town.place(id)?, town.building(id)?);
    let ground = b.level(0)?;
    let door = ground.openings.iter().position(|o| o.kind == OpeningKind::Door && o.out.is_some())?;
    let side = ground.openings[door].out?;
    let foot = town.span(ground.cells.in_units());
    let ([mx, mz], turn) = (foot.mid(), turn_of(side));
    let lying = matches!(side, Side::North | Side::South);
    let (w, deep) = if lying { (foot.wide(), foot.deep()) } else { (foot.deep(), foot.wide()) };

    let rich = rich_of(town, place, b);
    let (walls, roof) = (walls_of(town, place, rich), roof_of(town, place, rich));
    let gable = if w < deep * 0.9 || (w < deep * 1.2 && town.roll(id, 4) < 0.5) { "front" } else { "side" };
    let trade = match (place.kind, town.trade(id)) {
        (PlaceKind::Tavern, _) => "tavern",
        (PlaceKind::Store, _) => "store",
        (PlaceKind::Workshop, Some("smith")) => "smith",
        (PlaceKind::Workshop, Some("baker")) => "baker",
        (PlaceKind::Workshop, Some("tailor" | "weaver")) => "tailor",
        _ => "home",
    };
    let pitch = if roof == "thatch" { 47.0 } else { 40.0 } + (town.roll(id, 5) * 6.0).floor();
    let storeys = b.levels.iter().filter(|l| l.nr >= 0).count();
    let mut said = Val::map();
    said.set("kind", "house").set("seed", 1.0 + (town.roll(id, 6) * 9000.0).floor());
    said.set("wide", fixed(w, 3)).set("deep", fixed(deep, 3)).set("storeys", storeys as f64).set("wealth", (rich * 100.0).round());
    said.set("age", 15.0 + (town.roll(id, 7) * 50.0).floor()).set("pitch", pitch);
    said.set("walls", walls).set("roof", roof).set("gable", gable).set("season", "summer").set("trade", trade).set("open", 0.0);
    let d = whole_of(&said);

    // the plan of a description, then what the plan of the game says instead
    let mut plan = house_plan(&plain_of("house").with(&d));
    let wall = f64::from(CELL) * town.m();
    let mut y = base_of(rich, walls == "stone");
    plan.storeys = (0..storeys)
        .map(|i| {
            let s = Storey { y, h: high_of(rich, i) };
            y += s.h + FLOOR;
            s
        })
        .collect();
    (plan.w, plan.d, plan.wall, plan.out, plan.yard) = (w, deep, wall, 0.0, false);
    let top = y - 0.05;
    let across = if gable == "side" { deep } else { w };
    plan.roof = RoofPlan { foot: top, top: top + (pitch * RAD).tan() * across / 2.0, ..plan.roof };
    for room in &mut plan.rooms {
        (room.x0, room.x1, room.z0, room.z1) = (wall - w / 2.0, w / 2.0 - wall, wall - deep / 2.0, deep / 2.0 - wall);
        (room.y, room.h) = (plan.storeys[room.storey].y, plan.storeys[room.storey].h);
    }
    let mut house = House { place: id, d, plan, at: [mx, 0.0, mz], turn, cellar: None, door, hung_right: false };
    house.plan.sides = sides(town, &house, b, side);
    let hole = house.plan.front_door().copied()?;
    house.plan.door = Entry { x: (hole.x0 + hole.x1) / 2.0, z: deep / 2.0, wide: hole.x1 - hole.x0, high: DOOR_HIGH };
    fire(town, &mut house, ground, rich);
    if let Some(l) = b.level(-1) {
        let cells = Rect::new(l.cells.x0 + 1, l.cells.y0 + 1, l.cells.x1 - 1, l.cells.y1 - 1);
        house.cellar = Some(Cellar { inner: town.span(cells.in_units()), y: -CELLAR, high: CELLAR });
    }
    house.plan.wells = b.links.iter().filter_map(|l| well(town, &house, b, l.high)).collect();
    // the door hangs where its leaf, standing open, meets the least
    let meets = |right: bool| {
        let x = if right { hole.x1 - 0.14 } else { hole.x0 };
        let leaf = house.world_span(&Span { x0: x, x1: x + 0.14, z0: deep / 2.0 - wall - (hole.x1 - hole.x0), z1: deep / 2.0 - wall });
        ground.fixtures.iter().map(|f| leaf.shared(&town.span(f.floor))).sum::<f64>()
    };
    house.hung_right = meets(true) < meets(false);
    Some(house)
}

/// The holes of the four sides, storey by storey, from left to right for who looks at a side from outside.
fn sides(town: &Town, house: &House, b: &Building, door: Side) -> Sides {
    let (rich, mut sides) = (house.plan.rich, Sides::default());
    let high = 0.78 + 0.3 * rich;
    for (n, storey) in house.plan.storeys.iter().enumerate() {
        let level = b.level(n as i8);
        for face in Face::ALL {
            let mut holes: Vec<PlanHole> = Vec::new();
            for o in level.iter().flat_map(|l| &l.openings) {
                if o.out.is_none_or(|out| face_of(out, door) != face) {
                    continue;
                }
                let s = house.local_span(&town.span(o.cells.in_units()));
                let (x0, x1) = match face {
                    Face::Front => (s.x0, s.x1),
                    Face::Back => (-s.x1, -s.x0),
                    Face::Right => (-s.z1, -s.z0),
                    Face::Left => (s.z0, s.z1),
                };
                holes.push(if o.kind == OpeningKind::Window {
                    PlanHole { what: "window", kind: "window", x0, x1, y0: storey.y + 0.95, y1: storey.y + 0.95 + high }
                } else {
                    PlanHole { what: "door", kind: "door", x0, x1, y0: storey.y, y1: storey.y + DOOR_HIGH }
                });
            }
            holes.sort_by(|a, b| a.x0.total_cmp(&b.x0));
            sides.of_mut(face).push(SideStorey { storey: n, holes });
        }
    }
    sides
}

/// The chimney over the first fire of the ground floor; a house without one has none.
fn fire(town: &Town, house: &mut House, ground: &Level, rich: f64) {
    let hot = |k: FixtureKind| matches!(k, FixtureKind::Hearth | FixtureKind::Forge | FixtureKind::Oven);
    let Some(f) = ground.fixtures.iter().find(|f| hot(f.kind)) else {
        house.plan.chimney = Chimney { wide: 0.0, inside: false, ..house.plan.chimney };
        return;
    };
    let [x, z] = house.local(town.span(f.floor).mid());
    house.plan.chimney = Chimney { x, z, wide: 0.6 + 0.12 * rich, inside: false };
    house.plan.hearth = Hearth { x, z, turn: turn_of(f.facing) - house.turn };
}

/// The box a way down from a level leaves open in its floor, in the house's own metres.
fn well(town: &Town, house: &House, b: &Building, (nr, at): (i8, world::built::Cell)) -> Option<Well> {
    let f = way_from(b, nr, at)?.1;
    let mut s = house.local_span(&town.span(f.floor));
    if f.kind == FixtureKind::Hatch {
        s = s.within(HATCH_RIM);
    }
    Some(Well { storey: usize::try_from(nr).ok()?, x0: s.x0, x1: s.x1, z0: s.z0, z1: s.z1 })
}
/// The stairs or the hatch of a level that is stepped on or off at a cell, with its index: the nearest one.
pub(crate) fn way_from(b: &Building, nr: i8, at: world::built::Cell) -> Option<(usize, &world::built::Fixture)> {
    let (x, y) = at.middle();
    let ways = b.level(nr)?.fixtures.iter().enumerate().filter(|(_, f)| matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch));
    ways.min_by_key(|(_, f)| f.floor.apart2(x, y))
}
