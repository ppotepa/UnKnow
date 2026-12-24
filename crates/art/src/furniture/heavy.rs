//! Bed, barrel, altar and anvil.

use super::brush::{dot, hash, Brush};
use super::wares;
use super::Point;
use present::palette as p;

pub(super) const ALTAR_FLAMES: [Point; 2] = [Point(14, -17), Point(50, -17)];

pub(super) fn bed(b: &mut Brush) {
    let seed = b.seed;
    // The blanket's colours: shade, body and the lit ridge of a fold.
    let [dark, body, ridge] = [[p::TRIM + 2, p::CLOTH_DARK + 3, p::CLOTH + 3], [p::TRIM + 1, p::CLOTH_DARK, p::CLOTH], [p::TRIM, p::CLOTH_DARK + 5, p::CLOTH + 5], [p::TRIM + 4, p::CLOTH_DARK + 4, p::CLOTH + 4]][(hash(seed, 1, 80) % 4) as usize];
    b.ground(3, 61, 59, 64);
    // Headboard with its posts.
    b.boards(8, -18, 56, 0, 10, false);
    b.rect(8, -20, 56, -16, p::FENCE);
    b.hline(8, 56, -20, p::FIELD);
    b.hline(8, 56, -16, p::WOOD);
    for x in [3, 54] {
        b.post(x, -22, x + 7, 60);
        b.disc(x + 3, -21, 4, 3, p::WOOD + 2);
        b.spot(x + 2, -22, p::FIELD);
    }
    // The mattress of straw in its ticking, and straw that gets out.
    b.mix(9, -4, 55, 46, p::PLASTER + 2, p::PLASTER + 1, 1);
    for k in 0..10 {
        let y = -2 + (hash(seed, k, 81) % 46) as i32;
        let x = if k % 2 == 0 { 8 } else { 55 };
        b.hline(x - 2, x + 2, y, p::THATCH + 2);
    }
    // The pillow, dented in its middle.
    let px = 30 + (hash(seed, 2, 82) % 5) as i32;
    b.oval(px, 3, 18, 8, |x, y, dx, dy| if dy + dx / 2 > 30 { p::PLASTER + 1 } else if dy + dx / 2 > 8 && dot(x, y, 2) { p::PLASTER + 2 } else { p::PLASTER + 3 });
    b.hline(px - 6, px + 7, 4, p::PLASTER + 2);
    // The blanket, with its turned down sheet and folds.
    b.paint(9, 12, 55, 46, |x, y| if dot(x, y, 1) && hash(seed, x / 7, y / 9) % 3 == 0 { dark } else { body });
    b.vline(9, 12, 46, ridge);
    b.mix(45, 18, 55, 46, body, dark, 3);
    b.rect(9, 11, 55, 17, p::PLASTER + 2);
    b.hline(9, 55, 11, p::PLASTER + 3);
    b.mix(9, 17, 55, 19, dark, p::INK, 1);
    for k in 0..3 {
        let x = 13 + 13 * k + (hash(seed, k, 83) % 6) as i32;
        for i in 0..14 {
            b.spot(x + i / 2, 22 + i + 3 * k, dark);
            b.spot(x + i / 2 + 1, 22 + i + 3 * k, dark);
            b.spot(x + i / 2 - 1, 22 + i + 3 * k, ridge);
        }
    }
    // Stripes woven near the foot.
    b.mix(9, 35, 55, 38, p::THATCH + 2, body, 1);
    b.mix(9, 40, 55, 41, p::THATCH + 2, body, 2);
    // The foot board.
    b.rect(8, 44, 56, 49, p::FENCE);
    b.hline(8, 56, 44, p::FIELD);
    b.hline(8, 56, 48, p::WOOD);
    b.boards(8, 49, 56, 58, 12, false);
    b.hline(8, 56, 57, p::WOOD);
    for x in [3, 54] {
        b.post(x, 40, x + 7, 62);
        b.disc(x + 3, 41, 4, 2, p::WOOD + 2);
    }
}

