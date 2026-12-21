//! The night over the world (decision D4): the ground darkens as the night deepens and as the moon
//! goes, and a lamp or a window holds the darkness back where it shines. The darkness is a shade of
//! each colour (`palette::Shades::dark`), in levels from none to `DEEPEST`. A pixel takes the level its
//! darkness and its light give, dithered only between the two levels next to it, so the night grows
//! smoothly and no pixel turns black. The dither is ordered, fixed to the world, so it does not move
//! with the frames.

use pane::Rect;
use present::canvas::Canvas;
use present::light::{fade, FULL};

use super::lights::{dither_threshold, shades};

/// The deepest darkness of the night, in levels out of `palette::DARK_LEVELS`: the unlit ground at
/// midnight under a moonless sky. A full moon takes it to half of this.
pub(crate) const DEEPEST: u32 = 5;

/// The strength of the night at a minute and a moon, 0 to `FULL`: the fade of the minute, halved by a
/// full moon. None by day.
pub(crate) fn strength(minute: u32, moon: u32) -> u32 {
    let moon = moon.min(FULL);
    fade(minute) * (2 * FULL - moon) / (2 * FULL)
}

/// The darkness level of the world pixel (wx, wy) whose light is `lit` (0 to `FULL`), at a minute and a
/// moon: 0 for none, up to `DEEPEST`. The level is the strength times the unlit share, dithered between
/// the two levels next to it.
#[cfg(test)]
pub(crate) fn level(minute: u32, moon: u32, lit: u32, wx: i32, wy: i32) -> u8 {
    level_of(strength(minute, moon), lit, wx, wy)
}

/// `level` with the strength already known. Unlit ground takes one whole level, rounded, with no dither,
/// so the night has no speckle; only the gradient of a light dithers between the two levels next to it.
fn level_of(strength: u32, lit: u32, wx: i32, wy: i32) -> u8 {
    let unlit = FULL - lit.min(FULL);
    // In 256ths of a level: the strength, the unlit share and the deepest level, scaled back once.
    let v = strength * unlit * DEEPEST / FULL;
    let threshold = if lit == 0 { FULL / 2 } else { dither_threshold(wx, wy) };
    ((v + threshold) / FULL).min(DEEPEST) as u8
}

/// Darkens the world view `v` at night. `cam` is the camera's offset: a canvas pixel (x, y) is the
/// world pixel (x + cam.0, y + cam.1). `lit` gives the light there, 0 to `FULL`; a lit pixel is not
/// darkened, and the darkness fades out at the edge of a pool of light. A darkened pixel takes the
/// shade of its colour at its level (`palette::Shades::dark`).
#[cfg(test)]
pub(super) fn darkness(c: &mut Canvas, v: Rect, cam: (i32, i32), _t: i32, minute: u32, moon: u32, lit: impl Fn(i32, i32) -> u32) {
    let s = strength(minute, moon);
    if s == 0 {
        return;
    }
    let shades = shades();
    for y in v.y..v.y + v.h {
        for x in v.x..v.x + v.w {
            let (wx, wy) = (x + cam.0, y + cam.1);
            let k = level_of(s, lit(wx, wy), wx, wy);
            if k == 0 {
                continue;
            }
            if let Some(index) = c.at(x, y) {
                c.pixel(x, y, shades.dark(index, k));
            }
        }
    }
}

