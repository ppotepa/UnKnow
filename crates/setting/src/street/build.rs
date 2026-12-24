//! The world of solids of a part of the map: the ground with what is strewn on it, what stands on its tiles, the
//! buildings on their footprints.

use super::land::{self, tile_m, Tiles};
use super::stand::{self, Item, What};
use crate::plan::{house_of, House, Town};
use crate::{Lying, Part, Season};
use kernel::PlaceId;
use scenery::ground::{look_of, strew_patch, Look, Materials};
use scenery::scene::{feet_of, solid_of};
use solid::{Draw, Kit, Mesh, Take, Val, World};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// The side of a square of strewn ground, in metres.
const CELL: f64 = 6.0;
/// How many such squares and how many houses are kept.
const KEPT: usize = 500;
/// How far beyond the picture things are taken in, in metres: west, north, east and south (what stands south of the
/// picture reaches up into it).
const BEYOND: [f64; 4] = [4.0, 3.0, 4.0, 9.0];

/// What has been made once and is used again.
#[derive(Default)]
pub struct Cache {
    houses: HashMap<PlaceId, Option<Arc<House>>>,
    walls: HashMap<(PlaceId, Season), Arc<Mesh>>,
    cells: HashMap<(Season, i32, i32), Arc<Mesh>>,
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

/// A built part of the street.
pub struct Built {
    pub world: Arc<World>,
    /// What each thing of the world is, by its number.
    pub whats: Vec<What>,
    /// The things whose flames move, with their numbers: they are drawn with the people.
    pub flames: Vec<(i32, Item)>,
    /// The doors that have been moved: they are drawn with the people.
    pub leaves: Vec<Leaf>,
}

/// The number a description is drawn from, for a square of ground.
fn seed_of(town: &Town, i: i32, j: i32) -> f64 {
    let z = (town.seed ^ 0x5bd1_e995).wrapping_add((i as u32 as u64) << 32 | j as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    1.0 + (z >> 40) as f64
}

/// The descriptions of the ground of a part of the map.
fn ground_of(town: &Town, floors: &[Vec<Val>; 3], middle: [f64; 2], half: f64, season: Season) -> Val {
    let mut d = Val::map();
    d.set("kind", "ground").set("seed", 1.0 + (town.seed % 97) as f64).set("season", season.name()).set("size", half).set("middle", middle);
    d.set("paths", Val::List(floors[0].clone())).set("yards", Val::List(floors[1].clone())).set("calm", Val::List(floors[2].clone()));
    scenery::plain_of("ground").with(&d)
}

/// The house of a place, made once.
pub fn house(town: &Town, cache: &mut Cache, id: PlaceId) -> Option<Arc<House>> {
    cache.houses.entry(id).or_insert_with(|| house_of(town, id).map(Arc::new)).clone()
}

/// Builds what a picture that shows the ground of `shown` (`[x0, z0, x1, z1]`, metres) needs. A door that is a key of
/// `parts` has been moved.
#[allow(clippy::too_many_arguments)]
pub fn build(town: &Town, cache: &mut Cache, things: &[Lying], parts: &BTreeMap<Part, (f64, bool)>, shown: [f64; 4], season: Season, hour: f64, detail: f64) -> Built {
    let t = tile_m(town);
    let wide = [shown[0] - BEYOND[0], shown[1] - BEYOND[1], shown[2] + BEYOND[2], shown[3] + BEYOND[3]];
    let region: Tiles = land::tiles_of(town, wide);
    let inside = |i: &Item| {
        let (x, z) = (i.at[0], i.at[2]);
        x >= wide[0] - t && x <= wide[2] + t && z >= wide[1] - t && z <= wide[3] + t
    };
    let mut items = stand::standing(town, region, season, hour, detail);
    let fixed_things = items.len();
    items.extend(stand::lying(town, things).into_iter().filter(inside));

    // nothing is strewn where something stands; loose things come and go, and the ground under them stays
    let mut floors = land::floors(town, region);
    let mut scene = Val::map();
    let still = items[..fixed_things].iter().filter(|i| !i.flat).map(|i| {
        let mut d = i.d.clone();
        d.set("at", [i.at[0], i.at[2]]).set("turn", i.turn);
        d
    });
    scene.set("things", Val::List(still.collect()));
    floors[2].extend(feet_of(&scene));

    let mid = [((shown[0] + shown[2]) / 2.0).round(), ((shown[1] + shown[3]) / 2.0).round()];
    let half = ((wide[2] - wide[0]).max(wide[3] - wide[1]) / 2.0 + CELL).ceil().min(100.0);
    let mut world = World::new();
    let ground = ground_of(town, &floors, mid, half, season);
    let mut sheet = ground.clone();
    sheet.set("strewn", 0.0);
    if let Some(k) = scenery::build(&sheet) {
        world.take(&k.mesh, &Take { ground: true, ..Take::default() });
    }
    strewn(town, cache, &ground, shown, season, &mut world);

    let mut whats = Vec::new();
    let (mut flames, mut leaves) = (Vec::new(), Vec::new());
    for item in items {
        let Some(k) = solid_of(&item.d) else {
            continue;
        };
        let thing = whats.len() as i32;
        whats.push(item.what);
        let set = Take { at: item.at, turn: item.turn, scale: item.scale, thing, ground: item.flat, ..Take::default() };
        if item.burns {
            world.take_lamps(&k, &set);
            flames.push((thing, item));
        } else {
            world.take(&k, &set);
        }
    }

    for place in &town.places {
        let (c, w, h) = (place.corner, place.width, place.height);
        if c.x > region[2] + 1 || c.y > region[3] + 1 || c.x + w < region[0] - 1 || c.y + h < region[1] - 1 {
            continue;
        }
        let Some(house) = house(town, cache, place.id) else {
            continue;
        };
        let walls = cache.walls.entry((place.id, season)).or_insert_with(|| Arc::new(house.mesh(season))).clone();
        let thing = whats.len() as i32;
        whats.push(What::House(place.id));
        world.take(&walls, &Take { at: house.at, turn: house.turn, thing, ..Take::default() });
        let thing = whats.len() as i32;
        whats.push(What::Door { place: place.id, opening: house.door });
        let part = Part::Door { place: place.id, level: 0, opening: house.door };
        let leaf = Leaf { thing, part, house };
        if parts.contains_key(&part) {
            leaves.push(leaf);
        } else {
            leaf.take(&mut world, 0.0, &Take::default());
        }
    }
    Built { world: Arc::new(world), whats, flames, leaves }
}

/// The blades, stones and flowers of the squares of ground under the picture, each square made once.
fn strewn(town: &Town, cache: &mut Cache, ground: &Val, shown: [f64; 4], season: Season, world: &mut World) {
    let cell = |v: f64| (v / CELL).floor() as i32;
    let mut look: Option<(Look, Vec<scenery::ground::Yard>)> = None;
    if cache.cells.len() > KEPT {
        cache.cells.clear();
    }
    for j in cell(shown[1] - 1.0)..=cell(shown[3] + 1.0) {
        for i in cell(shown[0] - 1.0)..=cell(shown[2] + 1.0) {
            let mesh = cache.cells.entry((season, i, j)).or_insert_with(|| {
                let (look, calm) = look.get_or_insert_with(|| look_of(ground, Materials::default()));
                let mut k = Kit::new();
                let rect = [f64::from(i) * CELL, f64::from(j) * CELL, f64::from(i + 1) * CELL, f64::from(j + 1) * CELL];
                strew_patch(&mut k, ground, &mut Draw::new(seed_of(town, i, j)), look, calm, rect);
                Arc::new(k.mesh)
            });
            world.take(mesh, &Take { ground: true, ..Take::default() });
        }
    }
}
