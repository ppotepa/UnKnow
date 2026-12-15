//! Local light: the faint warm lift a source puts on the ground in front of it, at dusk and night.
//! Global light is the palette of the minute (`palette::light`); local light changes only the
//! ground's indexes to their lifted ones (`palette::lifted`), where the dither of
//! `art::lighting::lit_pixel` says so. Integers only: the same sources give the same light on
//! every machine.
//!
//! A source lights the tiles within its reach that lie in front of it (below its tile, the side
//! the buildings' windows and doors face) and that it can see: a line on the tile grid from its
//! tile to the tile must cross no obstacle (`blocks`). The intensity falls with the distance from
//! the source, to nothing at the reach. The whole light fades in from 18:00 to 19:00 and out from
//! 05:00 to 06:00, and is none by day.

/// Full intensity: a fraction of 256.
pub const FULL: u32 = 256;

/// A source of local light on the tile grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub x: i32,
    pub y: i32,
    /// How far the light reaches, in tiles.
    pub reach: i32,
}

/// How much local light shows at a minute, 0 to `FULL`: none from 06:00 to 18:00, a straight
/// fade from 18:00 to 19:00, full from 19:00 to 05:00, and a straight fade from 05:00 to 06:00.
pub fn fade(minute: u32) -> u32 {
    let m = minute % (24 * 60);
    match m {
        1080..=1139 => (m - 1080) * FULL / 60,
        300..=359 => (360 - m) * FULL / 60,
        0..=299 | 1140..=1439 => FULL,
        _ => 0,
    }
}

/// The intensity of the light at a point `dx`, `dy` away from a source, with the reach in the same
/// units (pixels, say): full at the source, falling as the square of the distance, 0 at the reach.
pub fn falloff(dx: i64, dy: i64, reach: i64) -> u32 {
    let r2 = reach * reach;
    let d2 = dx * dx + dy * dy;
    if r2 == 0 || d2 >= r2 {
        return 0;
    }
    (FULL as i64 * (r2 - d2) / r2) as u32
}

/// The sources that see a tile: within their reach, on the front side (the tile lies below the
/// source's row), and with no obstacle on the line between them. `blocks(x, y)` says whether a
/// tile stops light.
pub fn seen_by(sources: &[Source], tile: (i32, i32), blocks: impl Fn(i32, i32) -> bool) -> Vec<Source> {
    sources
        .iter()
        .copied()
        .filter(|s| tile.1 > s.y && (s.x - tile.0).abs().max((s.y - tile.1).abs()) <= s.reach && sees((s.x, s.y), tile, &blocks))
        .collect()
}

