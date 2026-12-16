//! What is held in the hand, drawn upright from the grip. The figure and the portrait both call
//! this, the portrait with a larger `k` (a percentage of the size used for the figure).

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
        Held::Axe => axe(pen, g),
        Held::Spear => spear(pen, g),
        Held::Knife => knife(pen, g),
        Held::Bow => bow(pen, g),
        Held::Basket => basket(pen, g),
    }
}

/// A shaft of wood from (x0, y0) to (x1, y1): dark, with a light line on the lit side from size tier 2.
fn shaft(pen: &mut Pen, g: Grip, x0: i32, y0: i32, x1: i32, y1: i32) {
    pen.line(x0, y0, x1, y1, 3, p::TRUNK);
    if g.tier >= 2 {
        pen.line(x0, y0, x1, y1, 1, p::FENCE);
    }
}

/// An axe: a long haft, a dark poll, a broad blade with a bright edge, and a binding.
fn axe(pen: &mut Pen, g: Grip) {
    let top = g.y - g.s(24);
    shaft(pen, g, g.x, g.y + g.s(14), g.x, top);
    pen.rect(g.x - g.s(3), top + g.s(1), g.x + g.s(2), top + g.s(10), p::ROCK_DARK);
    pen.trapezoid(g.x + g.s(6), top - g.s(1), g.s(4), top + g.s(13), g.s(6), p::ROCK);
    pen.rect(g.x + g.s(9), top - g.s(2), g.x + g.s(12), top + g.s(14), p::ROCK_LIGHT);
    if g.tier >= 2 {
        pen.rect(g.x + g.s(2), top + g.s(2), g.x + g.s(8), top + g.s(3), p::ROCK_LIGHT);
        pen.rect(g.x - g.s(1), top + g.s(10), g.x + g.s(2), top + g.s(12), p::CROP);
    }
    if g.tier >= 3 {
        pen.rect(g.x + g.s(2), top + g.s(9), g.x + g.s(8), top + g.s(10), p::ROCK_DARK);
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

/// A basket on the arm: woven sides, a rim, a handle and something in it.
fn basket(pen: &mut Pen, g: Grip) {
    pen.ellipse(g.x + g.s(2), g.y + g.s(7), g.s(11), g.s(8), p::TRUNK);
    pen.ellipse(g.x + g.s(2), g.y + g.s(7), g.s(10), g.s(7), p::FENCE);
    pen.ellipse(g.x + g.s(2), g.y + g.s(2), g.s(11), g.s(4), p::TRUNK);
    pen.ellipse(g.x + g.s(2), g.y + g.s(2), g.s(9), g.s(3), p::LEAF_ALT);
    if g.tier >= 1 {
        pen.line(g.x - g.s(8), g.y + g.s(2), g.x + g.s(2), g.y - g.s(8), 2, p::TRUNK);
        pen.line(g.x + g.s(2), g.y - g.s(8), g.x + g.s(12), g.y + g.s(2), 2, p::TRUNK);
    }
    if g.tier >= 2 {
        for k in [-4, 2, 8] {
            pen.dot(g.x + g.s(k), g.y + g.s(1), p::ACCENT);
            pen.rect(g.x + g.s(k), g.y + g.s(9), g.x + g.s(k) + 1, g.y + g.s(14), p::TRUNK);
        }
    }
}

/// The tool of a trade in the hand of a person who holds nothing: a hammer, a hoe or an axe.
pub fn tool(pen: &mut Pen, action: super::Action, g: Grip) {
    use super::Action;
    match action {
        Action::Hammer => {
            shaft(pen, g, g.x, g.y + g.s(12), g.x, g.y - g.s(12));
            pen.rect(g.x - g.s(6), g.y - g.s(18), g.x + g.s(6), g.y - g.s(10), p::ROCK_DARK);
            pen.rect(g.x - g.s(6), g.y - g.s(18), g.x + g.s(6), g.y - g.s(16), p::ROCK);
            if g.tier >= 2 {
                pen.rect(g.x + g.s(4), g.y - g.s(17), g.x + g.s(6), g.y - g.s(11), p::ROCK_LIGHT);
            }
        }
        Action::Dig => {
            shaft(pen, g, g.x, g.y + g.s(16), g.x, g.y - g.s(22));
            pen.trapezoid(g.x + g.s(3), g.y - g.s(25), g.s(6), g.y - g.s(19), g.s(6), p::ROCK);
            if g.tier >= 2 {
                pen.rect(g.x - g.s(2), g.y - g.s(25), g.x + g.s(10), g.y - g.s(24), p::ROCK_LIGHT);
            }
        }
        Action::Chop => axe(pen, g),
        _ => {}
    }
}

/// A load held at the chest, centred on (x, y): a stack of logs bound with a cord.
pub fn pile(pen: &mut Pen, x: i32, y: i32, tier: u8) {
    pen.rect(x - 9, y, x + 10, y + 6, p::TRUNK);
    pen.rect(x - 9, y, x + 10, y + 1, p::FENCE);
    pen.rect(x - 7, y - 5, x + 8, y, p::FENCE);
    pen.rect(x - 7, y - 1, x + 8, y, p::TRUNK);
    pen.ellipse(x - 9, y + 3, 2, 3, p::DOOR);
    pen.ellipse(x + 9, y + 3, 2, 3, p::DOOR);
    if tier >= 1 {
        pen.rect(x - 1, y - 5, x + 2, y + 6, p::CROP);
    }
}
