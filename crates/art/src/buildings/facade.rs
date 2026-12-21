//! Facades: one whole building as a single cell. The bottom tile row is the wall, with its doors
//! and windows; every row above it is roof. The top tile row is free space for a chimney, a sign
//! and the ridge, which rises up to half a tile above the footprint. The foot is the bottom edge.

use super::sign::draw_sign;
use crate::cell::{Cell, Dice, Pen};
use present::palette as p;

/// What the wall row is built of.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum WallKind {
    Stone,
    Timber,
    Boards,
    Clay,
}

/// What the roof is laid with.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum RoofKind {
    Thatch,
    Shingle,
    Slate,
}

/// The door in the wall.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum DoorKind {
    Plain,
    Double,
    Arch,
    Shop,
}

/// Everything that tells one facade from another. The seed decides the small details: the stones,
/// the planks, the straw, the shutters and the moss.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct FacadeArt {
    pub wall: WallKind,
    pub roof: RoofKind,
    /// Tile column of the chimney, counted from the left.
    pub chimney: Option<u8>,
    /// Whether the chimney shows smoke (a marker only; particles come later).
    pub smoke: bool,
    /// Eight rows of eight bits, bit 7 the left pixel: an icon drawn on a sign board.
    pub sign: Option<[u8; 8]>,
    /// Tile column of the door, counted from the left.
    pub door_col: u8,
    pub door: DoorKind,
    /// 0 clean to 3 worn: moss, a patched roof, a crooked shutter and cracks in the wall.
    pub wear: u8,
    pub snow: bool,
    /// Whether the windows show light.
    pub lit: bool,
    pub seed: u64,
}

/// Dice salts of this file, apart from the other drawings: wall 50, roof 51, windows 52,
/// moss 53, cracks 54, snow 55.
const SALT_WALL: u64 = 50;
const SALT_ROOF: u64 = 51;
const SALT_WINDOWS: u64 = 52;
const SALT_MOSS: u64 = 53;
const SALT_CRACKS: u64 = 54;
const SALT_SNOW: u64 = 55;

/// A whole building: a footprint of `w_tiles` by `h_tiles` tiles, `size` pixels per tile. The cell
/// is `w_tiles * size` wide and `(h_tiles + 1) * size` tall: one tile row above the footprint.
pub fn building(f: &FacadeArt, w_tiles: u8, h_tiles: u8, size: i32) -> Cell {
    let (wt, ht, s) = (w_tiles.max(1) as i32, h_tiles.max(1) as i32, size.max(1));
    let (ws, wy) = (wt * s, ht * s);
    let mut c = Cell::new(ws, wy + s);
    let door_col = (f.door_col as i32).min(wt - 1);
    draw_wall(&mut c, f, wt, door_col, wy, s);
    // The eave throws a shadow onto the top of the wall.
    c.rect(0, wy, ws, (s / 8).max(1), p::SHADE);
    draw_roof(&mut c, f, wt, ht, s);
    if f.snow {
        snow(&mut c, ws, wy, s, f.seed, eave_round(f.roof, s));
    }
    if let Some(col) = f.chimney {
        chimney(&mut c, f.smoke, col as i32, wt, s, wy);
    }
    if let Some(icon) = f.sign {
        draw_sign(&mut c, icon, 2 * door_col + 1 < wt, s);
    }
    c
}

/// The radius of the rounded bottom corners of the roof; zero where the roof has square corners.
fn eave_round(roof: RoofKind, s: i32) -> i32 {
    if roof == RoofKind::Thatch {
        (s / 4).max(2)
    } else {
        0
    }
}

/// The height of the roof's top edge at column `x`: a gable, a tile row's worth above the wall at
/// the edges and half a tile above the footprint at the ridge.
fn ridge(x: i32, ws: i32, s: i32) -> i32 {
    let g = ws - (2 * x + 1 - ws).abs();
    s - s * g / (2 * ws)
}

/// Whether the pixel lies outside a roof whose bottom corners are cut round with radius `rc`.
fn outside_eave(x: i32, y: i32, ws: i32, wy: i32, rc: i32) -> bool {
    let m = x.min(ws - 1 - x);
    let cy = wy - rc;
    if m >= rc || y < cy {
        return false;
    }
    let (dx, dy) = (rc - m, y - cy);
    dx * dx + dy * dy > rc * rc
}