pub(super) fn barrel(b: &mut Brush) {
    let seed = b.seed;
    b.ground(8, 56, 55, 63);
    // The staves, bulging in the middle: a column of the body at a time.
    for x in b.px(12)..b.px(52) {
        let dx = ((2 * x + 1) * 32 - 32 * b.t) / b.t;
        let drop = 7 * (400 - dx * dx).max(0) / 400;
        let bulge = 14 + drop;
        for y in b.px(bulge)..b.px(52 + drop) {
            let v = y * 64 / b.t;
            let narrow = if v < 24 { (24 - v) / 3 } else if v > 44 { (v - 44) / 3 } else { 0 };
            if dx.abs() > 20 - narrow {
                continue;
            }
            let stave = ((dx + 64) * 2 + (dx * dx.abs()) / 20) / 13;
            let edge = ((dx + 64) * 2 + (dx * dx.abs()) / 20) % 13 < 2;
            let light = dx + (hash(seed, stave, 90) % 7) as i32;
            let c = if edge {
                p::WOOD
            } else if light < -11 {
                p::FENCE
            } else if light < -4 || (light < 0 && dot(x, y, 2)) {
                p::WOOD + 2
            } else if light < 9 || (light < 14 && dot(x, y, 2)) {
                p::WOOD + 1
            } else {
                p::WOOD
            };
            b.put(x, y, if hash(seed, x, y / 4) % 13 == 0 && !edge { p::TRUNK } else { c });
        }
        // Two iron hoops, curved with the barrel.
        for (at, thick) in [(22, 4), (44, 5)] {
            let narrow = if at < 24 { 1 } else { 0 };
            if dx.abs() <= 20 - narrow {
                let y0 = b.px(at + drop - 1);
                for y in y0..y0 + b.px(thick).max(1) {
                    let c = if dx < -8 && y == y0 { p::ROCK_LIGHT } else if dx < -3 { p::ROCK } else if y == y0 { p::ROCK } else { p::ROCK_DARK };
                    b.put(x, y, c);
                }
                if (dx + 20) % 9 == 4 {
                    b.put(x, y0 + 1, p::ROCK_LIGHT);
                }
            }
        }
    }
    // The lid, set inside its rim.
    b.oval(32, 14, 18, 9, |_, _, dx, dy| if dx + 2 * dy < -30 { p::FIELD } else if dy > 40 { p::WOOD } else { p::WOOD + 2 });
    b.oval(32, 15, 14, 6, |x, y, dx, dy| {
        if dy < -40 {
            p::WOOD
        } else if (dx + 64) % 34 < 4 {
            p::WOOD + 1
        } else if dx < 0 || dot(x, y, 2) {
            p::FENCE
        } else {
            p::WOOD + 2
        }
    });
    b.disc(38, 15, 2, 1, p::WOOD);
    // A spigot.
    if hash(seed, 2, 91) % 2 == 0 {
        b.rect(30, 46, 34, 50, p::ROCK_DARK);
        b.hline(30, 34, 46, p::ROCK_LIGHT);
    }
}

