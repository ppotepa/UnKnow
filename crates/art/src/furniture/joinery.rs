//! The joiner's pieces: counter, shelf, table and bench. Neighbours of a kind join into one.

use super::brush::{dot, hash, Brush};
use super::wares::{self, Ware};
use super::{Point, Spec};
use present::palette as p;
use world::things::Kind;

pub(super) const TABLE_FLAMES: [Point; 2] = [Point(9, 3), Point(55, 3)];

/// Counts the wares out: a loaf of a stack each, up to three.
fn spread(items: &[(Kind, u16)]) -> Vec<Ware> {
    items.iter().flat_map(|&(k, qty)| std::iter::repeat(Ware::of(k)).take(if k == Kind::Loaf { qty.clamp(1, 3) as usize } else { 1 })).collect()
}

pub(super) fn counter(b: &mut Brush, s: &Spec) {
    let (l, r) = (if s.left { 0 } else { 2 }, if s.right { 64 } else { 62 });
    b.ground(l, r, 60, 64);
    // The top: a thick slab seen from above, then its front edge.
    b.top(l, 2, r, 25, 8);
    b.hline(l, r, 2, p::FIELD);
    b.mix(l, 25, r, 30, p::WOOD + 2, p::FENCE, 1);
    b.hline(l, r, 25, p::FIELD);
    b.hline(l, r, 30, p::WOOD);
    // The front: boards, an inset panel and a plinth.
    let (a, z) = (if s.left { 0 } else { 3 }, if s.right { 64 } else { 61 });
    b.boards(a, 31, z, 57, 11, false);
    b.mix(a, 31, z, 34, p::TRUNK, p::WOOD, 3);
    b.rect(a, 36, z, 40, p::WOOD + 2);
    b.mix(a, 38, z, 40, p::WOOD + 2, p::WOOD + 1, 2);
    b.hline(a, z, 40, p::WOOD);
    for k in 0..3 {
        let x = 7 + 22 * k + (hash(s.seed, k, 40) % 5) as i32;
        if x > a && x < z - 2 {
            b.spot(x, 38, p::ROCK_LIGHT);
            b.spot(x + 1, 39, p::WOOD);
        }
    }
    b.mix(a, 57, z, 61, p::WOOD, p::TRUNK, 1);
    b.hline(a, z, 57, p::WOOD + 2);
    // A knot and a stain, never at the same place twice.
    let k = 8 + (hash(s.seed, 1, 41) % 44) as i32;
    b.disc(k, 47, 2, 3, p::WOOD);
    b.spot(k, 46, p::WOOD + 2);
    if !s.left {
        b.post(2, 31, 8, 61);
        b.vline(2, 3, 30, p::WOOD + 2);
    }
    if !s.right {
        b.post(56, 31, 62, 61);
        b.vline(61, 3, 30, p::WOOD + 1);
    }
    let lying = match s.wares {
        Some(items) => spread(items),
        None => {
            let own = [[Ware::Cup, Ware::Loaf], [Ware::Bowl, Ware::Cup], [Ware::Jug, Ware::Cup], [Ware::Loaf, Ware::Cloth]];
            own[(hash(s.seed, 2, 42) % 4) as usize].to_vec()
        }
    };
    for (i, w) in lying.into_iter().take(4).enumerate() {
        let jitter = (hash(s.seed, i as i32, 43) % 3) as i32 - 1;
        let at = if s.wares.is_some() { [10, 25, 40, 54][i] } else { [15, 46][i % 2] + jitter * 4 };
        wares::draw(b, w, at + jitter, 20 + (i as i32 % 2) * 2, hash(s.seed, i as i32, 44));
    }
}

pub(super) fn shelf(b: &mut Brush, s: &Spec) {
    let (l, r) = (if s.left { 0 } else { 2 }, if s.right { 64 } else { 62 });
    b.ground(l, r, 56, 61);
    // The top of the rack and the boards behind it, dark in the shade of the shelves.
    b.top(l, -48, r, -38, 5);
    b.hline(l, r, -48, p::FIELD);
    b.hline(l, r, -38, p::WOOD);
    b.boards(l, -37, r, 52, 9, true);
    b.mix(l, -37, r, 52, p::WOOD, p::TRUNK, 1);
    b.paint(l, -37, r, 52, |x, y| if dot(x, y, 2) || hash(s.seed >> 24, x / 9, y / 3) % 5 == 0 { p::WOOD } else { p::TRUNK });
    for k in 0..6 {
        b.vline(k * 11 + 6, -37, 52, p::WOOD);
    }
    let lying: Vec<Ware> = match s.wares {
        Some(items) => spread(items),
        None => (0..9).map(|i| Ware::stored(hash(s.seed, i, 50))).collect(),
    };
    for (row, y) in [-14, 14, 44].into_iter().enumerate() {
        // The shadow of the board above, then what stands here, then this board.
        b.mix(l, y - 24, r, y - 19, p::WOOD, p::TRUNK, 1);
        for (i, &w) in lying.iter().enumerate().skip(row * 3).take(3) {
            let jitter = (hash(s.seed, i as i32, 51) % 3) as i32 - 1;
            wares::draw(b, w, [13, 32, 51][i % 3] + jitter, y + 1, hash(s.seed, i as i32, 52));
        }
        b.rect(l, y, r, y + 3, p::FENCE);
        b.hline(l, r, y, p::FIELD);
        b.mix(l, y + 3, r, y + 7, p::WOOD + 1, p::TRUNK, 1);
        b.hline(l, r, y + 6, p::WOOD);
    }
    b.boards(l, 51, r, 58, 16, false);
    if !s.left {
        b.post(2, -38, 7, 60);
    }
    // One post between two joined racks.
    b.post(if s.right { 61 } else { 57 }, -38, if s.right { 64 } else { 62 }, 60);
}

