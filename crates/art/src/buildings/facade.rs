//! Facades: one whole building as a single cell. The bottom tile row is the wall, with its doors
//! and windows; every row above it is roof. The top tile row is free space for a chimney, a sign
//! and the ridge, which rises up to half a tile above the footprint. The foot is the bottom edge.

use super::brush::{odd, Brush};
use super::sign::draw_sign;
use super::{openings, roofs, walls};
use crate::cell::{Cell, Dice, CLEAR};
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

/// Dice salt of the windows.
const SALT_WINDOWS: u64 = 52;

/// A whole building: a footprint of `w_tiles` by `h_tiles` tiles, `size` pixels per tile. The cell
/// is `w_tiles * size` wide and `(h_tiles + 1) * size` tall: one tile row above the footprint.
pub fn building(f: &FacadeArt, w_tiles: u8, h_tiles: u8, size: i32) -> Cell {
    let (wt, ht, s) = (w_tiles.max(1) as i32, h_tiles.max(1) as i32, size.max(1));
    let mut c = Cell::new(wt * s, (ht + 1) * s);
    let door_col = (f.door_col as i32).min(wt - 1);
    draw_wall(&mut Brush { cell: &mut c, s, seed: f.seed }, f, wt, door_col, ht * 64);
    draw_roof(&mut c, f, wt, ht, s);
    let mut b = Brush { cell: &mut c, s, seed: f.seed };
    if f.snow {
        let ws = wt * 64;
        roofs::snow(&mut b, ht * 64, |x| ridge(x, ws));
    }
    if let Some(col) = f.chimney {
        let col = (col as i32).min(wt - 1);
        roofs::chimney(&mut b, col * 64 + 22, (ht * 64).min(84), f.smoke);
    }
    if let Some(icon) = f.sign {
        draw_sign(&mut c, icon, 2 * door_col + 1 < wt, s);
    }
    c
}

/// The radius of the rounded bottom corners of the roof, in units; zero where the corners are square.
fn eave_round(roof: RoofKind) -> i32 {
    if roof == RoofKind::Thatch {
        16
    } else {
        0
    }
}

/// The height of the roof's top edge at a column of units: a gable, a tile row's worth above the wall
/// at the edges and half a tile above the footprint at the ridge.
fn ridge(x: i32, ws: i32) -> i32 {
    let g = ws - (2 * x + 1 - ws).abs();
    64 - 32 * g / ws
}

/// Whether the point lies outside a roof whose bottom corners are cut round with radius `rc`.
fn outside_eave(x: i32, y: i32, ws: i32, wy: i32, rc: i32) -> bool {
    let m = x.min(ws - 1 - x);
    let cy = wy - rc;
    if m >= rc || y < cy {
        return false;
    }
    let (dx, dy) = (rc - m, y - cy);
    dx * dx + dy * dy > rc * rc
}

/// The wall row: the wall kind, the windows on every tile but the door's, the door and, when worn,
/// the cracks; over all of it the shadow of the eave.
fn draw_wall(b: &mut Brush, f: &FacadeArt, wt: i32, door_col: i32, y: i32) {
    let ws = wt * 64;
    match f.wall {
        WallKind::Stone => {
            walls::stones(b, 0, y, ws, 64);
            walls::moss(b, y + 63, 122);
        }
        WallKind::Timber => walls::timber(b, wt, y),
        WallKind::Boards => walls::boards(b, y),
        WallKind::Clay => walls::clay(b, y),
    }
    // The corners of the house: the left one takes the light, the right one turns away.
    walls::beam(b, 0, y, 4, 60);
    b.shade(ws - 7, y, 7, 62, |px, py, now| if odd(px, py) || px >= ws - 2 { p::WOOD } else { now });
    let mut wd = Dice::new(f.seed, SALT_WINDOWS);
    let mut first = true;
    for i in 0..wt {
        let shutters = wd.chance(1, 2);
        if i == door_col {
            continue;
        }
        // The first window of a worn wall has the crooked shutter.
        let crooked = first && f.wear >= 3;
        first = false;
        openings::window(b, i * 64, y, f.lit, shutters || crooked, crooked);
    }
    openings::door(b, f.door, door_col * 64, y, f.lit);
    if f.wear >= 3 {
        for k in 0..wt + 1 {
            let mut x = b.roll(123, k, 0) % ws;
            let mut at = y + 14 + b.roll(123, k, 1) % 30;
            for i in 0..18 {
                b.dot(x, at, p::WOOD);
                x += b.roll(124, k, i) % 3 - 1;
                at += 1;
            }
        }
    }
    // The eave throws its shadow on the top of the wall: solid under the boards, then thinning.
    b.shade(0, y, ws, 12, |px, py, now| {
        let at = py - y;
        let dark = if now == p::WINDOW_LIT { false } else { at < 6 || (at < 12 && odd(px, py)) };
        if dark {
            if at < 3 {
                p::WOOD
            } else {
                p::SHADE
            }
        } else {
            CLEAR
        }
    });
}

