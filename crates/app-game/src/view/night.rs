//! The night over the world (decision D4): the ground darkens as the night deepens and as the moon
//! goes, and a lamp or a window holds the darkness back where it shines. The darkness is a shade of
//! each colour (`palette::Shades::dark`), in whole levels from none to `DEEPEST`, so the night is made of
//! bands and no pixel turns black. There is no dither: a band's edge is a plain line.

use pane::Rect;
use present::canvas::Canvas;
use present::light::{fade, FULL};

use super::lights::shades;

/// The deepest darkness of the night, in levels out of `palette::DARK_LEVELS`: the unlit ground at
/// midnight under a moonless sky. A full moon takes it to half of this.
pub(crate) const DEEPEST: u32 = 5;

/// The strength of the night at a minute and a moon, 0 to `FULL`: the fade of the minute, halved by a
/// full moon. None by day.
pub(crate) fn strength(minute: u32, moon: u32) -> u32 {
    let moon = moon.min(FULL);
    fade(minute) * (2 * FULL - moon) / (2 * FULL)
}

/// The darkness level of a pixel whose light is `lit` (0 to `FULL`), at a minute and a moon: 0 for none,
/// up to `DEEPEST`. The level is the strength times the unlit share, in whole levels.
#[cfg(test)]
pub(crate) fn level(minute: u32, moon: u32, lit: u32) -> u8 {
    level_of(strength(minute, moon), lit)
}

/// `level` with the strength already known: the strength times the unlit share times `DEEPEST`, rounded to
/// a whole level.
fn level_of(strength: u32, lit: u32) -> u8 {
    let unlit = FULL - lit.min(FULL);
    let scale = FULL * FULL;
    ((strength * unlit * DEEPEST + scale / 2) / scale).min(DEEPEST) as u8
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
            let k = level_of(s, lit(wx, wy));
            if k == 0 {
                continue;
            }
            if let Some(index) = c.at(x, y) {
                c.pixel(x, y, shades.dark(index, k));
            }
        }
    }
}

/// `darkness` over the frame's own light, tile by tile. A tile no light reaches, or whose light is none on
/// the pixels it shows, takes its plain level in one pass, without asking the light pixel by pixel. `map` is
/// the world's, `local` the frame's light. `cover` marks, over the view `v` (index `(y - v.y) * v.w + (x -
/// v.x)`), the pixels a standing thing was painted on: their light is the lamps' without any shadow, so a
/// thing's shadow never darkens the thing.
pub(super) fn darkness_over(c: &mut Canvas, v: Rect, cam: (i32, i32), t: i32, minute: u32, moon: u32, local: &super::lights::Lights, map: &world::Map, cover: Option<&[bool]>) {
    let s = strength(minute, moon);
    if s == 0 || t <= 0 || v.w <= 0 || v.h <= 0 {
        return;
    }
    let shades = shades();
    // Unlit ground takes one level for the whole frame (`level_of` rounds it), so it is worked out once.
    let unlit = level_of(s, 0);
    let covered = |x: i32, y: i32| cover.is_some_and(|m| m.get(((y - v.y) * v.w + (x - v.x)) as usize).copied().unwrap_or(false));
    let (wx0, wy0) = (v.x + cam.0, v.y + cam.1);
    let (wx1, wy1) = (wx0 + v.w, wy0 + v.h);
    for ty in wy0.div_euclid(t)..=(wy1 - 1).div_euclid(t) {
        for tx in wx0.div_euclid(t)..=(wx1 - 1).div_euclid(t) {
            let reached = !local.near_of(map, (tx, ty)).is_empty();
            let (ax, bx) = (wx0.max(tx * t), wx1.min((tx + 1) * t));
            let (ay, by) = (wy0.max(ty * t), wy1.min((ty + 1) * t));
            // Unreached, or uncovered with no recorded light: the plain level for every pixel of the tile.
            let plain = !reached
                || (ay..by).all(|wy| (ax..bx).all(|wx| !covered(wx - cam.0, wy - cam.1) && local.recorded(wx, wy) == Some(0)));
            for wy in ay..by {
                for wx in ax..bx {
                    let (x, y) = (wx - cam.0, wy - cam.1);
                    let k = if plain {
                        unlit
                    } else {
                        // The light the ground pass recorded is read, not computed again; a covered pixel was
                        // lit without its shadows, so its light is computed here.
                        let recorded = if covered(x, y) { None } else { local.recorded(wx, wy) };
                        match recorded {
                            Some(0) => unlit,
                            Some(lit) => level_of(s, lit),
                            None => level_of(s, if reached { local.at(map, t, wx, wy) } else { 0 }),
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

    /// The darkness level of unlit ground at a minute and moon.
    fn depth(minute: u32, moon: u32) -> u32 {
        u32::from(level(minute, moon, 0))
    }

    #[test]
    fn no_darkness_by_day() {
        assert_eq!(night_of(GRASS, NOON, 0, |_, _| 0), grass());
        assert_eq!(strength(NOON, 0), 0);
    }

    #[test]
    fn a_moonless_night_darkens_more_than_a_full_moon() {
        assert!(changed(&night_of(GRASS, MIDNIGHT, FULL, |_, _| 0)) > 0, "a full moon still shows the night");
        assert!(depth(MIDNIGHT, 0) > depth(MIDNIGHT, FULL), "moonless {} full {}", depth(MIDNIGHT, 0), depth(MIDNIGHT, FULL));
        assert!(depth(MIDNIGHT, FULL) > 0);
        for lit in 0..=FULL {
            assert!(u32::from(level(MIDNIGHT, 0, lit)) <= DEEPEST, "the deepest level is {DEEPEST}");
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
    fn the_darkness_is_in_whole_bands() {
        // One more unit of light lifts the level by at most one band, and never darkens it.
        for lit in 0..FULL {
            let (a, b) = (level(MIDNIGHT, 0, lit), level(MIDNIGHT, 0, lit + 1));
            assert!(a >= b && a - b <= 1, "light {lit} and {}: levels {a} and {b}", lit + 1);
        }
    }

    #[test]
    fn darkness_grows_smoothly() {
        // A pixel darkens by one level at most from one minute to the next as the evening falls.
        let mut last = level(17 * 60, 0, 0);
        for minute in 17 * 60 + 1..=19 * 60 {
            let now = level(minute, 0, 0);
            assert!(now >= last && now - last <= 1, "minute {minute}: {last} then {now}");
            last = now;
        }
    }
}
