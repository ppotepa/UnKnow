//! The furniture's art: each piece is a short list of rectangles in sixteenths of a tile, as the tiles and people
//! are drawn; a piece may reach up into the tile above it. The wood is the dark, mid and light of the wood ramp;
//! each piece's small variations (a knot, a cloth, the colour of a jar) come from the room's seed. The hearth's
//! flame takes one of four frames from the game's animation counter. A piece is also a picture of its own
//! (`cell`) that the depth list draws once and keeps (K15).

use crate::room::Furn;
use art::cell::Dice;
use present::canvas::Canvas;
use present::lighting::Fire;
use present::palette as pal;

/// One rectangle: left, top, width, height in sixteenths of a tile, and colour.
pub(super) type Rect = (i8, i8, i8, i8, u8);

pub(super) const COUNTER: &[Rect] = &[(0, 0, 16, 15, pal::WOOD), (0, 0, 16, 4, pal::PATH), (0, 4, 16, 1, pal::INK), (2, 7, 5, 6, pal::WOOD + 1), (9, 7, 5, 6, pal::WOOD + 1), (0, 14, 16, 1, pal::WOOD + 2)];
pub(super) const SHELF: &[Rect] = &[
    (0, -12, 16, 26, pal::WOOD), (1, -11, 14, 24, pal::WOOD + 1), (1, -5, 14, 1, pal::WOOD), (1, 2, 14, 1, pal::WOOD),
    (2, -9, 3, 4, pal::CROP), (6, -8, 3, 3, pal::ROCK_LIGHT), (11, -9, 3, 4, pal::WATER), (2, -2, 4, 4, pal::ACCENT), (8, -1, 5, 3, pal::PAPER),
    (3, 5, 3, 4, pal::ROCK), (9, 6, 4, 3, pal::CROP),
];
pub(super) const TABLE: &[Rect] = &[(1, 3, 14, 7, pal::WOOD + 1), (1, 9, 14, 1, pal::WOOD), (2, 10, 2, 5, pal::WOOD), (12, 10, 2, 5, pal::WOOD), (6, 1, 3, 4, pal::PAPER), (10, 4, 3, 2, pal::CROP)];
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
/// The embers a hearth leaves: one row of fire at the bottom of the pit.
const EMBERS: &[Rect] = &[(4, 12, 8, 1, pal::FIRE)];
/// Ticks of the animation counter that each flame frame lasts.
const FLAME_TICKS: u64 = 6;

/// The flame's frame at the animation counter `anim`: 0 to 3, one after another.
pub fn flame_frame(anim: u64) -> usize {
    ((anim / FLAME_TICKS) % 4) as usize
}
const BARREL: &[Rect] = &[(3, 2, 10, 13, pal::WOOD + 1), (4, 2, 8, 2, pal::WOOD + 2), (3, 5, 10, 1, pal::ROCK_DARK), (3, 11, 10, 1, pal::ROCK_DARK)];
const ALTAR: &[Rect] = &[(1, 3, 14, 12, pal::ROCK_LIGHT), (1, 3, 14, 4, pal::PAPER), (7, 7, 2, 6, pal::ACCENT), (3, -3, 2, 6, pal::PAPER), (11, -3, 2, 6, pal::PAPER), (3, -5, 2, 2, pal::CROP), (11, -5, 2, 2, pal::CROP)];
const ANVIL: &[Rect] = &[(1, 4, 14, 4, pal::ROCK_DARK), (5, 8, 6, 4, pal::ROCK_DARK), (3, 12, 10, 3, pal::ROCK), (2, 4, 12, 1, pal::ROCK_LIGHT)];
/// The altar's two candles, lit: a flame over each wick.
const ALTAR_FLAMES: &[Rect] = &[(3, -5, 2, 2, pal::FIRE + 2), (11, -5, 2, 2, pal::FIRE + 2)];
/// Two candles on a tavern table, lit: a stick of wax one sixteenth wide and three high, a flame on its top.
pub(super) const TABLE_CANDLES: &[Rect] = &[(3, 2, 1, 3, pal::PAPER), (3, 1, 1, 1, pal::FIRE + 2), (12, 2, 1, 3, pal::PAPER), (12, 1, 1, 1, pal::FIRE + 2)];
/// The two flames of the table candles and of the altar's candles, to put lights on.
pub(super) const TABLE_FLAMES: [Rect; 2] = [TABLE_CANDLES[1], TABLE_CANDLES[3]];
pub(super) const ALTAR_LIGHTS: [Rect; 2] = [ALTAR_FLAMES[0], ALTAR_FLAMES[1]];
/// The part of the flame a light sits in: the middle of its body.
pub(super) const FLAME_BODY: Rect = FLAMES[0][0];
/// The row of the embers.
pub(super) const EMBER_ROW: Rect = EMBERS[0];