/// Fills the circle at (cx, cy) with radius `r`, down to row `last`.
fn round(c: &mut Cell, cx: i32, cy: i32, r: i32, col: u8, last: i32) {
    for y in (cy - r)..=last {
        for x in (cx - r)..=(cx + r) {
            let (dx, dy) = (x - cx, y - cy);
            if dx * dx + dy * dy <= r * r {
                c.set(x, y, col);
            }
        }
    }
}

/// The wall row: the wall kind, the windows on every tile but the door's, the door and, when worn,
/// the cracks.
fn draw_wall(c: &mut Cell, f: &FacadeArt, wt: i32, door_col: i32, y0: i32, s: i32) {
    let ws = wt * s;
    let mut d = Dice::new(f.seed, SALT_WALL);
    match f.wall {
        WallKind::Stone => {
            for i in 0..wt {
                let tile = super::wall(f.seed.wrapping_add(i as u64 * 131), s);
                c.blit(&tile, i * s, y0);
            }
        }
        WallKind::Timber => timber(c, &mut d, wt, y0, s),
        WallKind::Boards => boards(c, &mut d, ws, y0, s),
        WallKind::Clay => clay(c, &mut d, ws, y0, s),
    }
    let mut wd = Dice::new(f.seed, SALT_WINDOWS);
    let glass = if f.lit { p::WINDOW_LIT } else { p::WINDOW };
    let mut first = true;
    for i in 0..wt {
        let shutters = wd.chance(1, 2);
        if i == door_col {
            continue;
        }
        // The first window of a worn wall has the crooked shutter.
        let crooked = first && f.wear >= 3;
        first = false;
        window(c, i * s, y0, s, glass, shutters || crooked, crooked);
    }
    draw_door(c, f, door_col * s, y0, s);
    if f.wear >= 3 {
        let mut kd = Dice::new(f.seed, SALT_CRACKS);
        for _ in 0..3 {
            let mut x = kd.below(ws as u32);
            let mut y = y0 + s / 4 + kd.below((s / 2).max(1) as u32);
            for _ in 0..(s / 4).max(2) {
                c.set(x, y, p::INK);
                x += kd.pick(&[-1, 0, 0, 1]);
                y += 1;
            }
        }
    }
}

/// Timber framing: plaster between dark posts at every tile edge, a top beam, a mid rail and a
/// diagonal brace in some tiles, chosen by the dice.
fn timber(c: &mut Cell, d: &mut Dice, wt: i32, y0: i32, s: i32) {
    let ws = wt * s;
    c.rect(0, y0, ws, s, p::PLASTER + 1);
    for _ in 0..(ws * s / 12).max(1) {
        let (x, y) = (d.below(ws as u32), y0 + d.below(s as u32));
        let col = if d.chance(1, 2) { p::PLASTER } else { p::PLASTER + 2 };
        c.set(x, y, col);
    }
    let (bw, rail) = ((s / 10).max(2), y0 + s / 2);
    for i in 0..wt {
        c.rect(i * s, y0, bw, s, p::WOOD);
    }
    // The post at the right corner stands inside the cell.
    c.rect(ws - bw, y0, bw, s, p::WOOD);
    c.rect(0, y0, ws, bw, p::WOOD);
    c.rect(0, rail, ws, bw, p::WOOD);
    let t = (s / 16).max(1);
    for i in 0..wt {
        let (l, r) = (i * s + bw, i * s + s - bw);
        let (a, b) = if d.chance(1, 2) { (l, r) } else { (r, l) };
        let (w, h) = (c.w, c.h);
        Pen::new(c, w, h).line(a, rail + bw, b, y0 + s - 1, t, p::WOOD);
    }
}

/// Upright boards: mid-wood planks with a dark seam and a light edge, some with a knot.
fn boards(c: &mut Cell, d: &mut Dice, ws: i32, y0: i32, s: i32) {
    let pw = (s / 4).max(3);
    for x in (0..ws).step_by(pw as usize) {
        c.rect(x, y0, pw, s, p::WOOD + 1);
        c.rect(x, y0, 1, s, p::WOOD);
        c.rect(x + 1, y0, 1, s, p::WOOD + 2);
        if d.chance(1, 3) {
            let ky = y0 + s / 4 + d.below((s / 2).max(1) as u32);
            c.rect(x + pw / 2, ky, 2, 1, p::WOOD);
        }
    }
}