/// Whether the tile `to` is seen from `from`: a Bresenham line on the tile grid crosses no
/// blocking tile other than its two ends.
pub fn sees(from: (i32, i32), to: (i32, i32), blocks: &impl Fn(i32, i32) -> bool) -> bool {
    let (mut x, mut y) = from;
    let (dx, dy) = ((to.0 - x).abs(), -(to.1 - y).abs());
    let (sx, sy) = (if x < to.0 { 1 } else { -1 }, if y < to.1 { 1 } else { -1 });
    let mut err = dx + dy;
    loop {
        if (x, y) == to {
            return true;
        }
        if (x, y) != from && blocks(x, y) {
            return false;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
}

/// The intensity at the world pixel (wx, wy) from the sources that see its tile, `t` pixels to a
/// tile: the strongest of them. 0 where none reaches.
pub fn intensity_at(seen: &[Source], t: i32, wx: i32, wy: i32) -> u32 {
    let t = i64::from(t);
    seen.iter()
        .map(|s| {
            let (cx, cy) = (i64::from(s.x) * t + t / 2, i64::from(s.y) * t + t / 2);
            falloff(i64::from(wx) - cx, i64::from(wy) - cy, i64::from(s.reach) * t)
        })
        .max()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(_: i32, _: i32) -> bool {
        false
    }

    #[test]
    fn local_light_falls_off() {
        // A window at (10, 10) with a reach of 2 tiles, 16 pixels a tile: full at its centre,
        // falling along the front, nothing at or past the reach.
        let s = [Source { x: 10, y: 10, reach: 2 }];
        let (cx, cy) = (10 * 16 + 8, 10 * 16 + 8);
        assert_eq!(intensity_at(&s, 16, cx, cy), FULL);
        let mut last = FULL;
        for k in 0..=40 {
            let d = intensity_at(&s, 16, cx, cy + k);
            assert!(d <= last, "intensity rose at {k}: {d} after {last}");
            last = d;
        }
        assert_eq!(intensity_at(&s, 16, cx, cy + 32), 0, "at the reach");
        assert!(intensity_at(&s, 16, cx, cy + 31) > 0);
        assert_eq!(falloff(0, 0, 0), 0, "a source of no reach lights nothing");
        assert_eq!(falloff(16, 0, 32), FULL * 3 / 4, "a quarter of the way out, three quarters of the light");
        // Tiles seen: in front and within the reach only.
        assert_eq!(seen_by(&s, (10, 11), open).len(), 1);
        assert_eq!(seen_by(&s, (11, 12), open).len(), 1);
        assert!(seen_by(&s, (13, 10), open).is_empty() && seen_by(&s, (10, 13), open).is_empty());
    }

    #[test]
    fn walls_stop_light() {
        let source = (0, 0);
        // A wall at (0, 1) directly in front hides the tile behind it on the line, not the tiles beside it.
        let wall = |x: i32, y: i32| (x, y) == (0, 1);
        assert!(!sees(source, (0, 2), &wall), "the tile behind the wall is dark");
        assert!(sees(source, (1, 2), &wall), "a tile beside the line is lit");
        assert!(sees(source, (0, 1), &wall), "the wall tile itself is the end of the line");
        // A wall at (1, 0) on the window's own row does not hide the tiles in front of the window.
        let beside = |x: i32, y: i32| (x, y) == (1, 0);
        assert!(!sees(source, (2, 0), &beside));
        assert!(sees(source, (2, 1), &beside), "the front is lit past the wall at the side");
        // A diagonal wall: the tile two steps away on the diagonal is dark.
        let diag = |x: i32, y: i32| (x, y) == (1, 1);
        assert!(!sees(source, (2, 2), &diag));
        // seen_by drops the sources behind a wall and keeps the others.
        let s = [Source { x: 0, y: 0, reach: 3 }, Source { x: 0, y: 2, reach: 3 }];
        let behind = |x: i32, y: i32| (x, y) == (0, 1);
        assert_eq!(seen_by(&s, (0, 3), behind), vec![Source { x: 0, y: 2, reach: 3 }]);
    }

    #[test]
    fn no_local_light_by_day() {
        assert_eq!(fade(6 * 60), 0, "06:00 is the end of the fade out");
        assert_eq!(fade(8 * 60), 0);
        assert_eq!(fade(12 * 60), 0);
        assert_eq!(fade(17 * 60 + 59), 0);
        assert_eq!(fade(18 * 60), 0, "the fade in starts at 18:00");
        assert_eq!(fade(18 * 60 + 30), FULL / 2);
        assert_eq!(fade(19 * 60), FULL, "full from 19:00");
        assert_eq!(fade(2 * 60), FULL);
        assert_eq!(fade(5 * 60), FULL, "full until 05:00");
        assert_eq!(fade(5 * 60 + 30), FULL / 2);
        for m in (6 * 60)..(18 * 60) {
            assert_eq!(fade(m), 0, "minute {m}");
        }
    }

    #[test]
    fn light_is_deterministic() {
        let s = [Source { x: 3, y: 4, reach: 3 }, Source { x: 6, y: 4, reach: 2 }, Source { x: 1, y: 9, reach: 3 }];
        let wall = |x: i32, y: i32| x == 4 && y == 5;
        let grid = |order: &[Source]| -> Vec<u32> {
            let mut out = Vec::new();
            for ty in 0..12 {
                for tx in 0..12 {
                    let seen = seen_by(order, (tx, ty), wall);
                    for py in 0..16 {
                        for px in 0..16 {
                            out.push(intensity_at(&seen, 16, tx * 16 + px, ty * 16 + py));
                        }
                    }
                }
            }
            out
        };
        let a = grid(&s);
        assert_eq!(a, grid(&s), "the same sources give the same light");
        let mut rev = s;
        rev.reverse();
        assert_eq!(a, grid(&rev), "the order of the sources does not matter");
        assert!(a.iter().any(|&v| v > FULL / 2) && a.contains(&0));
    }
}
