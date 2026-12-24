//! The hearth: a chimney breast of stones under a timber mantel, the dark opening, logs, and the fire.

use super::brush::{dot, hash, Brush};
use super::{Flame, Point};
use present::palette as p;

/// The middle of the flame's body and of the embers.
pub(super) const BODY: Point = Point(32, 42);
pub(super) const EMBER: Point = Point(32, 49);

/// One tongue of flame: its foot column, half width, and height in units.
const TONGUES: [[(i32, i32, i32); 3]; 4] = [
    [(31, 9, 30), (23, 5, 17), (41, 5, 20)],
    [(29, 9, 26), (40, 6, 24), (22, 4, 12)],
    [(33, 9, 33), (24, 6, 21), (43, 4, 13)],
    [(34, 8, 27), (26, 6, 25), (41, 4, 16)],
];

/// Stones laid in courses, from the seed.
fn stones(seed: u64, t: i32, x: i32, y: i32) -> u8 {
    let (u, v) = (x * 64 / t, y * 64 / t + 40);
    let row = v.div_euclid(12);
    let shift = (hash(seed, row, 100) % 20) as i32;
    let width = 17 + (hash(seed, row, 101) % 8) as i32;
    let k = (u + shift).div_euclid(width);
    let at = (u + shift).rem_euclid(width) * t / 64;
    let low = v.rem_euclid(12) * t / 64;
    if low >= 11 * t / 64 || at == 0 {
        return p::WOOD + 3;
    }
    let base = [p::SHADE, p::ROCK, p::SHADE, p::PLASTER][(hash(seed, k, row) % 4) as usize];
    if low == 0 {
        p::ROCK_LIGHT
    } else if hash(seed, x, y) % 9 == 0 || (low >= 8 * t / 64 && dot(x, y, 2)) {
        p::ROCK_DARK
    } else {
        base
    }
}

