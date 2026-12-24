//! Whole-number noise over the world: a hash of a point and a smooth value between lattice points.

/// A well mixed number for one point, seed and salt.
pub fn hash(seed: u64, salt: u64, x: i32, y: i32) -> u64 {
    let mut z = seed ^ salt.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    z = z.wrapping_add((x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    z ^= (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    z = (z ^ (z >> 31)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z ^ (z >> 29)
}

/// Noise from 0 to 255 that changes smoothly over lattice cells `cell` units wide.
pub fn value(seed: u64, salt: u64, x: i32, y: i32, cell: i32) -> i32 {
    let (gx, gy) = (x.div_euclid(cell), y.div_euclid(cell));
    let ease = |f: i32| f * f * (3 * 256 - 2 * f) / 65536;
    let (fx, fy) = (ease(x.rem_euclid(cell) * 256 / cell), ease(y.rem_euclid(cell) * 256 / cell));
    let at = |i: i32, j: i32| (hash(seed, salt, i, j) & 255) as i32;
    let top = at(gx, gy) * (256 - fx) + at(gx + 1, gy) * fx;
    let low = at(gx, gy + 1) * (256 - fx) + at(gx + 1, gy + 1) * fx;
    (top * (256 - fy) + low * fy) >> 16
}