/// Clay render: plaster with uneven dark and mid blotches, and a wooden plinth at the foot.
fn clay(c: &mut Cell, d: &mut Dice, ws: i32, y0: i32, s: i32) {
    c.rect(0, y0, ws, s, p::PLASTER + 1);
    for _ in 0..(ws * s / 16).max(1) {
        let (x, y) = (d.below(ws as u32), y0 + d.below(s as u32));
        let col = if d.chance(1, 2) { p::PLASTER } else { p::PLASTER + 2 };
        c.rect(x, y, 2, 1, col);
    }
    let base = (s / 6).max(2);
    c.rect(0, y0 + s - base, ws, base, p::WOOD);
}

/// A window in the tile at `tx`: a frame, a pane of glass with a cross, a sill, and shutters when
/// asked. A crooked shutter hangs by its top and leans out by one pixel.
fn window(c: &mut Cell, tx: i32, y0: i32, s: i32, glass: u8, shutters: bool, crooked: bool) {
    let t = (s / 16).max(1);
    let (x0, x1) = (tx + s * 2 / 7, tx + s * 5 / 7);
    let (y0w, y1w) = (y0 + s / 5, y0 + s * 11 / 20);
    let (w, h) = (x1 - x0, y1w - y0w);
    if shutters {
        let sw = (s / 8).max(2);
        let (lx, dx, dy) = (x0 - t - sw, if crooked { -1 } else { 0 }, if crooked { s / 10 } else { 0 });
        c.rect(lx + dx, y0w - t + dy, sw, h + 2 * t - dy, p::WOOD + 1);
        c.rect(x1 + t, y0w - t, sw, h + 2 * t, p::WOOD + 1);
    }
    c.rect(x0 - t, y0w - t, w + 2 * t, h + 2 * t, p::WOOD);
    c.rect(x0, y0w, w, h, glass);
    c.rect(x0 + w / 2, y0w, t, h, p::WOOD);
    c.rect(x0, y0w + h / 2, w, t, p::WOOD);
    c.rect(x0 - 2 * t, y1w + t, w + 4 * t, t, p::WOOD + 2);
}

/// The dark frame of a door, `t` pixels wide, around the rectangle (x0, top) to (x1, bot).
fn frame(c: &mut Cell, (x0, top, x1, bot): (i32, i32, i32, i32), t: i32) {
    c.rect(x0 - t, top - t, x1 - x0 + 2 * t, bot - top + t, p::WOOD);
}

/// Planks of a door leaf between (x0, top) and (x1, bot), with a light edge, dark seams and an iron
/// handle at column `hx`.
fn planks(c: &mut Cell, (x0, top, x1, bot): (i32, i32, i32, i32), hx: i32, t: i32) {
    c.rect(x0, top, x1 - x0, bot - top, p::WOOD + 1);
    let pw = ((x1 - x0) / 3).max(2);
    for x in (x0 + pw..x1).step_by(pw as usize) {
        c.rect(x, top, 1, bot - top, p::WOOD);
        c.rect(x + 1, top, 1, bot - top, p::WOOD + 2);
    }
    c.rect(x0, top, 1, bot - top, p::WOOD + 2);
    c.rect(hx, (top + bot) / 2, t, 2 * t, p::INK);
}

