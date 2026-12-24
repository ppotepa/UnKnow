//! The small things on tables, counters and shelves, each told apart by its shape: about 12 to 18 units, standing on
//! the point given (the middle of its bottom edge). Candles too.

use super::brush::{dot, hash, Brush};
use present::palette as p;
use world::things::Kind;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ware {
    Loaf,
    Bowl,
    Cup,
    Jug,
    Notebook,
    Plank,
    Wood,
    Saw,
    Hammer,
    Axe,
    Spade,
    Lamp,
    Basket,
    Seed,
    Grain,
    Flour,
    Jar,
    Cloth,
    Crate,
    Bundle,
}

impl Ware {
    pub fn of(k: Kind) -> Ware {
        match k {
            Kind::Loaf => Ware::Loaf,
            Kind::Bowl => Ware::Bowl,
            Kind::Cup => Ware::Cup,
            Kind::Notebook => Ware::Notebook,
            Kind::Plank => Ware::Plank,
            Kind::Wood => Ware::Wood,
            Kind::Saw => Ware::Saw,
            Kind::Hammer => Ware::Hammer,
            Kind::Axe => Ware::Axe,
            Kind::Spade => Ware::Spade,
            Kind::Lamp => Ware::Lamp,
            Kind::Basket => Ware::Basket,
            Kind::Seed => Ware::Seed,
            Kind::Grain => Ware::Grain,
            Kind::Flour => Ware::Flour,
            _ => Ware::Bundle,
        }
    }

    /// Something a rack of a room holds when the town's things are not known.
    pub fn stored(h: u32) -> Ware {
        [Ware::Jar, Ware::Jar, Ware::Jug, Ware::Basket, Ware::Crate, Ware::Seed, Ware::Flour, Ware::Cloth, Ware::Bowl, Ware::Loaf, Ware::Bundle, Ware::Cup][h as usize % 12]
    }
}

/// A rounded body, lit upper left: `ramp` from dark to light.
fn round(b: &mut Brush, x: i32, y: i32, rx: i32, ry: i32, ramp: [u8; 3]) {
    b.oval(x, y, rx, ry, |px, py, dx, dy| {
        let v = dx + dy * 3 / 2;
        if v < -34 || (v < -20 && dot(px, py, 2)) {
            ramp[2]
        } else if v > 40 || (v > 22 && dot(px, py, 2)) {
            ramp[0]
        } else {
            ramp[1]
        }
    });
}

