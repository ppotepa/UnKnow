//! A portrait: head and shoulders of the same description, with the held item at the shoulder.

use super::equip::{self, Grip};
use super::head::{self, Head, View};
use super::{torso, Age, Build, Held, Person};
use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// Draws a portrait, `size` pixels square.
pub fn draw(person: &Person, seed: u64, size: i32) -> Cell {
    let (t, mut d) = (tier(size), Dice::new(seed, 42));
    let backdrop = d.pick(&[p::WALL_ALT, p::WINDOW, p::PATH, p::WATER_ALT]);
    let mut fg = Cell::new(size, size);
    {
        let mut pen = Pen::new(&mut fg, 64, 64);
        let child = person.age == Age::Child;
        let (r, cy) = if child { (17, 36) } else { (16, 32) };
        let hw = match (person.age, person.build) {
            (Age::Child, _) => 19,
            (_, Build::Slight) => 22,
            (_, Build::Average) => 26,
            (_, Build::Stocky) => 30,
        };
        if person.held != Held::Nothing {
            behind_item(&mut pen, person, t);
        }
        let region = torso::Region { cx: 32, y0: cy + r, y1: 74, hw, flare: 0 };
        torso::draw(&mut pen, person, &region, View::Front);
        pen.rect(32 - r / 3 - 1, cy + r - 6, 32 + r / 3 + 2, cy + r + 4, person.skin_shade());
        head::draw(&mut pen, person, &Head { cx: 32, cy, r, view: View::Front }, seed);
        if person.held != Held::Nothing {
            front_item(&mut pen, person, t);
        }
    }
    fg.outline(p::INK);
    frame(&mut Cell::filled(size, size, backdrop), fg, size, t)
}

/// The held item drawn at the shoulder, behind the figure so the head and body overlap its shaft.
fn behind_item(pen: &mut Pen, person: &Person, t: u8) {
    let (x, y) = match person.held {
        Held::Axe => (50, 42),
        Held::Spear => (54, 58),
        Held::Bow => (52, 40),
        Held::Knife | Held::Basket => return,
        Held::Nothing => return,
    };
    equip::draw(pen, person.held, Grip { x, y, k: 100, tier: t });
}

/// Items that sit in front of the shoulder: a knife held up and a basket on the arm.
fn front_item(pen: &mut Pen, person: &Person, t: u8) {
    match person.held {
        Held::Knife => equip::draw(pen, Held::Knife, Grip { x: 52, y: 62, k: 190, tier: t }),
        Held::Basket => equip::draw(pen, Held::Basket, Grip { x: 48, y: 56, k: 160, tier: t }),
        _ => {}
    }
}

/// Puts the person on the backdrop, with a light inner glow, and a border.
fn frame(bg: &mut Cell, fg: Cell, size: i32, t: u8) -> Cell {
    let backdrop = bg.get(0, 0);
    let mut pen = Pen::new(bg, 64, 64);
    if t >= 1 {
        let glow = if backdrop == p::WALL_ALT { p::WALL } else { p::PAPER };
        pen.ellipse(32, 30, 27, 29, glow);
    }
    bg.blit(&fg, 0, 0);
    let edge = if t >= 3 { 2 } else { 1 };
    for i in 0..edge {
        bg.rect(i, i, size - 2 * i, 1, if i == 0 { p::INK } else { p::SHADE });
        bg.rect(i, size - 1 - i, size - 2 * i, 1, if i == 0 { p::INK } else { p::SHADE });
        bg.rect(i, i, 1, size - 2 * i, if i == 0 { p::INK } else { p::SHADE });
        bg.rect(size - 1 - i, i, 1, size - 2 * i, if i == 0 { p::INK } else { p::SHADE });
    }
    bg.clone()
}