/// The door in the tile at `dx`, of the kind the facade gives.
fn draw_door(c: &mut Cell, f: &FacadeArt, dx: i32, y0: i32, s: i32) {
    let t = (s / 16).max(1);
    let bot = y0 + s;
    match f.door {
        DoorKind::Plain => {
            let (x0, x1, top) = (dx + s / 5, dx + s - s / 5, y0 + s / 3);
            frame(c, (x0, top, x1, bot), t);
            planks(c, (x0, top, x1, bot), x1 - 2 * t, t);
        }
        DoorKind::Double => {
            let (x0, x1, top) = (dx + s / 8, dx + s - s / 8, y0 + s / 3);
            let cx = (x0 + x1) / 2;
            frame(c, (x0, top, x1, bot), t);
            planks(c, (x0, top, cx, bot), cx - 2 * t, t);
            planks(c, (cx, top, x1, bot), cx + t, t);
            c.rect(cx - t / 2, top, t, bot - top, p::WOOD);
        }
        DoorKind::Arch => {
            let (x0, x1) = (dx + s / 5, dx + s - s / 5);
            let r = (x1 - x0) / 2;
            let (cx, top) = (x0 + r, y0 + s / 4);
            let cy = top + r;
            round(c, cx, cy, r + t, p::ROCK, cy);
            c.rect(x0 - t, cy, x1 - x0 + 2 * t, bot - cy, p::ROCK);
            round(c, cx, cy, r, p::WOOD + 1, cy);
            c.rect(x0, cy, x1 - x0, bot - cy, p::WOOD + 1);
            c.rect(cx, top, t, bot - top, p::WOOD);
            c.rect(x0 - t, bot - t, x1 - x0 + 2 * t, t, p::ROCK_LIGHT);
            c.rect(x1 - 2 * t, cy, t, 2 * t, p::INK);
        }
        DoorKind::Shop => {
            let (x0, x1, top) = (dx + s / 5, dx + s - s / 5, y0 + s / 2);
            // The counter hatch sits above the door, with a shelf under it.
            let (hy, hh) = (y0 + s / 6, (s / 4).max(2));
            c.rect(x0 - t, hy - t, x1 - x0 + 2 * t, hh + 2 * t, p::WOOD);
            c.rect(x0, hy, x1 - x0, hh, if f.lit { p::WINDOW_LIT } else { p::SHADE });
            c.rect(x0 - 2 * t, hy + hh + t, x1 - x0 + 4 * t, t, p::WOOD + 2);
            frame(c, (x0, top, x1, bot), t);
            planks(c, (x0, top, x1, bot), x1 - 2 * t, t);
        }
    }
}

/// The roof: its rows of the kind given, the eave, the moss and patches when worn, and the lit
/// top edge. Its pixels are copied into the cell only below the gable outline.
fn draw_roof(c: &mut Cell, f: &FacadeArt, wt: i32, ht: i32, s: i32) {
    let (ws, wy) = (wt * s, ht * s);
    let mut tex = Cell::new(ws, wy);
    let mut d = Dice::new(f.seed, SALT_ROOF);
    let (lit, patch) = match f.roof {
        RoofKind::Thatch => {
            thatch(&mut tex, s, &mut d);
            (p::THATCH + 3, p::WOOD + 1)
        }
        RoofKind::Shingle => {
            for r in 0..ht {
                for k in 0..wt {
                    let tile = super::roof(f.seed.wrapping_add(((r * wt + k) as u64) * 977), s);
                    tex.blit(&tile, k * s, r * s);
                }
            }
            (p::ROOF_LIGHT, p::SLATE + 1)
        }
        RoofKind::Slate => {
            slate(&mut tex, s);
            (p::SLATE + 3, p::THATCH + 1)
        }
    };
    if f.wear > 0 {
        let mut md = Dice::new(f.seed, SALT_MOSS);
        weather(&mut tex, f.wear, s, &mut md, patch);
    }
    let rc = eave_round(f.roof, s);
    for x in 0..ws {
        let top = ridge(x, ws, s);
        for y in top..wy {
            if !outside_eave(x, y, ws, wy, rc) {
                c.set(x, y, tex.get(x, y));
            }
        }
        if top < wy && !outside_eave(x, top, ws, wy, rc) {
            c.set(x, top, lit);
        }
    }
}

/// Thatch: bands of straw with a seam at each band's top, a thick dark eave along the bottom, and
/// short straw strokes.
fn thatch(tex: &mut Cell, s: i32, d: &mut Dice) {
    let (ws, wy) = (tex.w, tex.h);
    let (band, rc) = ((s / 4).max(2), (s / 4).max(2));
    let eave = wy - rc;
    for (k, y) in (0..eave).step_by(band as usize).enumerate() {
        tex.rect(0, y, ws, band, if k % 2 == 0 { p::THATCH + 1 } else { p::THATCH + 2 });
        tex.rect(0, y, ws, 1, p::THATCH);
    }
    tex.rect(0, eave, ws, rc, p::THATCH);
    tex.rect(0, eave, ws, 1, p::THATCH + 2);
    for _ in 0..(ws * eave.max(1) / (s * s)).max(1) * 4 {
        let (x, y) = (d.below(ws as u32), d.below(eave.max(1) as u32));
        let col = if d.chance(1, 2) { p::THATCH + 3 } else { p::THATCH };
        tex.set(x, y, col);
        tex.set(x + 1, y + 1, col);
    }
}

