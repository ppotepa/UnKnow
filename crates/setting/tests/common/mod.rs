//! Generated towns for the tests, and questions about triangles.
#![allow(dead_code)]

use solid::V3;
use world::World;

/// The seeds every test walks.
pub const SEEDS: [u64; 5] = [1, 2, 3, 5, 8];

pub fn town(seed: u64) -> World {
    genesis::generate(&genesis::prototype_params(seed))
}

/// A box in metres.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub lo: V3,
    pub hi: V3,
}

/// Whether a triangle meets a box: no axis parts them (the sides of the box, the triangle's own way, and the crossings
/// of their edges).
pub fn meets(t: &[V3; 3], b: &Block) -> bool {
    let mid: V3 = std::array::from_fn(|a| (b.lo[a] + b.hi[a]) / 2.0);
    let half: V3 = std::array::from_fn(|a| (b.hi[a] - b.lo[a]) / 2.0);
    let p = t.map(|q| solid::math::sub(q, mid));
    let parted = |n: V3| {
        let r: f64 = (0..3).map(|a| half[a] * n[a].abs()).sum();
        let d = p.map(|q| solid::math::dot(q, n));
        d[0].min(d[1]).min(d[2]) > r || d[0].max(d[1]).max(d[2]) < -r
    };
    let edges = [0, 1, 2].map(|i| solid::math::sub(p[(i + 1) % 3], p[i]));
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    !(axes.iter().any(|&n| parted(n)) || parted(solid::math::cross(edges[0], edges[1])) || edges.iter().any(|&e| axes.iter().any(|&a| parted(solid::math::cross(e, a)))))
}

/// The triangles of a mesh or a world of solids: `v` eight numbers a corner, `i` three corners a triangle.
pub fn triangle(v: &[f32], i: &[u32], t: usize) -> [V3; 3] {
    [0, 1, 2].map(|c| {
        let o = i[t * 3 + c] as usize * 8;
        [f64::from(v[o]), f64::from(v[o + 1]), f64::from(v[o + 2])]
    })
}
