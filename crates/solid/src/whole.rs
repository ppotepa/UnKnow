//! Whole numbers near a number, without a call of the library: points of a picture and of a map are asked for so often
//! that the calls were a quarter of the painter's time. Good up to 2^51, far beyond any picture.

/// The nearest whole number, twice; of two as near the even one. Added to `WHOLE` a number has no part after the point left.
#[inline(always)]
fn whole(x: f64) -> (i64, f64) {
    const WHOLE: f64 = 6_755_399_441_055_744.0;
    let sum = x + WHOLE;
    (sum.to_bits().wrapping_sub(WHOLE.to_bits()) as i64, sum - WHOLE)
}
/// `x.floor()` as a whole number.
#[inline(always)]
pub(crate) fn floor(x: f64) -> i64 {
    let (i, near) = whole(x);
    i - i64::from(near > x)
}
/// `math::round` as a whole number: a half goes up.
#[inline(always)]
pub(crate) fn round(x: f64) -> i64 {
    let (i, near) = whole(x);
    i + i64::from(x - near >= 0.5)
}
/// `x.ceil()` as a whole number.
#[inline(always)]
pub(crate) fn ceil(x: f64) -> i64 {
    let (i, near) = whole(x);
    i + i64::from(near < x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_are_those_of_the_library() {
        let half = [0.5_f64, 1.5, -0.5, -1.5, -2.5, 0.499_999_999_999_999_94, -0.0, 0.0, 7.0, -7.0];
        let far = [1e9, -1e9, 1e12 + 0.5, -1e12 - 0.5, -1e12 - 0.25, 2e15 + 0.5, -2e15 - 0.75];
        let some = (0..4000).map(|i| f64::from(i) * 0.137 - 270.0);
        for x in half.into_iter().chain(far).chain(some) {
            assert_eq!([floor(x), round(x), ceil(x)], [x.floor(), crate::math::round(x), x.ceil()].map(|x| x as i64), "{x}");
        }
    }
}
