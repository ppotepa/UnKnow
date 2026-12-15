//! Local light: the glow of a source (a lit window, a door with a hearth behind it, a lamp, a
//! torch, a fire) over the tiles round it. Global light is the palette of the minute
//! (`palette::light`); this adds rings on top of it. Integers only: the same sources give the
//! same rings on every machine. Drawing the rings is in `art::lighting::ring_colour`.
//!
//! A source lights the tiles within its reach, a square of tiles, that it can see: a line on the
//! tile grid from its tile to the tile must cross no obstacle (`blocks`, the walls and the
//! buildings; see `app-game` view.rs). The depth of the light at a pixel is the ring it lies in:
//! `RINGS` rings step down from the reach to a core a quarter of it across. By day no ring shows;
//! as the light falls the rings spread out from the core (`strength`).

use crate::palette::daylight;

/// Rings of a local light: depth 1 is the outer ring, `RINGS` the solid core.
pub const RINGS: u8 = 4;

/// A source of local light on the tile grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source {
    pub x: i32,
    pub y: i32,
    /// How far the light reaches, in tiles.
    pub reach: i32,
}

/// How many rings show at a minute, 0 to `RINGS`: none while the day is full, all of them at
/// full night, and more of them as the light falls from 17:00 to 20:00 and rises at dawn. Rounded
/// up, so the first ring shows as soon as the light begins to fall.
pub fn strength(minute: u32) -> u8 {
    ((256 - daylight(minute)) * RINGS as u32 + 255).div_euclid(256) as u8
}

/// The depth of a point `dx`, `dy` away from a source, with the reach in the same units (pixels,
/// say): 0 outside the reach, 1 in the outer ring, up to `RINGS` at the core.
pub fn depth(dx: i64, dy: i64, reach: i64) -> u8 {
    let d2 = dx * dx + dy * dy;
    let rings = i64::from(RINGS);
    (0..rings).filter(|j| {
        let r = reach * (rings - j) / rings;
        d2 <= r * r
    }).count() as u8
}

/// The sources that see a tile: within their reach and with no obstacle on the line between
/// them and the tile, the two ends aside. `blocks(x, y)` says whether a tile stops light.
pub fn seen_by(sources: &[Source], tile: (i32, i32), blocks: impl Fn(i32, i32) -> bool) -> Vec<Source> {
    sources
        .iter()
        .copied()
        .filter(|s| (s.x - tile.0).abs().max((s.y - tile.1).abs()) <= s.reach && sees((s.x, s.y), tile, &blocks))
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

/// The deepest ring at the world pixel (wx, wy) from the sources that see its tile, `t` pixels
/// to a tile. 0 where none reaches.
pub fn depth_at(seen: &[Source], t: i32, wx: i32, wy: i32) -> u8 {
    let t = i64::from(t);
    seen.iter()
        .map(|s| {
            let (cx, cy) = (i64::from(s.x) * t + t / 2, i64::from(s.y) * t + t / 2);
            depth(i64::from(wx) - cx, i64::from(wy) - cy, i64::from(s.reach) * t)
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
        // Along a line from a source of reach 4 tiles at 16 pixels a tile: the core at the
        // centre, outer rings further out, nothing past the reach, and never deeper going out.
        let s = [Source { x: 10, y: 10, reach: 4 }];
        let centre = depth_at(&s, 16, 10 * 16 + 8, 10 * 16 + 8);
        assert_eq!(centre, RINGS);
        let mut last = centre;
        for k in 0..=80 {
            let d = depth_at(&s, 16, 10 * 16 + 8 + k, 10 * 16 + 8);
            assert!(d <= last, "depth rose at {k}: {d} after {last}");
            last = d;
        }
        assert_eq!(depth_at(&s, 16, 10 * 16 + 8 + 64, 10 * 16 + 8), 1, "the reach's edge is the outer ring");
        assert_eq!(depth_at(&s, 16, 10 * 16 + 8 + 65, 10 * 16 + 8), 0, "past the reach");
        assert_eq!(depth_at(&s, 16, 10 * 16 + 8 + 80, 10 * 16 + 8), 0);
        assert_eq!(depth(0, 0, 0), RINGS, "the core of a source of no reach still lights its own tile");
        assert_eq!(depth(40, 0, 40), 1);
        assert_eq!(depth(41, 0, 40), 0);
        // Tiles within the reach are seen; those beyond it, by the square of the reach, are not.
        assert_eq!(seen_by(&s, (14, 10), open).len(), 1);
        assert_eq!(seen_by(&s, (14, 14), open).len(), 1);
        assert!(seen_by(&s, (15, 10), open).is_empty() && seen_by(&s, (10, 15), open).is_empty());
    }

    #[test]
    fn walls_stop_light() {
        let source = (0, 0);
        // A wall at (1, 0) hides the tile behind it on the line, but not the tiles beside that line.
        let wall = |x: i32, y: i32| (x, y) == (1, 0);
        assert!(!sees(source, (2, 0), &wall), "the tile behind the wall is dark");
        assert!(!sees(source, (3, 0), &wall));
        assert!(sees(source, (1, 1), &wall), "the wall's own neighbour is lit");
        assert!(sees(source, (2, 1), &wall), "a tile beside the line is lit");
        assert!(sees(source, (1, 0), &wall), "the wall tile itself is the end of the line");
        // A wall between a source and a tile two steps away, on a diagonal line.
        let diag = |x: i32, y: i32| (x, y) == (1, 1);
        assert!(!sees(source, (2, 2), &diag));
        // Seen_by drops the sources behind a wall and keeps the others.
        let s = [Source { x: 0, y: 0, reach: 3 }, Source { x: 0, y: 2, reach: 3 }];
        let behind = |x: i32, y: i32| (x, y) == (0, 1);
        assert_eq!(seen_by(&s, (0, 3), behind), vec![Source { x: 0, y: 2, reach: 3 }]);
    }

    #[test]
    fn no_local_light_by_day() {
        assert_eq!(strength(12 * 60), 0);
        assert_eq!(strength(8 * 60), 0);
        assert_eq!(strength(16 * 60), 0, "the light still full at 16:00");
        assert!(strength(18 * 60) > 0 && strength(18 * 60) < RINGS, "the rings spread as the light falls");
        assert_eq!(strength(2 * 60), RINGS, "all rings at night");
        assert_eq!(strength(23 * 60), RINGS);
        // The rings at a minute: none where the palette's daylight is full.
        for m in (8 * 60)..(17 * 60) {
            assert_eq!(strength(m), 0, "minute {m}");
        }
    }

    #[test]
    fn light_is_deterministic() {
        let s = [Source { x: 3, y: 4, reach: 3 }, Source { x: 6, y: 4, reach: 2 }, Source { x: 1, y: 9, reach: 3 }];
        let wall = |x: i32, y: i32| x == 4 && y == 5;
        let grid = |order: &[Source]| -> Vec<u8> {
            let mut out = Vec::new();
            for ty in 0..12 {
                for tx in 0..12 {
                    let seen = seen_by(order, (tx, ty), wall);
                    for py in 0..16 {
                        for px in 0..16 {
                            out.push(depth_at(&seen, 16, tx * 16 + px, ty * 16 + py));
                        }
                    }
                }
            }
            out
        };
        let a = grid(&s);
        assert_eq!(a, grid(&s), "the same sources give the same rings");
        let mut rev = s;
        rev.reverse();
        assert_eq!(a, grid(&rev), "the order of the sources does not matter");
        assert!(a.iter().any(|&d| d == RINGS) && a.iter().any(|&d| d == 0));
    }
}
