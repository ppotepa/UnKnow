//! Draws a room: wooden floor, walls, the doorway and the furniture. Each
//! piece is a short list of rectangles in sixteenths of a tile, as the tiles
//! and people are drawn; a piece may reach up into the tile above it. The wood
//! is the dark, mid and light of the wood ramp; each piece's small variations (a
//! knot, a cloth, the colour of a jar) come from the room's seed. The hearth's
//! flame takes one of four frames from the game's animation counter.

use crate::room::{Furn, Room};
use art::cell::Dice;
use world::things::{At, Kind, Things};
use present::canvas::Canvas;
use present::palette as pal;
use present::tiles::{self, TileArt};

/// One rectangle: left, top, width, height in sixteenths of a tile, and colour.
type Rect = (i8, i8, i8, i8, u8);

const COUNTER: &[Rect] = &[(0, 0, 16, 15, pal::WOOD), (0, 0, 16, 4, pal::PATH), (0, 4, 16, 1, pal::INK), (2, 7, 5, 6, pal::WOOD + 1), (9, 7, 5, 6, pal::WOOD + 1), (0, 14, 16, 1, pal::WOOD + 2)];
const SHELF: &[Rect] = &[
    (0, -12, 16, 26, pal::WOOD), (1, -11, 14, 24, pal::WOOD + 1), (1, -5, 14, 1, pal::WOOD), (1, 2, 14, 1, pal::WOOD),
    (2, -9, 3, 4, pal::CROP), (6, -8, 3, 3, pal::ROCK_LIGHT), (11, -9, 3, 4, pal::WATER), (2, -2, 4, 4, pal::ACCENT), (8, -1, 5, 3, pal::PAPER),
    (3, 5, 3, 4, pal::ROCK), (9, 6, 4, 3, pal::CROP),
];
const TABLE: &[Rect] = &[(1, 3, 14, 7, pal::WOOD + 1), (1, 9, 14, 1, pal::WOOD), (2, 10, 2, 5, pal::WOOD), (12, 10, 2, 5, pal::WOOD), (6, 1, 3, 4, pal::PAPER), (10, 4, 3, 2, pal::CROP)];
const BENCH: &[Rect] = &[(0, 6, 16, 4, pal::WOOD), (0, 6, 16, 1, pal::PATH), (2, 10, 2, 5, pal::INK), (12, 10, 2, 5, pal::INK)];
const BED: &[Rect] = &[(1, -5, 14, 20, pal::WOOD), (2, -4, 12, 18, pal::PAPER), (3, 1, 10, 13, pal::CLOTH + 2), (3, 1, 10, 1, pal::CLOTH_DARK + 2), (4, -3, 8, 3, pal::WALL_ALT)];
/// The hearth without its flame: the stones and the ember bed, the pit.
const HEARTH: &[Rect] = &[(0, -8, 16, 23, pal::ROCK), (0, -8, 16, 2, pal::ROCK_DARK), (3, 2, 10, 11, pal::INK), (0, 13, 16, 2, pal::ROCK_DARK)];
/// The four frames of the flame, from the fire ramp (`FIRE`, `FIRE + 1`, `FIRE + 2`): the tongues
/// lean and rise in turn, and the colours shift in the last frame.
const FLAMES: [&[Rect]; 4] = [
    &[(5, 7, 6, 6, pal::FIRE), (6, 5, 4, 3, pal::FIRE + 1), (7, 3, 2, 2, pal::FIRE + 2)],
    &[(5, 7, 6, 6, pal::FIRE), (5, 5, 4, 3, pal::FIRE + 1), (6, 3, 2, 2, pal::FIRE + 2)],
    &[(5, 7, 6, 6, pal::FIRE + 1), (6, 4, 4, 3, pal::FIRE), (8, 2, 2, 3, pal::FIRE + 2)],
    &[(5, 7, 6, 6, pal::FIRE), (7, 5, 4, 3, pal::FIRE + 1), (7, 3, 2, 2, pal::FIRE + 2)],
];
/// Ticks of the animation counter that each flame frame lasts.
const FLAME_TICKS: u64 = 6;

