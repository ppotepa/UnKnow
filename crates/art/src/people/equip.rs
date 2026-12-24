//! What is held in the hand, drawn upright from the grip, for the portraits.

use super::Held;
use crate::cell::Pen;
use present::palette as p;

/// Where and how large an item is: the grip at (x, y), its size `k` in percent, and the
/// detail tier of the cell it is drawn on.
#[derive(Clone, Copy)]
pub struct Grip {
    pub x: i32,
    pub y: i32,
    pub k: i32,
    pub tier: u8,
}

impl Grip {
    /// A distance of `u` units at this grip's size.
    fn s(&self, u: i32) -> i32 {
        u * self.k / 100
    }
}

/// Draws the item in the hand.
pub fn draw(pen: &mut Pen, held: Held, g: Grip) {
    match held {
        Held::Nothing => {}
        Held::Spear => spear(pen, g),
        Held::Knife => knife(pen, g),
        Held::Bow => bow(pen, g),
    }
}

/// A shaft of wood from (x0, y0) to (x1, y1): dark, with a light line on the lit side from size tier 2.
fn shaft(pen: &mut Pen, g: Grip, x0: i32, y0: i32, x1: i32, y1: i32) {
    pen.line(x0, y0, x1, y1, 3, p::TRUNK);
    if g.tier >= 2 {
        pen.line(x0, y0, x1, y1, 1, p::FENCE);
    }
}

/// A spear: a very long shaft with a leaf-shaped head and a cloth tassel.
fn spear(pen: &mut Pen, g: Grip) {
    let top = g.y - g.s(44);
    shaft(pen, g, g.x, g.y + g.s(18), g.x, top);
    pen.trapezoid(g.x, top - g.s(8), 0, top + g.s(4), g.s(3), p::ROCK_LIGHT);
    if g.tier >= 1 {
        pen.rect(g.x - g.s(2), top + g.s(4), g.x + g.s(3), top + g.s(8), p::ACCENT);
    }
    if g.tier >= 2 {
        pen.rect(g.x, top - g.s(6), g.x + g.s(2), top + g.s(3), p::ROCK);
    }
}

/// A knife: a short grip, a guard and a pointed blade.
fn knife(pen: &mut Pen, g: Grip) {
    pen.rect(g.x - g.s(1), g.y - g.s(2), g.x + g.s(2), g.y + g.s(5), p::DOOR);
    pen.rect(g.x - g.s(3), g.y - g.s(4), g.x + g.s(4), g.y - g.s(2), p::ROCK_DARK);
    pen.trapezoid(g.x, g.y - g.s(18), 0, g.y - g.s(4), g.s(2), p::ROCK_LIGHT);
    if g.tier >= 2 {
        pen.rect(g.x, g.y - g.s(14), g.x + g.s(2), g.y - g.s(5), p::ROCK);
    }
}

/// A bow: a curved limb of wood with a taut string.
fn bow(pen: &mut Pen, g: Grip) {
    let pts = [(0, -28), (5, -15), (7, 0), (5, 15), (0, 28)];
    for w in pts.windows(2) {
        shaft(pen, g, g.x + g.s(w[0].0), g.y + g.s(w[0].1), g.x + g.s(w[1].0), g.y + g.s(w[1].1));
    }
    pen.line(g.x, g.y - g.s(28), g.x, g.y + g.s(28), 1, p::PAPER);
    if g.tier >= 2 {
        pen.rect(g.x + g.s(5), g.y - g.s(3), g.x + g.s(9), g.y + g.s(3), p::DOOR);
    }
}
