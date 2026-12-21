//! The yard props (decision 315): what each trade leaves beside its building, a bucket by each well and
//! a stump where a tree was felled. The pictures are cached by `sprites`; where they stand is worked out
//! here from the state, so the same state always gives the same list.

use std::collections::BTreeSet;

use art::things::{prop, prop_foot, Prop};
use world::items::Item;
use world::{Place, PlaceKind, Pos, Tile, World};

use super::sprites::{sprite, Placed, SpriteKey};
use crate::game::Game;

/// A prop to draw: its kind, the tile it stands on (the left one for laundry, which spans two), and its seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Spot {
    pub kind: Prop,
    pub tile: Pos,
    pub seed: u64,
}

/// The yard props in view as pictures set in the world: each one's foot in world pixels and the
/// cell with its foot pixel.
pub(crate) fn props(g: &Game) -> Vec<Placed> {
    let t = g.tile;
    plan(g)
        .into_iter()
        .map(|s| {
            let cell = sprite(SpriteKey::Other(number(s.kind), s.seed, t), move || prop(s.kind, s.seed, t));
            let (fx, fy) = prop_foot(s.kind, t);
            let (x, y) = anchor(s, t);
            Placed { x, y, cell, fx, fy }
        })
        .collect()
}

/// Where each prop stands, in a fixed order: the stumps, then the buildings in place order, then the wells.
pub(crate) fn plan(g: &Game) -> Vec<Spot> {
    let world = g.sim.world();
    let map = &world.map;
    let seed = world.params.seed;
    let steps = doorsteps(world);
    let open = |p: Pos, taken: &BTreeSet<Pos>| {
        map.contains(p) && matches!(map.get(p), Tile::Grass | Tile::Tuft | Tile::Dirt) && !steps.contains(&p) && !taken.contains(&p)
    };
    let mut out = Vec::new();
    let mut taken: BTreeSet<Pos> = BTreeSet::new();

    if let Some(living) = g.life.living() {
        for &(pos, _) in living.terrain.stumps() {
            taken.insert(pos);
            out.push(Spot { kind: Prop::Stump, tile: pos, seed: mix(seed, (pos.x as u64) << 16 | pos.y as u64) });
        }
    }

    let mut home_no = 0u64;
    for place in &world.places {
        let laundry_here = place.kind == PlaceKind::Home && (home_no + seed) % 3 == 0;
        if place.kind == PlaceKind::Home {
            home_no += 1;
        }
        if place.width <= 0 || place.height <= 0 || place.kind == PlaceKind::Square {
            continue;
        }
        let mut wants = building_props(g, world, place);
        if laundry_here {
            wants.push(Prop::Laundry);
        }
        let cands = ring(place);
        for (k, kind) in wants.into_iter().enumerate() {
            let start = place.id.0 as usize * 7 + k * 5;
            let spot = if kind == Prop::Laundry {
                pick(&cands, start, |p| open(p, &taken) && open(Pos::new(p.x + 1, p.y), &taken))
            } else {
                pick(&cands, start, |p| open(p, &taken))
            };
            let Some(tile) = spot else { continue };
            taken.insert(tile);
            if kind == Prop::Laundry {
                taken.insert(Pos::new(tile.x + 1, tile.y));
            }
            out.push(Spot { kind, tile, seed: mix(seed, (place.id.0 as u64) << 8 | k as u64) });
        }
    }

    for y in 0..map.size() {
        for x in 0..map.size() {
            let well = Pos::new(x, y);
            if map.get(well) != Tile::Well {
                continue;
            }
            let around = neighbours8(well);
            if let Some(tile) = pick(&around, 0, |p| open(p, &taken)) {
                taken.insert(tile);
                out.push(Spot { kind: Prop::Bucket, tile, seed: mix(seed, (x as u64) << 16 | y as u64 | 1 << 40) });
            }
        }
    }
    out
}

/// The props a building's people and kind ask for, in order.
fn building_props(g: &Game, world: &World, place: &Place) -> Vec<Prop> {
    let mut wants = Vec::new();
    if place.kind == PlaceKind::Tavern {
        wants.extend([Prop::Barrel, Prop::Barrel, Prop::Bench]);
    }
    if place.kind == PlaceKind::Farm {
        wants.push(Prop::Haystack);
    }
    for person in world.people.iter().filter(|p| p.work == place.id) {
        match person.trade.as_str() {
            "carpenter" => wants.push(Prop::WoodPile(wood_pile(g.soc.goods[person.id.index()].count(Item::Wood)))),
            "smith" => wants.extend([Prop::Anvil, Prop::Barrel]),
            "cook" | "keeper" | "clerk" => wants.push(Prop::HerbPots),
            "farmer" => wants.push(Prop::Haystack),
            _ => {}
        }
    }
    wants
}

/// The size of a carpenter's pile for the wood they hold: 0 to 2 units is a pile of 0, and each
/// further three units make one size more, up to 3.
fn wood_pile(held: u16) -> u8 {
    match held {
        0..=2 => 0,
        3..=5 => 1,
        6..=9 => 2,
        _ => 3,
    }
}