/// `darkness` over the frame's own light: a tile no light reaches is darkened without asking the light
/// pixel by pixel, which keeps the night's draw cheap. `map` is the world's, `local` the frame's light.
pub(super) fn darkness_over(c: &mut Canvas, v: Rect, cam: (i32, i32), t: i32, minute: u32, moon: u32, local: &super::lights::Lights, map: &world::Map) {
    let s = strength(minute, moon);
    if s == 0 || t <= 0 {
        return;
    }
    let shades = shades();
    // Unlit ground takes one level for the whole frame (`level_of` rounds it), so it is worked out once.
    let unlit = level_of(s, 0, 0, 0);
    let mut tile = (i32::MIN, i32::MIN);
    let mut reached = false;
    for y in v.y..v.y + v.h {
        for x in v.x..v.x + v.w {
            let (wx, wy) = (x + cam.0, y + cam.1);
            // The light the ground pass recorded for this pixel is read, not computed again.
            let k = match local.recorded(wx, wy) {
                Some(0) => unlit,
                Some(lit) => level_of(s, lit, wx, wy),
                None => {
                    let here = (wx.div_euclid(t), wy.div_euclid(t));
                    if here != tile {
                        tile = here;
                        reached = !local.near_of(map, here).is_empty();
                    }
                    level_of(s, if reached { local.at(map, t, wx, wy) } else { 0 }, wx, wy)
                }
            };
            if k == 0 {
                continue;
            }
            if let Some(index) = c.at(x, y) {
                c.pixel(x, y, shades.dark(index, k));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use present::palette::{GRASS, GRASS_ALT, VOID};
    use platform::Frame;

    const MIDNIGHT: u32 = 0;
    const NOON: u32 = 12 * 60;

    fn view() -> Rect {
        Rect { x: 0, y: 0, w: 32, h: 32 }
    }

    /// The pixels of a 32 by 32 field of `fill` after the darkness at a minute, moon and light.
    fn night_of(fill: u8, minute: u32, moon: u32, lit: impl Fn(i32, i32) -> u32) -> Vec<u8> {
        let mut f = Frame::new(32, 32);
        let mut c = Canvas::new(&mut f);
        c.clear(fill);
        darkness(&mut c, view(), (0, 0), 16, minute, moon, lit);
        (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).map(|(x, y)| c.at(x, y).unwrap()).collect()
    }

    fn grass() -> Vec<u8> {
        vec![GRASS; 32 * 32]
    }

    fn changed(px: &[u8]) -> usize {
        px.iter().filter(|&&p| p != GRASS).count()
    }

    /// The darkness levels of the field at a minute and moon, summed.
    fn total(minute: u32, moon: u32) -> u32 {
        (0..32i32).flat_map(|y| (0..32i32).map(move |x| (x, y))).map(|(x, y)| u32::from(level(minute, moon, 0, x, y))).sum()
    }

    #[test]
    fn no_darkness_by_day() {
        assert_eq!(night_of(GRASS, NOON, 0, |_, _| 0), grass());
        assert_eq!(strength(NOON, 0), 0);
    }

    #[test]
    fn a_moonless_night_darkens_more_than_a_full_moon() {
        assert!(changed(&night_of(GRASS, MIDNIGHT, FULL, |_, _| 0)) > 0, "a full moon still shows the night");
        assert!(total(MIDNIGHT, 0) > total(MIDNIGHT, FULL), "moonless {} full {}", total(MIDNIGHT, 0), total(MIDNIGHT, FULL));
        assert!(total(MIDNIGHT, FULL) > 0);
        for y in 0..32 {
            for x in 0..32 {
                assert!(u32::from(level(MIDNIGHT, 0, 0, x, y)) <= DEEPEST, "the deepest level is {DEEPEST}");
            }
        }
    }

    #[test]
    fn a_lit_pixel_is_not_darkened() {
        assert_eq!(night_of(GRASS, MIDNIGHT, 0, |_, _| FULL), grass(), "fully lit ground stays as it is");
        // Lit on the left half only: the right half darkens as it would have, the left stays.
        let half = night_of(GRASS, MIDNIGHT, 0, |x, _| if x < 16 { FULL } else { 0 });
        for y in 0..32 {
            for x in 0..16 {
                assert_eq!(half[y * 32 + x], GRASS, "lit pixel {x},{y} was darkened");
            }
        }
        assert!(changed(&half) > 0, "the unlit half still darkens");
    }

    #[test]
    fn the_night_has_no_black_dots() {
        for fill in [GRASS, GRASS_ALT, 40, 80, 110] {
            let px = night_of(fill, MIDNIGHT, 0, |_, _| 0);
            assert!(!px.contains(&VOID), "no pixel of colour {fill} turns black");
            assert!(px.iter().any(|&p| p != fill), "the night darkens colour {fill}");
        }
    }

    #[test]
    fn darkness_grows_smoothly() {
        // Across a field whose light rises two in 256 a pixel, neighbours differ by one level at most.
        for y in 0..8 {
            for x in 0..31 {
                let a = level(MIDNIGHT, 0, 2 * x as u32, x, y);
                let b = level(MIDNIGHT, 0, 2 * (x as u32 + 1), x + 1, y);
                assert!(a.abs_diff(b) <= 1, "pixels {x},{y} and {}: levels {a} and {b}", x + 1);
            }
        }
        // A pixel darkens by one level at most from one minute to the next as the evening falls.
        for wy in 0..8 {
            for wx in 0..8 {
                let mut last = level(17 * 60, 0, 0, wx, wy);
                for minute in 17 * 60 + 1..=19 * 60 {
                    let now = level(minute, 0, 0, wx, wy);
                    assert!(now >= last && now - last <= 1, "pixel {wx},{wy} at minute {minute}: {last} then {now}");
                    last = now;
                }
            }
        }
    }
}
