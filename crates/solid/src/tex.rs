//! What is drawn on a surface; all measures in metres (`TEX` of `spikes/world-2d5/kit.js`).
use crate::math::{clamp, hash, noise, step};
use crate::mesh::{tex, Hit, Tex};

/// Fades a detail of the size `s` out as it becomes smaller than the points of the picture.
pub fn seen_at(s: f64, px: f64) -> f64 {
    clamp((s / px - 1.2) / 1.6, 0.0, 1.0)
}

/// Grain along u, boards of the width `board` side by side along w (0: one piece), a dark gap between them, ends
/// every `long` metres.
#[derive(Clone, Copy, Debug)]
pub struct Wood {
    pub board: f64,
    pub long: f64,
    pub grain: f64,
    pub gap: f64,
    pub uneven: f64,
    pub seed: f64,
}
impl Default for Wood {
    fn default() -> Wood {
        Wood { board: 0.0, long: 0.0, grain: 1.0, gap: 0.012, uneven: 0.1, seed: 0.0 }
    }
}
/// The light a wood texture adds at a place: kinds that turn the grain call this with u and w changed.
pub fn wood_at(o: &Wood, u: f64, w: f64, q: &mut Hit) {
    let Wood { board, long, grain, gap, uneven, seed } = *o;
    let n = if board != 0.0 { (w / board).floor() } else { 0.0 };
    let s = n * 7.3 + seed * 13.7;
    let mut l = 0.0;
    if board != 0.0 {
        let f = w - n * board;
        let e = f.min(board - f);
        l += (hash(s + 0.5) - 0.5) * uneven * 2.0;
        if e < gap.max(q.px * 0.5) {
            l -= 0.3 * (gap / q.px * 1.4).min(1.0);
        }
        if long != 0.0 {
            let at = u / long + hash(s + 3.1);
            let k = at.floor();
            let d = (at - k - 0.5).abs() * long;
            l += (hash(s + k * 5.7) - 0.5) * uneven;
            if d > long / 2.0 - gap.max(q.px * 0.5) {
                l -= 0.25 * (gap / q.px * 1.4).min(1.0);
            }
        }
    }
    q.l += l + grain * ((noise(u * 1.7 + s, w * 22.0 + s) - 0.5) * 0.16 * seen_at(0.06, q.px) + (noise(u * 0.6 + s * 2.0, w * 5.0 + s) - 0.5) * 0.1);
}
pub fn wood(o: Wood) -> Tex {
    tex(move |u, w, q| wood_at(&o, u, w, q))
}

/// Courses of stone or brick: `long` by `high`, joints `gap` wide; `ragged` makes them unlike. `joint`: the material
/// of the joints.
#[derive(Clone, Copy, Debug)]
pub struct Stone {
    pub long: f64,
    pub high: f64,
    pub gap: f64,
    pub ragged: f64,
    pub uneven: f64,
    pub joint: Option<usize>,
    pub seed: f64,
}
impl Default for Stone {
    fn default() -> Stone {
        Stone { long: 0.42, high: 0.22, gap: 0.02, ragged: 0.35, uneven: 0.16, joint: None, seed: 0.0 }
    }
}
pub fn stone_at(o: &Stone, u: f64, w: f64, q: &mut Hit) {
    let Stone { long, high, gap, ragged, uneven, joint, seed } = *o;
    let y = w / high + (noise(u * 0.9 + seed, w * 0.7) - 0.5) * ragged * 0.6;
    let r = y.floor();
    let odd = (r as i64 & 1) as f64;
    let x = u / long + odd * 0.5 + (hash(r * 3.7 + seed) - 0.5) * ragged;
    let c = (x + (noise(r * 5.1 + seed, w) - 0.5) * ragged * 0.2).floor();
    let (fx, fy, k) = (x - c, y - r, hash(c * 12.9 + r * 78.2 + seed));
    let e = (fx.min(1.0 - fx) * long).min(fy.min(1.0 - fy) * high);
    if e < (gap * (0.7 + 0.6 * k)).max(q.px * 0.45) {
        q.l -= 0.24 * (gap / q.px * 1.5).min(1.0);
        if let Some(j) = joint {
            if gap > q.px * 0.6 {
                q.m = j;
            }
        }
    } else {
        let edge = if fy > 0.72 {
            0.05
        } else if fy < 0.2 {
            -0.05
        } else {
            0.0
        };
        q.l += (k - 0.5) * uneven * 2.0 + (noise(u * 9.0 + seed, w * 9.0) - 0.5) * 0.12 * seen_at(0.1, q.px) + edge;
    }
}
pub fn stone(o: Stone) -> Tex {
    tex(move |u, w, q| stone_at(&o, u, w, q))
}

