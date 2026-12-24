//! How much floor each kind of fixture takes, in centimetres.

use world::built::{units, FixtureKind, CELL, FINE};

/// How a thing is made: for a cramped room or a poor house, for most, for a rich house.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Make {
    Small,
    Plain,
    Good,
}

/// The floor a fixture takes in centimetres: along its front, then from its front to its back. A table of one kind
/// for each make; what is made in one size only repeats it.
const fn floor_cm(kind: FixtureKind) -> [(i32, i32); 3] {
    use FixtureKind::*;
    match kind {
        Bed => [(75, 180), (80, 190), (95, 200)],
        Cradle => [(45, 75), (45, 80), (50, 90)],
        Table => [(75, 60), (110, 75), (140, 80)],
        Bench => [(90, 28), (120, 30), (150, 32)],
        Chair => [(40, 40), (42, 42), (46, 46)],
        Stool => [(30, 30), (33, 33), (36, 36)],
        Chest => [(65, 40), (80, 45), (95, 50)],
        Shelf => [(70, 25), (90, 30), (120, 35)],
        Cupboard => [(75, 40), (90, 45), (110, 50)],
        Counter => [(120, 50), (180, 55), (240, 60)],
        Hearth => [(90, 45), (110, 50), (130, 50)],
        Oven => [(85, 75), (105, 80), (120, 80)],
        Forge => [(100, 75), (120, 80), (140, 80)],
        Anvil => [(50, 30), (55, 32), (60, 34)],
        Loom => [(110, 75), (140, 80), (150, 80)],
        SpinningWheel => [(65, 40), (75, 45), (80, 48)],
        Altar => [(110, 50), (130, 60), (150, 65)],
        Barrel => [(48, 48), (55, 55), (60, 60)],
        Crate => [(45, 45), (55, 50), (65, 50)],
        Sack => [(40, 35), (45, 40), (50, 45)],
        Rack => [(90, 35), (120, 40), (150, 45)],
        Rug => [(90, 70), (120, 90), (160, 110)],
        // along the front is the width of the flight, the depth is its length
        Stairs => [(75, 150), (80, 180), (80, 200)],
        Hatch => [(70, 70), (75, 75), (80, 80)],
    }
}

/// The fewest cells that are at least `cm` centimetres long, for a tile of `tile` centimetres.
pub(crate) const fn cells(cm: i32, tile: i32) -> i32 {
    (units(cm, tile) + CELL - 1) / CELL
}

/// How many times a piece of floor of `each` square centimetres goes into a room of `w` by `h` cells.
pub(crate) const fn times(w: i32, h: i32, each: i32, tile: i32) -> i32 {
    w * h * (tile * tile / (FINE * FINE)) / each
}

/// The floor of a fixture in units, for a tile of `tile` centimetres: along its front, then its depth.
pub(crate) fn floor(kind: FixtureKind, make: Make, tile: i32) -> (i32, i32) {
    let (along, deep) = floor_cm(kind)[make as usize];
    (units(along, tile), units(deep, tile))
}

/// The floor of a bed for two, in units.
pub(crate) fn bed_for_two(make: Make, tile: i32) -> (i32, i32) {
    let (along, deep) = [(115, 180), (130, 190), (140, 200)][make as usize];
    (units(along, tile), units(deep, tile))
}

/// A place on a bench or a pew takes this many centimetres of it.
pub(crate) const SEAT_CM: i32 = 55;

/// True for what stands higher than a window's sill, so that no window is made behind it.
pub(crate) const fn tall(kind: FixtureKind) -> bool {
    use FixtureKind::*;
    matches!(kind, Shelf | Cupboard | Hearth | Oven | Forge | Loom | Rack | Stairs)
}