/// Slate: courses of stone with a light top edge and a dark bottom seam, the joints offset every
/// other course.
fn slate(tex: &mut Cell, s: i32) {
    let (ws, wy) = (tex.w, tex.h);
    let (row, sw) = ((s / 4).max(3), (s / 4).max(3) * 2);
    for (k, y) in (0..wy).step_by(row as usize).enumerate() {
        let shift = if k % 2 == 0 { 0 } else { sw / 2 };
        tex.rect(0, y, ws, row, p::SLATE + 1);
        for x in (shift - sw..ws).step_by(sw as usize) {
            tex.rect(x, y, 1, row, p::SLATE);
        }
        tex.rect(0, y, ws, 1, p::SLATE + 2);
        tex.rect(0, y + row - 1, ws, 1, p::SLATE);
    }
}

/// Wear on the roof: moss flecks (a few at wear 1, more at 2 and up) and, from wear 2, a patch of
/// another material's colour.
fn weather(tex: &mut Cell, wear: u8, s: i32, d: &mut Dice, patch: u8) {
    let (ws, wy) = (tex.w, tex.h);
    let top = s / 2;
    let span = (wy - top).max(1) as u32;
    let spots = if wear >= 2 { 22 } else { 8 };
    for _ in 0..spots {
        let (x, y) = (d.below(ws as u32), top + d.below(span));
        tex.set(x, y, p::GRASS_ALT);
        if d.chance(1, 2) {
            tex.set(x + 1, y, p::GRASS_ALT);
        }
    }
    if wear >= 2 {
        let (pw, ph) = ((s / 2).max(2), (s / 3).max(2));
        let x = d.below((ws - pw).max(1) as u32);
        let y = wy / 3 + d.below((wy - wy / 3 - ph).max(1) as u32);
        tex.rect(x, y, pw, ph, patch);
    }
}

/// Snow on the roof's top surfaces, one or two pixels deep, and along the eave.
fn snow(c: &mut Cell, ws: i32, wy: i32, s: i32, seed: u64, rc: i32) {
    let mut d = Dice::new(seed, SALT_SNOW);
    let step = (s / 16).max(1);
    for x in 0..ws {
        let top = ridge(x, ws, s);
        let depth = step * (1 + d.below(2));
        for k in 0..depth {
            let y = top + k;
            if y < wy && !outside_eave(x, y, ws, wy, rc) {
                c.set(x, y, if k == 0 { p::SNOW } else { p::SNOW + 1 });
            }
        }
        if d.chance(1, 2) && !outside_eave(x, wy - 1, ws, wy, rc) {
            c.set(x, wy - 1, p::SNOW + 1);
        }
    }
}

/// A stone chimney at tile column `col`, rising from the top row down into the roof, with a cap and
/// courses. With `smoke`, three puffs of smoke mark the top.
fn chimney(c: &mut Cell, smoke: bool, col: i32, wt: i32, s: i32, wy: i32) {
    let col = col.min(wt - 1).max(0);
    let cw = (s / 4).max(3);
    let x0 = col * s + s / 3;
    let x1 = x0 + cw;
    let (top, bot) = (s / 4, (s * 5 / 4).min(wy));
    c.rect(x0, top, cw, bot - top, p::ROCK);
    c.rect(x0, top, 1, bot - top, p::ROCK_LIGHT);
    c.rect(x1 - 1, top, 1, bot - top, p::ROCK_DARK);
    let mut y = top + s / 6;
    while y < bot {
        c.rect(x0, y, cw, 1, p::ROCK_DARK);
        y += (s / 6).max(2);
    }
    c.rect(x0 - 1, top, cw + 2, (s / 12).max(1), p::ROCK_DARK);
    if smoke {
        let cx = x0 + cw / 2;
        for (dx, dy, r) in [(0, s / 8, s / 10), (s / 6, s / 24, s / 12), (-s / 7, s / 28, s / 13)] {
            let r = r.max(1);
            round(c, cx + dx, dy, r, p::FIRE + 3, dy + r);
        }
    }
}