/// The tiles all round a building's footprint, in scan order (row by row), the footprint left out.
fn ring(place: &Place) -> Vec<Pos> {
    let (c, w, h) = (place.corner, place.width, place.height);
    let mut out = Vec::new();
    for y in c.y - 1..=c.y + h {
        for x in c.x - 1..=c.x + w {
            let inside = x >= c.x && x < c.x + w && y >= c.y && y < c.y + h;
            if !inside {
                out.push(Pos::new(x, y));
            }
        }
    }
    out
}

/// The eight tiles round a tile, in scan order.
fn neighbours8(p: Pos) -> Vec<Pos> {
    let mut out = Vec::new();
    for y in p.y - 1..=p.y + 1 {
        for x in p.x - 1..=p.x + 1 {
            if (x, y) != (p.x, p.y) {
                out.push(Pos::new(x, y));
            }
        }
    }
    out
}

/// The first candidate, counting on from `start` and wrapping, that `ok` accepts.
fn pick(cands: &[Pos], start: usize, ok: impl Fn(Pos) -> bool) -> Option<Pos> {
    let n = cands.len();
    (0..n).map(|i| cands[(start + i) % n]).find(|&p| ok(p))
}

/// The doors, the entries of the places and the tiles beside them: no yard prop stands there.
fn doorsteps(world: &World) -> BTreeSet<Pos> {
    let map = &world.map;
    let mut doors: Vec<Pos> = world.places.iter().map(|p| p.entry).collect();
    for y in 0..map.size() {
        for x in 0..map.size() {
            let p = Pos::new(x, y);
            if map.get(p) == Tile::Door {
                doors.push(p);
            }
        }
    }
    let mut out = BTreeSet::new();
    for d in doors {
        out.insert(d);
        for n in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            out.insert(Pos::new(d.x + n.0, d.y + n.1));
        }
    }
    out
}

/// Where a prop's picture stands: the foot of its tile, three quarters down; laundry is set on the
/// line between its two tiles.
fn anchor(s: Spot, t: i32) -> (i32, i32) {
    let y = s.tile.y * t + t * 3 / 4;
    if s.kind == Prop::Laundry {
        ((s.tile.x + 1) * t, y)
    } else {
        (s.tile.x * t + t / 2, y)
    }
}

/// The number that names a prop's picture in the cache.
fn number(kind: Prop) -> u16 {
    match kind {
        Prop::WoodPile(n) => 1000 + n as u16,
        Prop::Anvil => 1010,
        Prop::Barrel => 1011,
        Prop::Bench => 1012,
        Prop::HerbPots => 1013,
        Prop::Haystack => 1014,
        Prop::Laundry => 1015,
        Prop::Bucket => 1016,
        Prop::Stump => 1017,
    }
}

/// A seed for one prop, from the world's seed and a number of the prop.
fn mix(seed: u64, n: u64) -> u64 {
    (seed ^ n.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ (n >> 5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use world::terrain::{Edit, MATURE};
    use world::Params;

    fn game(seed: u64) -> Game {
        let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 32);
        g.life.set_living(&g.sim);
        g
    }

    /// Fells the first mature tree of the living terrain and gives the sim the new terrain.
    fn fell_one(g: &mut Game) {
        let Some(living) = g.life.living_mut() else { return };
        let Some(pos) = living.terrain.trees().iter().find(|t| t.size == MATURE).map(|t| t.pos) else { return };
        living.terrain.apply(Edit::Fell(pos), 3).unwrap();
        let terrain = living.terrain.clone();
        g.sim.set_terrain(&terrain);
    }

    fn pictures(g: &Game) -> Vec<(i32, i32, i32, i32, art::Cell)> {
        props(g).into_iter().map(|p| (p.x, p.y, p.fx, p.fy, (*p.cell).clone())).collect()
    }

    #[test]
    fn props_are_a_pure_function_of_the_state() {
        let mut g = game(1);
        fell_one(&mut g);
        let a = plan(&g);
        assert!(!a.is_empty(), "a town has yard props");
        assert!(a.iter().any(|s| s.kind == Prop::Stump), "the felled tree leaves a stump");
        assert_eq!(plan(&g), a);
        assert_eq!(pictures(&g), pictures(&g));
        let mut again = game(1);
        fell_one(&mut again);
        assert_eq!(plan(&again), a);
        assert_eq!(pictures(&again), pictures(&g));
    }

    #[test]
    fn no_prop_stands_on_a_path_or_a_doorstep() {
        for seed in [1, 2, 3] {
            let mut g = game(seed);
            fell_one(&mut g);
            let world = g.sim.world();
            let steps = doorsteps(world);
            for s in plan(&g) {
                let tiles = if s.kind == Prop::Laundry { vec![s.tile, Pos::new(s.tile.x + 1, s.tile.y)] } else { vec![s.tile] };
                for t in tiles {
                    assert_ne!(world.map.get(t), Tile::Path, "{:?} on a path at {t:?}, seed {seed}", s.kind);
                    if s.kind != Prop::Stump {
                        assert!(!steps.contains(&t), "{:?} on a doorstep at {t:?}, seed {seed}", s.kind);
                    }
                }
            }
        }
    }
}
