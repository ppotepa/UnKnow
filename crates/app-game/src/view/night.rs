//! The night over the world (decision D4): a dither of darkness that thickens with the night and with
//! a moonless sky, and is held back where a lamp or a window shines. The dither is ordered (4 by 4
//! Bayer thresholds from the world position), so the pattern does not move with the frames.

use pane::Rect;
use present::canvas::Canvas;
use present::light::{fade, FULL};
use present::palette::{shaded, VOID};

/// The 4 by 4 Bayer matrix, row by row: each cell's threshold from 0 to 15.
const BAYER: [[u32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// The darkness density out of 16 at a minute and a moon: 5 of 16 at midnight under a moonless sky,
/// 1 of 16 under a full moon, none by day.
pub(crate) fn density(minute: u32, moon: u32) -> u32 {
    let moon = moon.min(FULL);
    fade(minute) * (4 * (FULL - moon) + FULL) / (FULL * FULL)
}

/// Darkens the world view `v` at night. `cam` is the camera's offset: a canvas pixel (x, y) is the
/// world pixel (x + cam.0, y + cam.1). `lit` gives the light there, 0 to `FULL`; a lit pixel is not
/// darkened, and the darkening fades out at the edge of a pool of light. A darkened pixel takes its
/// shadow colour, or the void colour where it has none.
pub(super) fn darkness(c: &mut Canvas, v: Rect, cam: (i32, i32), _t: i32, minute: u32, moon: u32, lit: impl Fn(i32, i32) -> u32) {
    let d = density(minute, moon);
    if d == 0 {
        return;
    }
    for y in v.y..v.y + v.h {
        for x in v.x..v.x + v.w {
            let (wx, wy) = (x + cam.0, y + cam.1);
            // The light is asked only where the darkness could fall at all: the same result, a few
            // pixels in sixteen asked instead of all.
            let threshold = BAYER[(wy & 3) as usize][(wx & 3) as usize];
            if threshold >= d || threshold >= d * (FULL - lit(wx, wy).min(FULL)) / FULL {
                continue;
            }
            let Some(index) = c.at(x, y) else { continue };
            c.pixel(x, y, shaded(index).unwrap_or(VOID));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use present::palette::GRASS;
    use platform::Frame;

    const MIDNIGHT: u32 = 0;
    const NOON: u32 = 12 * 60;

    fn view() -> Rect {
        Rect { x: 0, y: 0, w: 32, h: 32 }
    }

    /// The pixels of a grass field after the darkness at a minute, moon and light.
    fn night_of(minute: u32, moon: u32, lit: impl Fn(i32, i32) -> u32) -> Vec<u8> {
        let mut f = Frame::new(32, 32);
        let mut c = Canvas::new(&mut f);
        c.clear(GRASS);
        darkness(&mut c, view(), (0, 0), 16, minute, moon, lit);
        (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).map(|(x, y)| c.at(x, y).unwrap()).collect()
    }

    fn grass() -> Vec<u8> {
        vec![GRASS; 32 * 32]
    }

    fn changed(px: &[u8]) -> usize {
        px.iter().filter(|&&p| p != GRASS).count()
    }

    #[test]
    fn no_darkness_by_day() {
        assert_eq!(night_of(NOON, 0, |_, _| 0), grass());
        assert_eq!(density(NOON, 0), 0);
    }

    #[test]
    fn a_moonless_night_darkens_more_than_a_full_moon() {
        let moonless = changed(&night_of(MIDNIGHT, 0, |_, _| 0));
        let full = changed(&night_of(MIDNIGHT, FULL, |_, _| 0));
        assert!(full > 0, "a full moon still shows the night");
        assert!(moonless > full, "moonless {moonless} full {full}");
        assert!(moonless <= 32 * 32 * 5 / 16, "at most 5 of 16 pixels: {moonless}");
    }

    #[test]
    fn a_lit_pixel_is_not_darkened() {
        assert_eq!(night_of(MIDNIGHT, 0, |_, _| FULL), grass(), "fully lit ground stays as it is");
        // Lit on the left half only: the right half darkens as it would have, the left stays.
        let half = night_of(MIDNIGHT, 0, |x, _| if x < 16 { FULL } else { 0 });
        for y in 0..32 {
            for x in 0..16 {
                assert_eq!(half[y * 32 + x], GRASS, "lit pixel {x},{y} was darkened");
            }
        }
        assert!(changed(&half) > 0, "the unlit half still darkens");
    }
}