pub(super) fn draw(b: &mut Brush, w: Ware, x: i32, y: i32, h: u32) {
    // The shadow each thing lays to its lower right.
    b.paint(x - 6, y - 1, x + 8, y + 2, |px, py| if dot(px, py, 2) { p::WOOD } else { p::WOOD + 1 });
    match w {
        Ware::Loaf => {
            round(b, x, y - 5, 8, 6, [p::WOOD + 2, p::FENCE, p::FIELD]);
            for k in [-3, 1, 5] {
                b.spot(x + k, y - 9, p::PATH);
                b.spot(x + k - 1, y - 8, p::PATH);
                b.spot(x + k - 2, y - 7, p::WOOD + 2);
            }
            b.hline(x - 6, x + 6, y - 1, p::WOOD + 1);
        }
        Ware::Bowl => {
            round(b, x, y - 4, 8, 5, [p::WOOD, p::DOOR, p::FENCE]);
            b.disc(x, y - 7, 8, 3, p::FIELD);
            let soup = [p::THATCH + 1, p::GRASS_ALT, p::ROOF][h as usize % 3];
            b.disc(x, y - 7, 6, 2, soup);
            b.spot(x - 2, y - 8, p::PATH);
            b.spot(x + 2, y - 7, p::WOOD);
        }
        Ware::Cup => {
            b.oval(x + 5, y - 6, 3, 4, |_, _, _, _| p::ROCK_DARK);
            b.disc(x + 5, y - 6, 1, 2, p::WOOD + 2);
            b.rect(x - 4, y - 11, x + 4, y - 1, p::ROCK_LIGHT);
            b.rect(x + 1, y - 11, x + 4, y - 1, p::ROCK);
            b.vline(x - 3, y - 10, y - 2, p::PAPER);
            b.hline(x - 3, x + 3, y - 1, p::ROCK_DARK);
            b.disc(x, y - 11, 4, 2, p::PAPER);
            b.disc(x, y - 11, 3, 1, p::WOOD + 1);
        }
        Ware::Jug => {
            let ramp = [[p::WOOD + 1, p::DOOR, p::FENCE], [p::ROOF_ALT, p::ROOF, p::FIELD], [p::ROCK_DARK, p::ROCK, p::ROCK_LIGHT]][h as usize % 3];
            b.oval(x + 6, y - 10, 4, 5, |_, _, _, _| ramp[0]);
            b.disc(x + 6, y - 10, 2, 3, p::WOOD);
            round(b, x, y - 7, 7, 8, ramp);
            b.rect(x - 3, y - 18, x + 3, y - 12, ramp[1]);
            b.vline(x - 3, y - 18, y - 12, ramp[2]);
            b.disc(x, y - 18, 4, 2, ramp[2]);
            b.disc(x, y - 18, 2, 1, p::WOOD);
        }
        Ware::Jar => {
            let body = [[p::ROCK_DARK, p::ROCK, p::ROCK_LIGHT], [p::WOOD + 1, p::DOOR, p::FIELD], [p::LEAF, p::LEAF_ALT, p::GRASS], [p::WATER, p::ROCK, p::WINDOW]][h as usize % 4];
            round(b, x, y - 7, 7, 8, body);
            b.rect(x - 4, y - 17, x + 4, y - 13, p::PLASTER + 1);
            b.hline(x - 4, x + 4, y - 17, p::PLASTER + 3);
            b.hline(x - 4, x + 4, y - 14, p::THATCH);
            if h & 8 == 0 {
                b.rect(x - 3, y - 8, x + 2, y - 4, p::PLASTER + 2);
                b.hline(x - 2, x + 1, y - 6, p::WOOD + 1);
            }
        }
        Ware::Notebook => {
            b.rect(x - 8, y - 10, x + 7, y, p::TRIM + (h % 3) as u8);
            b.rect(x - 7, y - 10, x + 6, y - 2, p::PAPER);
            b.vline(x - 1, y - 10, y - 2, p::PLASTER + 1);
            for k in [-8, -6, -4] {
                b.hline(x - 6, x - 2, y + k, p::SHADE);
                b.hline(x + 1, x + 4, y + k, p::SHADE);
            }
        }
        Ware::Plank => {
            b.rect(x - 9, y - 6, x + 9, y - 2, p::PATH);
            b.hline(x - 7, x + 5, y - 4, p::FIELD);
            b.rect(x - 9, y - 2, x + 9, y, p::WOOD + 2);
            b.rect(x + 7, y - 6, x + 9, y - 2, p::FENCE);
        }
        Ware::Wood => {
            for (dx, dy) in [(-4, 0), (4, 0), (0, -6)] {
                b.rect(x + dx - 4, y + dy - 8, x + dx + 3, y + dy - 2, p::WOOD + 3);
                b.hline(x + dx - 4, x + dx + 3, y + dy - 8, p::WOOD + 2);
                b.disc(x + dx, y + dy - 3, 4, 3, p::WOOD + 3);
                b.disc(x + dx, y + dy - 3, 3, 2, p::FIELD);
                b.spot(x + dx, y + dy - 3, p::WOOD + 2);
            }
        }
        Ware::Saw => {
            b.rect(x - 9, y - 7, x + 4, y - 3, p::ROCK_LIGHT);
            b.hline(x - 9, x + 4, y - 7, p::PAPER);
            for k in 0..6 {
                b.spot(x - 8 + 2 * k, y - 2, p::ROCK_LIGHT);
            }
            b.rect(x + 4, y - 10, x + 10, y - 2, p::DOOR);
            b.rect(x + 6, y - 8, x + 8, y - 4, p::WOOD);
        }
        Ware::Hammer | Ware::Axe | Ware::Spade => {
            b.rect(x - 9, y - 4, x + 6, y - 2, p::FENCE);
            b.hline(x - 9, x + 6, y - 2, p::WOOD + 1);
            match w {
                Ware::Hammer => {
                    b.rect(x + 3, y - 9, x + 9, y, p::ROCK_DARK);
                    b.vline(x + 3, y - 9, y, p::ROCK_LIGHT);
                }
                Ware::Axe => {
                    for i in 0..6 {
                        b.rect(x + 2 + i, y - 6 - i, x + 3 + i, y - 1 + i / 2, p::ROCK);
                    }
                    b.vline(x + 7, y - 11, y + 1, p::ROCK_LIGHT);
                }
                _ => {
                    b.rect(x + 3, y - 8, x + 9, y + 1, p::ROCK);
                    b.disc(x + 9, y - 4, 2, 4, p::ROCK_LIGHT);
                    b.vline(x - 9, y - 6, y, p::DOOR);
                }
            }
        }
        Ware::Lamp => {
            b.rect(x - 5, y - 3, x + 5, y, p::THATCH);
            b.rect(x - 4, y - 14, x + 4, y - 3, p::WINDOW);
            b.vline(x - 2, y - 13, y - 4, p::PAPER);
            for k in [-4, 3] {
                b.vline(x + k, y - 14, y - 3, p::THATCH);
            }
            b.rect(x - 5, y - 17, x + 5, y - 14, p::THATCH + 1);
            b.hline(x - 5, x + 5, y - 17, p::THATCH + 3);
            b.rect(x - 1, y - 20, x + 1, y - 17, p::THATCH);
            b.vline(x, y - 9, y - 4, p::ROCK_DARK);
        }
        Ware::Basket => {
            b.oval(x, y - 9, 7, 7, |_, _, dx, dy| if dx * dx + dy * dy > 2200 { p::THATCH + 1 } else { p::WOOD });
            b.paint(x - 8, y - 8, x + 8, y - 1, |px, py| if (px / 2 + py / 2) % 2 == 0 { p::THATCH + 2 } else { p::THATCH + 1 });
            b.mix(x + 3, y - 8, x + 8, y - 1, p::THATCH + 1, p::THATCH, 3);
            b.hline(x - 8, x + 8, y - 8, p::THATCH + 3);
            b.hline(x - 7, x + 7, y - 1, p::WOOD + 1);
            if h & 1 == 0 {
                b.disc(x - 3, y - 9, 3, 2, p::ROOF);
                b.disc(x + 3, y - 9, 3, 2, p::LEAF_AUTUMN);
                b.spot(x - 4, y - 10, p::FIELD);
            }
        }
        Ware::Seed | Ware::Grain | Ware::Flour => {
            let ramp = if w == Ware::Flour { [p::PLASTER + 1, p::PLASTER + 2, p::PLASTER + 3] } else { [p::THATCH, p::THATCH + 1, p::THATCH + 2] };
            round(b, x, y - 6, 8, 7, ramp);
            b.rect(x - 3, y - 15, x + 3, y - 11, ramp[1]);
            b.spot(x - 4, y - 16, ramp[2]);
            b.spot(x + 3, y - 16, ramp[2]);
            b.hline(x - 3, x + 3, y - 12, p::WOOD + 1);
            match w {
                Ware::Seed => {
                    for k in 0..6 {
                        let dx = (hash(u64::from(h), k, 1) % 11) as i32 - 5;
                        b.spot(x + dx, y + (hash(u64::from(h), k, 2) % 2) as i32, p::CROP);
                    }
                }
                Ware::Grain => {
                    for k in [-3, 0, 3] {
                        b.vline(x + k, y - 20, y - 14, p::CROP);
                        b.spot(x + k + 1, y - 19, p::CROP);
                    }
                }
                _ => b.disc(x + 6, y - 1, 4, 2, p::PAPER),
            }
        }
        Ware::Cloth => {
            let c = p::TRIM + (h % 8) as u8;
            for k in 0..3 {
                let top = y - 4 - 4 * k;
                b.rect(x - 8 + k, top, x + 8 - k, top + 4, if k == 1 { p::PLASTER + 1 } else { c });
                b.hline(x - 8 + k, x + 8 - k, top, if k == 1 { p::PLASTER + 3 } else { p::SHADE });
                b.hline(x - 8 + k, x + 8 - k, top + 3, p::WOOD);
            }
        }
        Ware::Crate => {
            b.rect(x - 9, y - 13, x + 9, y, p::FENCE);
            b.hline(x - 9, x + 9, y - 13, p::FIELD);
            b.hline(x - 9, x + 9, y - 7, p::WOOD);
            b.hline(x - 9, x + 9, y - 1, p::WOOD);
            b.vline(x - 9, y - 13, y, p::FIELD);
            b.vline(x + 8, y - 13, y, p::WOOD);
            for k in [-7, 6] {
                b.spot(x + k, y - 11, p::ROCK_DARK);
                b.spot(x + k, y - 4, p::ROCK_DARK);
            }
        }
        Ware::Bundle => {
            round(b, x, y - 5, 8, 6, [p::WOOD + 1, p::WOOD + 2, p::FENCE]);
            b.vline(x, y - 11, y, p::THATCH + 2);
            b.hline(x - 7, x + 7, y - 5, p::THATCH + 2);
            b.disc(x, y - 11, 2, 2, p::THATCH + 3);
        }
    }
}

