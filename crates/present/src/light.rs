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
//! The light is cast tile by tile (decision 317): `lit_grid` says, per tile, whether a source lights
//! it fully, in penumbra or not at all, and `intensity_with` sums what each source lights. Where a lit tile meets a shadow, the light
//! fades across the lit tile (`edge`), so a shadow edge is a gradient of one tile, not a step.

mod cast;

pub use cast::{lit_grid, Grid};

use std::borrow::Borrow;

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
        .filter(|s| sees_tile(s, tile, &blocks))
        .collect()
}

/// Whether one source sees a tile: the test `seen_by` makes of each source (in front of it, within
/// its reach, and with no blocking tile on the line between them).
pub fn sees_tile(s: &Source, tile: (i32, i32), blocks: impl Fn(i32, i32) -> bool) -> bool {
    tile.1 > s.y && (s.x - tile.0).abs().max((s.y - tile.1).abs()) <= s.reach && sees((s.x, s.y), tile, &blocks)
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

/// The intensity at the world pixel (wx, wy) with each source's own grid of what it lights (see
/// `lit_grid`): a fully lit tile gives the falloff, a penumbra tile half of it, a shadow none. The
/// strongest source counts, as in `intensity_at`; capped at `FULL`. `t` is the pixels to a tile.
/// The grids are read through `Borrow`, so a shared `Rc<Grid>` costs nothing to pass.
/// The grids light all round their source (right for lamps). `intensity_at` lights only the
/// tiles in front, so a window's source must only be asked for tiles south of it: the caller
/// filters them (`seen_by`).
pub fn intensity_with<'a, G: Borrow<Grid> + 'a>(grids: impl Iterator<Item = &'a (Source, G)>, t: i32, wx: i32, wy: i32) -> u32 {
    if t <= 0 {
        return 0;
    }
    let (tx, ty) = (wx.div_euclid(t), wy.div_euclid(t));
    let t64 = i64::from(t);
    grids
        .map(|(s, g)| {
            // Outside its square a grid lights nothing: that is checked before the grid is read.
            if (tx - s.x).abs() > s.reach || (ty - s.y).abs() > s.reach {
                return 0;
            }
            let (cx, cy) = (i64::from(s.x) * t64 + t64 / 2, i64::from(s.y) * t64 + t64 / 2);
            let full = falloff(i64::from(wx) - cx, i64::from(wy) - cy, i64::from(s.reach) * t64);
            let grid = Borrow::<Grid>::borrow(g);
            match grid.lit(tx, ty) {
                2 => full * edge(grid, t, (tx, ty), (wx.rem_euclid(t), wy.rem_euclid(t))) / FULL,
                1 => full / 2,
                _ => 0,
            }
        })
        .max()
        .unwrap_or(0)
        .min(FULL)
}

/// The share of full light, out of `FULL`, that the pixel (px, py) of a lit tile keeps for the shadow
/// or penumbra of the neighbours it faces. In each direction the nearer neighbour (left or right,
/// above or below) fades the light from its own level at its edge to full light at the tile's middle,
/// so a shadow edge is a gradient of one tile. The far half of a tile keeps full light, so only the
/// half nearer a shadow fades. Diagonal neighbours are not read: where two edges meet, the lower share
/// applies.
fn edge(grid: &Grid, t: i32, (tx, ty): (i32, i32), (px, py): (i32, i32)) -> u32 {
    let level = |x: i32, y: i32| match grid.lit(x, y) {
        2 => FULL,
        1 => FULL / 2,
        _ => 0,
    };
    let (nx, dx) = if 2 * px < t { (tx - 1, px) } else { (tx + 1, t - px) };
    let (ny, dy) = if 2 * py < t { (ty - 1, py) } else { (ty + 1, t - py) };
    let mut share = FULL;
    for (l, d) in [(level(nx, ty), dx), (level(tx, ny), dy)] {
        if l < FULL {
            let reach = (2 * d).min(t) as u32;
            share = share.min(l + (FULL - l) * reach / t as u32);
        }
    }
    share
}

/// The sun's shadow at a minute: the direction and length of the shadow of something one tile
/// high, in 256ths of a tile, and how strongly it shows (0 to `FULL`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sun {
    /// East-west: negative falls to the west (morning), positive to the east (evening).
    pub dx: i32,
    /// North-south: negative falls to the north, which is up the screen (the sun is south).
    pub dy: i32,
    /// Strength, 0 to `FULL`: a straight ramp from 06:00 to 07:00 and from 17:00 to 18:00.
    pub strength: u32,
}

