//! A portrait: head and shoulders of the same description, in the same layers as the figure
//! (see `layers`), with the item held at the shoulder and the picture set on a backdrop.

use super::equip::{self, Grip};
use super::figure::scarf;
use super::head::{self, Head, View};
use super::layers::{behind, Canvas, Layer};
use super::{torso, Accessory, Age, Build, HeadWear, Held, Person};
use crate::cell::{tier, Cell, Dice, Pen};
use present::palette as p;

/// The portrait's pen grid, in units.
const GRID: i32 = 64;

/// Draws a portrait, `size` pixels square.
pub fn draw(person: &Person, seed: u64, size: i32) -> Cell {
    let (t, mut d) = (tier(size), Dice::new(seed, 42));
    let backdrop = d.pick(&[p::WALL_ALT, p::WINDOW, p::PATH, p::WATER_ALT]);
    let mut fg = Cell::new(size, size);
    let parts = layers(person, seed, size, t);
    for (_, c) in &parts {
        fg.blit(c, 0, 0);
    }
    fg.outline(p::INK);
    frame(&mut Cell::filled(size, size, backdrop), fg, size, t)
}

/// The layers of a portrait, bottom first, in `layers::ORDER`.
fn layers(person: &Person, seed: u64, size: i32, t: u8) -> Vec<(Layer, Cell)> {
    let cv = Canvas { w: size, h: size, uw: GRID, uh: GRID };
    let child = person.age == Age::Child;
    let (r, cy) = if child { (17, 36) } else { (16, 32) };
    let hw = match (person.age, person.build) {
        (Age::Child, _) => 19,
        (_, Build::Slight) => 22,
        (_, Build::Average) => 26,
        (_, Build::Stocky) => 30,
    };
    let g = Head { cx: 32, cy, r, view: View::Front };
    let rp = r * size / GRID;
    let mut d = Dice::new(seed, 41);
    let region = torso::Region { cx: 32, y0: cy + r, y1: 74, hw, flare: 0 };

    let mut skin = cv.cell();
    {
        let mut pen = cv.pen(&mut skin);
        pen.rect(32 - r / 3 - 1, cy + r - 6, 32 + r / 3 + 2, cy + r + 4, person.skin_shade());
        head::skin(&mut pen, person, &g);
    }

    let mut face = cv.cell();
    {
        let mut pen = cv.pen(&mut face);
        if person.beard {
            head::beard(&mut pen, person, &g);
        }
        head::face(&mut pen, person, &g, rp, &mut d);
    }

    let mut hair = cv.cell();
    if person.head != HeadWear::Hood {
        let mut back = cv.cell();
        head::hair_behind(&mut cv.pen(&mut back), person, &g);
        behind(&mut hair, &back, &skin);
        head::hair_front(&mut cv.pen(&mut hair), person, &g, rp, &mut d);
    }

    let mut clothing = cv.cell();
    torso::garment(&mut cv.pen(&mut clothing), person, &region, View::Front);

    let mut armour = cv.cell();
    torso::armour(&mut cv.pen(&mut armour), person, &region, View::Front);

    let mut headwear = cv.cell();
    if person.head == HeadWear::Hood {
        let mut back = cv.cell();
        head::hood(&mut cv.pen(&mut back), person, &g, true);
        behind(&mut headwear, &back, &skin);
    }
    {
        let mut pen = cv.pen(&mut headwear);
        match person.head {
            HeadWear::Bare => {}
            HeadWear::Hat => head::hat(&mut pen, person, &g, rp),
            HeadWear::Helmet => head::helmet(&mut pen, &g, rp),
            HeadWear::Hood => head::hood(&mut pen, person, &g, false),
        }
    }

    let mut accessory = cv.cell();
    if person.accessory == Accessory::Scarf {
        scarf(&mut cv.pen(&mut accessory), cy + r - 1, r / 2 + 3);
    }

    let mut held = cv.cell();
    if let Some(grip) = held_grip(person.held, t) {
        equip::draw(&mut cv.pen(&mut held), person.held, grip);
    }

    vec![
        (Layer::Skin, skin),
        (Layer::Face, face),
        (Layer::Hair, hair),
        (Layer::Clothing, clothing),
        (Layer::Armour, armour),
        (Layer::Headwear, headwear),
        (Layer::Accessory, accessory),
        (Layer::Held, held),
    ]
}

/// Where an item sits at the shoulder of a portrait. None when nothing is held.
fn held_grip(held: Held, t: u8) -> Option<Grip> {
    let (x, y, k) = match held {
        Held::Nothing => return None,
        Held::Axe => (50, 42, 100),
        Held::Spear => (54, 58, 100),
        Held::Bow => (52, 40, 100),
        Held::Knife => (52, 62, 190),
        Held::Basket => (48, 56, 160),
    };
    Some(Grip { x, y, k, tier: t })
}

/// Puts the person on the backdrop, with a light inner glow, and a border.
fn frame(bg: &mut Cell, fg: Cell, size: i32, t: u8) -> Cell {
    let backdrop = bg.get(0, 0);
    let mut pen = Pen::new(bg, GRID, GRID);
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
