//! How a level is divided into rooms: walls one cell thick, each with a doorway three cells wide. A body keeps its
//! width from both jambs, so of a narrower doorway no cell could be walked through.

use world::built::{Opening, OpeningKind, Rect, Room, RoomUse, Side, FINE};
use world::{Place, PlaceKind, Pos};

use super::draft::Wall;
use super::sizes::cells;
use crate::rng::Rng;

/// Cells a doorway is wide.
const DOORWAY: i32 = 3;

/// The cells a room is at least wide: 150 cm, or no bed and no body beside it have room in it, and a doorway with a
/// cell of wall on both sides.
fn narrow(tile: i32) -> i32 {
    cells(150, tile).max(DOORWAY + 2)
}

/// The rooms of a level and the openings between them.
pub(crate) struct Plan {
    pub rooms: Vec<Room>,
    pub openings: Vec<Opening>,
}

/// The cells inside the outer walls.
pub(crate) const fn inside(cells: Rect) -> Rect {
    Rect::new(cells.x0 + 1, cells.y0 + 1, cells.x1 - 1, cells.y1 - 1)
}

/// The side of its building a place's entry is on.
pub(crate) fn front(place: &Place) -> Side {
    let (e, c) = (place.entry, place.corner);
    if e.y == c.y + place.height - 1 {
        Side::South
    } else if e.y == c.y {
        Side::North
    } else if e.x == c.x {
        Side::West
    } else {
        Side::East
    }
}

/// The outer door: in the wall at the entry's tile, never in the corner of the walls. A place narrower than three tiles
/// by three has no room between its walls for a house, and the generator makes none.
pub(crate) fn outer_door(rng: &mut Rng, place: &Place, cells: Rect) -> Opening {
    assert!(place.width >= 3 && place.height >= 3, "{} is {} by {} tiles, and a building takes 3 by 3", place.name, place.width, place.height);
    let side = front(place);
    let floor = inside(cells);
    let turn = rng.below(2) as i32;
    let start = |tile: i32, lo: i32, hi: i32| (tile * FINE + turn).clamp(lo, hi - DOORWAY);
    let Pos { x, y } = place.entry;
    let cells = match side {
        Side::South | Side::North => {
            let (a, row) = (start(x, floor.x0, floor.x1), if side == Side::South { floor.y1 } else { cells.y0 });
            Rect::new(a, row, a + DOORWAY, row + 1)
        }
        Side::West | Side::East => {
            let (a, col) = (start(y, floor.y0, floor.y1), if side == Side::East { floor.x1 } else { cells.x0 });
            Rect::new(col, a, col + 1, a + DOORWAY)
        }
    };
    Opening { kind: OpeningKind::Door, cells, out: Some(side) }
}

/// Cuts a strip `deep` cells wide off one side of a room: what is left, the strip, the wall between them.
fn cut(whole: Rect, side: Side, deep: i32) -> (Rect, Rect, Rect) {
    let w = Wall { side, room: whole };
    (w.rect(0, w.length(), deep + 1, w.depth()), w.rect(0, w.length(), 0, deep), w.rect(0, w.length(), deep, deep + 1))
}

/// A doorway in a wall between two rooms, at least one cell from their corners and with nothing of `off` (in units)
/// before or behind it.
fn doorway(rng: &mut Rng, (a, b, wall): (Rect, Rect, Rect), kind: OpeningKind, off: &[Rect]) -> Option<Opening> {
    let lying = wall.width() > wall.height() || (wall.width() == wall.height() && a.x0 < b.x1 && b.x0 < a.x1);
    let (lo, hi) = if lying { (a.x0.max(b.x0), a.x1.min(b.x1)) } else { (a.y0.max(b.y0), a.y1.min(b.y1)) };
    let spots: Vec<Rect> = (lo + 1..=hi - 1 - DOORWAY)
        .map(|p| if lying { Rect::new(p, wall.y0, p + DOORWAY, wall.y0 + 1) } else { Rect::new(wall.x0, p, wall.x0 + 1, p + DOORWAY) })
        .filter(|c| {
            let (dx, dy) = if lying { (0, 2) } else { (2, 0) };
            let clear = Rect::new(c.x0 - dx, c.y0 - dy, c.x1 + dx, c.y1 + dy).in_units();
            !off.iter().any(|o| o.meets(clear))
        })
        .collect();
    (!spots.is_empty()).then(|| Opening { kind, cells: *rng.pick(&spots), out: None })
}

/// What the room behind the main one is for.
const fn uses(kind: PlaceKind) -> (RoomUse, RoomUse) {
    match kind {
        PlaceKind::Tavern => (RoomUse::Taproom, RoomUse::Store),
        PlaceKind::Store => (RoomUse::Shop, RoomUse::Store),
        PlaceKind::Shrine => (RoomUse::Shrine, RoomUse::Store),
        PlaceKind::Home => (RoomUse::Living, RoomUse::Bedroom),
        _ => (RoomUse::Workshop, RoomUse::Store),
    }
}