pub(super) fn art(f: Furn) -> &'static [Rect] {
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
pub(super) fn rects(c: &mut Canvas, x: i32, y: i32, t: i32, list: &[Rect]) {
    for &(l, top, w, h, col) in list {
        let (x0, y0) = (x + l as i32 * t / 16, y + top as i32 * t / 16);
        c.fill(x0, y0, x + (l + w) as i32 * t / 16 - x0, y + (top + h) as i32 * t / 16 - y0, col);
    }
}

/// The small variations of one piece, drawn over its art from the room's seed: a knot in a counter's
/// front, a cloth of one of the trim colours on a table, the colour of a jar on a shelf, a stave on a barrel.
pub(super) fn detail(f: Furn, d: &mut Dice) -> Option<Rect> {
    match f {
        Furn::Counter => Some((d.below(12) as i8 + 2, 9, 1, 2, pal::WOOD)),
        Furn::Table => Some((2, 3, 12, 3, pal::TRIM + d.below(8) as u8)),
        Furn::Shelf => {
            let jar = [pal::CROP, pal::ACCENT, pal::WATER, pal::ROCK_LIGHT, pal::PAPER][d.below(5) as usize];
            Some((11, -9, 3, 4, jar))
        }
        Furn::Barrel => Some((4, 7, 8, 1, pal::WOOD)),
        _ => None,
    }
}

/// What a hearth shows of its fire at the counter `anim`: the flame's four frames for a hearth or a forge,
/// the row of embers, nothing for any other fire or none.
pub(super) fn fire_art(fire: Option<Fire>, anim: u64) -> &'static [Rect] {
    match fire {
        Some(Fire::Hearth | Fire::Forge) => FLAMES[flame_frame(anim)],
        Some(Fire::Embers) => EMBERS,
        _ => &[],
    }
}

/// Every rectangle of one piece, in the order they are drawn. `wares` is the town's own things lying on a table,
/// counter or shelf (`lay_on`): then the art is drawn without its painted wares. `flame` is the hearth's fire
/// (`fire_art`), `lit` the candles on a table or an altar.
pub(super) fn parts(f: Furn, d: &mut Dice, wares: Option<Vec<Rect>>, flame: &[Rect], lit: bool) -> Vec<Rect> {
    let base = match (&wares, f) {
        (Some(_), Furn::Table) => &TABLE[..4],
        (Some(_), Furn::Shelf) => &SHELF[..4],
        _ => art(f),
    };
    let mut out = base.to_vec();
    out.extend(detail(f, d));
    out.extend(wares.into_iter().flatten());
    if f == Furn::Hearth {
        out.extend_from_slice(flame);
    }
    if lit {
        out.extend_from_slice(if f == Furn::Altar { ALTAR_FLAMES } else { TABLE_CANDLES });
    }
    out
}

/// A number that tells one list of rectangles from another.
pub(super) fn signature(list: &[Rect]) -> u64 {
    list.iter().fold(0xCBF2_9CE4_8422_2325, |h, &(l, t, w, ht, c)| {
        [l as u8, t as u8, w as u8, ht as u8, c].iter().fold(h, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01B3))
    })
}

/// A rectangle's box in pixels of the tile at size `t`: left, top, right, bottom, as `rects` computes it.
pub(super) fn pixels(&(l, top, w, h, _): &Rect, t: i32) -> (i32, i32, i32, i32) {
    (l as i32 * t / 16, top as i32 * t / 16, (l as i32 + w as i32) * t / 16, (top as i32 + h as i32) * t / 16)
}

/// The box of a piece in tile pixels, at least the tile itself: left, top, right, bottom.
pub(super) fn bounds(list: &[Rect], t: i32) -> (i32, i32, i32, i32) {
    list.iter().fold((0, 0, t, t), |(x0, y0, x1, y1), r| {
        let (a, b, c, d) = pixels(r, t);
        (x0.min(a), y0.min(b), x1.max(c), y1.max(d))
    })
}

/// The picture of a piece: its rectangles in a cell as big as `bounds`, clear where nothing is drawn, and the
/// foot (the middle of the tile's bottom edge) inside it.
pub(super) fn cell(list: &[Rect], t: i32) -> art::Cell {
    let (x0, y0, x1, y1) = bounds(list, t);
    let mut cell = art::Cell::new(x1 - x0, y1 - y0);
    for r in list {
        let (a, b, c, d) = pixels(r, t);
        cell.rect(a - x0, b - y0, c - a, d - b, r.4);
    }
    cell
}
