//! Fixed-point numbers: signed `Fx` (16.16) and the fraction type `Unit`.

use core::ops::{Add, Div, Mul, Neg, Sub};

/// Signed fixed point with 16 fractional bits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Fx(pub i32);

fn sat(v: i64) -> Fx {
    Fx(v.clamp(i32::MIN as i64, i32::MAX as i64) as i32)
}

impl Fx {
    /// Zero.
    pub const ZERO: Fx = Fx(0);
    /// One.
    pub const ONE: Fx = Fx(1 << 16);
    /// The largest value.
    pub const MAX: Fx = Fx(i32::MAX);
    /// The smallest value.
    pub const MIN: Fx = Fx(i32::MIN);

    /// A whole number, saturating.
    pub fn from_int(v: i32) -> Fx {
        sat((v as i64) << 16)
    }

    /// The ratio `num / den`, saturating; see `Div` for a zero denominator.
    pub fn from_ratio(num: i32, den: i32) -> Fx {
        Fx::from_int(num) / Fx::from_int(den)
    }

    /// The whole part, rounded toward negative infinity.
    pub fn to_int(self) -> i32 {
        self.0 >> 16
    }

    /// Absolute value, saturating.
    pub fn abs(self) -> Fx {
        if self.0 < 0 {
            -self
        } else {
            self
        }
    }

    /// The smaller of two values.
    pub fn min(self, o: Fx) -> Fx {
        if o.0 < self.0 {
            o
        } else {
            self
        }
    }

    /// The larger of two values.
    pub fn max(self, o: Fx) -> Fx {
        if o.0 > self.0 {
            o
        } else {
            self
        }
    }

    /// Limits the value to `lo..=hi`.
    pub fn clamp(self, lo: Fx, hi: Fx) -> Fx {
        self.max(lo).min(hi)
    }
}

impl Add for Fx {
    type Output = Fx;
    fn add(self, o: Fx) -> Fx {
        Fx(self.0.saturating_add(o.0))
    }
}

impl Sub for Fx {
    type Output = Fx;
    fn sub(self, o: Fx) -> Fx {
        Fx(self.0.saturating_sub(o.0))
    }
}

impl Neg for Fx {
    type Output = Fx;
    fn neg(self) -> Fx {
        Fx(self.0.saturating_neg())
    }
}

impl Mul for Fx {
    type Output = Fx;
    fn mul(self, o: Fx) -> Fx {
        sat((self.0 as i64 * o.0 as i64) >> 16)
    }
}

impl Div for Fx {
    type Output = Fx;
    fn div(self, o: Fx) -> Fx {
        if o.0 == 0 {
            return match self.0.signum() {
                0 => Fx::ZERO,
                1 => Fx::MAX,
                _ => Fx::MIN,
            };
        }
        sat(((self.0 as i64) << 16) / o.0 as i64)
    }
}

/// A fraction: 0 is 0.0 and 65535 is 1.0.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub struct Unit(pub u16);

impl Unit {
    /// 0.0.
    pub const ZERO: Unit = Unit(0);
    /// 0.5 (32768).
    pub const HALF: Unit = Unit(32768);
    /// 1.0.
    pub const ONE: Unit = Unit(65535);

    /// A percentage, 0 to 100 (larger values count as 100).
    pub fn from_percent(p: u8) -> Unit {
        let p = p.min(100) as u32;
        Unit(((p * 65535 + 50) / 100) as u16)
    }

    /// The same fraction as an `Fx` where `ONE` maps to `Fx::ONE`.
    pub fn to_fx(self) -> Fx {
        Fx(((self.0 as u32 * 65536 + 32767) / 65535) as i32)
    }

    /// An `Fx` clamped to 0..1 as a `Unit`.
    pub fn from_fx(v: Fx) -> Unit {
        let c = v.0.clamp(0, 65536) as u32;
        Unit(((c * 65535 + 32768) >> 16) as u16)
    }

