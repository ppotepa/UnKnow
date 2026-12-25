//! The world of solids behind a part of the picture: the ground with what is strewn on it, what stands on its tiles, the
//! buildings on their footprints. All of it stands where the map has it, taken in one order, so that two parts that meet
//! show the same thing at the same place.

use super::land::{self, tile_m};
use super::reach::{Bounds, Ground, Reach};
use super::stand::{self, Item, What};
use crate::plan::{house_of, House, Town};
use crate::worker::each;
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
/// The ground beside a changed tile changes so far, in metres; so far beside a sheet things still wear its edge.
const EDGE: f64 = 4.0;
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
    /// The town that everything here shows.
    town: Option<Arc<Town>>,
    /// The season and the make of the trees that everything here has.
    made: Option<(Season, f64)>,
    /// Everything that stands on the tiles of the map, row by row.
    standing: Vec<Standing>,
    houses: HashMap<PlaceId, Option<Arc<House>>>,
    walls: HashMap<PlaceId, Walls>,
    sheets: Vec<([i32; 2], Sheet)>,
    cells: HashMap<[i32; 2], Arc<Mesh>>,
}
impl Cache {
    /// Forgets what looks otherwise in another season, with trees of another make, or where the map has changed.
    fn turn(&mut self, town: &Arc<Town>, season: Season, detail: f64) {
        let before = self.town.replace(town.clone());
        let all = self.made != Some((season, detail));
        if !all && before.as_ref().is_some_and(|b| Arc::ptr_eq(b, town)) {
            return;
        }
        let n = town.map.size() - 1;
        let lamp = |i: &Item| matches!(i.what, What::Tile(p) if town.map.get(p) == Tile::Lamp);
        let new = stand::standing(town, [0, 0, n, n], season, 12.0, detail);
        let mut old = std::mem::take(&mut self.standing).into_iter().filter(|_| !all).peekable();
        // both lists go through the tiles in the same order: what is as it was keeps its solid
        let place = |i: &Item| [i.at[2], i.at[0]];
        for item in new {
            let mut kept = None;
            while let Some(o) = old.next_if(|o| o.item.row < item.row || o.item.row == item.row && kept.is_none()) {
                if o.item.row == item.row && place(&o.item) == place(&item) && o.item.turn == item.turn && o.item.d == item.d {
                    kept = Some(o);
                    break;
                }
            }
            self.standing.push(kept.unwrap_or_else(|| Standing { lamp: lamp(&item), item, solid: None }));
        }
        if all {
            (self.made, self.walls, self.sheets, self.cells) = (Some((season, detail)), HashMap::new(), Vec::new(), HashMap::new());
            return;
        }
        // the ground, where a tile has changed on it
        let changed: Vec<[f64; 2]> = before.iter().flat_map(|b| town.changed(b)).map(|p| land::middle(town, p)).collect();
        let on = |id: &[i32; 2], side: f64, by: f64| changed.iter().any(|p| (0..2).all(|a| p[a] >= f64::from(id[a]) * side - by && p[a] <= f64::from(id[a] + 1) * side + by));
        self.sheets.retain(|s| !on(&s.0, SHEET, EDGE + tile_m(town)));
        self.cells.retain(|id, _| !on(id, CELL, EDGE));
    }
    /// The house of a place, made once.
    fn house(&mut self, town: &Town, id: PlaceId) -> Option<Arc<House>> {
        self.houses.entry(id).or_insert_with(|| house_of(town, id).map(Arc::new)).clone()
    }
}

