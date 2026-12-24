//! The map's tiles as the ground of the solids: ways along the runs of path, yards of cobble, earth under houses, and
//! the places where nothing is strewn.

use crate::plan::Town;
use solid::Val;
use world::joint::{mask_at, EAST, NORTH, SOUTH, WEST};
use world::{PlaceKind, Pos, Tile};

/// Tiles `[x0, y0, x1, y1]`, both ends in it.
pub type Tiles = [i32; 4];

/// The side of a tile in metres.
pub fn tile_m(town: &Town) -> f64 {
    f64::from(town.tile_cm) / 100.0
}
/// The middle of a tile on the ground, in metres.
pub fn middle(town: &Town, p: Pos) -> [f64; 2] {
    let t = tile_m(town);
    [(f64::from(p.x) + 0.5) * t, (f64::from(p.y) + 0.5) * t]
}

/// The tiles that a rectangle of the ground (metres) touches.
pub fn tiles_of(town: &Town, [x0, z0, x1, z1]: [f64; 4]) -> Tiles {
    let t = tile_m(town);
    let at = |v: f64| (v / t).floor() as i32;
    [at(x0), at(z0), at(x1), at(z1)]
}

fn way(t: Tile) -> bool {
    matches!(t, Tile::Path | Tile::Bridge)
}
/// Whether a tile lies in the square, which is paved as a whole.
fn in_square(town: &Town, p: Pos) -> bool {
    town.places.iter().any(|s| s.kind == PlaceKind::Square && p.x >= s.corner.x && p.y >= s.corner.y && p.x < s.corner.x + s.width && p.y < s.corner.y + s.height)
}

/// A yard `{at, d, kind}` or a round one `{at, r, kind}`.
fn yard(at: [f64; 2], size: Result<f64, [f64; 2]>, kind: &str) -> Val {
    let mut y = Val::map();
    y.set("at", at).set("kind", kind);
    match size {
        Ok(r) => y.set("r", r),
        Err(d) => y.set("d", d),
    };
    y
}
/// The yard of a box of tiles, grown by `more` metres on every side.
fn over(town: &Town, corner: Pos, width: i32, height: i32, more: f64, kind: &str) -> Val {
    let t = tile_m(town);
    let (w, d) = (f64::from(width) * t, f64::from(height) * t);
    yard([f64::from(corner.x) * t + w / 2.0, f64::from(corner.y) * t + d / 2.0], Err([w + 2.0 * more, d + 2.0 * more]), kind)
}

/// The ways, the yards and the calm places of the tiles of `of`.
pub fn floors(town: &Town, of: Tiles) -> [Vec<Val>; 3] {
    let (map, t) = (&town.map, tile_m(town));
    let (mut paths, mut yards, mut calm) = (Vec::new(), Vec::new(), Vec::new());
    let near = |corner: Pos, w: i32, h: i32| corner.x <= of[2] + 2 && corner.y <= of[3] + 2 && corner.x + w >= of[0] - 2 && corner.y + h >= of[1] - 2;
    for p in &town.places {
        if !near(p.corner, p.width, p.height) {
            continue;
        }
        if p.kind == PlaceKind::Square {
            yards.push(over(town, p.corner, p.width, p.height, 0.0, "cobble"));
        }
        if town.building(p.id).is_some() {
            yards.push(over(town, p.corner, p.width, p.height, 0.35, "earth"));
            yards.push(yard(middle(town, p.entry), Ok(t * 0.6), "earth"));
            calm.push(over(town, p.corner, p.width, p.height, 0.0, ""));
        }
    }
    let street = |x: i32, y: i32| way(map.get(Pos::new(x, y))) && map.contains(Pos::new(x, y)) && !in_square(town, Pos::new(x, y));
    // a way from one end of each straight run to the other, whole, so that it is the same wherever it is seen from
    let mut run = |from: Pos, step: (i32, i32)| {
        let mut to = from;
        while street(to.x + step.0, to.y + step.1) {
            to = Pos::new(to.x + step.0, to.y + step.1);
        }
        // one tile into the square, so that the way meets its paving
        let past = |p: Pos, s: i32| {
            let q = Pos::new(p.x + s * step.0, p.y + s * step.1);
            if way(map.get(q)) && in_square(town, q) {
                q
            } else {
                p
            }
        };
        let (a, b) = (past(from, -1), past(to, 1));
        if a != b {
            let mut v = Val::map();
            v.set("pts", Val::List(vec![middle(town, a).into(), middle(town, b).into()])).set("wide", t).set("kind", "earth");
            paths.push((a, b, v));
        }
    };
    for y in of[1] - 1..=of[3] + 1 {
        for x in of[0] - 1..=of[2] + 1 {
            let p = Pos::new(x, y);
            if !map.contains(p) {
                continue;
            }
            match map.get(p) {
                Tile::Dirt => yards.push(yard(middle(town, p), Err([t, t]), "earth")),
                Tile::Water | Tile::Bridge | Tile::Field => calm.push(yard(middle(town, p), Err([t, t]), "")),
                _ => {}
            }
            if map.get(p) == Tile::Field {
                yards.push(yard(middle(town, p), Err([t, t]), "earth"));
            }
            if !street(x, y) {
                continue;
            }
            // runs are begun where the region first meets them
            for (dx, dy) in [(1, 0), (0, 1)] {
                if (dx == 1 && x > of[0] - 1 && street(x - 1, y)) || (dy == 1 && y > of[1] - 1 && street(x, y - 1)) {
                    continue;
                }
                let mut from = p;
                while street(from.x - dx, from.y - dy) {
                    from = Pos::new(from.x - dx, from.y - dy);
                }
                run(from, (dx, dy));
            }
            if mask_at(map, p, way) & (NORTH | EAST | SOUTH | WEST) == 0 {
                yards.push(yard(middle(town, p), Ok(t / 2.0), "earth"));
            }
        }
    }
    paths.sort_by_key(|(a, b, _)| (a.y, a.x, b.y, b.x));
    paths.dedup_by_key(|(a, b, _)| (*a, *b));
    [paths.into_iter().map(|p| p.2).collect(), yards, calm]
}