/// The flame's frame at the animation counter `anim`: 0 to 3, one after another.
pub fn flame_frame(anim: u64) -> usize {
    ((anim / FLAME_TICKS) % 4) as usize
}
const BARREL: &[Rect] = &[(3, 2, 10, 13, pal::WOOD + 1), (4, 2, 8, 2, pal::WOOD + 2), (3, 5, 10, 1, pal::ROCK_DARK), (3, 11, 10, 1, pal::ROCK_DARK)];
const ALTAR: &[Rect] = &[(1, 3, 14, 12, pal::ROCK_LIGHT), (1, 3, 14, 4, pal::PAPER), (7, 7, 2, 6, pal::ACCENT), (3, -3, 2, 6, pal::PAPER), (11, -3, 2, 6, pal::PAPER), (3, -5, 2, 2, pal::CROP), (11, -5, 2, 2, pal::CROP)];
const ANVIL: &[Rect] = &[(1, 4, 14, 4, pal::ROCK_DARK), (5, 8, 6, 4, pal::ROCK_DARK), (3, 12, 10, 3, pal::ROCK), (2, 4, 12, 1, pal::ROCK_LIGHT)];

fn art(f: Furn) -> &'static [Rect] {
    match f {
        Furn::Counter => COUNTER,
        Furn::Shelf => SHELF,
        Furn::Table => TABLE,
        Furn::Bench => BENCH,
        Furn::Bed => BED,
        Furn::Hearth => HEARTH,
        Furn::Barrel => BARREL,
        Furn::Altar => ALTAR,
        Furn::Anvil => ANVIL,
    }
}

/// Draws a list of rectangles on the tile whose corner is at `(x, y)`.
fn rects(c: &mut Canvas, x: i32, y: i32, t: i32, list: &[Rect]) {
    for &(l, top, w, h, col) in list {
        let (x0, y0) = (x + l as i32 * t / 16, y + top as i32 * t / 16);
        c.fill(x0, y0, x + (l + w) as i32 * t / 16 - x0, y + (top + h) as i32 * t / 16 - y0, col);
    }
}

/// Where the room's corner goes on the screen: centred when it fits, else
/// following the player, in a view of `(w, h)` pixels. Returns the room pixel
/// at the view's top left.
pub fn camera(r: &Room, px: i32, py: i32, t: i32, (w, h): (i32, i32)) -> (i32, i32) {
    let fit = |size: i32, screen: i32, at: i32| if size <= screen { (size - screen) / 2 } else { (at - screen / 2).clamp(0, size - screen) };
    (fit(r.w * t, w, px), fit(r.h * t, h - 24, py) - 12)
}

/// How a thing lying on a surface looks: width, height in sixteenths, and colour.
fn lying_art(k: Kind) -> (i8, i8, u8) {
    match k {
        Kind::Loaf => (4, 3, pal::CROP),
        Kind::Bowl => (4, 3, pal::ROCK_LIGHT),
        Kind::Cup => (2, 3, pal::WATER),
        Kind::Notebook => (3, 4, pal::PAPER),
        Kind::Plank => (6, 2, pal::PATH),
        Kind::Wood => (5, 3, pal::TRUNK),
        Kind::Saw | Kind::Hammer | Kind::Axe | Kind::Spade => (4, 2, pal::ROCK),
        Kind::Lamp => (2, 4, pal::ACCENT),
        Kind::Basket => (4, 4, pal::DOOR),
        Kind::Seed | Kind::Grain | Kind::Flour => (3, 2, pal::CROP),
        _ => (3, 3, pal::ROCK),
    }
}

/// What lies on the surface standing at `p` of `place`, in the store's order: kind and quantity.
fn lying(things: &Things, place: kernel::PlaceId, p: world::Pos) -> Vec<(Kind, u16)> {
    let surface = things.ids().into_iter().find(|&id| things.get(id).is_some_and(|t| t.kind.info().surface && t.at == At::Room(place, p)));
    let Some(surface) = surface else { return Vec::new() };
    things.contents(surface).into_iter().filter_map(|i| things.get(i)).filter(|t| t.at == At::On(surface)).map(|t| (t.kind, t.qty)).collect()
}

