//! What stands on the tiles of the map, and what lies on them: each as a description of a solid, its place and what it
//! is for the game. A tile's look follows from the tile and the world's seed alone.

use super::land::{middle, tile_m, Tiles};
use crate::plan::Town;
use crate::{Floor, Lies, Lying, Season};
use scenery::extra::shown_as;
use solid::Val;
use world::joint::{is_fence_line, mask_at, EAST, NORTH, SOUTH, WEST};
use world::lamps::{lamp_kind, lamp_lit, LampKind};
use world::things::Kind;
use world::{PlaceKind, Pos, Tile};

/// What a solid of the street is for the game.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    /// It stands on a tile of the map.
    Tile(Pos),
    /// A loose thing.
    Thing(u32),
    /// The house of a place.
    House(kernel::PlaceId),
    /// The leaf of a front door.
    Door { place: kernel::PlaceId, opening: usize },
}

/// A solid to take into the world.
#[derive(Clone, Debug)]
pub struct Item {
    pub d: Val,
    pub at: [f64; 3],
    pub turn: f64,
    pub scale: f64,
    pub what: What,
    /// The tile where it was found, counted row by row: a run of fence at its first one.
    pub row: i32,
    /// It is walked over: water, crops, flowers.
    pub flat: bool,
    /// Its flame moves.
    pub burns: bool,
}

/// A number from 0 up to 1 of a tile: the `n`-th, the same each time.
fn roll(town: &Town, p: Pos, n: u64) -> f64 {
    let mut z = town.seed ^ ((p.x as u32 as u64) << 40 | (p.y as u32 as u64) << 16 | n).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for (by, times) in [(30, 0xbf58_476d_1ce4_e5b9), (27, 0x94d0_49bb_1331_11eb)] {
        z = (z ^ (z >> by)).wrapping_mul(times);
    }
    (z >> 40) as f64 / (1_u64 << 24) as f64
}
/// One of `n`, by a tile.
fn of(town: &Town, p: Pos, k: u64, n: u32) -> u32 {
    (roll(town, p, k) * f64::from(n)) as u32
}

/// The solid that the table names for a thing of the game, with its settings.
fn named(what: &str) -> Val {
    dressed(shown_as(what).unwrap_or(("crate", Val::map())))
}

/// The description of a solid of a kind with its settings.
fn dressed((kind, mut d): (&'static str, Val)) -> Val {
    d.set("kind", kind).set("seed", 1.0);
    d
}

/// The make of the trees of a wood when the game says nothing: a fifth of the triangles (`scenery`'s `detail`).
pub const WOOD_DETAIL: f64 = 0.3;

/// The light of a lamp reaches no farther, in metres.
const LIGHT: f64 = 7.5;

/// Whether a tree stands in a wood: with it, three or more trees within two tiles.
fn wooded(town: &Town, p: Pos) -> bool {
    let tree = |dx: i32, dy: i32| {
        let q = Pos::new(p.x + dx, p.y + dy);
        town.map.contains(q) && town.map.get(q) == Tile::Tree
    };
    (-2..=2).flat_map(|dx| (-2..=2).map(move |dy| (dx, dy))).filter(|&(dx, dy)| tree(dx, dy)).count() >= 3
}

/// A tree: a few of each kind, turned every way, so that a forest is made of a handful of solids. Where someone can
/// walk beside it, it is an oak, whose crown begins over their head; the kinds whose boughs hang low stand deeper in
/// the wood. In a wood it is of the make `detail`, alone it is the full one.
fn tree(town: &Town, p: Pos, season: Season, detail: f64) -> (Val, f64) {
    const EDGE: [(&str, f64); 5] = [("oak", 5.0), ("oak", 6.0), ("oak", 6.5), ("oak", 7.0), ("oak", 5.5)];
    const DEEP: [(&str, f64); 5] = [("pine", 5.5), ("birch", 6.0), ("pine", 6.5), ("apple", 5.0), ("birch", 5.0)];
    let beside = (-1..=1).any(|dx| (-1..=1).any(|dy| town.map.walkable(Pos::new(p.x + dx, p.y + dy))));
    let (sort, tall) = if beside { EDGE } else { DEEP }[of(town, p, 1, 5) as usize];
    let mut d = named("Tile::Tree");
    d.set("sort", sort).set("tall", tall).set("seed", f64::from(1 + of(town, p, 2, 4)));
    d.set("season", season.name()).set("leaves", 45.0).set("spread", 40.0).set("lean", 10.0);
    if detail < 1.0 && wooded(town, p) {
        d.set("detail", detail);
    }
    (d, f64::from(of(town, p, 3, 24)) * 15.0)
}

/// The ways water goes on from a tile, as the kind `water` names them. Beyond the edge the water goes on.
fn join(town: &Town, p: Pos) -> &'static str {
    const JOINS: [&str; 16] = ["none", "n", "e", "ne", "s", "ns", "es", "nes", "w", "nw", "ew", "new", "sw", "nsw", "esw", "nesw"];
    let wet = |dx: i32, dy: i32| {
        let q = Pos::new(p.x + dx, p.y + dy);
        !town.map.contains(q) || matches!(town.map.get(q), Tile::Water | Tile::Bridge)
    };
    JOINS[usize::from(world::joint::mask(wet))]
}