/// The ground floor: the main room, with the outer door, and with `split` a second one beside or behind it where both
/// keep a fair size, for a tile of `tile` centimetres.
pub(crate) fn ground(rng: &mut Rng, kind: PlaceKind, floor: Rect, door: Opening, split: bool, tile: i32) -> Plan {
    let (main, second) = uses(kind);
    let at = door.out.unwrap_or(Side::South);
    let (wide, deep) = match kind {
        PlaceKind::Tavern => (360, 240),
        PlaceKind::Home => (240, 240),
        _ => (300, 240),
    };
    let (wide, deep) = (cells(wide, tile), cells(deep, tile));
    let mut ways = Vec::new();
    if split {
        for side in Side::ALL.into_iter().filter(|&s| s != at) {
            for strip in narrow(tile)..=cells(240, tile) {
                let (rest, _, _) = cut(floor, side, strip);
                let (across, away) = if matches!(at, Side::North | Side::South) { (rest.width(), rest.height()) } else { (rest.height(), rest.width()) };
                let d = door.cells;
                // the door opens into the main room with all its width
                let joined = if matches!(at, Side::North | Side::South) { d.x0 >= rest.x0 && d.x1 <= rest.x1 } else { d.y0 >= rest.y0 && d.y1 <= rest.y1 };
                if across >= wide && away >= deep && joined {
                    ways.push((side, strip));
                }
            }
        }
    }
    if !ways.is_empty() {
        let (side, strip) = *rng.pick(&ways);
        let (rest, back, wall) = cut(floor, side, strip);
        let leaf = if second == RoomUse::Bedroom || rng.percent(60) { OpeningKind::Door } else { OpeningKind::Arch };
        if let Some(way) = doorway(rng, (rest, back, wall), leaf, &[]) {
            return Plan { rooms: vec![Room { cells: rest, purpose: main }, Room { cells: back, purpose: second }], openings: vec![door, way] };
        }
    }
    Plan { rooms: vec![Room { cells: floor, purpose: main }], openings: vec![door] }
}

/// A storey reached by stairs along its wall on `side`: a hall with the stairs and up to `rooms` bedrooms off it, or
/// one bedroom with the stairs in it when there is no room for a hall or `open` asks for it. For a tile of `tile`
/// centimetres.
pub(crate) fn storey(rng: &mut Rng, floor: Rect, stairs: Rect, side: Side, rooms: i32, open: bool, tile: i32) -> Plan {
    let whole = Plan { rooms: vec![Room { cells: floor, purpose: RoomUse::Bedroom }], openings: Vec::new() };
    let depth = Wall { side, room: floor }.depth();
    // beside the stairs a body has to pass in the hall, and a bed stands the long way in a bedroom
    let (least, bedroom) = (narrow(tile), cells(210, tile).max(DOORWAY + 2));
    let hall = if depth >= cells(450, tile) { rng.range(least, least + 1) } else { least };
    if open || depth - hall - 1 < bedroom {
        return whole;
    }
    let (rest, hall, wall) = cut(floor, side, hall);
    let length = Wall { side, room: rest }.length();
    let n = rooms.min((length + 1) / bedroom).max(1);
    let share = (length - (n - 1)) / n;
    let mut spare = (length - (n - 1)) % n;
    let mut plan = Plan { rooms: vec![Room { cells: hall, purpose: RoomUse::Hall }], openings: Vec::new() };
    let mut from = 0;
    for i in 0..n {
        let more = if spare > 0 && (i == n - 1 || rng.below(2) == 0) { std::mem::take(&mut spare) } else { 0 };
        let room = Wall { side, room: rest }.rect(from, from + share + more, 0, Wall { side, room: rest }.depth());
        from += share + more + 1;
        let Some(way) = doorway(rng, (hall, room, wall), OpeningKind::Door, &[stairs]) else { return whole };
        plan.rooms.push(Room { cells: room, purpose: RoomUse::Bedroom });
        plan.openings.push(way);
    }
    plan
}

/// The cells a cellar takes under a house: all of them or fewer, but always `need` (cells) inside its walls. For a
/// tile of `tile` centimetres.
pub(crate) fn cellar(rng: &mut Rng, house: Rect, need: Rect, tile: i32) -> Rect {
    let mut c = house;
    let (wide, deep) = (cells(420, tile), cells(360, tile));
    let mut trim = |room: i32, size: i32, least: i32| rng.range(0, room.min(size - least).clamp(0, 5));
    c.x0 += trim(need.x0 - 1 - c.x0, c.width(), wide);
    c.x1 -= trim(c.x1 - 1 - need.x1, c.width(), wide);
    c.y0 += trim(need.y0 - 1 - c.y0, c.height(), deep);
    c.y1 -= trim(c.y1 - 1 - need.y1, c.height(), deep);
    c
}