#[derive(Clone, Copy, Debug)]
pub struct Plaster {
    pub stains: f64,
    pub seed: f64,
}
impl Default for Plaster {
    fn default() -> Plaster {
        Plaster { stains: 1.0, seed: 0.0 }
    }
}
pub fn plaster(o: Plaster) -> Tex {
    let Plaster { stains, seed } = o;
    tex(move |u, w, q| {
        q.l += (noise(u * 0.8 + seed, w * 0.8) - 0.5) * 0.14 * stains + (noise(u * 5.0 + seed, w * 5.0) - 0.5) * 0.07 * seen_at(0.15, q.px)
            - 0.1 * stains * step(0.5, 0.0, w) * noise(u * 2.0 + seed, 3.0);
    })
}

/// Rows of tiles or shingles laid over one another: w goes up the roof.
#[derive(Clone, Copy, Debug)]
pub struct Tiles {
    pub wide: f64,
    pub high: f64,
    pub uneven: f64,
    pub round: bool,
    pub seed: f64,
}
impl Default for Tiles {
    fn default() -> Tiles {
        Tiles { wide: 0.24, high: 0.3, uneven: 0.16, round: true, seed: 0.0 }
    }
}
pub fn tiles(o: Tiles) -> Tex {
    let Tiles { wide, high, uneven, round, seed } = o;
    tex(move |u, w, q| {
        let r = (w / high).floor();
        let x = u / wide + (r as i64 & 1) as f64 * 0.5;
        let c = x.floor();
        let (fx, fy, k) = (x - c - 0.5, w / high - r, hash(c * 9.7 + r * 31.3 + seed));
        let low = if round { fy - 0.34 * (1.0 - (1.0 - 4.0 * fx * fx).max(0.0).sqrt()) } else { fy - 0.06 * k };
        let f = seen_at(high * 0.5, q.px);
        let lap = if low < 0.1 {
            -0.26 * f
        } else if low < 0.24 {
            0.08 * f
        } else {
            0.0
        };
        let side = if fx.abs() > 0.5 - (q.px / wide * 0.4).max(0.05) { 0.16 * f } else { 0.0 };
        q.l += (k - 0.5) * uneven * 2.0 * f + lap - side + (noise(u * 0.5 + seed, w * 0.5) - 0.5) * 0.14;
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Thatch {
    pub rows: f64,
    pub seed: f64,
}
impl Default for Thatch {
    fn default() -> Thatch {
        Thatch { rows: 0.55, seed: 0.0 }
    }
}
pub fn thatch(o: Thatch) -> Tex {
    let Thatch { rows, seed } = o;
    tex(move |u, w, q| {
        let y = w / rows + (noise(u * 1.5 + seed, 1.0) - 0.5) * 0.35;
        let f = y - y.floor();
        q.l += (noise(u * 26.0 + seed, w * 2.2) - 0.5) * 0.34 * seen_at(0.05, q.px) + (noise(u * 5.0 + seed, w * 0.9) - 0.5) * 0.16 - if f < 0.14 { 0.18 } else { 0.0 }
            + if f > 0.7 { 0.04 } else { 0.0 };
    })
}

/// Cloth; `stripe` metres wide stripes of the material `to`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cloth {
    pub stripe: f64,
    pub to: Option<usize>,
    pub seed: f64,
}
pub fn cloth(o: Cloth) -> Tex {
    let Cloth { stripe, to, seed } = o;
    tex(move |u, w, q| {
        if let (true, Some(to)) = (stripe != 0.0, to) {
            if (u / stripe).floor() as i64 & 1 == 1 {
                q.m = to;
            }
        }
        q.l += (noise(u * 3.0 + seed, w * 3.0) - 0.5) * 0.1;
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Rough {
    pub size: f64,
    pub much: f64,
    pub seed: f64,
}
impl Default for Rough {
    fn default() -> Rough {
        Rough { size: 0.2, much: 0.14, seed: 0.0 }
    }
}
pub fn rough(o: Rough) -> Tex {
    let Rough { size, much, seed } = o;
    tex(move |u, w, q| {
        q.l += (noise(u / size + seed, w / size) - 0.5) * much * 2.0 * seen_at(size * 0.6, q.px) + (noise(u / size / 5.0 + seed, w / size / 5.0) - 0.5) * much;
    })
}

/// Textures one over the other.
pub fn both(all: Vec<Tex>) -> Tex {
    tex(move |u, w, q| {
        for f in &all {
            f(u, w, q);
        }
    })
}