/// How a field stands in a season.
fn stage(town: &Town, p: Pos, season: Season) -> &'static str {
    // one field is at one stage: by the place it belongs to
    let farm = town.places.iter().find(|f| f.kind == PlaceKind::Farm && p.x >= f.corner.x && p.y >= f.corner.y && p.x < f.corner.x + f.width && p.y < f.corner.y + f.height);
    let early = farm.is_some_and(|f| town.roll(f.id, 9) < 0.5);
    match season {
        Season::Spring if early => "ploughed",
        Season::Spring => "growing",
        Season::Summer if early => "growing",
        Season::Summer => "ripe",
        Season::Autumn => "stubble",
        Season::Winter => "ploughed",
    }
}

/// Whether the run of a fence goes north and south through a tile.
fn upright(town: &Town, p: Pos) -> bool {
    let m = mask_at(&town.map, p, is_fence_line);
    m & (NORTH | SOUTH) != 0 && m & (EAST | WEST) == 0
}

/// The pieces of the fence that begin at this tile: one solid for a whole straight run, cut where it is longer than the
/// kind goes. A run reaches half a tile further where a gate follows it.
fn fences(town: &Town, p: Pos, out: &mut Vec<Item>) {
    let t = tile_m(town);
    let fence = |q: Pos| town.map.contains(q) && town.map.get(q) == Tile::Fence;
    let gate = |q: Pos| town.map.contains(q) && matches!(town.map.get(q), Tile::Gate | Tile::GateOpen);
    let mut in_a_run = false;
    for (dx, dy, turn) in [(1, 0, 0.0), (0, 1, 90.0)] {
        let at = |n: i32| Pos::new(p.x + dx * n, p.y + dy * n);
        in_a_run |= fence(at(1)) || fence(at(-1)) || gate(at(1)) || gate(at(-1));
        if fence(at(-1)) {
            continue;
        }
        let mut n = 1;
        while fence(at(n)) {
            n += 1;
        }
        let head = if gate(at(-1)) { 0.5 } else { 0.0 };
        let tail = if gate(at(n)) { 0.5 } else { 0.0 };
        let long = (f64::from(n - 1) + head + tail) * t;
        if long <= 0.0 {
            continue;
        }
        let pieces = (long / 6.0).ceil();
        for i in 0..pieces as i32 {
            let along = -head * t + (f64::from(i) + 0.5) * long / pieces;
            let [x, z] = middle(town, p);
            let tile = at((along / t).round().max(0.0) as i32);
            out.push(fence_item(town, p, long / pieces, [x + f64::from(dx) * along, 0.0, z + f64::from(dy) * along], turn, tile));
        }
    }
    if !in_a_run {
        let [x, z] = middle(town, p);
        out.push(fence_item(town, p, t, [x, 0.0, z], 0.0, p));
    }
}
fn fence_item(town: &Town, from: Pos, long: f64, at: [f64; 3], turn: f64, tile: Pos) -> Item {
    let mut d = named("Tile::Fence");
    d.set("long", long).set("tall", 0.9).set("sort", if roll(town, from, 4) < 0.5 { "rails" } else { "pales" });
    d.set("seed", f64::from(1 + of(town, from, 5, 6)));
    Item { d, at, turn, scale: 1.0, what: What::Tile(tile), row: 0, flat: false, burns: false }
}

