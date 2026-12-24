//! The trees in view. Each tree is a picture of its own from the art crate, drawn once per shape and kept
//! (`sprites`), placed by its foot at the bottom middle of its tile. The species follows from the world seed
//! and the tile, and from the town: far from every building a pine, near a home or farm some fruit trees.
//! Inside a forest, where all eight neighbours are trees too, every tree is full grown and its foot is
//! lifted by a seeded 0..=2 pixels (at a tile of 32), so the rows do not line up.
//!
//! What a tree is does not change between frames, so the species and seed of each tree are kept in a memo,
//! and the list of places (the sites) is built once per world. Growth and sway are worked out every frame.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use super::sprites::{kept, sprite, Placed, SpriteKey};
use crate::game::Game;
use art::plants::{Species, TreeSpec};
use kernel::Season;
use world::{PlaceKind, Pos, Tile, World};

/// Most species entries kept in the memo; when full it is emptied and filled again.
const LIMIT: usize = 8192;

/// A place for the species rules: its footprint in tiles (`x0..x1` by `y0..y1`, the far edges excluded),
/// whether it is indoors, and whether it is a home or a farm.
pub(crate) struct Site {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
    pub indoor: bool,
    pub home_or_farm: bool,
}

/// What the trees of a view are made from: the world seed, the trees as (x, y, size 0..=4) in tiles, the
/// tiles of the forest interior (trees with eight tree neighbours), the places, the season (0 spring .. 3
/// winter), whether it rains or snows, the animation counter and the tile size in pixels.
pub(crate) struct Gather {
    pub seed: u64,
    pub trees: Vec<(i32, i32, u8)>,
    pub deep: BTreeSet<(i32, i32)>,
    pub sites: Rc<Vec<Site>>,
    pub season: u8,
    pub wet: bool,
    pub anim: u64,
    pub t: i32,
}

/// The species and seed of trees by place, size, season and tile size, for the world they were worked out in.
#[derive(Default)]
struct Memo {
    world: u64,
    kinds: BTreeMap<(i32, i32, u8, u8, i32), (Species, u64)>,
}

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
    /// The sites of the last world, with the fingerprint of its seed and places.
    static SITES: RefCell<Option<(u64, Rc<Vec<Site>>)>> = const { RefCell::new(None) };
}

/// The season as a number: spring 0, summer 1, autumn 2, winter 3.
pub(crate) fn season_index(s: Season) -> u8 {
    match s {
        Season::Spring => 0,
        Season::Summer => 1,
        Season::Autumn => 2,
        Season::Winter => 3,
    }
}

