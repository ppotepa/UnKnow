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
    let drift = d.below(9) as i32 - 4;
    let puffs = if t >= 2 { 4 } else { 3 };
    for i in 0..puffs {
        let (x, y) = (30 + drift + i * 2 + k / 2, 54 - i * 13 - k * 3);
        let r = 6 + i * 2 + k / 2;
        pen.ellipse(x, y, r, r, if i % 2 == 0 { p::PAPER } else { p::SHADE });
    }
}

/// A hot spark that climbs and cools: a gold head with a red trail behind it.
fn spark(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    let (x0, y0) = (24 + d.below(16) as i32, 44 + d.below(8) as i32);
    let lean = d.below(5) as i32 - 2;
    let (x, y) = (x0 + lean * k, y0 - k * 6);
    pen.line(x - lean * 2, y + 10, x, y, 2, p::ACCENT);
    let head = if t >= 2 { 4 } else { 3 };
    pen.ellipse(x, y, head, head, p::CROP);
}

/// Motes of dust in a sunbeam: each drifts a little, some catch the light.
fn dust(pen: &mut Pen, d: &mut Dice, k: i32, t: u8) {
    for i in 0..4 + t as i32 {
        let (x, y) = (d.below(56) as i32 + 4, d.below(56) as i32 + 4);
        let (x, y) = (x + [0, 1, 2, 1][((i + k) % 4) as usize], y - k);
        pen.ellipse(x, y, 2, 2, if (i + k) % 3 == 0 { p::PAPER } else { p::CROP });
    }
}

/// A falling leaf: an oval that tips from wide to tall as it turns and sways down.
fn leaf(pen: &mut Pen, d: &mut Dice, k: i32) {
    let (x0, y0) = (20 + d.below(24) as i32, 8 + d.below(12) as i32);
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
        let x = d.below(60) as i32 + 2;
        let y = (d.below(40) as i32 + i * 10 + k * 12) % 64;
        pen.line(x, y, x - 2, y + 7, if t >= 1 { 2 } else { 1 }, p::WATER_ALT);
        if t >= 2 && i % 2 == 0 {
            pen.dot(x - 2, y + 6, p::PAPER);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_frame_that_differs_from_the_next() {
        for kind in ALL {
            let frames: Vec<Cell> = (0..FRAMES).map(|s| draw(kind, s, 3, 32)).collect();
            assert!(frames.windows(2).all(|w| w[0] != w[1]), "{kind:?}");
        }
    }
}