/// Draws what lies on a table, counter or shelf at the tile whose corner is `(x, y)`.
fn lay_on(c: &mut Canvas, f: Furn, x: i32, y: i32, t: i32, items: &[(Kind, u16)]) {
    let mut slot = 0i32;
    for &(k, qty) in items {
        let (w, h, col) = lying_art(k);
        for _ in 0..if k == Kind::Loaf { qty.min(3) } else { 1 } {
            let (l, top) = match f {
                Furn::Shelf => (2 + 4 * (slot % 3), [-8, -2, 5][(slot / 3 % 3) as usize]),
                Furn::Counter => (1 + 4 * (slot % 4), -2),
                _ => (1 + 4 * (slot % 3), if slot < 3 { 4 } else { 6 }),
            };
            rects(c, x, y, t, &[(l as i8, top as i8, w, h, col)]);
            slot += 1;
        }
    }
}

/// The small variations of one piece, drawn over its art from the room's seed: a knot in a counter's
/// front, a cloth of one of the trim colours on a table, the colour of a jar on a shelf, a stave on a barrel.
fn detail(c: &mut Canvas, f: Furn, x: i32, y: i32, t: i32, d: &mut Dice) {
    match f {
        Furn::Counter => rects(c, x, y, t, &[(d.below(12) as i8 + 2, 9, 1, 2, pal::WOOD)]),
        Furn::Table => rects(c, x, y, t, &[(2, 3, 12, 3, pal::TRIM + d.below(8) as u8)]),
        Furn::Shelf => {
            let jar = [pal::CROP, pal::ACCENT, pal::WATER, pal::ROCK_LIGHT, pal::PAPER][d.below(5) as usize];
            rects(c, x, y, t, &[(11, -9, 3, 4, jar)]);
        }
        Furn::Barrel => rects(c, x, y, t, &[(4, 7, 8, 1, pal::WOOD)]),
        _ => {}
    }
}

/// The same, drawing the things on tables, counters and shelves from the town's things when
/// they are given, and as the furniture's own art shows them otherwise. `anim` is the game's
/// animation counter: the hearth's flame takes its frame from it (`flame_frame`).
pub fn room_with(c: &mut Canvas, r: &Room, cam: (i32, i32), t: i32, area: (i32, i32, i32, i32), living: Option<&Things>, anim: u64) {
    c.fill(area.0, area.1, area.2, area.3, pal::INK);
    for ty in 0..r.h {
        for tx in 0..r.w {
            let (x, y) = (tx * t - cam.0, ty * t - cam.1);
            let edge = tx == 0 || tx == r.w - 1 || ty == r.h - 1;
            if ty == 0 && !edge {
                tiles::tile(c, x, y, t, TileArt::Wall, (tx * 7) as u32, 0);
            } else if tx == r.door && ty == r.h - 1 {
                rects(c, x, y, t, &[(0, 0, 16, 16, pal::TRUNK), (2, 0, 12, 16, pal::PATH), (2, 0, 12, 2, pal::DIRT)]);
            } else if edge || ty == 0 {
                rects(c, x, y, t, &[(0, 0, 16, 16, pal::WALL_ALT), (0, 0, 16, 1, pal::SHADE)]);
            } else {
                let joint = if (tx + ty) % 2 == 0 { 4 } else { 11 };
                rects(c, x, y, t, &[(0, 0, 16, 16, pal::FENCE), (0, 7, 16, 1, pal::TRUNK), (0, 15, 16, 1, pal::TRUNK), (joint, 0, 1, 7, pal::TRUNK), (15 - joint, 8, 1, 7, pal::TRUNK)]);
            }
        }
    }
    let seed = u64::from(r.place.0).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for &(f, p) in &r.things {
        let (x, y) = (p.x * t - cam.0, p.y * t - cam.1);
        let mut d = Dice::new(seed, u64::from(p.x as u32) * 64 + u64::from(p.y as u32));
        match (living, f) {
            (Some(things), Furn::Table | Furn::Counter | Furn::Shelf) => {
                // The art without its painted wares, then what the town says lies there.
                let base = match f {
                    Furn::Table => &TABLE[..4],
                    Furn::Shelf => &SHELF[..4],
                    _ => art(f),
                };
                rects(c, x, y, t, base);
                detail(c, f, x, y, t, &mut d);
                lay_on(c, f, x, y, t, &lying(things, r.place, p));
            }
            _ => {
                rects(c, x, y, t, art(f));
                detail(c, f, x, y, t, &mut d);
                if f == Furn::Hearth {
                    rects(c, x, y, t, FLAMES[flame_frame(anim)]);
                }
            }
        }
    }
}
