//! The world of solids behind a part of the picture: the ground with what is strewn on it, what stands on its tiles, the
//! buildings on their footprints. All of it stands where the map has it, taken in one order, so that two parts that meet
//! show the same thing at the same place.

use super::land::{self, tile_m};
use super::reach::{Bounds, Reach};
use super::stand::{self, Item, What};
use crate::plan::{house_of, House, Town};
use crate::{Lying, Part, Season};
use kernel::PlaceId;
use scenery::ground::{look_of, strew_patch, Look, Materials, Yard};
use scenery::scene::{feet_of, solid_of, FLICKER};
use solid::{Draw, Kit, Mesh, Take, Val, World};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use world::Tile;

/// The side of a square of strewn ground, in metres.
const CELL: f64 = 6.0;
/// The side of a sheet of the ground, in metres: whole squares, and no wider than what `scenery` works out ahead.
const SHEET: f64 = 54.0;
/// How many such squares and sheets are kept.
const CELLS: usize = 500;
const SHEETS: usize = 6;
/// Blades of grass reach and throw their shadows so far, in metres.
const BLADES: f64 = 2.0;
/// Nothing in a town is higher, in metres.
const TALLEST: f64 = 16.0;
/// A solid reaches no farther from its place, in metres.
const WIDEST: f64 = 6.0;

/// A thing of the map with its solid, once it was asked for.
struct Standing {
    item: Item,
    /// Its solid and the box round it in the world.
    solid: Option<(Arc<Mesh>, Bounds)>,
    lamp: bool,
}
/// The ground of a sheet as `scenery` describes it, and its squares.
struct Sheet {
    mesh: Arc<Mesh>,
    ground: Val,
    /// What the strewing asks; let go when others are asked for.
    look: Option<Arc<(Look, Vec<Yard>)>>,
}
/// The walls of a building and the box round them in the world.
type Walls = (Arc<Mesh>, Bounds);

/// What has been made once and is used again.
#[derive(Default)]
pub struct Cache {
    season: Option<Season>,
    /// Everything that stands on the tiles of the map, row by row.
    standing: Vec<Standing>,
    houses: HashMap<PlaceId, Option<Arc<House>>>,
    walls: HashMap<PlaceId, Walls>,
    sheets: Vec<([i32; 2], Sheet)>,
    cells: HashMap<[i32; 2], Arc<Mesh>>,
}
impl Cache {
    /// Forgets what looks otherwise in another season.
    fn turn(&mut self, town: &Town, season: Season) {
        if self.season == Some(season) {
            return;
        }
        let n = town.map.size() - 1;
        let lamp = |i: &Item| matches!(i.what, What::Tile(p) if town.map.get(p) == Tile::Lamp);
        self.standing = stand::standing(town, [0, 0, n, n], season, 12.0).into_iter().map(|item| Standing { lamp: lamp(&item), item, solid: None }).collect();
        (self.season, self.walls, self.sheets, self.cells) = (Some(season), HashMap::new(), Vec::new(), HashMap::new());
    }
    /// The house of a place, made once.
    fn house(&mut self, town: &Town, id: PlaceId) -> Option<Arc<House>> {
        self.houses.entry(id).or_insert_with(|| house_of(town, id).map(Arc::new)).clone()
    }
}

/// The leaf of a front door as it is taken into a world.
#[derive(Clone, Debug)]
pub struct Leaf {
    pub thing: i32,
    pub part: Part,
    pub house: Arc<House>,
}
impl Leaf {
    /// Takes the leaves into a world, so far open.
    pub fn take(&self, into: &mut World, open: f64, set: &Take) {
        for (d, at, turn) in self.house.leaves(open) {
            if let Some(k) = solid_of(&d) {
                into.take(&k, &Take { at, turn, thing: self.thing, part: "door".into(), ..set.clone() });
            }
        }
    }
}
/// A thing whose flame moves: its solid at each step of the flame.
#[derive(Clone)]
pub struct Flame {
    pub thing: i32,
    pub item: Item,
    pub steps: Vec<Arc<Mesh>>,
}
impl Flame {
    fn of(thing: i32, item: Item) -> Flame {
        let steps = (0..FLICKER as i32).filter_map(|n| {
            let mut d = item.d.clone();
            d.set("flicker", f64::from(n));
            solid_of(&d)
        });
        Flame { thing, steps: steps.collect(), item }
    }
}
/// What lives by itself in a part of the street and is drawn with the people.
#[derive(Default)]
pub struct Lively {
    /// What each thing of the world is, by its number.
    pub whats: Vec<What>,
    pub flames: Vec<Flame>,
    /// The doors that have been moved.
    pub leaves: Vec<Leaf>,
    /// Both of them with the boxes they take.
    pub live: Vec<(What, Bounds)>,
}

/// A built part of the street.
pub struct Built {
    pub world: Arc<World>,
    pub lively: Arc<Lively>,
}
/// What the building of a part goes by.
pub struct Ask<'a> {
    pub town: &'a Town,
    pub things: &'a [Lying],
    /// The parts that have been moved: they are drawn with the people.
    pub moved: &'a BTreeSet<Part>,
    pub season: Season,
    /// The hour, for the lamps.
    pub hour: f64,
}