/// A small mix of the world seed and a tile, the same for the same tile in the same world.
pub(crate) fn mix(seed: u64, x: i32, y: i32) -> u64 {
    let mut z = seed.wrapping_add((x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z = z.wrapping_add((y as i64 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Folds one number into a running fingerprint.
fn fold(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(7)
}

/// Chebyshev distance in tiles from (x, y) to the footprint of a site; zero inside it.
fn reach(s: &Site, x: i32, y: i32) -> i32 {
    let dx = (s.x0 - x).max(x - (s.x1 - 1)).max(0);
    let dy = (s.y0 - y).max(y - (s.y1 - 1)).max(0);
    dx.max(dy)
}

/// Folds one place's site into a fingerprint.
fn fold_site(h: u64, s: &Site) -> u64 {
    let h = [s.x0, s.y0, s.x1, s.y1].iter().fold(h, |h, &v| fold(h, v as i64 as u64));
    fold(h, (s.indoor as u64) << 1 | s.home_or_farm as u64)
}

/// The fingerprint of a seed and the sites: the memo is only used for the world it was filled in.
fn fingerprint(seed: u64, sites: &[Site]) -> u64 {
    sites.iter().fold(fold(0, seed), fold_site)
}

/// The species and seed of a tree: pine when more than 12 tiles from every indoor place; fruit within 3 tiles
/// of a home or farm for a third of the trees there; old for one in 25; else oak or birch.
fn kind_of(input: &Gather, x: i32, y: i32) -> (Species, u64) {
    let h = mix(input.seed, x, y);
    let far = input.sites.iter().all(|s| !s.indoor || reach(s, x, y) > 12);
    let near = input.sites.iter().any(|s| s.home_or_farm && reach(s, x, y) <= 3);
    let species = if far {
        Species::Pine
    } else if near && h % 3 == 0 {
        Species::Fruit
    } else if h % 25 == 0 {
        Species::Old
    } else if h % 2 == 0 {
        Species::Oak
    } else {
        Species::Birch
    };
    (species, h)
}

/// The species and seed of a tree, from the memo when this world and place were seen before at this size,
/// season and tile size. `world` is the fingerprint of the sites.
fn memo_kind(world: u64, input: &Gather, x: i32, y: i32, size: u8) -> (Species, u64) {
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.world != world {
            m.world = world;
            m.kinds.clear();
        }
        let key = (x, y, size, input.season, input.t);
        if let Some(&k) = m.kinds.get(&key) {
            return k;
        }
        if m.kinds.len() >= LIMIT {
            m.kinds.clear();
        }
        let k = kind_of(input, x, y);
        m.kinds.insert(key, k);
        k
    })
}

/// The species and sway of each tree, with its tile. Trees sway only in rain or snow, each by its own phase.
/// A tree in the forest interior is full grown.
pub(crate) fn specs(input: &Gather) -> Vec<(TreeSpec, i32, i32)> {
    let world = fingerprint(input.seed, &input.sites);
    input
        .trees
        .iter()
        .map(|&(x, y, size)| {
            let (species, h) = memo_kind(world, input, x, y, size);
            let growth = if input.deep.contains(&(x, y)) { 4 } else { size.min(4) };
            let sway = if input.wet { ((input.anim / 8).wrapping_add(h) % 4) as u8 } else { 0 };
            (TreeSpec { species, growth, season: input.season, sway, seed: h }, x, y)
        })
        .collect()
}

/// New tree pictures drawn in one frame, at most. A sway phase is drawn once and kept, so the rain's cycle of
/// phases costs nothing once every phase of the trees in view is kept; the first draws are spread over frames.
const NEW_PER_FRAME: u32 = 24;

/// The picture of a tree in its sway phase: the phase itself when kept, else drawn while the frame has budget,
/// else the nearest other phase kept (the previous one first). None while no phase is kept and the budget is spent.
/// The foot does not depend on the sway, so any phase stands in for another.
fn picture(spec: &TreeSpec, t: i32, new: &mut u32) -> Option<Rc<art::Cell>> {
    let phase = |sway: u8| SpriteKey::Tree(TreeSpec { sway, ..*spec }, t);
    if let Some(cell) = kept(phase(spec.sway)) {
        return Some(cell);
    }
    if *new > 0 {
        *new -= 1;
        return Some(sprite(phase(spec.sway), || art::plants::tree_of(spec, t)));
    }
    (1..4).find_map(|k| kept(phase((spec.sway + 4 - k) % 4)))
}

/// The pictures of the trees in `input`, each with its foot in world pixels. A tree with no picture yet waits.
pub(crate) fn lay(input: &Gather) -> Vec<Placed> {
    let t = input.t;
    let mut new = NEW_PER_FRAME;
    specs(input)
        .into_iter()
        .filter_map(|(spec, x, y)| {
            let cell = picture(&spec, t, &mut new)?;
            let (fx, fy) = art::plants::tree_foot(&spec, t);
            let lift = if input.deep.contains(&(x, y)) { ((spec.seed >> 7) % 3) as i32 * (t / 32).max(1) } else { 0 };
            Some(Placed { x: x * t + t / 2, y: y * t + t - 1 - lift, cell, fx, fy })
        })
        .collect()
}

/// The places of a world as the species rules see them, built once for each seed and set of places.
fn sites_of(world: &World) -> Rc<Vec<Site>> {
    let fp = world.places.iter().fold(fold(0, world.params.seed), |h, p| fold_site(h, &site(p)));
    SITES.with(|s| {
        let mut s = s.borrow_mut();
        if let Some((k, sites)) = s.as_ref() {
            if *k == fp {
                return sites.clone();
            }
        }
        let sites = Rc::new(world.places.iter().map(site).collect::<Vec<_>>());
        *s = Some((fp, sites.clone()));
        sites
    })
}

/// The site of one place.
fn site(p: &world::Place) -> Site {
    Site {
        x0: p.corner.x,
        y0: p.corner.y,
        x1: p.corner.x + p.width,
        y1: p.corner.y + p.height,
        indoor: p.indoor,
        home_or_farm: matches!(p.kind, PlaceKind::Home | PlaceKind::Farm),
    }
}

/// The trees for the tiles in view: `first` is the first tile, `count` the tiles across and down, and two
/// tiles of margin are added on each side. With a living world its terrain's trees are used (their growth
/// is their size); otherwise every map tile of `Tile::Tree` is a full-grown tree.
pub(crate) fn trees(g: &Game, first: (i32, i32), count: (i32, i32)) -> Vec<Placed> {
    let (x0, y0, x1, y1) = (first.0 - 2, first.1 - 2, first.0 + count.0 + 2, first.1 + count.1 + 2);
    let world = g.sim.world();
    let mut list = Vec::new();
    match g.life.living() {
        Some(living) => {
            for tree in living.terrain.trees() {
                if (x0..x1).contains(&tree.pos.x) && (y0..y1).contains(&tree.pos.y) {
                    list.push((tree.pos.x, tree.pos.y, tree.size));
                }
            }
            // Past the edge of the map the world is forest (`Map::get`): full-grown trees.
            for y in y0..y1 {
                for x in x0..x1 {
                    if !world.map.contains(Pos::new(x, y)) {
                        list.push((x, y, 4));
                    }
                }
            }
        }
        None => {
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = Pos::new(x, y);
                    if world.map.get(p) == Tile::Tree {
                        list.push((x, y, 4));
                    }
                }
            }
        }
    }
    let all: BTreeSet<(i32, i32)> = list.iter().map(|&(x, y, _)| (x, y)).collect();
    let deep = all
        .iter()
        .filter(|&&(x, y)| (-1..=1).all(|dy| (-1..=1).all(|dx| (dx, dy) == (0, 0) || all.contains(&(x + dx, y + dy)))))
        .copied()
        .collect();
    let wet = matches!(g.sim.weather(), sim::weather::Weather::Rain | sim::weather::Weather::Snow);
    lay(&Gather {
        seed: world.params.seed,
        trees: list,
        deep,
        sites: sites_of(world),
        season: season_index(g.sim.now().season()),
        wet,
        anim: g.anim,
        t: g.tile,
    })
}

/// Empties the memo and the sites, so the next call works everything out again.
#[cfg(test)]
pub(crate) fn forget() {
    MEMO.with(|m| *m.borrow_mut() = Memo::default());
    SITES.with(|s| *s.borrow_mut() = None);
}

/// How many species entries the memo holds.
#[cfg(test)]
pub(crate) fn remembered() -> usize {
    MEMO.with(|m| m.borrow().kinds.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Game;
    use world::Params;

    fn home(x0: i32, y0: i32) -> Site {
        Site { x0, y0, x1: x0 + 2, y1: y0 + 2, indoor: true, home_or_farm: true }
    }

    fn input(trees: Vec<(i32, i32, u8)>, sites: Vec<Site>) -> Gather {
        Gather { seed: 42, trees, deep: BTreeSet::new(), sites: Rc::new(sites), season: 1, wet: false, anim: 0, t: 16 }
    }

    fn game(seed: u64) -> Game {
        let mut g = Game::new(&Params { seed, size: 44, people: 16, ..Params::default() }, 16);
        g.life.set_living(&g.sim);
        g
    }

    fn pictures(list: Vec<Placed>) -> Vec<(i32, i32, i32, i32, art::Cell)> {
        list.into_iter().map(|p| (p.x, p.y, p.fx, p.fy, (*p.cell).clone())).collect()
    }

    #[test]
    fn the_same_world_places_the_same_trees() {
        let a = input(vec![(3, 4, 2), (9, 9, 4), (30, 2, 0)], vec![home(0, 0)]);
        let b = input(vec![(3, 4, 2), (9, 9, 4), (30, 2, 0)], vec![home(0, 0)]);
        assert_eq!(specs(&a), specs(&b));
    }

    #[test]
    fn a_sapling_is_placed_and_visible() {
        let placed = lay(&input(vec![(40, 40, 0)], Vec::new()));
        assert_eq!(placed.len(), 1);
        assert!(placed[0].cell.visible() >= 10, "the sapling shows {} pixels", placed[0].cell.visible());
        // The foot is at the bottom middle of its tile.
        assert_eq!((placed[0].x, placed[0].y), (40 * 16 + 8, 40 * 16 + 15));
    }

    #[test]
    fn pines_grow_far_from_the_town() {
        let found = specs(&input(vec![(40, 40, 4), (3, 1, 4)], vec![home(0, 0)]));
        let species_at = |x: i32, y: i32| found.iter().find(|(_, tx, ty)| (*tx, *ty) == (x, y)).map(|(s, _, _)| s.species);
        assert_eq!(species_at(40, 40), Some(Species::Pine));
        assert_ne!(species_at(3, 1), Some(Species::Pine));
    }

    #[test]
    fn the_same_view_gives_the_same_trees_from_the_cache() {
        let g = game(1);
        // The first frames draw a few new pictures each (`NEW_PER_FRAME`): the trees are the same once the frames have drawn them all.
        let settled = || {
            for _ in 0..40 {
                trees(&g, (0, 0), (44, 44));
            }
            pictures(trees(&g, (0, 0), (44, 44)))
        };
        forget();
        let first = settled();
        assert!(!first.is_empty(), "the town has trees in view");
        assert!(remembered() > 0, "the species were remembered");
        assert_eq!(pictures(trees(&g, (0, 0), (44, 44))), first, "the next frame gives the same trees");
        forget();
        assert_eq!(settled(), first, "without the memo the trees are the same");
    }
}
