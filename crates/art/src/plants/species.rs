//! Tree species: a drawing per species, growth stage, season and sway, on see-through cells.
//! The crown is drawn on its own layer, so the season can recolour it and sway can move its top
//! third; the trunk and the ground shadow never move.

use super::lumps;
use crate::cell::{tier, Cell, Dice, Pen, CLEAR};
use present::palette as p;

/// The kinds of tree.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Species {
    Oak,
    Birch,
    Pine,
    Fruit,
    Old,
}

/// One tree: its species, growth 0..=4, season (0 spring, 1 summer, 2 autumn, 3 winter),
/// sway 0..=3 and seed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub struct TreeSpec {
    pub species: Species,
    pub growth: u8,
    pub season: u8,
    pub sway: u8,
    pub seed: u64,
}

const SPRING: u8 = 0;
const AUTUMN: u8 = 2;
const WINTER: u8 = 3;
const BIRCH_MID: u8 = p::LEAF_BIRCH + 1;
const WOOD_MID: u8 = p::WOOD + 1;

/// Cell width and height in percent of the full cell, by growth 0..=4.
const WIDTH_PCT: [i32; 5] = [35, 55, 75, 90, 100];
const HEIGHT_PCT: [i32; 5] = [25, 45, 65, 85, 100];

/// Horizontal shift in pixels of the crown's top third, by sway 0..=3.
const SWAY_DX: [i32; 4] = [0, 1, 0, -1];

/// The cell size of a tree at a native tile size.
fn dims(spec: &TreeSpec, size: i32) -> (i32, i32) {
    let (fw, fh) = match spec.species {
        Species::Oak | Species::Old => (size * 2, size * 3),
        Species::Birch | Species::Pine => (size * 3 / 2, size * 3),
        Species::Fruit => (size * 3 / 2, size * 2),
    };
    let g = spec.growth.min(4) as usize;
    ((fw * WIDTH_PCT[g] / 100).max(3), (fh * HEIGHT_PCT[g] / 100).max(5))
}

/// The foot of the trunk: its bottom middle pixel. The bottom row under it is ground shadow.
pub fn tree_foot(spec: &TreeSpec, size: i32) -> (i32, i32) {
    let (w, h) = dims(spec, size);
    (w / 2, h - 2)
}

/// Draws a tree in its cell.
pub fn tree_of(spec: &TreeSpec, size: i32) -> Cell {
    let (w, h) = dims(spec, size);
    let t = tier(size);
    let sapling = spec.growth == 0;
    let mut cell = Cell::new(w, h);
    let mut crown = Cell::new(w, h);
    let (mut d, mut e) = (Dice::new(spec.seed, 40), Dice::new(spec.seed, 41));
    shadow(&mut cell);
    let top = if sapling { h * 45 / 100 } else { trunk_of(spec.species).top * h / 128 };
    draw_trunk(&mut cell, spec.species, top, t, &mut e);
    {
        let mut pen = Pen::new(&mut crown, 96, 128);
        if sapling {
            sapling_crown(&mut pen, spec, &mut d);
        } else {
            grown_crown(&mut pen, spec, t, &mut d);
        }
    }
    if spec.season == AUTUMN && spec.species != Species::Pine {
        for _ in 0..(2 + t as u32) {
            let x = e.below(w as u32);
            cell.set(x, h - 1, if e.chance(1, 2) { p::LEAF_AUTUMN } else { p::LEAF_AUTUMN + 1 });
        }
    }
    let crown = sway_layer(&season_layer(&crown, spec.season, spec.seed), spec.sway);
    cell.blit(&crown, 0, 0);
    cell
}

/// One pixel row of ground shadow under the trunk foot.
fn shadow(cell: &mut Cell) {
    let half = (cell.w * 3 / 10).max(1);
    let (cx, y) = (cell.w / 2, cell.h - 1);
    cell.rect(cx - half, y, half * 2, 1, p::LEAF_ALT);
}

/// A trunk in units: its top, its half width, and its shaded and lit colours.
struct Trunk {
    top: i32,
    half: i32,
    dark: u8,
    light: u8,
}

fn trunk_of(species: Species) -> Trunk {
    match species {
        Species::Oak => Trunk { top: 80, half: 6, dark: p::WOOD, light: p::WOOD + 2 },
        Species::Old => Trunk { top: 56, half: 8, dark: p::WOOD, light: WOOD_MID },
        Species::Birch => Trunk { top: 70, half: 3, dark: p::PLASTER + 1, light: p::PLASTER + 2 },
        Species::Pine => Trunk { top: 92, half: 4, dark: WOOD_MID, light: p::WOOD + 2 },
        Species::Fruit => Trunk { top: 84, half: 4, dark: p::FENCE, light: p::TRUNK },
    }
}

