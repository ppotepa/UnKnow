//! Draws a room: wooden floor, walls, the doorway and the furniture. The furniture's art is in `furniture`: each
//! piece is a short list of rectangles. The room is drawn two ways: flat (`room_with`), and as the depth list
//! takes it: the floor, the side and bottom walls and the door flat (`floor`), the back wall as one strip and each
//! piece as a picture of its own (`layers`), so that a person north of a table stands behind it, with the places
//! of the room's lights (`glows`) taken from the same art.

mod furniture;
#[cfg(test)]
mod tests;

use crate::room::{Furn, Room};
use crate::view::sprites::{self, SpriteKey};
use crate::view::{Layer, What};
use art::cell::Dice;
use furniture::{bounds, fire_art, flame_frame, parts, rects, signature, Rect};
use present::canvas::Canvas;
use present::lighting::Fire;
use present::palette as pal;
use present::tiles::{self, TileArt};
use world::things::{At, Kind, Things};
use world::Pos;

/// Where the room's corner goes in the world's picture: centred when it fits, else
/// following the player, in a view of `(w, h)` world pixels. Returns the room pixel
/// at the view's top left. Three quarters of a tile are kept below the room, and it
/// stands three eighths of a tile down from the middle.
pub fn camera(r: &Room, px: i32, py: i32, t: i32, (w, h): (i32, i32)) -> (i32, i32) {
    let fit = |size: i32, screen: i32, at: i32| if size <= screen { (size - screen) / 2 } else { (at - screen / 2).clamp(0, size - screen) };
    (fit(r.w * t, w, px), fit(r.h * t, h - 3 * t / 4, py) - 3 * t / 8)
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

/// The rectangles of what lies on a table, counter or shelf, in the tile's sixteenths.
fn lay_on(f: Furn, items: &[(Kind, u16)]) -> Vec<Rect> {
    let mut out = Vec::new();
    let mut slot = 0i32;
    for &(k, qty) in items {
        let (w, h, col) = lying_art(k);
        for _ in 0..if k == Kind::Loaf { qty.min(3) } else { 1 } {
            let (l, top) = match f {
                Furn::Shelf => (2 + 4 * (slot % 3), [-8, -2, 5][(slot / 3 % 3) as usize]),
                Furn::Counter => (1 + 4 * (slot % 4), -2),
                _ => (1 + 4 * (slot % 3), if slot < 3 { 4 } else { 6 }),
            };
            out.push((l as i8, top as i8, w, h, col));
            slot += 1;
        }
    }
    out
}

/// One tile of the room drawn flat, at `(x, y)` on the canvas: the back wall (with its windows), the plain side
/// and bottom walls, the doorway, or the wooden floor.
fn tile_at(c: &mut Canvas, r: &Room, (tx, ty): (i32, i32), (x, y): (i32, i32), t: i32) {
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

/// The room's seed for the small variations of its furniture.
fn seed_of(r: &Room) -> u64 {
    u64::from(r.place.0).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

/// A tavern has a counter and tables; a home has tables and no counter, a store counters and no tables.
fn is_tavern(r: &Room) -> bool {
    r.things.iter().any(|&(f, _)| f == Furn::Counter) && r.things.iter().any(|&(f, _)| f == Furn::Table)
}

/// Every rectangle of the piece `f` standing at `p`, in drawing order, and a number for the look of its fire and
/// candles (0 none, 1 to 4 the flame's frame, 5 embers, plus 128 when candles are lit on it). `living` is
/// the town's things, drawn on tables, counters and shelves when given; `fire` the hearth's, `candles` whether
/// the candles of the room are lit (on the tavern's tables and the altar).
fn piece(r: &Room, (f, p): (Furn, Pos), living: Option<&Things>, anim: u64, fire: Option<Fire>, candles: bool) -> (Vec<Rect>, u8) {
    let mut d = Dice::new(seed_of(r), u64::from(p.x as u32) * 64 + u64::from(p.y as u32));
    let wares = living.filter(|_| matches!(f, Furn::Table | Furn::Counter | Furn::Shelf)).map(|things| lay_on(f, &lying(things, r.place, p)));
    let fire = if f == Furn::Hearth { fire } else { None };
    let lit = candles && (f == Furn::Altar || (f == Furn::Table && is_tavern(r)));
    let look = match fire {
        Some(Fire::Hearth | Fire::Forge) => 1 + flame_frame(anim) as u8,
        Some(Fire::Embers) => 5,
        _ => 0,
    };
    (parts(f, &mut d, wares, fire_art(fire, anim), lit), look | if lit { 0x80 } else { 0 })
}

/// The floor, the side and bottom walls and the door, flat: what `room_with` draws, without the back wall
/// (row 0, which `layers` has as a strip) and without the furniture.
pub(crate) fn floor(c: &mut Canvas, r: &Room, cam: (i32, i32), t: i32, area: (i32, i32, i32, i32)) {
    c.fill(area.0, area.1, area.2, area.3, pal::INK);
    for ty in 1..r.h {
        for tx in 0..r.w {
            tile_at(c, r, (tx, ty), (tx * t - cam.0, ty * t - cam.1), t);
        }
    }
}

/// The back wall, row 0 of the room, as one picture `w * t` by `t`, the windows as the wall art draws them.
fn wall_strip(r: &Room, t: i32) -> art::Cell {
    let mut frame = platform::Frame::new((r.w * t) as usize, t as usize);
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(art::CLEAR);
        for tx in 0..r.w {
            tile_at(&mut c, r, (tx, 0), (tx * t, 0), t);
        }
    }
    art::Cell { w: r.w * t, h: t, px: frame.pixels }
}

/// The room's standing things as layers of the depth list, in room pixels: the back wall as one strip (its foot at
/// `y = t`, rank 0), each piece of furniture as a picture drawn once with its wares and details (rank 1, its foot
/// the middle of its tile's bottom edge, so a person north of it, rank 3 with a smaller base, is behind it), the
/// hearth's fire when `fire` is one, the candles on the tavern's tables and the altar when `candles`.
pub(crate) fn layers(r: &Room, t: i32, living: Option<&Things>, anim: u64, fire: Option<Fire>, candles: bool) -> Vec<Layer> {
    let mut out = Vec::with_capacity(r.things.len() + 1);
    let strip = sprites::sprite(SpriteKey::Furn(u8::MAX, r.w as u64, 0, t), || wall_strip(r, t));
    out.push(Layer { base: t, rank: 0, x: 0, what: What::Sprite(strip, 0, t) });
    for &(f, p) in &r.things {
        let (list, look) = piece(r, (f, p), living, anim, fire, candles);
        let (x0, y0, _, _) = bounds(&list, t);
        let cell = sprites::sprite(SpriteKey::Furn(f as u8, signature(&list), look, t), || furniture::cell(&list, t));
        out.push(Layer { base: (p.y + 1) * t, rank: 1, x: p.x * t + t / 2, what: What::Sprite(cell, t / 2 - x0, t - y0) });
    }
    out
}

/// The middle of a rectangle's span between `a` and `b` sixteenths, in pixels of the tile.
fn mid((a, b): (i8, i8), t: i32) -> i32 {
    (a as i32 * t / 16 + b as i32 * t / 16).div_euclid(2)
}

/// Where the room's lights are, in room pixels: `x`, `y` the ground under the light (the foot of its tile, for
/// the back-wall windows the wall's foot) and `h` the height of its centre above it. The hearth's flame (or its
/// embers) by `fire`, a flame on each table candle of a tavern and each altar candle when `candles`, and each
/// back-wall window at `tx % 3 == 0` (the wall art's own rule). The places are those of the art in `layers`.
pub(crate) fn glows(r: &Room, t: i32, fire: Option<Fire>, candles: bool) -> Vec<crate::view::sources::Glow> {
    use crate::view::sources::{Glow, GlowKind};
    let mut out = Vec::new();
    let tavern = is_tavern(r);
    for &(f, p) in &r.things {
        let (foot, left) = ((p.y + 1) * t, p.x * t);
        // A light of the piece: the middle of the rectangle's columns and rows, as a glow of that kind.
        let on = |rect: Rect, kind: GlowKind| {
            let (l, top, w, h, _) = rect;
            Glow { x: left + mid((l, l + w), t), y: foot, h: t - mid((top, top + h), t), kind }
        };
        match f {
            Furn::Hearth => match fire {
                Some(k @ (Fire::Hearth | Fire::Forge)) => out.push(on(furniture::FLAME_BODY, GlowKind::Fire(k))),
                Some(Fire::Embers) => out.push(on(furniture::EMBER_ROW, GlowKind::Fire(Fire::Embers))),
                _ => {}
            },
            Furn::Table if candles && tavern => out.extend(furniture::TABLE_FLAMES.map(|c| on(c, GlowKind::Fire(Fire::Candle)))),
            Furn::Altar if candles => out.extend(furniture::ALTAR_LIGHTS.map(|c| on(c, GlowKind::Fire(Fire::Candle)))),
            _ => {}
        }
    }
    for tx in 1..r.w - 1 {
        if tx % 3 == 0 {
            out.push(Glow { x: tx * t + t / 2, y: t, h: 3 * t / 4, kind: GlowKind::Window });
        }
    }
    out
}

/// The same flat, drawing the things on tables, counters and shelves from the town's things when
/// they are given, and as the furniture's own art shows them otherwise. `anim` is the game's
/// animation counter: the hearth's flame takes its frame from it (`flame_frame`).
/// Kept as the reference the depth-list drawing is checked against.
#[cfg(test)]
pub fn room_with(c: &mut Canvas, r: &Room, cam: (i32, i32), t: i32, area: (i32, i32, i32, i32), living: Option<&Things>, anim: u64) {
    c.fill(area.0, area.1, area.2, area.3, pal::INK);
    for ty in 0..r.h {
        for tx in 0..r.w {
            tile_at(c, r, (tx, ty), (tx * t - cam.0, ty * t - cam.1), t);
        }
    }
    for &(f, p) in &r.things {
        let (list, _) = piece(r, (f, p), living, anim, Some(Fire::Hearth), false);
        rects(c, p.x * t - cam.0, p.y * t - cam.1, t, &list);
    }
}