pub(super) fn table(b: &mut Brush, s: &Spec) {
    let (l, r) = (if s.left { 0 } else { 3 }, if s.right { 64 } else { 61 });
    b.ground(l + 1, r - 1, 55, 63);
    // Legs: the far pair short and in shade under the top, the near pair down to the floor.
    for (x, open) in [(l + 4, !s.left), (r - 10, !s.right)] {
        if open {
            b.mix(x + 6, 38, x + 9, 50, p::WOOD, p::TRUNK, 1);
            b.post(x, 38, x + 6, 61);
            b.hline(x, x + 6, 60, p::WOOD);
        }
    }
    b.top(l, 12, r, 37, 9);
    b.hline(l, r, 12, p::FIELD);
    b.rect(l, 37, r, 43, p::WOOD + 1);
    b.mix(l, 37, r, 40, p::WOOD + 2, p::WOOD + 1, 1);
    b.hline(l, r, 37, p::FIELD);
    b.hline(l, r, 42, p::WOOD);
    if !s.left {
        b.vline(l, 13, 42, p::WOOD + 2);
    }
    if !s.right {
        b.vline(r - 1, 13, 42, p::WOOD + 1);
    }
    // Some tables carry a runner of one of the trim colours, hanging over the front.
    if hash(s.seed, 3, 60) % 3 == 0 {
        let c = p::TRIM + (hash(s.seed, 4, 60) % 8) as u8;
        let x = 22 + (hash(s.seed, 5, 60) % 5) as i32;
        b.paint(x, 13, x + 16, 48, |px, py| if dot(px, py, 1) { p::WOOD + 1 } else { c });
        b.vline(x + 2, 13, 47, p::FIELD);
        b.vline(x + 13, 13, 47, p::FIELD);
        b.hline(x, x + 16, 37, p::WOOD);
        for k in 0..5 {
            b.vline(x + 1 + 3 * k, 48, 50, c);
        }
    }
    let lying = match s.wares {
        Some(items) => spread(items),
        None => {
            let own = [[Ware::Cup, Ware::Bowl], [Ware::Loaf, Ware::Cup], [Ware::Bowl, Ware::Notebook], [Ware::Jug, Ware::Cup]];
            own[(hash(s.seed, 2, 61) % 4) as usize].to_vec()
        }
    };
    for (i, w) in lying.into_iter().take(6).enumerate() {
        let jitter = (hash(s.seed, i as i32, 62) % 5) as i32 - 2;
        let (x, y) = [(23, 25), (40, 33), (41, 22), (22, 35), (12, 32), (53, 31)][i];
        wares::draw(b, w, x + jitter, y, hash(s.seed, i as i32, 63));
    }
    if s.lit {
        for Point(x, _) in TABLE_FLAMES {
            wares::candle(b, x, 22, 14);
        }
    }
}

pub(super) fn bench(b: &mut Brush, s: &Spec) {
    let (l, r) = (if s.left { 0 } else { 3 }, if s.right { 64 } else { 61 });
    b.ground(l + 1, r - 1, 56, 63);
    for (x, open) in [(l + 4, !s.left), (r - 10, !s.right)] {
        if open {
            b.post(x, 40, x + 6, 61);
            b.mix(x + 6, 40, x + 8, 50, p::WOOD, p::TRUNK, 1);
        }
    }
    b.top(l, 27, r, 41, 7);
    b.hline(l, r, 27, p::FIELD);
    b.rect(l, 41, r, 46, p::WOOD + 1);
    b.hline(l, r, 41, p::FIELD);
    b.hline(l, r, 45, p::WOOD);
    if !s.left {
        b.vline(l, 28, 45, p::WOOD + 2);
        b.spot(l + 5, 33, p::WOOD);
        b.spot(l + 5, 32, p::ROCK_LIGHT);
    }
    if !s.right {
        b.vline(r - 1, 28, 45, p::WOOD);
        b.spot(r - 6, 33, p::WOOD);
    }
    let k = 12 + (hash(s.seed, 1, 70) % 36) as i32;
    b.disc(k, 33, 2, 1, p::WOOD + 1);
}