/// The trunk from pixel row `top` down to the foot. Oak has a root flare, old trees a gnarled edge,
/// birches black dashes.
fn draw_trunk(cell: &mut Cell, species: Species, top: i32, t: u8, e: &mut Dice) {
    let tr = trunk_of(species);
    let (cx, base) = (cell.w / 2, cell.h - 2);
    let half = ((2 * tr.half * cell.w / 96) / 2).max(1);
    let top = top.clamp(0, base);
    for y in top..=base {
        let left = if species == Species::Old { cx - half - e.below(2) } else { cx - half };
        cell.rect(left, y, cx - left, 1, tr.dark);
        cell.rect(cx, y, half, 1, tr.light);
    }
    if species == Species::Oak {
        for y in base - 1..=base {
            cell.set(cx - half - 1, y, tr.dark);
            cell.set(cx + half, y, tr.light);
        }
    }
    if species == Species::Birch {
        for _ in 0..(2 + t as u32) {
            let y = top + e.below((base - top).max(1) as u32);
            let x = cx - half + e.below((2 * half) as u32);
            cell.set(x, y, p::INK);
            cell.set(x, y + 1, p::INK);
        }
    }
}

/// Lumps of a broad crown around the middle of the tree, the first one of radius `r0`.
fn broad(d: &mut Dice, n: i32, r0: i32) -> Vec<(i32, i32, i32)> {
    let mut c = vec![(48, 46, r0)];
    for _ in 0..n {
        let x = 48 + d.below(56) - 28;
        let y = 50 + d.below(44) - 30;
        c.push((x, y, 14 + d.below(8)));
    }
    c
}

/// Birch leaves: a dark outer layer and a lighter core on each lump.
fn birch(pen: &mut Pen, c: &[(i32, i32, i32)]) {
    for &(x, y, r) in c {
        pen.ellipse(x, y, r + 1, r + 1, p::LEAF_BIRCH);
    }
    for &(x, y, r) in c {
        pen.ellipse(x - 1, y - 2, r, r, BIRCH_MID);
    }
}

/// One pine tier: dark at the bottom, light at the top, snow on the top in winter.
fn pine_tier(pen: &mut Pen, cy: i32, rx: i32, ry: i32, winter: bool) {
    pen.ellipse(48, cy, rx, ry, p::PINE + 1);
    pen.ellipse_between(48, cy, rx, ry, p::PINE, cy, cy + ry);
    let top = if winter { p::SNOW } else { p::PINE + 2 };
    pen.ellipse_between(48, cy, rx, ry, top, cy - ry, cy - ry / 3);
}

/// Twigs from the trunk up into the bare crown.
fn branches(pen: &mut Pen, species: Species, count: i32, d: &mut Dice) {
    let colour = match species {
        Species::Birch => p::PLASTER + 1,
        Species::Fruit => p::TRUNK,
        _ => WOOD_MID,
    };
    for _ in 0..count {
        let (x, y) = (8 + d.below(80), 6 + d.below(56));
        pen.line(48, 80, x, y, 2, colour);
    }
}

/// Fruit or blossom dots on the foliage: only where a leaf already lies.
fn dots(pen: &mut Pen, d: &mut Dice, colour: u8, count: u32) {
    for _ in 0..count {
        let (x, y) = (16 + d.below(64), 24 + d.below(56));
        if pen.cell.get(pen.x(x), pen.y(y)) != CLEAR {
            pen.dot(x, y, colour);
        }
    }
}

/// A count of lumps or tiers at a growth stage: most of it when grown, at least two.
fn scaled(n: i32, g: i32) -> i32 {
    (n * (g + 2) / 6).max(2)
}

