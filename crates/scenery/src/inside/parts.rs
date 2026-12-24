//! What the kinds of the inside share: the look of their house, faces that look a given way, boards cut to a shape and
//! stones that stand out of a wall.
use crate::goods::blendc;
use crate::houses::materials::{materials, stone_span, Materials, COURSE, STONE_LONG};
use crate::kinds::plain_of;
use crate::plan::house_plan;
use crate::street::parts::{wood, wood_colour};
use solid::math::{cross, dot, sub, V3};
use solid::{Draw, Hole, Kit, Val};

/// The seed of a description: 1 when it says none.
pub(super) fn seed_of(d: &Val) -> f64 {
    let seed = d.n("seed");
    if seed != 0.0 {
        seed
    } else {
        1.0
    }
}

/// How the house a thing belongs to looks.
pub(super) struct Look {
    pub m: Materials,
    pub rich: f64,
    pub wear: f64,
    /// How its timber frame is laid (0 to 4), and how high its middle rail is.
    pub style: i64,
    pub rail_at: f64,
}
/// The look of the house with the seed `house` (the thing's own seed when it says none) and the walls of `d`: the same
/// draws in the same order as the house itself makes them.
pub(super) fn look_of(k: &mut Kit, d: &Val) -> Look {
    let mut h = plain_of("house");
    h.set("seed", d.at("house").num_or(seed_of(d))).set("wealth", d.at("wealth").num_or(45.0)).set("age", d.at("age").num_or(35.0));
    if let Some(walls) = d.at("walls").text() {
        h.set("walls", walls);
    }
    let p = house_plan(&h);
    let mut r = Draw::new(seed_of(&h));
    let m = materials(k, &h, &p, &mut r);
    r.next(); // the light of the house's sign
    let style = (r.next() * 5.0) as i64;
    let rail_at = r.within(0.36, 0.5);
    Look { m, rich: p.rich, wear: p.wear, style, rail_at }
}

/// Three shades of one wood, greyed with `age` (0 to 1).
pub(super) fn shades(k: &mut Kit, tone: &str, age: f64) -> [usize; 3] {
    [("#3a2c20", 0.14), ("#3a2c20", 0.0), ("#d8bd90", 0.13)].map(|(to, much)| wood(k, &blendc(wood_colour(tone), to, much), age))
}

/// A flat piece of four corners that looks toward `toward`, whichever way round its corners are given.
pub(super) fn toward(k: &mut Kit, name: &str, mat: usize, mut pts: [V3; 4], toward: V3, mut uv: [[f64; 2]; 4]) {
    if dot(cross(sub(pts[1], pts[0]), sub(pts[3], pts[0])), toward) < 0.0 {
        pts.reverse();
        uv.reverse();
    }
    k.face(name, mat, &pts, Some(&uv));
}

/// A board cut to a bulging outline `[z, y]`, from `x0` to `x1`; the grain runs along `grain` (a way of length 1 in the
/// same measure).
pub(super) fn cut_board(k: &mut Kit, name: &str, mat: usize, outline: &[[f64; 2]], x0: f64, x1: f64, grain: [f64; 2]) {
    let n = outline.len();
    let about: f64 = (0..n).map(|i| (outline[i], outline[(i + 1) % n])).map(|(a, b)| a[1] * b[0] - a[0] * b[1]).sum();
    let mut ring = outline.to_vec();
    if about < 0.0 {
        ring.reverse();
    }
    let uv = |q: &[f64; 2]| [q[0] * grain[0] + q[1] * grain[1], q[0] * grain[1] - q[1] * grain[0]];
    let side = |x: f64, ring: &[[f64; 2]]| ring.iter().map(|q| [x, q[1], q[0]]).collect::<Vec<V3>>();
    k.face(name, mat, &side(x1, &ring), Some(&ring.iter().map(uv).collect::<Vec<_>>()));
    let back: Vec<[f64; 2]> = ring.iter().rev().copied().collect();
    k.face(name, mat, &side(x0, &back), Some(&back.iter().map(uv).collect::<Vec<_>>()));
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let (l, w) = ((b[0] - a[0]).hypot(b[1] - a[1]), x1 - x0);
        let pts = [[x1, a[1], a[0]], [x0, a[1], a[0]], [x0, b[1], b[0]], [x1, b[1], b[0]]];
        k.face(name, mat, &pts, Some(&[[0.0, 0.0], [0.0, w], [l, w], [l, 0.0]]));
    }
}

/// Single stones of the courses that stand out from the face z = 0 of a wall `[x0, x1, y0, y1]`, clear of its holes;
/// `much`: how many of them do, 0 to 1.
pub(super) fn proud_stones(k: &mut Kit, r: &mut Draw, mats: &[usize; 3], [x0, x1, y0, y1]: [f64; 4], holes: &[Hole], much: f64) {
    let mut row = (y0 / COURSE).ceil() as i64;
    while (row + 1) as f64 * COURSE < y1 - 0.02 {
        let mut n = (x0 / STONE_LONG).floor() as i64;
        while (n as f64) * STONE_LONG < x1 {
            let here = n;
            n += 1;
            if !r.is(much) {
                continue;
            }
            let [a, b] = stone_span(row, here);
            let (p, q) = (a + 0.016, b - 0.016);
            let (e, f) = (row as f64 * COURSE + 0.016, (row + 1) as f64 * COURSE - 0.016);
            let z = r.within(0.01, 0.026);
            let mat = *r.of(mats);
            if p < x0 + 0.02 || q > x1 - 0.02 || holes.iter().any(|h| p < h.x1 + 0.1 && q > h.x0 - 0.1 && e < h.y1 + 0.2 && f > h.y0 - 0.1) {
                continue;
            }
            // the front a little smaller than the foot: the edges of a stone are worn
            let i = 0.012;
            let front = [[p + i, e + i], [q - i, e + i], [q - i, f - i], [p + i, f - i]];
            let foot = [[p, e], [q, e], [q, f], [p, f]];
            k.face("proud stone", mat, &front.map(|c| [c[0], c[1], z]), Some(&front));
            for s in 0..4 {
                let t = (s + 1) % 4;
                let pts = [[foot[s][0], foot[s][1], 0.0], [foot[t][0], foot[t][1], 0.0], [front[t][0], front[t][1], z], [front[s][0], front[s][1], z]];
                k.face("proud stone", mat, &pts, Some(&[foot[s], foot[t], front[t], front[s]]));
            }
        }
        row += 1;
    }
}