/// The sun between 06:00 and 18:00, none at other minutes. At sunrise the shadow lies a tile and
/// a half to the west, shrinks and swings north to half a tile at noon, and grows again to the
/// east by evening. Integers only.
pub fn sun(minute: u32) -> Option<Sun> {
    let m = minute % (24 * 60);
    if !(360..1080).contains(&m) {
        return None;
    }
    let k = (m - 360) as i32; // 0..720 from sunrise
    let dx = (2 * k - 720) * 384 / 720;
    let dy = -(4 * k * (720 - k)) * 128 / (720 * 720);
    let strength = match m {
        360..=419 => (m - 360) * FULL / 60,
        1020..=1079 => (1080 - m) * FULL / 60,
        _ => FULL,
    };
    Some(Sun { dx, dy, strength })
}

/// The tallest height `shadow_at` looks for, in 16ths of a tile.
pub const MAX_CAST: u32 = 24;

/// Whether the world pixel (wx, wy), `t` pixels to a tile, lies in a shadow: walking from it
/// towards the sun, some tile on the way stands taller than the height reached so far.
/// `height(x, y)` is the height of the tile in 16ths of a tile, 0 for flat ground.
pub fn shadow_at(sun: &Sun, t: i32, wx: i32, wy: i32, height: impl Fn(i32, i32) -> u32) -> bool {
    let t = i64::from(t);
    let mut h = 2;
    while h <= MAX_CAST {
        // The point on the ground that the top of a thing of height h casts onto (wx, wy) is
        // the one h up the shadow's way back to its foot.
        let ox = i64::from(sun.dx) * i64::from(h) * t / (16 * 256);
        let oy = i64::from(sun.dy) * i64::from(h) * t / (16 * 256);
        let (px, py) = (i64::from(wx) - ox, i64::from(wy) - oy);
        if height(px.div_euclid(t) as i32, py.div_euclid(t) as i32) >= h {
            return true;
        }
        h += 2;
    }
    false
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

    #[test]
    fn the_sun_swings_and_shortens_by_the_hour() {
        assert!(sun(5 * 60 + 59).is_none() && sun(18 * 60).is_none());
        let (a, n, e) = (sun(7 * 60).unwrap(), sun(12 * 60).unwrap(), sun(17 * 60).unwrap());
        assert!(a.dx < 0 && n.dx == 0 && e.dx > 0, "west, none, east: {a:?} {n:?} {e:?}");
        assert!(n.dy < 0 && n.dy.abs() > a.dy.abs(), "north at noon only");
        assert_eq!(a.dx, -e.dx, "the day is symmetric");
        assert_eq!((sun(6 * 60).unwrap().strength, sun(9 * 60).unwrap().strength), (0, FULL));
        assert_eq!(sun(9 * 60), sun(9 * 60 + 24 * 60), "a pure function of the minute of the day");
    }

    #[test]
    fn a_wall_throws_a_shadow_away_from_the_sun() {
        // One tall tile at (5, 5), 16 pixels a tile. In the morning its shadow lies to the west.
        let wall = |x: i32, y: i32| if (x, y) == (5, 5) { 20 } else { 0 };
        let morning = sun(7 * 60).unwrap();
        assert!(shadow_at(&morning, 16, 4 * 16 + 8, 5 * 16 + 8, wall), "west of it in the morning");
        assert!(!shadow_at(&morning, 16, 6 * 16 + 8, 5 * 16 + 8, wall), "not east of it");
        let evening = sun(17 * 60).unwrap();
        assert!(shadow_at(&evening, 16, 6 * 16 + 8, 5 * 16 + 8, wall) && !shadow_at(&evening, 16, 4 * 16 + 8, 5 * 16 + 8, wall));
        let noon = sun(12 * 60).unwrap();
        assert!(shadow_at(&noon, 16, 5 * 16 + 8, 4 * 16 + 12, wall), "just north at noon");
        assert!(!shadow_at(&noon, 16, 5 * 16 + 8, 3 * 16, wall) && !shadow_at(&noon, 16, 5 * 16 + 8, 6 * 16 + 8, wall));
    }

    #[test]
    fn a_wall_between_the_source_and_a_tile_leaves_it_dark() {
        // A wall right in front of a source: the tiles straight behind it, far enough back, are in shadow.
        let wall = |x: i32, y: i32| (x, y) == (0, 1);
        let g = lit_grid((0, 0), 5, wall);
        assert_eq!(g.lit(0, 1), 2, "the wall's face is lit");
        assert_eq!(g.lit(0, 4), 0, "deep in the shadow behind the wall");
        assert!(g.lit(0, 2) < 2, "right behind it is no full light");
        assert_eq!(g.lit(1, 2), 2, "beside the shadow it is lit");
        assert_eq!(g.lit(9, 9), 0, "outside the square nothing is lit");
        // The tile straight behind a wall three tiles wide has no lit open neighbour, so it is dark:
        // the lit faces of the wall do not make penumbra. (With the single wall above, (0, 2) is
        // penumbra only because the open ground at (1, 1) is lit.)
        let wide = |x: i32, y: i32| y == 1 && (-1..=1).contains(&x);
        let w = lit_grid((0, 0), 5, wide);
        assert_eq!(w.lit(0, 2), 0, "behind a wall three tiles wide the tile is dark");
        assert_eq!(w.lit(-1, 1), 2, "a wall's face is lit");
    }

    #[test]
    fn open_ground_matches_intensity_at() {
        // Nothing blocks, so every tile in a circle is lit and the grids add nothing to
        // `intensity_at`. The pixels lie on rows below both sources (the front side).
        let open = |_: i32, _: i32| false;
        let sources = [Source { x: 5, y: 2, reach: 3 }, Source { x: 8, y: 1, reach: 4 }];
        let grids: Vec<(Source, Grid)> = sources.iter().map(|&s| (s, lit_grid((s.x, s.y), s.reach, &open))).collect();
        let pixels: [(i32, i32); 7] = [(80, 56), (90, 50), (95, 60), (120, 56), (88, 72), (85, 70), (118, 58)];
        for (wx, wy) in pixels {
            let seen = seen_by(&sources, (wx.div_euclid(16), wy.div_euclid(16)), &open);
            assert_eq!(intensity_with(grids.iter(), 16, wx, wy), intensity_at(&seen, 16, wx, wy), "at ({wx}, {wy})");
        }
        assert!(intensity_with(grids.iter(), 16, 80, 56) > 0, "the light is not zero there");
        // Above a source the grid lights all round, while the front-only `seen_by` does not: this
        // pixel is kept out of the comparison above and checked on its own.
        assert!(intensity_with(grids.iter(), 16, 88, 24) > 0, "lit above the source by the grid");
        assert_eq!(intensity_at(&seen_by(&sources, (5, 1), &open), 16, 88, 24), 0, "not in front: the front-only path is dark");
    }

    #[test]
    fn the_cast_is_symmetric() {
        // On a small map with blockers, a floor tile A lights a floor tile B exactly when B lights A.
        let blocked = [(2, 1), (3, 3), (1, 4), (4, 0), (0, 2)];
        let blocks = |x: i32, y: i32| blocked.contains(&(x, y));
        let floors: Vec<(i32, i32)> = (0..6).flat_map(|y| (0..6).map(move |x| (x, y))).filter(|&(x, y)| !blocks(x, y)).collect();
        for &a in &floors {
            let ga = lit_grid(a, 8, &blocks);
            for &b in &floors {
                let gb = lit_grid(b, 8, &blocks);
                assert_eq!(ga.lit(b.0, b.1) == 2, gb.lit(a.0, a.1) == 2, "{a:?} and {b:?}");
            }
        }
    }

    #[test]
    fn the_cast_is_deterministic() {
        let blocks = |x: i32, y: i32| (x * 7 + y * 3) % 5 == 0 && (x, y) != (3, 3);
        let a = lit_grid((3, 3), 6, &blocks);
        assert_eq!(a, lit_grid((3, 3), 6, &blocks), "the same blockers give the same grid");
        let g = &a;
        let vals: Vec<u8> = (-6..=6).flat_map(|y| (-6..=6).map(move |x| g.lit(3 + x, 3 + y))).collect();
        assert!(vals.contains(&0) && vals.contains(&2), "some shadow and some light");
    }

    #[test]
    fn a_shadow_edge_is_penumbra() {
        // The wall at (0, 1) casts its shadow straight back. The tile at the edge of the shadow,
        // (0, 2), touches the lit tile (1, 1) and is penumbra; the lit ground beside it stays lit.
        let wall = |x: i32, y: i32| (x, y) == (0, 1);
        let g = lit_grid((0, 0), 5, wall);
        assert_eq!(g.lit(1, 1), 2, "the lit ground beside the wall");
        assert_eq!(g.lit(0, 2), 1, "the edge of the shadow is penumbra");
        assert_eq!(g.lit(1, 2), 2, "the lit ground beside the shadow");
        assert_eq!(g.lit(0, 1), 2, "the wall's face");
    }

    #[test]
    fn the_blocking_tile_is_lit_on_its_face() {
        // A pillar two tiles east of the source: its face is lit, the tile behind it is not fully lit.
        let pillar = |x: i32, y: i32| (x, y) == (2, 0);
        let g = lit_grid((0, 0), 4, pillar);
        assert_eq!(g.lit(2, 0), 2, "the face of the pillar is lit");
        assert_eq!(g.lit(0, 0), 2, "the origin is lit");
        assert_eq!(g.lit(1, 0), 2, "the tile before the pillar is lit");
        assert_ne!(g.lit(3, 0), 2, "the tile behind the pillar is not fully lit");
    }

    #[test]
    fn a_pool_edge_is_a_gradient() {
        // A wall at (2, 0) throws its shadow on (3, 0) for a source at (0, 0); the wall's face is lit.
        let grid = lit_grid((0, 0), 4, |x, y| (x, y) == (2, 0));
        assert_eq!(grid.lit(2, 0), 2, "the wall's face is lit");
        assert!(grid.lit(3, 0) < 2, "the tile behind the wall is not lit");
        let grids = [(Source { x: 0, y: 0, reach: 4 }, grid)];
        let t = 8;
        let row = t / 2;
        // The light without any shadow: the source's falloff at the pixel.
        let unshaded = |px: i32| falloff(i64::from(2 * t + px - t / 2), 0, i64::from(4 * t));
        let at = |px: i32| intensity_with(grids.iter(), t, 2 * t + px, row);
        assert!(unshaded(t / 2) > 0, "the middle of the wall's tile is lit");
        assert_eq!(at(t / 2), unshaded(t / 2), "the middle of the tile keeps its full light");
        assert_eq!(at(0), unshaded(0), "the side towards the source keeps its light");
        assert!(at(t - 1) < unshaded(t - 1), "the edge fades into the shadow: {} of {}", at(t - 1), unshaded(t - 1));
        let mut last = at(t / 2);
        for px in t / 2 + 1..t {
            let v = at(px);
            assert!(v <= last, "the light falls from the middle to the shadow at pixel {px}: {v} after {last}");
            last = v;
        }
    }
}