/// The roof: its covering, moss and patches, the shaded end, the barge boards along the gable and
/// the board along the eave. Its pixels are copied into the cell only below the gable outline.
fn draw_roof(c: &mut Cell, f: &FacadeArt, wt: i32, ht: i32, s: i32) {
    let mut tex = Cell::new(wt * s, ht * s);
    let mut t = Brush { cell: &mut tex, s, seed: f.seed };
    let patch = match f.roof {
        RoofKind::Thatch => {
            roofs::thatch(&mut t);
            (p::WOOD, p::WOOD + 1, p::WOOD + 2)
        }
        RoofKind::Shingle => {
            roofs::shingles(&mut t);
            (p::SLATE, p::SLATE + 1, p::SLATE + 2)
        }
        RoofKind::Slate => {
            roofs::slates(&mut t);
            (p::THATCH, p::THATCH + 1, p::THATCH + 2)
        }
    };
    roofs::weather(&mut t, f.wear, patch);
    let (ws, wy) = (wt * 64, ht * 64);
    // The darkest tone of the covering, for its shaded end and lower part.
    let dim = match f.roof {
        RoofKind::Thatch => p::THATCH,
        RoofKind::Shingle => p::ROOF_ALT,
        RoofKind::Slate => p::SLATE,
    };
    // Light from the upper left: the right end and the foot of the slope fall into shade.
    t.shade(0, wy - 30, ws, 30, |px, py, now| if py > wy - 16 && (px + 2 * py) % 4 == 0 && px > ws / 3 { dim } else { now });
    t.shade(ws - 22, 0, 22, wy, |px, py, now| if px > ws - 8 || odd(px, py) && (px > ws - 15 || py % 2 == 0) { dim } else { now });
    let rc = eave_round(f.roof);
    for px in 0..c.w {
        let x = px * 64 / s;
        let top = ridge(x, ws);
        let from = top * s / 64;
        for py in from..ht * s {
            let y = py * 64 / s;
            if outside_eave(x, y, ws, wy, rc) {
                continue;
            }
            let v = tex.get(px, py);
            let at = y - top;
            let edge = x.min(ws - 1 - x);
            // Barge boards along the gable, the ridge tiles, the board under the eave.
            let v = if f.roof != RoofKind::Thatch && at < 7 {
                match at {
                    0 => p::WOOD + 2,
                    1..=2 if x < ws / 2 => p::WOOD + 2,
                    1..=4 => p::WOOD + 1,
                    5 => p::WOOD,
                    _ => dim,
                }
            } else if f.roof == RoofKind::Thatch && at < 14 {
                match at {
                    0..=1 => p::THATCH + 3,
                    4..=5 | 10..=11 if (x + at) % 12 < 9 => p::WOOD + 2,
                    6 | 12 => p::WOOD,
                    _ if (x - at).rem_euclid(12) < 2 => p::WOOD + 1,
                    _ => p::THATCH + 2,
                }
            } else if f.roof != RoofKind::Thatch && edge < 5 {
                if edge == 0 {
                    p::WOOD
                } else if x < ws / 2 {
                    p::WOOD + 2
                } else {
                    p::WOOD + 1
                }
            } else if f.roof != RoofKind::Thatch && y >= wy - 7 {
                match wy - y {
                    7 => dim,
                    6 => p::WOOD + 2,
                    3..=5 => p::WOOD + 1,
                    _ => p::WOOD,
                }
            } else if rc > 0 && outside_eave(x, y + 2, ws, wy, rc) {
                p::WOOD
            } else {
                v
            };
            c.set(px, py, v);
        }
    }
}
