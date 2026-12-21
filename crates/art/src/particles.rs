//! Particles: small things that travel: smoke, sparks, dust in a sunbeam, falling leaves and rain
//! drops. Each kind is drawn in four frames of a loop, `step` 0 to 3; the seed sets where a particle
//! starts and how it drifts, the frame how far it has moved. Particles take the palette and are not
//! outlined (see `style`).

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// The kinds of particle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Particle {
    Smoke,
    Spark,
    Dust,
    Leaf,
    Rain,
}

/// Every kind of particle.
pub const ALL: [Particle; 5] = [Particle::Smoke, Particle::Spark, Particle::Dust, Particle::Leaf, Particle::Rain];

/// Frames in the loop of every particle.
pub const FRAMES: u8 = 4;

/// Draws one frame of a particle, `size` pixels square.
pub fn draw(kind: Particle, step: u8, seed: u64, size: i32) -> Cell {
    let mut c = Cell::new(size, size);
    let (t, k) = (tier(size), (step % FRAMES) as i32);
    let mut d = Dice::new(seed, 80);
    let mut pen = Pen::new(&mut c, 64, 64);
    match kind {
        Particle::Smoke => smoke(&mut pen, &mut d, k, t),
        Particle::Spark => spark(&mut pen, &mut d, k, t),
        Particle::Dust => dust(&mut pen, &mut d, k, t),
        Particle::Leaf => leaf(&mut pen, &mut d, k),
        Particle::Rain => rain(&mut pen, &mut d, k, t),
    }
    c
}

/// Three puffs that rise and spread, drifting to one side by the seed.
fn smoke(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    let drift = d.below(9) - 4;
    let puffs = if t >= 2 { 4 } else { 3 };
    for i in 0..puffs {
        let (x, y) = (30 + drift + i * 2 + k / 2, 54 - i * 11 - k * 2);
        let r = 6 + i * 2 + k / 2;
        pen.ellipse(x, y, r, r, if i % 2 == 0 { p::PAPER } else { p::SHADE });
    }
}

/// A hot spark that climbs and cools: a gold head with a red trail behind it.
fn spark(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    let (x0, y0) = (24 + d.below(16), 40 + d.below(8));
    let lean = d.below(5) - 2;
    let (x, y) = (x0 + lean * k, y0 - k * 6);
    pen.line(x - lean * 2, y + 10, x, y, 2, p::ACCENT);
    let head = if t >= 2 { 4 } else { 3 };
    pen.ellipse(x, y, head, head, p::CROP);
}

/// Motes of dust in a sunbeam: each drifts a little, some catch the light.
fn dust(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    for i in 0..4 + t as i32 {
        let (x, y) = (d.below(48) + 8, d.below(48) + 8);
        let (x, y) = (x + [0, 1, 2, 1][((i + k) % 4) as usize], y - k);
        pen.ellipse(x, y, 2, 2, if (i + k) % 3 == 0 { p::PAPER } else { p::CROP });
    }
}

/// A falling leaf: an oval that tips from wide to tall as it turns and sways down.
fn leaf(pen: &mut Pen, d: &mut Dice, k: i32) {
    let (x0, y0) = (20 + d.below(24), 8 + d.below(8));
    let colour = if d.chance(1, 2) { p::CROP } else { p::ACCENT };
    let sway = [-4, 0, 4, 0][k as usize];
    let (x, y) = (x0 + sway, y0 + k * 12);
    if k % 2 == 0 {
        pen.ellipse(x, y, 7, 4, colour);
        pen.line(x - 6, y, x + 6, y, 1, p::TRUNK);
    } else {
        pen.ellipse(x, y, 4, 7, colour);
        pen.line(x, y - 6, x, y + 6, 1, p::TRUNK);
    }
}

/// Rain drops: slanted streaks that fall a step each frame.
fn rain(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    for i in 0..2 + t as i32 {
        let x = d.below(52) + 6;
        let y = 4 + (d.below(40) + i * 10 + k * 12) % 48;
        pen.line(x, y, x - 2, y + 7, if t >= 1 { 2 } else { 1 }, p::WATER_ALT);
        if t >= 2 && i % 2 == 0 {
            pen.dot(x - 2, y + 6, p::PAPER);
        }
    }
}

/// A hash of a seed, an index and a salt, the same on every machine: it gives where particles start.
pub fn mix(seed: u64, index: u64, salt: u64) -> u64 {
    let mut z = seed ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Where a particle is in a box of `w` by `h` pixels that it wraps round. It starts at a point the
/// seed and index give, and moves (`dx`, `dy`) pixels a frame: after `frame` frames it is at its
/// start plus `dx` times `frame`, wrapped into the box. Integers only.
pub fn wrap_track(seed: u64, index: u64, frame: u64, w: i32, h: i32, dx: i32, dy: i32) -> (i32, i32) {
    let (w, h) = (w.max(1), h.max(1));
    let x0 = (mix(seed, index, 1) % w as u64) as i64;
    let y0 = (mix(seed, index, 2) % h as u64) as i64;
    // dx * frame modulo w only depends on frame modulo w, so the frame is reduced first.
    let (fx, fy) = ((frame % w as u64) as i64, (frame % h as u64) as i64);
    let x = (x0 + i64::from(dx) * fx).rem_euclid(i64::from(w));
    let y = (y0 + i64::from(dy) * fy).rem_euclid(i64::from(h));
    (x as i32, y as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_track_stays_in_its_box_and_a_still_one_stays_put() {
        for index in 0..50 {
            for frame in 0..200 {
                let (x, y) = wrap_track(9, index, frame, 40, 30, 3, -2);
                assert!((0..40).contains(&x) && (0..30).contains(&y), "index {index} frame {frame}: {x}, {y}");
            }
        }
        assert_eq!(wrap_track(9, 1, 5, 40, 30, 0, 0), wrap_track(9, 1, 0, 40, 30, 0, 0), "a still particle stays put");
        assert_ne!(mix(9, 1, 1), mix(9, 2, 1), "different particles start apart");
    }

    #[test]
    fn every_kind_has_a_frame_that_differs_from_the_next() {
        for kind in ALL {
            let frames: Vec<Cell> = (0..FRAMES).map(|s| draw(kind, s, 3, 32)).collect();
            assert!(frames.windows(2).all(|w| w[0] != w[1]), "{kind:?}");
        }
    }

    /// No particle is cut by its cell: over every kind, every frame, several seeds and each size the
    /// art is drawn at, no opaque pixel lies on the cell's top, bottom, left or right row or column.
    #[test]
    fn no_particle_frame_touches_its_cell_edge() {
        for size in [16, 24, 32, 48] {
            for kind in ALL {
                for step in 0..FRAMES {
                    for seed in 0..40 {
                        let c = draw(kind, step, seed, size);
                        let edge = |x: i32, y: i32| c.get(x, y) != crate::cell::CLEAR;
                        let touched = (0..c.w).any(|x| edge(x, 0) || edge(x, c.h - 1)) || (0..c.h).any(|y| edge(0, y) || edge(c.w - 1, y));
                        assert!(!touched, "{kind:?} step {step} seed {seed} at size {size} touches its cell edge");
                    }
                }
            }
        }
    }
}