/// The crown of a grown tree; in winter the deciduous ones show only twigs.
fn grown_crown(pen: &mut Pen, spec: &TreeSpec, t: u8, d: &mut Dice) {
    let g = spec.growth.min(4) as i32;
    if spec.season == WINTER && spec.species != Species::Pine {
        branches(pen, spec.species, 4 + d.below(4), d);
        return;
    }
    match spec.species {
        Species::Oak => {
            let n = scaled(8 + d.below(4), g);
            lumps(pen, &broad(d, n, 30), t);
        }
        Species::Old => {
            let n = scaled((8 + d.below(4)) / 2, g);
            lumps(pen, &broad(d, n, 18), t);
            for i in 0..(2 + d.below(2)) {
                let x = if i % 2 == 0 { 18 + d.below(18) } else { 60 + d.below(18) };
                pen.line(48, 80, x, 14 + d.below(34), 3, WOOD_MID);
            }
        }
        Species::Birch => {
            let n = scaled(8 + d.below(3), g);
            let mut c = Vec::new();
            for _ in 0..n {
                let x = 48 + d.below(24) - 12;
                let y = 14 + d.below(64);
                c.push((x, y, 8 + d.below(4)));
            }
            birch(pen, &c);
        }
        Species::Pine => {
            let n = scaled(4 + d.below(3), g);
            for i in 0..n {
                let cy = 20 + i * 72 / (n - 1);
                let rx = 12 + i * 28 / (n - 1);
                pine_tier(pen, cy, rx, 6 + rx / 3, spec.season == WINTER);
            }
        }
        Species::Fruit => {
            let n = scaled(6 + d.below(3), g);
            let mut c = Vec::new();
            for _ in 0..n {
                let x = 48 + d.below(40) - 20;
                let y = 60 + d.below(16) - 8;
                c.push((x, y, 14 + d.below(7)));
            }
            lumps(pen, &c, t);
            let (colour, count) = if spec.season == SPRING {
                (p::PLASTER + 3, 6)
            } else {
                (p::ACCENT, 4 + 3 * t as u32)
            };
            dots(pen, d, colour, count);
        }
    }
}

/// The crown of a sapling: three leaf blobs on the stem, or twigs in winter. The blobs are pixel
/// discs, not units, so a sapling keeps its leaves at the smallest size (at least ten pixels).
fn sapling_crown(pen: &mut Pen, spec: &TreeSpec, d: &mut Dice) {
    let winter = spec.season == WINTER;
    if winter && spec.species != Species::Pine {
        branches(pen, spec.species, 4, d);
        return;
    }
    let (w, h) = (pen.cell.w, pen.cell.h);
    let (cx, r) = (w / 2, (w / 4).max(2));
    let (dark, light) = match spec.species {
        Species::Pine => (p::PINE, if winter { p::SNOW } else { p::PINE + 2 }),
        Species::Birch => (p::LEAF_BIRCH, BIRCH_MID),
        _ => (p::LEAF, p::LEAF_ALT),
    };
    for (x, y) in [(cx - w / 5, h * 55 / 100), (cx + w / 5, h * 48 / 100), (cx, h * 34 / 100)] {
        disc(&mut *pen.cell, x, y, r, dark);
        disc(&mut *pen.cell, x, y - 1, r - 1, light);
    }
}

/// A filled pixel disc of radius `r` centred on (x, y); pixels outside the cell are dropped.
fn disc(c: &mut Cell, x: i32, y: i32, r: i32, col: u8) {
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r {
                c.set(x + dx, y + dy, col);
            }
        }
    }
}

/// The colour a crown pixel takes in a season. Spring lightens the leaves; autumn turns them
/// yellow or rust, mixed in blocks by seed. Summer, and every other colour, stays.
fn season_colour(c: u8, season: u8, x: i32, y: i32, seed: u64) -> u8 {
    let light = matches!(c, p::GRASS | p::GRASS_ALT);
    let dark = matches!(c, p::LEAF | p::LEAF_ALT | p::LEAF_BIRCH | BIRCH_MID);
    match season {
        SPRING => match c {
            p::GRASS_ALT => p::GRASS,
            p::LEAF_ALT | BIRCH_MID => p::GRASS_ALT,
            _ => c,
        },
        AUTUMN if light || dark => {
            let swap = (x / 4 + y / 4 + (seed % 3) as i32) % 3 == 0;
            if light != swap {
                p::LEAF_AUTUMN
            } else {
                p::LEAF_AUTUMN + 1
            }
        }
        _ => c,
    }
}

/// The crown with its colours taken for the season.
fn season_layer(crown: &Cell, season: u8, seed: u64) -> Cell {
    let mut out = Cell::new(crown.w, crown.h);
    for y in 0..crown.h {
        for x in 0..crown.w {
            let c = crown.get(x, y);
            if c != CLEAR {
                out.set(x, y, season_colour(c, season, x, y, seed));
            }
        }
    }
    out
}

/// The crown with its top third moved sideways by the sway; the rest stays.
fn sway_layer(crown: &Cell, sway: u8) -> Cell {
    let dx = SWAY_DX[sway.min(3) as usize];
    let top = crown.h / 3;
    let mut out = Cell::new(crown.w, crown.h);
    for y in 0..crown.h {
        for x in 0..crown.w {
            let c = crown.get(x, y);
            if c != CLEAR {
                out.set(if y < top { x + dx } else { x }, y, c);
            }
        }
    }
    out
}
