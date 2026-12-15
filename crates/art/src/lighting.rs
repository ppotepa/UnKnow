//! Light sources: a lamp, a torch, a window with light behind it, a fire. A source is a small
//! object with the outline of the shared style; round it lies a glow of dithered rings. The rings
//! step from the see-through outside, through two warm colours, to a solid core, each step a
//! checkerboard of two palette colours, so the scene shows through the outer edge. The seed sets
//! the shape and reach; `step` 0 to 3 flickers the reach (a window does not flicker).

use crate::cell::{tier, Cell, Dice, Pen, CLEAR};
use crate::style::{self, OUTLINE};
use present::palette as p;

/// The kinds of light source.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Light {
    Lamp,
    Torch,
    Window,
    Fire,
}

/// Every kind of light source.
pub const ALL: [Light; 4] = [Light::Lamp, Light::Torch, Light::Window, Light::Fire];

/// The glow's colours from the outside in; the last is the solid core.
const RAMP: [u8; 3] = [p::CROP, p::WINDOW_LIT, p::PAPER];
/// Rings of the glow: the outer one reaches the full reach, each inner one a quarter less.
const RINGS: usize = 4;

/// Draws one frame of a light source, `size` pixels square.
pub fn draw(light: Light, step: u8, seed: u64, size: i32) -> Cell {
    let mut out = Cell::new(size, size);
    let (t, k) = (tier(size), (step % 4) as i32);
    let mut d = Dice::new(seed, 70);
    let (cx, cy, reach) = match light {
        Light::Lamp => (32, 26, 22 + d.below(5)),
        Light::Torch => (33, 24, 20 + d.below(4)),
        Light::Window => (32, 34, 26 + d.below(4)),
        Light::Fire => (32, 46, 24 + d.below(4)),
    };
    let flicker = if light == Light::Window { 0 } else { [0, 2, 0, -2][k as usize] };
    glow(&mut out, cx, cy, reach + flicker, size);
    let mut body = Cell::new(size, size);
    {
        let mut pen = Pen::new(&mut body, 64, 64);
        match light {
            Light::Lamp => lamp(&mut pen, &mut d, t),
            Light::Torch => torch(&mut pen, k, &mut d, t),
            Light::Window => window(&mut pen, &mut d, t),
            Light::Fire => fire(&mut pen, k, &mut d, t),
        }
    }
    body.outline(OUTLINE);
    out.blit(&body, 0, 0);
    out
}

/// The glow: rings from the outside in. Outside every ring is see-through; the outer band is a
/// checkerboard of the first colour and see-through, each inner band a checkerboard of two colours.
fn glow(out: &mut Cell, cx: i32, cy: i32, reach: i32, size: i32) {
    let masks: Vec<Vec<bool>> = (0..RINGS).map(|j| disc(size, cx, cy, reach * (RINGS - j) as i32 / RINGS as i32)).collect();
    for y in 0..size {
        for x in 0..size {
            let i = (y * size + x) as usize;
            let depth = masks.iter().filter(|m| m[i]).count() as u8;
            out.set(x, y, ring_colour(depth, x, y).unwrap_or(CLEAR));
        }
    }
}

/// The colour of a local light's dithered ring at the pixel (x, y), `depth` rings in from the
/// outside: 1 is the outer ring, `RINGS` the solid core, 0 none. None where the scene shows
/// through. The rings are a checkerboard of two palette colours, so a light drawn over the
/// ground keeps its pattern in place whatever is drawn beneath.
pub fn ring_colour(depth: u8, x: i32, y: i32) -> Option<u8> {
    let v = match depth {
        0 => CLEAR,
        1 => style::dither(CLEAR, RAMP[0], x, y),
        2 => style::dither(RAMP[0], RAMP[1], x, y),
        3 => style::dither(RAMP[1], RAMP[2], x, y),
        _ => RAMP[2],
    };
    (v != CLEAR).then_some(v)
}

/// Whether the pixel (x, y) takes the lit colour of the ground at intensity `f` (0 to 256, full at
/// 256): an ordered dither in 4 by 4 cells, so the lit pixels thin out in a checkerboard-like
/// pattern towards the edge of the light. No outline is drawn: the dither is the only edge.
pub fn lit_pixel(f: u32, x: i32, y: i32) -> bool {
    const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    let threshold = BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize] * 16 + 8;
    f > threshold
}

