//! Stateless randomness: every draw is a pure function of its inputs.

use crate::fx::Unit;

const GOLDEN: u64 = 0x9e37_79b9_7f4a_7c15;

/// Stream numbers that keep different uses of randomness apart.
pub mod stream {
    /// World creation.
    pub const GENESIS: u16 = 1;
    /// Looks of people.
    pub const APPEARANCE: u16 = 2;
    /// Daily routines.
    pub const ROUTINE: u16 = 3;
    /// Feelings.
    pub const AFFECT: u16 = 4;
    /// Conversation.
    pub const TALK: u16 = 5;
    /// Voices.
    pub const VOICE: u16 = 6;
    /// Terrain.
    pub const TERRAIN: u16 = 7;
    /// The eleven further traits of a persons character (5S5).
    pub const CHARACTER: u16 = 8;
    /// The canon of the world: what lies beyond the simulation (docs/lingua.md#contracts-of-reading).
    pub const CANON: u16 = 9;
}

const fn mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// A pure 64-bit random value from a seed, a stream and three free inputs.
pub const fn draw(seed: u64, stream: u16, a: u64, b: u64, t: u64) -> u64 {
    let mut h = mix(seed.wrapping_add(GOLDEN));
    h = mix(h.wrapping_add(GOLDEN) ^ stream as u64);
    h = mix(h.wrapping_add(GOLDEN) ^ a);
    h = mix(h.wrapping_add(GOLDEN) ^ b);
    mix(h.wrapping_add(GOLDEN) ^ t)
}

/// A random fraction in `Unit`.
pub fn draw_unit(seed: u64, stream: u16, a: u64, b: u64, t: u64) -> Unit {
    Unit((draw(seed, stream, a, b, t) >> 48) as u16)
}

/// A random number below `n`, or 0 when `n` is 0.
pub fn draw_below(seed: u64, stream: u16, a: u64, b: u64, t: u64, n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let r = draw(seed, stream, a, b, t) >> 32;
    ((r * n as u64) >> 32) as u32
}

/// True with probability `p`; never for `Unit::ZERO`, always for `Unit::ONE`.
pub fn chance(seed: u64, stream: u16, a: u64, b: u64, t: u64, p: Unit) -> bool {
    let r = draw(seed, stream, a, b, t) >> 32;
    ((r * 65535) >> 32) < p.0 as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_values() {
        assert_eq!(draw(0, 0, 0, 0, 0), PIN[0]);
        assert_eq!(draw(1, stream::GENESIS, 2, 3, 4), PIN[1]);
        assert_eq!(draw(42, stream::ROUTINE, 100, 200, 300), PIN[2]);
        assert_eq!(draw(u64::MAX, stream::TERRAIN, u64::MAX, 0, 1), PIN[3]);
        assert_eq!(draw(123_456_789, stream::TALK, 7, 7, 7), PIN[4]);
    }

    const PIN: [u64; 5] = [
        0x78ae_5a9a_6b5f_d45e,
        0xf736_a761_7c4b_8cd5,
        0xae3d_67a1_8c25_b709,
        0x1491_5d64_2427_835e,
        0x234f_f306_d250_375b,
    ];

    #[test]
    fn pure() {
        assert_eq!(draw(5, 2, 3, 4, 5), draw(5, 2, 3, 4, 5));
    }

    #[test]
    fn avalanche() {
        let mut total = 0u32;
        let mut n = 0u32;
        for i in 0..64u32 {
            for k in 0..8u64 {
                let base = draw(k, 3, k * 3, k * 5, k * 7);
                let flips = [
                    draw(k ^ (1 << i), 3, k * 3, k * 5, k * 7),
                    draw(k, 3 ^ (1 << (i % 16)), k * 3, k * 5, k * 7),
                    draw(k, 3, (k * 3) ^ (1 << i), k * 5, k * 7),
                    draw(k, 3, k * 3, (k * 5) ^ (1 << i), k * 7),
                    draw(k, 3, k * 3, k * 5, (k * 7) ^ (1 << i)),
                ];
                for f in flips {
                    let d = (base ^ f).count_ones();
                    assert!((8..=56).contains(&d), "{d}");
                    total += d;
                    n += 1;
                }
            }
        }
        let avg = total / n;
        assert!((30..=34).contains(&avg), "{avg}");
    }

    #[test]
    fn below_range_and_coverage() {
        let mut seen = [0u32; 10];
        for t in 0..10_000u64 {
            let v = draw_below(9, stream::AFFECT, 1, 2, t, 10);
            assert!(v < 10);
            seen[v as usize] += 1;
        }
        assert!(seen.iter().all(|&c| c > 700), "{seen:?}");
        assert_eq!(draw_below(1, 1, 1, 1, 1, 0), 0);
        assert_eq!(draw_below(1, 1, 1, 1, 1, 1), 0);
    }

    #[test]
    fn unit_spread() {
        let mut lo = u16::MAX;
        let mut hi = 0;
        for t in 0..2000u64 {
            let u = draw_unit(3, stream::VOICE, 0, 0, t).0;
            lo = lo.min(u);
            hi = hi.max(u);
        }
        assert!(lo < 2000 && hi > 63_000);
    }

    #[test]
    fn chance_extremes_and_rate() {
        let mut hits = 0;
        for t in 0..10_000u64 {
            assert!(!chance(1, 1, 0, 0, t, Unit::ZERO));
            assert!(chance(1, 1, 0, 0, t, Unit::ONE));
            if chance(1, 1, 0, 0, t, Unit::HALF) {
                hits += 1;
            }
        }
        assert!((4500..=5500).contains(&hits), "{hits}");
    }
}