pub(super) fn hearth(b: &mut Brush, flame: Option<Flame>) {
    let (seed, t) = (b.seed, b.t);
    b.ground(0, 64, 60, 64);
    // The chimney, narrower than the breast, with its shaded side.
    b.paint(12, -40, 52, -10, move |x, y| stones(seed, t, x, y));
    b.mix(44, -40, 52, -10, p::ROCK_DARK, p::WOOD + 3, 1);
    b.vline(12, -40, -10, p::ROCK_LIGHT);
    b.hline(12, 52, -40, p::ROCK_LIGHT);
    b.paint(2, -2, 62, 56, move |x, y| stones(seed, t, x, y));
    b.mix(56, -2, 62, 56, p::ROCK_DARK, p::WOOD + 3, 1);
    b.vline(2, -2, 56, p::ROCK_LIGHT);
    // The mantel: a beam with its top seen, and a pot and a plate on it.
    b.top(0, -12, 64, -5, 6);
    b.rect(0, -5, 64, 2, p::WOOD + 1);
    b.hline(0, 64, -12, p::FIELD);
    b.hline(0, 64, -5, p::FIELD);
    b.hline(0, 64, 1, p::WOOD);
    for x in [6, 56] {
        b.spot(x, -2, p::INK);
        b.spot(x + 1, -1, p::ROCK);
    }
    b.mix(2, 2, 62, 5, p::ROCK_DARK, p::WOOD + 3, 2);
    b.oval(13, -14, 6, 6, |_, _, dx, dy| if dx + dy < -35 { p::FENCE } else if dx > 20 { p::WOOD } else { p::DOOR });
    b.rect(9, -22, 17, -19, p::DOOR);
    b.hline(9, 17, -22, p::FENCE);
    b.oval(48, -17, 7, 8, |_, _, dx, dy| if dx * dx + dy * dy > 2500 { p::ROCK_LIGHT } else if dx + dy > 0 { p::ROCK } else { p::ROCK_LIGHT });
    // The arch of the opening, its ring of dressed stones, then the dark inside with soot.
    b.oval(32, 24, 23, 17, |x, y, dx, dy| if (dx + 64) % 21 < 3 { p::WOOD + 3 } else if dy < -30 && dx < 10 { p::ROCK_LIGHT } else if dot(x, y, 2) { p::ROCK } else { p::PLASTER });
    b.rect(9, 24, 55, 55, p::ROCK);
    b.mix(48, 24, 55, 55, p::ROCK, p::ROCK_DARK, 3);
    for y in [33, 43] {
        b.hline(9, 14, y, p::WOOD + 3);
        b.hline(50, 55, y + 2, p::WOOD + 3);
    }
    let dark = |x: i32, y: i32, _: i32, dy: i32| if dy > -20 && dot(x, y, 1) { p::WOOD } else { p::INK };
    b.oval(32, 24, 18, 13, dark);
    b.paint(14, 24, 50, 55, |x, y| if y * 64 / t > 40 && dot(x, y, 2) { p::WOOD } else { p::INK });
    // The hook and the chain.
    b.vline(32, 11, 17, p::ROCK_DARK);
    // Ash and two logs on the hearth floor.
    b.mix(15, 49, 49, 55, p::ROCK_DARK, p::SHADE, 1);
    for (x0, y0) in [(17, 48), (31, 50)] {
        b.rect(x0, y0, x0 + 16, y0 + 5, p::WOOD + 1);
        b.hline(x0, x0 + 16, y0, p::WOOD + 2);
        b.hline(x0, x0 + 16, y0 + 4, p::WOOD);
        b.disc(x0 + 1, y0 + 2, 2, 3, p::FENCE);
        b.spot(x0 + 1, y0 + 2, p::WOOD + 1);
    }
    match flame {
        Some(Flame::Burning(k)) => burn(b, usize::from(k % 4)),
        Some(Flame::Embers) => {
            for x in b.px(17)..b.px(47) {
                let top = 47 + (hash(seed, x / 3, 102) % 3) as i32;
                for y in b.px(top)..b.px(52).max(b.px(top) + 1) {
                    let h = hash(seed, x / 2, y / 2) % 6;
                    b.put(x, y, if h < 3 { p::FIRE } else if h == 3 && t >= 32 { p::FIRE + 1 } else { p::INK });
                }
            }
            b.rect(30, 48, 34, 51, p::FIRE);
        }
        None => {}
    }
    // The hearthstone, out on the floor, and the fire irons.
    b.paint(3, 55, 61, 62, |x, y| if hash(seed, x, y) % 7 == 0 { p::ROCK } else if dot(x, y, 1) { p::SHADE } else { p::PLASTER });
    b.hline(3, 61, 55, p::ROCK_LIGHT);
    b.hline(3, 61, 61, p::ROCK_DARK);
    b.vline(58, 30, 58, p::ROCK_DARK);
    b.vline(59, 30, 58, p::ROCK_LIGHT);
    b.disc(59, 30, 3, 3, p::ROCK_DARK);
}

fn burn(b: &mut Brush, frame: usize) {
    let seed = b.seed ^ frame as u64;
    // Outer, middle and heart of each tongue.
    for (step, colour) in [(0, p::FIRE), (1, p::FIRE + 1), (2, p::FIRE + 2)] {
        for &(cx, hw, high) in &TONGUES[frame] {
            let (w, h) = (hw * (3 - step) / 3 + i32::from(step == 0), high * (5 - step * 3 / 2) / 5);
            for i in 0..h {
                let taper = if i < h / 4 { w - (h / 4 - i) / 2 } else { w * (h - i) / (h - h / 4).max(1) };
                let lean = (hash(seed, cx, i / 5) % 3) as i32 - 1;
                let x = cx + lean * i / h.max(1) * 2 + lean * i32::from(i > h / 2);
                if taper > 0 {
                    b.rect(x - taper, 51 - i, x + taper, 52 - i, colour);
                }
            }
        }
    }
    b.rect(26, 45, 38, 51, p::FIRE + 1);
    b.disc(32, 47, 4, 4, p::FIRE + 2);
    b.disc(32, 42, 2, 4, p::FIRE + 2);
    // Sparks above, and the glow on the floor of the hearth.
    for k in 0..4 {
        let x = 19 + (hash(seed, k, 103) % 27) as i32;
        b.spot(x, 17 + (hash(seed, k, 104) % 14) as i32, p::FIRE + 1);
    }
    for x in b.px(16)..b.px(48) {
        let y = b.px(53);
        b.put(x, y, if x % 3 == 0 { p::FIRE + 1 } else { p::FIRE });
    }
}