    /// Product of two fractions, rounded.
    #[allow(clippy::should_implement_trait)]
    pub fn mul(self, o: Unit) -> Unit {
        Unit(((self.0 as u32 * o.0 as u32 + 32767) / 65535) as u16)
    }

    /// One minus this fraction.
    pub fn complement(self) -> Unit {
        Unit(65535 - self.0)
    }

    /// Sum, stopping at `ONE`.
    pub fn saturating_add(self, o: Unit) -> Unit {
        Unit(self.0.saturating_add(o.0))
    }

    /// Difference, stopping at `ZERO`.
    pub fn saturating_sub(self, o: Unit) -> Unit {
        Unit(self.0.saturating_sub(o.0))
    }

    /// Interpolates from `self` (t = 0) to `to` (t = 1).
    pub fn lerp(self, to: Unit, t: Unit) -> Unit {
        let a = self.0 as i64;
        let d = to.0 as i64 - a;
        let n = d * t.0 as i64;
        let r = if n >= 0 { (n + 32767) / 65535 } else { -((-n + 32767) / 65535) };
        Unit((a + r) as u16)
    }

    /// Moves toward `target` by at most `step`, never past it.
    pub fn toward(self, target: Unit, step: Unit) -> Unit {
        if self.0 < target.0 {
            Unit(self.0.saturating_add(step.0).min(target.0))
        } else {
            Unit(self.0.saturating_sub(step.0).max(target.0))
        }
    }
}

/// Moves `value` toward `rest`: the distance halves every `half_life`, linear in between.
pub fn decay_toward(value: Unit, rest: Unit, elapsed: u64, half_life: u64) -> Unit {
    if half_life == 0 {
        return rest;
    }
    let dist = value.0.abs_diff(rest.0) as u128;
    let n = elapsed / half_life;
    let rem = (elapsed % half_life) as u128;
    let cur = if n >= 17 {
        0
    } else {
        let d0 = dist >> n;
        let d1 = dist >> (n + 1);
        d0 - (d0 - d1) * rem / half_life as u128
    } as u16;
    if value.0 >= rest.0 {
        Unit(rest.0 + cur)
    } else {
        Unit(rest.0 - cur)
    }
}

/// Logistic table at steps of 1/4 over -8..=8, scaled to 0..=65535.
const LOGISTIC: [u16; 65] = [
    22, 28, 36, 47, 60, 77, 98, 126, 162, 208, 267, 342, 439, 562, 720, 922, 1179, 1506, 1921,
    2446, 3108, 3938, 4971, 6249, 7812, 9702, 11955, 14595, 17625, 21025, 24742, 28693, 32768,
    36842, 40793, 44510, 47910, 50940, 53580, 55833, 57723, 59286, 60564, 61597, 62427, 63089,
    63614, 64029, 64356, 64613, 64815, 64973, 65096, 65193, 65268, 65327, 65373, 65409, 65437,
    65458, 65475, 65488, 65499, 65507, 65513,
];