/// Which pixels a disc of radius `r` (in units) covers, row by row.
fn disc(size: i32, cx: i32, cy: i32, r: i32) -> Vec<bool> {
    let mut c = Cell::new(size, size);
    Pen::new(&mut c, 64, 64).ellipse(cx, cy, r, r, 1);
    c.px.iter().map(|&v| v != CLEAR).collect()
}

/// A lamp on a post: a round or square lantern with a lit window in it.
fn lamp(pen: &mut Pen, d: &mut Dice, t: u8) {
    pen.rect(31, 38, 33, 60, p::TRUNK);
    pen.rect(26, 58, 38, 62, p::ROCK_DARK);
    if d.chance(1, 2) {
        pen.ellipse(32, 26, 6, 7, p::FENCE);
    } else {
        pen.rect(26, 19, 38, 34, p::FENCE);
    }
    pen.rect(29, 22, 35, 30, p::WINDOW_LIT);
    pen.rect(24, 14, 40, 18, p::TRUNK);
    if t >= 2 {
        pen.dot(32, 26, p::PAPER);
    }
}

/// A torch: a stick with a flame at the top that leans with the flicker and with the seed.
fn torch(pen: &mut Pen, k: i32, d: &mut Dice, t: u8) {
    pen.line(30, 60, 34, 30, 4, p::TRUNK);
    let lean = [0, 2, 0, -2][k as usize] + (d.below(3) - 1) * 2;
    pen.ellipse(33 + lean / 2, 24, 5, 7, p::ACCENT);
    pen.ellipse(33 + lean / 2, 27, 3, 4, p::CROP);
    if t >= 1 {
        pen.dot(33 + lean, 16, p::CROP);
    }
}

/// A window with light behind it: a pane, a mullion, a sill, and a transom on some.
fn window(pen: &mut Pen, d: &mut Dice, t: u8) {
    pen.rect(18, 14, 46, 54, p::WALL);
    pen.rect(22, 18, 42, 50, p::WINDOW_LIT);
    pen.rect(31, 18, 33, 50, p::TRUNK);
    if d.chance(1, 2) {
        pen.rect(22, 33, 42, 35, p::TRUNK);
    }
    pen.rect(18, 50, 46, 54, p::ROCK_LIGHT);
    if t >= 2 {
        pen.rect(22, 18, 42, 20, p::PAPER);
    }
}

/// A fire: two crossed logs and tongues of flame that move with the step.
fn fire(pen: &mut Pen, k: i32, d: &mut Dice, t: u8) {
    pen.line(20, 56, 44, 50, 4, p::TRUNK);
    pen.line(20, 50, 44, 56, 4, p::DOOR);
    let tongues = 2 + d.below(2);
    for i in 0..tongues {
        let x = 26 + i * 12 - 6 * (tongues - 1) + (k - 2) * (i % 2);
        let y = 38 - (i % 2) * 3 - (k % 2) * 2;
        pen.ellipse(x, y, 5, 9, p::ACCENT);
        pen.ellipse(x, y + 3, 2, 5, p::CROP);
    }
    pen.ellipse(32, 46, 7, 6, p::CROP);
    if t >= 1 {
        pen.ellipse(32, 47, 3, 3, p::PAPER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lit pixels of a 4 by 4 cell grow with the intensity: none at 0, all at full, half at half.
    #[test]
    fn the_lift_thins_out_by_a_dither_and_never_outlines() {
        let lit = |f: u32| (0..4).flat_map(|y| (0..4).map(move |x| lit_pixel(f, x, y))).filter(|&v| v).count();
        assert_eq!(lit(0), 0);
        assert_eq!(lit(256), 16);
        assert_eq!(lit(128), 8);
        let mut last = 0;
        for f in 0..=256 {
            let n = lit(f);
            assert!(n >= last, "fewer lit pixels at {f}");
            last = n;
        }
        // The pattern is a dither: at half, neighbours differ.
        assert_ne!(lit_pixel(128, 0, 0), lit_pixel(128, 1, 0));
    }

    #[test]
    fn the_glow_is_dithered_rings_in_the_palette() {
        let c = draw(Light::Lamp, 0, 1, 32);
        let colours = style::colours(&c);
        for v in colours {
            assert!(v < style::COLOURS);
        }
        // Each ring's colour appears, and a see-through outer edge shows the scene through.
        assert!(c.count(RAMP[0]) > 0 && c.count(RAMP[1]) > 0 && c.count(RAMP[2]) > 0);
        assert!(c.px.contains(&CLEAR));
    }
}