/// A brass candle stick standing on `y`.
pub(super) fn brass(b: &mut Brush, x: i32, y: i32) {
    b.disc(x, y - 1, 6, 3, p::THATCH);
    b.disc(x - 1, y - 2, 4, 2, p::THATCH + 2);
    b.rect(x - 2, y - 6, x + 2, y - 2, p::THATCH + 1);
    b.spot(x - 2, y - 5, p::PATH);
}

/// The wax of a candle from `y` up `high` units, and its black wick.
pub(super) fn wax(b: &mut Brush, x: i32, y: i32, high: i32) {
    let top = y - high;
    b.rect(x - 2, top + 8, x + 3, y, p::PAPER);
    b.rect(x + 1, top + 8, x + 3, y, p::PLASTER + 1);
    b.hline(x - 2, x + 3, top + 8, p::PATH);
    b.spot(x - 2, top + 11, p::PAPER);
    b.vline(x, top + 5, top + 8, p::WOOD);
}

/// A lit candle: the wax and a flame whose middle is `high` units above the foot of the wax.
pub(super) fn candle(b: &mut Brush, x: i32, y: i32, high: i32) {
    brass_foot(b, x, y);
    wax(b, x, y, high);
    let mid = y - high;
    b.oval(x, mid + 1, 4, 6, |_, _, dx, dy| if dx * dx + dy * dy > 1500 { p::FIRE + 1 } else { p::FIRE + 2 });
    b.rect(x - 1, mid - 7, x + 1, mid - 4, p::FIRE + 1);
    b.rect(x - 1, mid - 1, x + 2, mid + 3, p::FIRE + 2);
}

fn brass_foot(b: &mut Brush, x: i32, y: i32) {
    b.disc(x, y, 5, 2, p::THATCH + 1);
    b.hline(x - 4, x + 4, y + 1, p::THATCH);
}