/// The logistic function 1/(1+e^-x) from a table with linear interpolation, clamped outside -8..8.
pub fn logistic(x: Fx) -> Unit {
    let pos = (x.0 as i64).clamp(-(8 << 16), 8 << 16) + (8 << 16);
    let idx = (pos >> 14) as usize;
    if idx >= 64 {
        return Unit(LOGISTIC[64]);
    }
    let frac = pos & 0x3fff;
    let a = LOGISTIC[idx] as i64;
    let b = LOGISTIC[idx + 1] as i64;
    Unit((a + (((b - a) * frac) >> 14)) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_basics() {
        assert_eq!(Fx::from_int(3).0, 3 << 16);
        assert_eq!(Fx::from_int(-3).to_int(), -3);
        assert_eq!(Fx::from_ratio(1, 2).0, 1 << 15);
        assert_eq!(Fx(-1).to_int(), -1);
        assert_eq!(Fx(65535).to_int(), 0);
        assert_eq!(Fx::from_int(-5).abs(), Fx::from_int(5));
        assert_eq!(Fx::MIN.abs(), Fx::MAX);
        assert_eq!(Fx::from_int(2).min(Fx::ONE), Fx::ONE);
        assert_eq!(Fx::from_int(2).max(Fx::ONE), Fx::from_int(2));
        assert_eq!(Fx::from_int(9).clamp(Fx::ZERO, Fx::ONE), Fx::ONE);
        assert_eq!(Fx::from_int(-9).clamp(Fx::ZERO, Fx::ONE), Fx::ZERO);
        assert_eq!(Fx::from_int(30000).to_int(), 30000);
        assert_eq!(Fx::from_int(i32::MAX), Fx::MAX);
    }

    #[test]
    fn fx_saturation() {
        assert_eq!(Fx::MAX + Fx::ONE, Fx::MAX);
        assert_eq!(Fx::MIN - Fx::ONE, Fx::MIN);
        assert_eq!(-Fx::MIN, Fx::MAX);
        assert_eq!(Fx::from_int(30000) * Fx::from_int(30000), Fx::MAX);
        assert_eq!(Fx::from_int(30000) * Fx::from_int(-30000), Fx::MIN);
        assert_eq!(Fx::from_int(3) * Fx::from_ratio(1, 2), Fx::from_ratio(3, 2));
        assert_eq!(Fx::from_int(3) - Fx::from_int(5), Fx::from_int(-2));
        assert_eq!(Fx::MAX / Fx(1), Fx::MAX);
    }

    #[test]
    fn fx_division() {
        assert_eq!(Fx::from_int(6) / Fx::from_int(3), Fx::from_int(2));
        assert_eq!(Fx::from_int(1) / Fx::from_int(-4), Fx::from_ratio(-1, 4));
        assert_eq!(Fx::ONE / Fx::ZERO, Fx::MAX);
        assert_eq!(-Fx::ONE / Fx::ZERO, Fx::MIN);
        assert_eq!(Fx::ZERO / Fx::ZERO, Fx::ZERO);
        assert_eq!(Fx::from_ratio(5, 0), Fx::MAX);
    }

    #[test]
    fn unit_constants_and_percent() {
        assert_eq!(Unit::ZERO.0, 0);
        assert_eq!(Unit::HALF.0, 32768);
        assert_eq!(Unit::ONE.0, 65535);
        assert_eq!(Unit::from_percent(0), Unit::ZERO);
        assert_eq!(Unit::from_percent(100), Unit::ONE);
        assert_eq!(Unit::from_percent(200), Unit::ONE);
        assert_eq!(Unit::from_percent(50).0, 32768);
        assert!(Unit::from_percent(25) < Unit::from_percent(26));
    }

    #[test]
    fn unit_fx_conversion() {
        assert_eq!(Unit::ONE.to_fx(), Fx::ONE);
        assert_eq!(Unit::ZERO.to_fx(), Fx::ZERO);
        assert_eq!(Unit::from_fx(Fx::ONE), Unit::ONE);
        assert_eq!(Unit::from_fx(Fx::from_int(5)), Unit::ONE);
        assert_eq!(Unit::from_fx(Fx::from_int(-5)), Unit::ZERO);
        assert_eq!(Unit::from_fx(Fx::from_ratio(1, 2)).0, 32768);
        for v in [0u16, 1, 100, 32768, 65534, 65535] {
            let back = Unit::from_fx(Unit(v).to_fx()).0;
            assert!(back.abs_diff(v) <= 1, "{v} {back}");
        }
    }

    #[test]
    fn unit_arithmetic() {
        assert_eq!(Unit::ONE.mul(Unit(1234)), Unit(1234));
        assert_eq!(Unit::ZERO.mul(Unit::ONE), Unit::ZERO);
        assert_eq!(Unit::HALF.mul(Unit::HALF).0, 16384);
        assert_eq!(Unit(1000).complement(), Unit(64535));
        assert_eq!(Unit::ONE.complement(), Unit::ZERO);
        assert_eq!(Unit(60000).saturating_add(Unit(60000)), Unit::ONE);
        assert_eq!(Unit(10).saturating_sub(Unit(20)), Unit::ZERO);
        assert_eq!(Unit(20).saturating_sub(Unit(5)), Unit(15));
    }

    #[test]
    fn unit_lerp() {
        let a = Unit(1000);
        let b = Unit(5000);
        assert_eq!(a.lerp(b, Unit::ZERO), a);
        assert_eq!(a.lerp(b, Unit::ONE), b);
        assert_eq!(b.lerp(a, Unit::ONE), a);
        assert_eq!(a.lerp(b, Unit::HALF).0, 3000);
        assert_eq!(Unit::ZERO.lerp(Unit::ONE, Unit::HALF).0, 32768);
    }

    #[test]
    fn unit_toward() {
        assert_eq!(Unit(100).toward(Unit(200), Unit(30)), Unit(130));
        assert_eq!(Unit(100).toward(Unit(110), Unit(30)), Unit(110));
        assert_eq!(Unit(100).toward(Unit(50), Unit(30)), Unit(70));
        assert_eq!(Unit(100).toward(Unit(90), Unit(30)), Unit(90));
        assert_eq!(Unit(100).toward(Unit(100), Unit(30)), Unit(100));
        assert_eq!(Unit(65000).toward(Unit::ONE, Unit::ONE), Unit::ONE);
    }

    #[test]
    fn decay_halves() {
        let v = Unit(60000);
        let r = Unit(0);
        assert_eq!(decay_toward(v, r, 0, 100), v);
        assert_eq!(decay_toward(v, r, 100, 100), Unit(30000));
        assert_eq!(decay_toward(v, r, 200, 100), Unit(15000));
        assert_eq!(decay_toward(Unit(0), Unit(60000), 100, 100), Unit(30000));
        assert_eq!(decay_toward(v, Unit(10000), 100, 100), Unit(35000));
        assert_eq!(decay_toward(v, r, 5, 0), r);
        assert_eq!(decay_toward(v, r, u64::MAX, 1), r);
        assert_eq!(decay_toward(v, r, u64::MAX, u64::MAX), Unit(30000));
        assert_eq!(decay_toward(v, v, 77, 10), v);
    }

    #[test]
    fn decay_monotone_no_overshoot() {
        for (v, r) in [(60000u16, 100u16), (100, 60000), (65535, 0), (0, 65535), (7, 3)] {
            let mut prev = Unit(v);
            for e in 0..500u64 {
                let d = decay_toward(Unit(v), Unit(r), e, 37);
                let (lo, hi) = (v.min(r), v.max(r));
                assert!(d.0 >= lo && d.0 <= hi);
                assert!(d.0.abs_diff(r) <= prev.0.abs_diff(r));
                prev = d;
            }
        }
    }

    #[test]
    fn logistic_properties() {
        assert!(logistic(Fx::ZERO).0.abs_diff(32768) <= 1);
        let mut prev = 0u16;
        let mut x = -(10 << 16);
        while x <= 10 << 16 {
            let p = logistic(Fx(x)).0;
            assert!(p >= prev, "x={x}");
            prev = p;
            let s = logistic(Fx(x)).0 as i32 + logistic(Fx(-x)).0 as i32;
            assert!((s - 65535).abs() <= 1, "x={x} s={s}");
            x += 997;
        }
        assert_eq!(logistic(Fx::from_int(50)), logistic(Fx::from_int(8)));
        assert_eq!(logistic(Fx::from_int(-50)), logistic(Fx::from_int(-8)));
        assert_eq!(logistic(Fx::MIN), logistic(Fx::from_int(-8)));
        assert_eq!(logistic(Fx::MAX), logistic(Fx::from_int(8)));
        assert!(logistic(Fx::from_int(8)).0 > 65500);
        assert!(logistic(Fx::from_int(-8)).0 < 40);
        assert_eq!(logistic(Fx::from_int(1)).0, 47910);
    }
}