/// The side of a tile that looks to a neighbour of which `is` holds: the step there and the turn that faces back.
fn beside(town: &Town, p: Pos, is: impl Fn(Tile) -> bool) -> Option<(i32, i32, f64)> {
    [(0, -1, 0.0), (-1, 0, 90.0), (1, 0, -90.0), (0, 1, 180.0)].into_iter().find(|(dx, dy, _)| is(town.map.get(Pos::new(p.x + dx, p.y + dy))))
}

/// A lamp of the map, lit by the hour.
pub fn lamp(town: &Town, p: Pos, hour: f64) -> Item {
    let t = tile_m(town);
    let kind = lamp_kind(&town.map, &town.places, p);
    let [mut x, mut z] = middle(town, p);
    let mut turn = 0.0;
    let wall = beside(town, p, |n| matches!(n, Tile::Wall | Tile::Roof));
    let mut d = match (kind, wall) {
        (LampKind::Brazier, _) => named("LampKind::Brazier"),
        // a wall lantern hangs on the wall beside its tile; with no wall there it stands on a post
        (LampKind::Lantern, Some((dx, dy, face))) => {
            (x, z, turn) = (x + f64::from(dx) * t / 2.0, z + f64::from(dy) * t / 2.0, face);
            named("LampKind::Lantern")
        }
        _ => {
            // the arm reaches toward the way
            if let Some((dx, dy, _)) = beside(town, p, |n| n == Tile::Path) {
                turn = match (dx, dy) {
                    (1, _) => 0.0,
                    (-1, _) => 180.0,
                    (_, -1) => 90.0,
                    _ => -90.0,
                };
            }
            named("LampKind::Post")
        }
    };
    let minute = (hour.rem_euclid(24.0) * 60.0) as u32;
    let lit = lamp_lit(kind, minute, true);
    d.set("lit", if lit { "yes" } else { "no" }).set("seed", f64::from(1 + of(town, p, 6, 2)));
    Item { d, at: [x, 0.0, z], turn, scale: 1.0, what: What::Tile(p), row: 0, flat: false, burns: lit }
}

/// The notice board, its face to the south.
fn board(town: &Town, p: Pos) -> Item {
    let [x, z] = middle(town, p);
    let mut d = Val::map();
    d.set("kind", "noticeBoard").set("seed", f64::from(1 + of(town, p, 17, 6)));
    // it stands at the back of its tile, so that there is room before it
    Item { d, at: [x, 0.0, z - 0.2 * tile_m(town)], turn: 0.0, scale: 1.0, what: What::Tile(p), row: 0, flat: false, burns: false }
}