/// The leaf of a front door as it is taken into a world.
#[derive(Clone, Debug)]
pub struct Leaf {
    pub what: What,
    pub part: Part,
    pub house: Arc<House>,
}
impl Leaf {
    /// The leaves, so far open, and how each is taken into a world as this thing.
    pub fn solids(&self, open: f64, thing: i32) -> impl Iterator<Item = (Arc<Mesh>, Take)> + '_ {
        let set = move |at, turn| Take { at, turn, thing, part: "door".into(), ..Take::default() };
        self.house.leaves(open).into_iter().filter_map(move |(d, at, turn)| Some((solid_of(&d)?, set(at, turn))))
    }
}
/// A thing whose flame moves: its solid at each step of the flame.
#[derive(Clone)]
pub struct Flame {
    pub item: Item,
    pub steps: Vec<Arc<Mesh>>,
}
impl Flame {
    fn of(item: Item) -> Flame {
        let steps = (0..FLICKER as i32).filter_map(|n| {
            let mut d = item.d.clone();
            d.set("flicker", f64::from(n));
            solid_of(&d)
        });
        Flame { steps: steps.collect(), item }
    }
}
/// A built part of the street.
pub struct Built {
    pub world: Arc<World>,
    /// What each thing of the world is, by its number.
    pub whats: Vec<What>,
    /// The box round the solids of each of them that stand still, in metres; an empty one for none.
    pub boxes: Vec<Bounds>,
    /// What lives by itself and is drawn with the people, with the boxes it takes: flames, and the doors that have been
    /// moved.
    pub flames: Vec<(Arc<Flame>, Bounds)>,
    pub leaves: Vec<(Arc<Leaf>, Bounds)>,
}
/// What the building of a part goes by.
pub struct Ask<'a> {
    pub town: &'a Arc<Town>,
    pub things: &'a [Lying],
    /// The parts that have been moved: they are drawn with the people.
    pub moved: &'a BTreeSet<Part>,
    pub season: Season,
    /// The make of the trees of a wood.
    pub detail: f64,
    /// The hour, for the lamps.
    pub hour: f64,
    /// With the ground; it throws no shadow on those who walk on it.
    pub ground: bool,
    pub threads: usize,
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

/// Something to take into the world: a solid and how, and whether only its lamps.
type Taking = (Arc<Mesh>, Take, bool);
/// Takes all in, one after another, on so many threads.
fn taken(threads: usize, all: &[Taking]) -> World {
    let some = all.iter().map(|t| t.0.nt()).sum::<usize>() / (threads * 3) + 1;
    let (mut parts, mut from, mut sum) = (Vec::new(), 0, 0);
    for (n, t) in all.iter().enumerate() {
        sum += t.0.nt();
        if sum >= some || n + 1 == all.len() {
            parts.push(&all[from..=n]);
            (from, sum) = (n + 1, 0);
        }
    }
    let made = each(threads, &parts, |part| {
        let mut w = World::new();
        for (k, set, lamps) in *part {
            if *lamps { w.take_lamps(k, set) } else { w.take(k, set) };
        }
        w
    });
    let mut out = World::new();
    out.v.reserve(made.iter().map(|w| w.v.len()).sum());
    out.i.reserve(made.iter().map(|w| w.i.len()).sum());
    for w in made {
        out.append(w);
    }
    out
}

