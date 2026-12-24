//! Vectors, turns and the few curves every solid shares. A matrix is its three columns.
//!
//! The same functions as the mock-up's (`spikes/rig-2d5/rig.js`) and as the character library's, so that a seed gives
//! the same thing in all three. Where JavaScript rounds another way than Rust, a function here does it JavaScript's way.
use std::f64::consts::PI;
pub use std::f64::consts::TAU;

pub type V3 = [f64; 3];
pub type M3 = [V3; 3];
/// One degree in radians.
pub const RAD: f64 = PI / 180.0;

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn len(a: V3) -> f64 {
    dot(a, a).sqrt()
}
/// The same direction, one long; a vector without length stays as it is.
pub fn unit(a: V3) -> V3 {
    let l = len(a);
    mul(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn mixv<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}
/// Holds `x` between two bounds; unlike `f64::clamp` it takes bounds that have crossed (the upper one wins).
pub fn clamp(x: f64, a: f64, b: f64) -> f64 {
    x.max(a).min(b)
}
pub fn ease(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}
/// Goes softly from 0 at `a` to 1 at `b`; `b` may lie before `a`.
pub fn step(a: f64, b: f64, x: f64) -> f64 {
    ease(clamp((x - a) / (b - a), 0.0, 1.0))
}
/// The part after the point, also below zero.
pub fn part1(x: f64) -> f64 {
    x - x.floor()
}

pub fn app(m: &M3, v: V3) -> V3 {
    std::array::from_fn(|i| m[0][i] * v[0] + m[1][i] * v[1] + m[2][i] * v[2])
}
pub fn mm(a: &M3, b: &M3) -> M3 {
    [app(a, b[0]), app(a, b[1]), app(a, b[2])]
}
pub fn rx(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]
}
pub fn ry(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
}
pub fn rz(a: f64) -> M3 {
    let (s, c) = a.sin_cos();
    [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]
}

/// A number between 0 and 1 that belongs to `n`: the only source of chance in a solid.
pub fn hash(n: f64) -> f64 {
    part1((n * 127.1 + 11.7).sin() * 43758.5453)
}
/// Smooth noise between 0 and 1 over a plane. Its table is kept in 32 bits, as the mock-up keeps it.
pub fn noise(x: f64, y: f64) -> f64 {
    use std::sync::OnceLock;
    static TABLE: OnceLock<Box<[f32; 4096]>> = OnceLock::new();
    let table = TABLE.get_or_init(|| Box::new(std::array::from_fn(|i| hash(i as f64 * 1.37 + 0.5) as f32)));
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (ease(x - i), ease(y - j));
    let (i, j) = (i as i64, j as i64);
    let at = |p: i64, q: i64| f64::from(table[((p * 57 + q * 131) & 4095) as usize]);
    mix(mix(at(i, j), at(i + 1, j), u), mix(at(i, j + 1), at(i + 1, j + 1), u), v)
}

/// `Math.round`: a half goes up, also below zero (-2.5 gives -2).
pub fn round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// `Math.sign`: 1, -1 or 0. Not `f64::signum`, which gives 1 for 0.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// `x | 0`: the whole part, toward zero.
pub fn whole(x: f64) -> i64 {
    x.trunc() as i64
}
/// `+x.toFixed(digits)`: rounded to so many places after the point, a half away from zero.
pub fn fixed(x: f64, digits: usize) -> f64 {
    // The exact decimal value of `x` decides, as in JavaScript; only a true half differs from Rust's own rounding.
    let long = format!("{:.*}", digits + 25, x.abs());
    let cut = long.len() - 25;
    let (head, tail) = long.split_at(cut);
    let half = tail.starts_with('5') && tail[1..].bytes().all(|b| b == b'0');
    let shown: f64 = if half {
        let scale = 10f64.powi(digits as i32);
        (head.parse::<f64>().unwrap_or(0.0) * scale + 1.0).round() / scale
    } else {
        format!("{:.*}", digits, x.abs()).parse().unwrap_or(0.0)
    };
    if x < 0.0 {
        -shown
    } else {
        shown
    }
}

/// A colour written as `#rrggbb`, each part 0 to 255.
pub fn rgb(hex: &str) -> [f64; 3] {
    let part = |i: usize| hex.get(i..i + 2).and_then(|s| u8::from_str_radix(s, 16).ok()).map_or(0.0, f64::from);
    [part(1), part(3), part(5)]
}

/// Draws by number: the same seed gives the same thing.
#[derive(Clone, Debug)]
pub struct Draw {
    seed: f64,
    drawn: f64,
}
impl Draw {
    pub fn new(seed: f64) -> Draw {
        Draw { seed, drawn: 0.0 }
    }
    /// The next number, 0 to 1.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.drawn += 1.0;
        hash(self.seed * 17.31 + self.drawn * 3.137)
    }
    /// One of a list.
    pub fn of<'a, T>(&mut self, list: &'a [T]) -> &'a T {
        let at = whole(self.next() * list.len() as f64) as usize;
        &list[at.min(list.len() - 1)]
    }
    /// A number between two.
    pub fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    /// True with the chance `p`.
    pub fn is(&mut self, p: f64) -> bool {
        self.next() < p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounding_follows_javascript() {
        assert_eq!(round(-2.5), -2.0);
        assert_eq!(round(2.5), 3.0);
        assert_eq!(round(0.499_999_999_999_999_94), 0.0);
        assert_eq!(fixed(0.125, 2), 0.13);
        assert_eq!(fixed(-0.125, 2), -0.13);
        assert_eq!(fixed(1.005, 2), 1.0);
        assert_eq!(fixed(2.345, 1), 2.3);
        assert_eq!(whole(-1.7), -1);
    }

    #[test]
    fn a_seed_draws_the_same_again() {
        let (mut a, mut b) = (Draw::new(3.0), Draw::new(3.0));
        let first: Vec<f64> = (0..5).map(|_| a.next()).collect();
        assert_eq!(first, (0..5).map(|_| b.next()).collect::<Vec<_>>());
        assert!(first.iter().all(|x| (0.0..1.0).contains(x)));
        assert_eq!(rgb("#80593a"), [128.0, 89.0, 58.0]);
    }
}