pub(super) fn altar(b: &mut Brush, lit: bool) {
    let seed = b.seed;
    b.ground(1, 63, 57, 64);
    // A block of dressed stone on a step.
    let stone = move |x: i32, y: i32| {
        let h = hash(seed, x, y) % 17;
        if h == 0 { p::ROCK_DARK } else if h == 1 { p::ROCK_LIGHT } else if dot(x, y, 1) { p::PLASTER } else { p::ROCK }
    };
    b.paint(7, 22, 57, 54, stone);
    b.paint(3, 53, 61, 61, stone);
    b.hline(3, 61, 53, p::ROCK_LIGHT);
    b.mix(3, 58, 61, 61, p::ROCK_DARK, p::ROCK, 1);
    b.mix(46, 24, 57, 53, p::ROCK, p::ROCK_DARK, 2);
    b.vline(7, 24, 53, p::ROCK_LIGHT);
    b.vline(56, 24, 53, p::ROCK_DARK);
    // The slab on top and the white cloth over it.
    b.paint(4, 6, 60, 24, stone);
    b.mix(4, 6, 60, 22, p::PLASTER + 2, p::ROCK_LIGHT, 1);
    b.hline(4, 60, 6, p::PLASTER + 3);
    b.hline(4, 60, 24, p::ROCK_DARK);
    b.paint(10, 8, 54, 22, |x, y| if hash(seed, x / 3, y) % 11 == 0 { p::PLASTER + 2 } else { p::PLASTER + 3 });
    // It hangs down the front in folds, with a red band and a woven ring.
    b.paint(20, 22, 44, 46, |x, y| if (x / 3) % 3 == 2 { p::PLASTER + 1 } else if dot(x, y, 1) { p::PLASTER + 2 } else { p::PLASTER + 3 });
    b.hline(20, 44, 24, p::PLASTER + 1);
    b.rect(20, 39, 44, 43, p::ACCENT);
    b.hline(20, 44, 39, p::CROP);
    b.oval(32, 31, 6, 6, |_, _, dx, dy| if dx * dx + dy * dy > 1800 { p::CROP } else if dx.abs() + dy.abs() < 30 { p::ACCENT } else { p::PLASTER + 3 });
    for k in 0..8 {
        b.vline(21 + 3 * k, 46, 49, p::CROP);
    }
    // A bowl for offerings between the candles.
    b.oval(32, 13, 8, 4, |_, _, dx, dy| if dy < 0 { p::THATCH } else if dx < -10 { p::CROP } else { p::THATCH + 1 });
    b.disc(32, 12, 5, 2, p::WOOD);
    for Point(x, y) in ALTAR_FLAMES {
        wares::brass(b, x, 17);
        if lit {
            wares::candle(b, x, 11, y + 11);
        } else {
            wares::wax(b, x, 11, y + 11);
        }
    }
}

pub(super) fn anvil(b: &mut Brush) {
    let seed = b.seed;
    b.ground(8, 58, 55, 63);
    // The stump: bark down its side and rings on top.
    b.paint(14, 42, 50, 58, |x, y| {
        let h = hash(seed, x / 2, y / 5) % 7;
        if h == 0 { p::WOOD } else if h == 1 { p::WOOD + 2 } else if x % 5 == 0 { p::WOOD } else { p::WOOD + 3 }
    });
    b.mix(40, 42, 50, 58, p::WOOD + 3, p::WOOD, 2);
    b.oval(32, 58, 18, 4, |_, _, _, dy| if dy > 0 { p::WOOD } else { p::WOOD + 3 });
    b.oval(32, 42, 18, 6, |_, _, dx, dy| {
        let d = dx * dx + dy * dy;
        if d > 3300 { p::WOOD + 3 } else if (d / 500) % 2 == 0 { p::FENCE } else { p::WOOD + 2 }
    });
    // Foot and waist of the anvil.
    b.rect(20, 36, 46, 43, p::ROCK_DARK);
    b.hline(20, 46, 36, p::ROCK);
    b.hline(20, 46, 42, p::INK);
    b.rect(26, 29, 40, 37, p::ROCK_DARK);
    b.vline(26, 29, 36, p::ROCK);
    b.mix(34, 29, 40, 36, p::ROCK_DARK, p::INK, 2);
    // The body, the face on top and the horn to the left.
    b.rect(19, 23, 54, 30, p::ROCK_DARK);
    b.mix(19, 23, 40, 26, p::ROCK_DARK, p::ROCK, 2);
    for i in 0..15 {
        let x = 5 + i;
        b.rect(x, 20 - i / 6, x + 1, 22 + i / 2, p::ROCK_DARK);
        b.rect(x, 20 - i / 6, x + 1, 21 + i / 8, p::ROCK_LIGHT);
    }
    b.rect(19, 17, 55, 23, p::ROCK);
    b.mix(19, 17, 55, 23, p::ROCK, p::ROCK_LIGHT, 1);
    b.hline(19, 55, 17, p::ROCK_LIGHT);
    b.hline(21, 40, 19, p::ROCK_LIGHT);
    b.hline(19, 55, 23, p::INK);
    b.rect(46, 19, 49, 22, p::INK);
    // Scale and filings on the stump.
    for k in 0..7 {
        let x = 17 + (hash(seed, k, 95) % 30) as i32;
        b.spot(x, 40 + (hash(seed, k, 96) % 5) as i32, p::ROCK_DARK);
    }
}