/// Where the picture of the street changes when these tiles do: places of the ground, with how wide and how high what
/// changes there may be, in metres, and whether what changes there stands up: what throws shadows on those who walk, and
/// lamps. The ground and what is walked over do not.
pub fn changes(old: &Town, new: &Town, tiles: &[Pos], season: Season, detail: f64) -> Vec<([f64; 2], [f64; 2], bool)> {
    let last = new.map.size() - 1;
    let mut starts: Vec<Tiles> = Vec::new();
    for p in tiles {
        // what stands beside goes by its neighbours: whether a tree stands in a wood, how water joins
        starts.push([p.x - 2, p.y - 2, p.x + 2, p.y + 2]);
        // and a run of fence is one solid, found at its first tile
        for (town, (dx, dy)) in [old, new].into_iter().flat_map(|t| [(t, (1, 0)), (t, (0, 1))]) {
            let mut q = Pos::new(p.x - dx, p.y - dy);
            while town.map.contains(q) && town.map.get(q) == Tile::Fence {
                q = Pos::new(q.x - dx, q.y - dy);
            }
            starts.push([q.x, q.y, q.x + dx, q.y + dy]);
        }
    }
    let mut out: Vec<_> = tiles.iter().map(|p| (middle(new, *p), [0.75 * tile_m(new), 0.4], false)).collect();
    for [x0, y0, x1, y1] in starts {
        let on = [x0.max(0), y0.max(0), x1.min(last), y1.min(last)];
        let [a, b] = [old, new].map(|t| standing(t, on, season, 12.0, detail));
        let same = |i: &Item, o: &Item| i.at == o.at && i.turn == o.turn && i.scale == o.scale && i.d == o.d;
        let gone = a.iter().filter(|i| !b.iter().any(|o| same(i, o)));
        for i in gone.chain(b.iter().filter(|i| !a.iter().any(|o| same(i, o)))) {
            let size = match i.d.s("kind") {
                "tree" => [4.5, i.d.n("tall") + 1.5],
                "fence" => [i.d.n("long") / 2.0 + 0.3, 1.3],
                _ if matches!(i.what, What::Tile(p) if [old, new].iter().any(|t| t.map.get(p) == Tile::Lamp)) => [LIGHT, 3.0],
                _ => [1.6, 2.6],
            };
            let here = ([i.at[0], i.at[2]], size, !i.flat);
            if !out.contains(&here) {
                out.push(here);
            }
        }
    }
    out
}

/// What stands on the tiles of `region`, row by row. Runs of fence are given at their first tile. `detail` is the make
/// of the trees of a wood.
pub fn standing(town: &Town, region: Tiles, season: Season, hour: f64, detail: f64) -> Vec<Item> {
    let (map, t) = (&town.map, tile_m(town));
    let mut out = Vec::new();
    for y in region[1]..=region[3] {
        for x in region[0]..=region[2] {
            let p = Pos::new(x, y);
            let [cx, cz] = middle(town, p);
            let here = |d: Val, turn: f64, scale: f64, flat: bool| Item { d, at: [cx, 0.0, cz], turn, scale, what: What::Tile(p), row: 0, flat, burns: false };
            // the table's water, footbridge, field and gate are a metre wide
            let fit = t;
            let seeded = |what: &str, k: u64, n: u32| {
                let mut d = named(what);
                d.set("seed", f64::from(1 + of(town, p, k, n))).set("season", season.name());
                d
            };
            let water = || {
                let mut d = seeded("Tile::Water", 7, 3);
                d.set("join", join(town, p));
                here(d, 0.0, fit, true)
            };
            let before = out.len();
            if town.board == Some(p) {
                out.push(board(town, p));
            }
            match map.get(p) {
                Tile::Tree => {
                    let (d, turn) = tree(town, p, season, detail);
                    out.push(here(d, turn, 1.0, false));
                }
                Tile::Rock => {
                    let mut d = seeded("Tile::Rock", 8, 6);
                    d.set("size", 0.55 + 0.1 * f64::from(of(town, p, 9, 3))).set("company", 1.0);
                    out.push(here(d, f64::from(of(town, p, 10, 12)) * 30.0, 1.0, false));
                }
                Tile::Tuft => {
                    // a tuft without blooms in winter: the ground has its own blades there
                    if season != Season::Winter {
                        out.push(here(seeded("Tile::Tuft", 11, 8), f64::from(of(town, p, 12, 12)) * 30.0, 1.0, true));
                    }
                }
                Tile::Water => out.push(water()),
                Tile::Bridge => {
                    out.push(water());
                    let across = mask_at(map, p, |n| matches!(n, Tile::Path | Tile::Bridge | Tile::Dirt));
                    let mut d = seeded("Tile::Bridge", 13, 3);
                    let ew = across & (EAST | WEST) != 0;
                    d.set("way", if ew { "ew" } else { "ns" });
                    out.push(here(d, 0.0, fit, true));
                }
                Tile::Field => {
                    let mut d = seeded("Tile::Field", 14, 4);
                    d.set("stage", stage(town, p, season));
                    out.push(here(d, 0.0, fit, true));
                }
                Tile::Fence => fences(town, p, &mut out),
                Tile::Gate | Tile::GateOpen => {
                    let mut d = named(if map.get(p) == Tile::Gate { "Tile::Gate" } else { "Tile::GateOpen" });
                    d.set("season", season.name());
                    out.push(here(d, if upright(town, p) { 90.0 } else { 0.0 }, fit, false));
                }
                Tile::Well => {
                    let mut d = seeded("Tile::Well", 15, 4);
                    d.set("wide", 1.2);
                    out.push(here(d, 0.0, 0.9, false));
                }
                Tile::Stall => {
                    let mut d = seeded("Tile::Stall", 16, 9);
                    d.set("wide", 1.6).set("aside", "no");
                    out.push(here(d, 0.0, 0.9, false));
                }
                Tile::Lamp => out.push(lamp(town, p, hour)),
                _ => {}
            }
            for item in &mut out[before..] {
                item.row = y * map.size() + x;
            }
        }
    }
    out
}