/// The number a description is drawn from, for a square of ground.
fn seed_of(town: &Town, i: i32, j: i32) -> f64 {
    let z = (town.seed ^ 0x5bd1_e995).wrapping_add((i as u32 as u64) << 32 | j as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    1.0 + (z >> 40) as f64
}
/// The box round a solid where it stands.
fn bounds_of(k: &Mesh, i: &Item) -> Bounds {
    let mut w = World::new();
    w.take(k, &Take { at: i.at, turn: i.turn, scale: i.scale, ..Take::default() });
    if w.bare() {
        Bounds { lo: i.at, hi: i.at }
    } else {
        Bounds { lo: w.lo, hi: w.hi }
    }
}

/// Builds the world that a part of the picture needs, as `reach` says: what is seen in it, and what stands between it and
/// its lights. What `reach` learns on the way (how high things stand there) stays in it.
pub fn build(ask: &Ask, cache: &mut Cache, reach: &mut Reach) -> Built {
    let town = ask.town;
    cache.turn(town, ask.season);
    let ground = reach.ground;
    let mut items = Vec::new();
    let near = |at: [f64; 3], reach: &Reach| reach.may([at[0], at[2]], WIDEST, TALLEST);
    for s in cache.standing.iter_mut().filter(|s| near(s.item.at, reach)) {
        // whether a lamp is lit is a matter of the hour
        let lit = match s.item.what {
            What::Tile(p) if s.lamp => Some(stand::lamp(town, p, ask.hour)),
            _ => None,
        };
        if let Some(lit) = lit.filter(|lit| lit.burns != s.item.burns) {
            (s.item, s.solid) = (lit, None);
        }
        if s.solid.is_none() {
            s.solid = solid_of(&s.item.d).map(|k| (k.clone(), bounds_of(&k, &s.item)));
        }
        if let Some((k, b)) = &s.solid {
            items.push((s.item.clone(), k.clone(), *b));
        }
    }
    for item in stand::lying(town, ask.things).into_iter().filter(|i| near(i.at, reach)) {
        if let Some(k) = solid_of(&item.d) {
            let b = bounds_of(&k, &item);
            items.push((item, k, b));
        }
    }
    let mut houses = Vec::new();
    for place in &town.places {
        let t = tile_m(town);
        let (w, h) = (f64::from(place.width) * t / 2.0, f64::from(place.height) * t / 2.0);
        if !reach.may([f64::from(place.corner.x) * t + w, f64::from(place.corner.y) * t + h], w.max(h) + WIDEST, TALLEST) {
            continue;
        }
        let Some(house) = cache.house(town, place.id) else { continue };
        let (walls, b) = cache
            .walls
            .entry(place.id)
            .or_insert_with(|| {
                let k = Arc::new(house.mesh(ask.season));
                let mut w = World::new();
                w.take(&k, &Take { at: house.at, turn: house.turn, ..Take::default() });
                (k, Bounds { lo: w.lo, hi: w.hi })
            })
            .clone();
        houses.push((place.id, house, walls, b));
    }
    let lamps = items.iter().flat_map(|(i, k, _)| lamps_of(k, i.at, i.turn, i.scale)).chain(houses.iter().flat_map(|(_, h, k, _)| lamps_of(k, h.at, h.turn, 1.0)));
    let lamps: Vec<_> = lamps.collect();
    reach.learn(items.iter().map(|i| i.2).chain(houses.iter().map(|h| h.3)), lamps);

    let mut world = World::new();
    lay_ground(ask, cache, ground, &mut world);
    let mut out = Lively::default();
    for (item, k, b) in items {
        if !reach.needs(&b) {
            continue;
        }
        let thing = out.whats.len() as i32;
        out.whats.push(item.what);
        let set = Take { at: item.at, turn: item.turn, scale: item.scale, thing, ground: item.flat, ..Take::default() };
        if item.burns {
            world.take_lamps(&k, &set);
            if reach.shows(&b) {
                out.live.push((item.what, b));
                out.flames.push(Flame::of(thing, item));
            }
        } else {
            world.take(&k, &set);
        }
    }
    for (place, house, walls, b) in houses {
        if !reach.needs(&b) {
            continue;
        }
        let thing = out.whats.len() as i32;
        out.whats.push(What::House(place));
        world.take(&walls, &Take { at: house.at, turn: house.turn, thing, ..Take::default() });
        let thing = out.whats.len() as i32;
        out.whats.push(What::Door { place, opening: house.door });
        let part = Part::Door { place, level: 0, opening: house.door };
        let leaf = Leaf { thing, part, house };
        if ask.moved.contains(&part) {
            let mut w = World::new();
            for open in [0.0, 1.0] {
                leaf.take(&mut w, open, &Take::default());
            }
            out.live.push((What::Door { place, opening: leaf.house.door }, Bounds { lo: w.lo, hi: w.hi }));
            out.leaves.push(leaf);
        } else {
            leaf.take(&mut world, 0.0, &Take::default());
        }
    }
    Built { world: Arc::new(world), lively: Arc::new(out) }
}
/// The lamps of a solid where it stands.
fn lamps_of(k: &Mesh, at: [f64; 3], turn: f64, scale: f64) -> Vec<solid::Lamp> {
    if k.lamps.is_empty() {
        return Vec::new();
    }
    let mut w = World::new();
    w.take_lamps(k, &Take { at, turn, scale, ..Take::default() });
    w.lamps
}

/// Lays the sheets of the ground and what is strewn on it.
fn lay_ground(ask: &Ask, cache: &mut Cache, [x0, z0, x1, z1]: [f64; 4], world: &mut World) {
    let on = |v: f64, side: f64| (v / side).floor() as i32;
    let ground = Take { ground: true, ..Take::default() };
    for j in on(z0, SHEET)..=on(z1, SHEET) {
        for i in on(x0, SHEET)..=on(x1, SHEET) {
            world.take(&sheet(ask, cache, [i, j]).mesh, &ground);
        }
    }
    if cache.cells.len() > CELLS {
        cache.cells.clear();
    }
    for j in on(z0 - BLADES, CELL)..=on(z1 + BLADES, CELL) {
        for i in on(x0 - BLADES, CELL)..=on(x1 + BLADES, CELL) {
            if !cache.cells.contains_key(&[i, j]) {
                let k = strewn(ask, cache, [i, j]);
                cache.cells.insert([i, j], k);
            }
            world.take(&cache.cells[&[i, j]], &ground);
        }
    }
}
/// The sheet of the ground with a number.
fn sheet<'a>(ask: &Ask, cache: &'a mut Cache, id: [i32; 2]) -> &'a mut Sheet {
    if let Some(n) = cache.sheets.iter().position(|(i, _)| *i == id) {
        let found = cache.sheets.remove(n);
        cache.sheets.push(found);
    } else {
        let mid = id.map(|n| (f64::from(n) + 0.5) * SHEET);
        let half = SHEET / 2.0;
        // things beside the sheet still wear its edge
        let wide = [mid[0] - half - 4.0, mid[1] - half - 4.0, mid[0] + half + 4.0, mid[1] + half + 4.0];
        let mut floors = land::floors(ask.town, land::tiles_of(ask.town, wide));
        // nothing is strewn where something stands; loose things come and go, and the ground under them stays
        let by = |at: [f64; 3]| at[0] >= wide[0] && at[0] <= wide[2] && at[2] >= wide[1] && at[2] <= wide[3];
        let still = cache.standing.iter().map(|s| &s.item).filter(|i| !i.flat && by(i.at)).map(|i| {
            let mut d = i.d.clone();
            d.set("at", [i.at[0], i.at[2]]).set("turn", i.turn);
            d
        });
        let mut scene = Val::map();
        scene.set("things", Val::List(still.collect()));
        floors[2].extend(feet_of(&scene));
        let mut d = Val::map();
        d.set("kind", "ground").set("seed", 1.0 + (ask.town.seed % 97) as f64).set("season", ask.season.name()).set("size", half).set("middle", mid);
        let [paths, yards, calm] = floors;
        d.set("paths", Val::List(paths)).set("yards", Val::List(yards)).set("calm", Val::List(calm));
        let ground = scenery::plain_of("ground").with(&d);
        let mut bare = ground.clone();
        bare.set("strewn", 0.0);
        let mesh = Arc::new(scenery::build(&bare).map_or_else(Mesh::default, |k| k.mesh));
        if cache.sheets.len() >= SHEETS {
            cache.sheets.remove(0);
        }
        cache.sheets.push((id, Sheet { mesh, ground, look: None }));
    }
    &mut cache.sheets.last_mut().expect("a sheet was just put there").1
}
/// The blades, stones and flowers of a square of ground.
fn strewn(ask: &Ask, cache: &mut Cache, [i, j]: [i32; 2]) -> Arc<Mesh> {
    let many = (SHEET / CELL) as i32;
    let id = [i.div_euclid(many), j.div_euclid(many)];
    let look = match &sheet(ask, cache, id).look {
        Some(look) => look.clone(),
        None => {
            for (_, s) in &mut cache.sheets {
                s.look = None;
            }
            let s = sheet(ask, cache, id);
            let look = Arc::new(look_of(&s.ground, Materials::default()));
            s.look = Some(look.clone());
            look
        }
    };
    let mut k = Kit::new();
    let rect = [f64::from(i) * CELL, f64::from(j) * CELL, f64::from(i + 1) * CELL, f64::from(j + 1) * CELL];
    let ground = sheet(ask, cache, id).ground.clone();
    strew_patch(&mut k, &ground, &mut Draw::new(seed_of(ask.town, i, j)), &look.0, &look.1, rect);
    Arc::new(k.mesh)
}
