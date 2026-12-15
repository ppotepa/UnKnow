//! Effects that stay in one place: flame and sparkle. `step` is the frame of the loop, 0 to 3, and
//! the seed chooses the variant (how far the flame leans, how long the sparkle's arms are).
//! Effects that travel are in `particles`.

use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// The kinds of effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Flame,
    Sparkle,
}

/// Every kind of effect.
pub const ALL: [Effect; 2] = [Effect::Flame, Effect::Sparkle];

/// Draws one frame of an effect, `size` pixels square.
pub fn draw(effect: Effect, step: u8, seed: u64, size: i32) -> Cell {
    let mut c = Cell::new(size, size);
    let (t, k) = (tier(size), (step % 4) as i32);
    let mut d = Dice::new(seed, 60);
    let mut pen = Pen::new(&mut c, 64, 64);
    match effect {
        Effect::Flame => {
            pen.line(14, 54, 50, 48, 5, p::TRUNK);
            pen.line(14, 48, 50, 54, 5, p::DOOR);
            let lean = d.below(3) as i32 - 1;
            let sway = [0, 2, 0, -2][k as usize] + lean * 3;
            pen.ellipse(32, 38, 12, 16, p::ACCENT);
            pen.ellipse(32 + sway, 26 - d.below(3) as i32, 7, 13, p::ACCENT);
            pen.ellipse(32, 40, 8, 11, p::CROP);
            if t >= 1 {
                pen.ellipse(32 + sway / 2, 44, 4, 6, p::PAPER);
            }
            if t >= 2 {
                pen.dot(24 + k * 4, 10 + k, p::CROP);
            }
        }
        Effect::Sparkle => {
            let arm = 5 + d.below(3) as i32;
            let r = arm + k * 2;
            pen.rect(32 - 1, 32 - r, 32 + 1, 32 + r, p::PAPER);
            pen.rect(32 - r, 32 - 1, 32 + r, 32 + 1, p::PAPER);
            pen.ellipse(32, 32, 4, 4, p::CROP);
            if d.chance(1, 2) && t >= 1 {
                for (x, y) in [(20, 20), (44, 20), (20, 44), (44, 44)] {
                    pen.dot(x, y, p::PAPER);
                }
            }
        }
    }
    c
}