/// The loose things that lie in the street, with those that lie in or on them.
pub fn lying(town: &Town, things: &[Lying]) -> Vec<Item> {
    let (t, m) = (tile_m(town), town.m());
    let mut out: Vec<Item> = Vec::new();
    let spread = |id: u32| {
        let a = f64::from(id) * 2.399_963;
        [a.cos() * 0.22 * t, a.sin() * 0.22 * t]
    };
    let item = |l: &Lying, at: [f64; 3]| {
        let mut d = dressed(crate::things::shows(l.kind));
        if l.kind == Kind::Wood {
            d.set("count", f64::from(l.count.clamp(6, 16)));
        }
        d.set("seed", f64::from(1 + l.id % 5));
        Item { d, at, turn: f64::from(l.id % 12) * 30.0, scale: 1.0, what: What::Thing(l.id), row: 0, flat: false, burns: false }
    };
    let mut waiting = Vec::new();
    for l in things {
        let at = match l.lies {
            Lies::Tile(p) => {
                let ([x, z], [dx, dz]) = (middle(town, p), spread(l.id));
                Some([x + dx, 0.0, z + dz])
            }
            Lies::Floor(s) if s.floor == Floor::Out => Some([f64::from(s.x) * m, 0.0, f64::from(s.y) * m]),
            Lies::OnThing(on) => {
                waiting.push((l, on));
                None
            }
            _ => None,
        };
        out.extend(at.map(|at| item(l, at)));
    }
    // what lies on a thing lies on top of its solid; a chain of them ends where nothing more can be placed
    loop {
        let before = waiting.len();
        waiting.retain(|(l, on)| {
            let Some(under) = out.iter().find(|i| i.what == What::Thing(*on)) else {
                return true;
            };
            let top = scenery::scene::solid_of(&under.d).map_or(0.0, |k| k.v.as_chunks::<8>().0.iter().fold(0.0_f64, |y, q| y.max(f64::from(q[1]))));
            let at = [under.at[0], under.at[1] + top, under.at[2]];
            out.push(item(l, at));
            false
        });
        if waiting.len() == before {
            break;
        }
    }
    out
}
