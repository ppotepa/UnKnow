//! Rooms: the inside of a building, laid out from its kind and the seed. The one
//! authority on where furniture stands and where people stand in a room. The
//! town seeds its things on this furniture and the game draws it.

use crate::{PlaceKind, Pos, World};
use kernel::rng::stream;
use kernel::{draw_below, PlaceId};

/// A piece of furniture, drawn by code and in the way of walking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Furn {
    Counter,
    Shelf,
    Table,
    Bench,
    Bed,
    Hearth,
    Barrel,
    Altar,
    Anvil,
}

/// One room's plan: its size in tiles with the walls, the door's column in the
/// bottom wall, the furniture, and where people stand, the keeper's first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub w: i32,
    pub h: i32,
    pub door: i32,
    pub furniture: Vec<(Furn, Pos)>,
    pub spots: Vec<Pos>,
}

/// Tables of a tavern: where one may stand, four of them chosen by the seed.
const TAVERN_TABLES: [(i32, i32); 6] = [(4, 4), (8, 4), (11, 4), (4, 7), (8, 7), (11, 7)];

/// Lays out the room of a place from its kind and the seed.
pub fn lay(world: &World, place: PlaceId) -> Layout {
    let seed = world.params.seed;
    let d = |k: u64, n: u32| draw_below(seed, stream::TERRAIN, 0x524F_4F4D, place.0 as u64, k, n) as i32;
    let kind = world.place(place).kind;
    let (w, h) = match kind {
        PlaceKind::Home => (9, 7),
        PlaceKind::Tavern => (14, 10),
        PlaceKind::Shrine => (11, 9),
        _ => (11, 8),
    };
    let w = w + d(0, 2);
    let mut r = Layout { w, h, door: w / 2 + d(1, 3) - 1, furniture: Vec::new(), spots: Vec::new() };
    let row = |r: &mut Layout, f: Furn, y: i32, xs: std::ops::Range<i32>| r.furniture.extend(xs.map(|x| (f, Pos::new(x, y))));
    match kind {
        PlaceKind::Store => {
            row(&mut r, Furn::Shelf, 1, 1..w - 1);
            row(&mut r, Furn::Counter, 3, 3..w - 3);
            r.spots.push(Pos::new(w / 2, 2));
            let corner = if d(2, 2) == 0 { 1 } else { w - 2 };
            r.furniture.extend([(Furn::Barrel, Pos::new(corner, 4)), (Furn::Barrel, Pos::new(corner, 5))]);
            r.spots.extend([(3, 5), (w - 4, 5), (2, 6), (w - 3, 6), (6, 6)].map(|(x, y)| Pos::new(x, y)));
        }
        PlaceKind::Tavern => {
            row(&mut r, Furn::Counter, 2, 1..5);
            r.furniture.extend([(Furn::Hearth, Pos::new(w - 3, 1)), (Furn::Barrel, Pos::new(1, 1)), (Furn::Barrel, Pos::new(3, 1))]);
            r.spots.push(Pos::new(2, 1));
            let skip = d(3, 6) as usize;
            for (i, &(x, y)) in TAVERN_TABLES.iter().enumerate().filter(|&(i, _)| i != skip && i != (skip + 3) % 6) {
                r.furniture.push((Furn::Table, Pos::new(x, y)));
                r.spots.extend([Pos::new(x - 1, y), Pos::new(x + 1, y)]);
                if i % 2 == 0 {
                    r.spots.push(Pos::new(x, y - 1));
                }
            }
        }
        PlaceKind::Workshop => {
            row(&mut r, Furn::Bench, 1, 2..6);
            r.furniture.extend([(Furn::Hearth, Pos::new(w - 2, 1)), (Furn::Anvil, Pos::new(w - 4, 3)), (Furn::Barrel, Pos::new(1, 4 + d(4, 2)))]);
            r.spots.extend([(3, 2), (w - 4, 4), (5, 2), (w - 3, 3), (3, 5)].map(|(x, y)| Pos::new(x, y)));
        }
        PlaceKind::Shrine => {
            r.furniture.push((Furn::Altar, Pos::new(w / 2, 1)));
            r.spots.push(Pos::new(w / 2, 2));
            for y in [4, 6] {
                row(&mut r, Furn::Bench, y, 2..w / 2 - 1);
                row(&mut r, Furn::Bench, y, w / 2 + 2..w - 2);
                r.spots.extend([Pos::new(3, y - 1), Pos::new(w - 4, y - 1), Pos::new(w / 2 - 2, y - 1), Pos::new(w / 2 + 2, y - 1)]);
            }
        }
        _ => {
            let beds = 2 + d(5, 2);
            for b in 0..beds {
                r.furniture.push((Furn::Bed, Pos::new(1 + b * 2, 1)));
            }
            r.furniture.extend([(Furn::Hearth, Pos::new(w - 2, 1)), (Furn::Table, Pos::new(w / 2, 4))]);
            r.spots.extend([(w / 2 - 1, 4), (w / 2 + 1, 4), (w / 2, 3), (w - 3, 2), (2, 3)].map(|(x, y)| Pos::new(x, y)));
        }
    }
    r
}
