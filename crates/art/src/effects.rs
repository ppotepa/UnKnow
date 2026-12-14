//! Effects that move: flame, smoke and sparkle. `step` is the frame of the loop, 0 to 3.

use crate::cell::{tier, Cell, Pen};
use present::palette as p;

/// The kinds of effect.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    Flame,
    Smoke,
    Sparkle,
}

/// Every kind of effect.
pub const ALL: [Effect; 3] = [Effect::Flame, Effect::Smoke, Effect::Sparkle];

/// Draws one frame of an effect, `size` pixels square.
pub fn draw(effect: Effect, step: u8, size: i32) -> Cell {
    let mut c = Cell::new(size, size);
    let (t, k) = (tier(size), (step % 4) as i32);
    let mut pen = Pen::new(&mut c, 64, 64);
    match effect {
        Effect::Flame => {
            pen.line(14, 54, 50, 48, 5, p::TRUNK);
            pen.line(14, 48, 50, 54, 5, p::DOOR);
            let sway = [0, 2, 0, -2][k as usize];
            pen.ellipse(32, 38, 12, 16, p::ACCENT);
            pen.ellipse(32 + sway, 26, 7, 13, p::ACCENT);
            pen.ellipse(32, 40, 8, 11, p::CROP);
            if t >= 1 {
                pen.ellipse(32 + sway / 2, 44, 4, 6, p::PAPER);
            }
            if t >= 2 {
                pen.dot(24 + k * 4, 10 + k, p::CROP);
            }
        }
        Effect::Smoke => {
            for i in 0..3 + t as i32 {
                let (y, r) = (54 - i * 12 - k * 2, 5 + i * 2);
                pen.ellipse(32 + [-3, 3, -2, 2][((i + k) % 4) as usize], y, r, r, if i % 2 == 0 { p::PAPER } else { p::SHADE });
            }
        }
        Effect::Sparkle => {
            let r = 6 + k * 2;
            pen.rect(32 - 1, 32 - r, 32 + 1, 32 + r, p::PAPER);
            pen.rect(32 - r, 32 - 1, 32 + r, 32 + 1, p::PAPER);
            pen.ellipse(32, 32, 4, 4, p::CROP);
        }
    }
    c
}