/// Builds the world that a part of the picture needs, as `reach` says: what is seen in it, and what stands between it and
/// its lights. What `reach` learns on the way (how high things stand there) stays in it.
pub fn build(ask: &Ask, cache: &mut Cache, reach: &mut Reach) -> Built {
    let town = ask.town;
    cache.turn(town, ask.season, ask.detail);
    let mut items = cache.items(ask, reach);
    items.extend(stand::lying(town, ask.things).into_iter().filter(|i| near(i, reach)).filter_map(|i| Some((solid_of(&i.d)?, i))).map(|(k, i)| {
        let b = bounds_of(&k, &i);
        (i, k, b)
    }));
    let houses = cache.buildings(ask, reach);
    let lamps = items.iter().flat_map(|(i, k, _)| lamps_of(k, i.at, i.turn, i.scale)).chain(houses.iter().flat_map(|(_, h, (k, _))| lamps_of(k, h.at, h.turn, 1.0)));
    let lamps: Vec<_> = lamps.collect();
    reach.learn(items.iter().map(|i| i.2).chain(houses.iter().map(|h| h.2 .1)), lamps);

    let mut all = if ask.ground { lay_ground(ask, cache, &reach.ground) } else { Vec::new() };
    let (mut whats, mut flames, mut leaves) = (Vec::new(), Vec::new(), Vec::new());
    for (item, k, b) in items.into_iter().filter(|i| reach.needs(&i.2)) {
        let thing = whats.len() as i32;
        whats.push(item.what);
        all.push((k, Take { at: item.at, turn: item.turn, scale: item.scale, thing, ground: item.flat, ..Take::default() }, item.burns));
        if item.burns && reach.shows(&b) {
            flames.push((Arc::new(Flame::of(item)), b));
        }
    }
    for (place, house, (walls, _)) in houses.into_iter().filter(|h| reach.needs(&h.2 .1)) {
        let thing = whats.len() as i32;
        whats.push(What::House(place));
        all.push((walls, Take { at: house.at, turn: house.turn, thing, ..Take::default() }, false));
        let what = What::Door { place, opening: house.door };
        let leaf = Leaf { what, part: Part::Door { place, level: 0, opening: house.door }, house };
        whats.push(what);
        if ask.moved.contains(&leaf.part) {
            let mut w = World::new();
            for (k, set) in leaf.solids(0.0, 0).chain(leaf.solids(1.0, 0)) {
                w.take(&k, &set);
            }
            leaves.push((Arc::new(leaf), Bounds { lo: w.lo, hi: w.hi }));
        } else {
            all.extend(leaf.solids(0.0, thing + 1).map(|(k, set)| (k, set, false)));
        }
    }
    let world = taken(ask.threads, &all);
    let mut boxes = vec![Bounds { lo: [f64::INFINITY; 3], hi: [f64::NEG_INFINITY; 3] }; whats.len()];
    for l in &world.lumps {
        if let Some(b) = usize::try_from(l.thing).ok().and_then(|n| boxes.get_mut(n)) {
            for a in 0..3 {
                (b.lo[a], b.hi[a]) = (b.lo[a].min(l.lo[a]), b.hi[a].max(l.hi[a]));
            }
        }
    }
    Built { world: Arc::new(world), whats, boxes, flames, leaves }
}
/// Whether a thing may have to do with a part of the picture, before its solid is known.
fn near(i: &Item, reach: &Reach) -> bool {
    reach.may([i.at[0], i.at[2]], WIDEST, TALLEST)
}
impl Cache {
    /// What stands on the tiles near a part of the picture.
    fn items(&mut self, ask: &Ask, reach: &Reach) -> Vec<(Item, Arc<Mesh>, Bounds)> {
        let mut new = HashMap::new();
        for s in self.standing.iter_mut().filter(|s| near(&s.item, reach)) {
            // whether a lamp is lit is a matter of the hour
            if let What::Tile(p) = s.item.what {
                let lit = s.lamp.then(|| stand::lamp(ask.town, p, ask.hour));
                if let Some(lit) = lit.filter(|lit| lit.burns != s.item.burns) {
                    (s.item, s.solid) = (Item { row: s.item.row, ..lit }, None);
                }
            }
            if s.solid.is_none() {
                new.insert(s.item.d.write(), s.item.d.clone());
            }
        }
        // each solid once, side by side; after this `solid_of` finds them made
        each(ask.threads, &new.into_values().collect::<Vec<_>>(), |d| drop(solid_of(d)));
        let mut out = Vec::new();
        for s in self.standing.iter_mut().filter(|s| near(&s.item, reach)) {
            if s.solid.is_none() {
                s.solid = solid_of(&s.item.d).map(|k| (k.clone(), bounds_of(&k, &s.item)));
            }
            out.extend(s.solid.as_ref().map(|(k, b)| (s.item.clone(), k.clone(), *b)));
        }
        out
    }
    /// The buildings near a part of the picture with their walls.
    fn buildings(&mut self, ask: &Ask, reach: &Reach) -> Vec<(PlaceId, Arc<House>, Walls)> {
        let t = tile_m(ask.town);
        let mut near = Vec::new();
        for p in &ask.town.places {
            let (w, h) = (f64::from(p.width) * t / 2.0, f64::from(p.height) * t / 2.0);
            if reach.may([f64::from(p.corner.x) * t + w, f64::from(p.corner.y) * t + h], w.max(h) + WIDEST, TALLEST) {
                near.extend(self.house(ask.town, p.id).map(|h| (p.id, h)));
            }
        }
        let new: Vec<_> = near.iter().filter(|h| !self.walls.contains_key(&h.0)).cloned().collect();
        let made = each(ask.threads, &new, |(id, house)| {
            let k = Arc::new(house.mesh(ask.season));
            let mut w = World::new();
            w.take(&k, &Take { at: house.at, turn: house.turn, ..Take::default() });
            (*id, (k, Bounds { lo: w.lo, hi: w.hi }))
        });
        self.walls.extend(made);
        near.into_iter().map(|(id, h)| (id, h, self.walls[&id].clone())).collect()
    }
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

/// The sheets of the ground and what is strewn on it.
fn lay_ground(ask: &Ask, cache: &mut Cache, ground: &Ground) -> Vec<Taking> {
    let on = |v: f64, side: f64| (v / side).floor() as i32;
    // the squares of this side that meet the ground, or come so near
    let net = |side: f64, by: f64| -> Vec<[i32; 2]> {
        let [x0, z0, x1, z1] = ground.span(by).map(|v| on(v, side));
        let square = |c: &[i32; 2]| [c[0], c[1], c[0] + 1, c[1] + 1].map(|v| f64::from(v) * side);
        (z0..=z1).flat_map(|j| (x0..=x1).map(move |i| [i, j])).filter(|c| ground.near(square(c), by)).collect()
    };
    let mut out: Vec<Arc<Mesh>> = net(SHEET, 0.0).into_iter().map(|id| sheet(ask, cache, id).mesh.clone()).collect();
    if cache.cells.len() > CELLS {
        cache.cells.clear();
    }
    let cells = net(CELL, BLADES);
    let many = (SHEET / CELL) as i32;
    let of = |c: &[i32; 2]| c.map(|v| v.div_euclid(many));
    let mut new: Vec<[i32; 2]> = cells.iter().filter(|c| !cache.cells.contains_key(*c)).copied().collect();
    new.sort_by_key(of);
    for cells in new.chunk_by(|a, b| of(a) == of(b)) {
        let (ground, look) = strewn_on(ask, cache, of(&cells[0]));
        let made = each(ask.threads, cells, |&[i, j]| {
            let mut k = Kit::new();
            let rect = [f64::from(i) * CELL, f64::from(j) * CELL, f64::from(i + 1) * CELL, f64::from(j + 1) * CELL];
            strew_patch(&mut k, &ground, &mut Draw::new(seed_of(ask.town, i, j)), &look.0, &look.1, rect);
            Arc::new(k.mesh)
        });
        cache.cells.extend(cells.iter().copied().zip(made));
    }
    out.extend(cells.iter().map(|c| cache.cells[c].clone()));
    out.into_iter().map(|k| (k, Take { ground: true, ..Take::default() }, false)).collect()
}
/// What the strewing on a sheet asks: its description and its look.
fn strewn_on(ask: &Ask, cache: &mut Cache, id: [i32; 2]) -> (Val, Arc<(Look, Vec<Yard>)>) {
    if sheet(ask, cache, id).look.is_none() {
        for (_, s) in &mut cache.sheets {
            s.look = None;
        }
    }
    let s = sheet(ask, cache, id);
    let look = s.look.get_or_insert_with(|| Arc::new(look_of(&s.ground, Materials::default()))).clone();
    (s.ground.clone(), look)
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
        let wide = [mid[0] - half - EDGE, mid[1] - half - EDGE, mid[0] + half + EDGE, mid[1] + half + EDGE];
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
