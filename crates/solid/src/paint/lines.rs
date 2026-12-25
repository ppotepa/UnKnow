//! What a point takes from its neighbours: dark corners, lines between things, and the line outside of what lives (the
//! second half of `point`, and `edge`, of the mock-up's painter).
use super::marks::banded;
use super::painter::{Painter, Place, LINE};
use super::surface::{Faces, Tint};
use super::TALL;
use crate::layer::MOVING_PART;
use crate::math::{clamp, mix, round, V3};
use crate::style::Edges;

/// Two points opposite each other, seen from the one between them.
struct Pair {
    dx: i64,
    dy: i64,
    /// Metres to each of them.
    r: f64,
}
/// The pairs asked for corners where a point covers so many metres.
struct Pairs {
    size: i64,
    list: Vec<Pair>,
}
/// What a painter writes while it works a point out, kept so that no point has to ask for room.
#[derive(Default)]
pub(super) struct Desk<'a> {
    /// The triangle of each finer point, -1 for none.
    pub ids: Vec<i32>,
    /// The material of each point asked and how light shapes it.
    pub picks: Vec<(Tint<'a>, f32)>,
    /// The faces of the triangles met last.
    pub faces: Faces,
    /// Of the feet of those who move the ones that reach the row at work (`Painter::near_row`).
    pub feet: Vec<u32>,
    pairs: Vec<Pairs>,
    /// Which of the pairs were asked last, and for how many metres to a point.
    last: usize,
    mpp: f64,
}

/// The pairs for the size step `k` of a point (six steps double it), three rings of four directions.
fn pairs_of(k: i64, fine: f64) -> Pairs {
    let e = (k as f64 / 6.0).exp2();
    let mut list: Vec<Pair> = Vec::new();
    for r in [0.022, 0.06, 0.16] {
        for (p, s) in [(1.0, 0.0), (0.0, 1.0), (0.7, 0.7), (-0.7, 0.7)] {
            let g = (26.0 * fine * e / r).min(1.0);
            let (dx, dy) = (round(p * r * g / e) as i64, round(s * r * g / e) as i64);
            if (dx, dy) == (0, 0) || list.iter().any(|o| (o.dx, o.dy) == (dx, dy)) {
                continue;
            }
            list.push(Pair { dx, dy, r: r * g });
        }
    }
    Pairs { size: k, list }
}

impl<'a> Painter<'a> {
    /// The distance of a point from the eye as the lines see it.
    fn stands(&self, i: usize, p: &Place) -> f64 {
        let z = f64::from(self.layer.z[i]);
        if z > 1e8 {
            p.depth
        } else {
            z
        }
    }

    /// Corners: how much what stands close before a place takes light from it, 0 to 1. `mpp`: metres to a point.
    pub(super) fn corner(&self, desk: &mut Desk<'a>, x: usize, y: usize, p: &Place, mpp: f64) -> f64 {
        if self.style.corners <= 0.0 {
            return 0.0;
        }
        if desk.mpp != mpp || desk.pairs.is_empty() {
            let size = round(mpp.log2() * 6.0) as i64;
            desk.mpp = mpp;
            desk.last = desk.pairs.iter().position(|a| a.size == size).unwrap_or_else(|| {
                desk.pairs.push(pairs_of(size, self.layer.k as f64));
                desk.pairs.len() - 1
            });
        }
        let pairs = &desk.pairs[desk.last].list;
        let (l, far) = (self.layer, self.layer.corner_z());
        let (w, h, i) = (l.gw as i64, l.gh as i64, y * l.gw + x);
        let (px, py, still) = (x as i64, y as i64, self.sight.movers.is_some() && !p.moving);
        let z = self.stands(i, p);
        let mut much = 0.0;
        for &Pair { dx, dy, r } in pairs {
            if px < dx || px + dx < 0 || px + dx >= w || px - dx >= w || py < dy || py + dy >= h {
                continue;
            }
            let d = dy * w + dx;
            let (a, b) = ((i as i64 + d) as usize, (i as i64 - d) as usize);
            if still && (l.part[a] >= MOVING_PART || l.part[b] >= MOVING_PART) {
                continue;
            }
            let (u, v) = (z - f64::from(far[a]), z - f64::from(far[b]));
            if u < -1e8 || v < -1e8 {
                continue;
            }
            // against the slope of the surface itself: only what rises over it counts
            for (g, other) in [(u, v), (v, u)] {
                let g = g - if other < 0.0 { (-other).min(g.max(0.0)) } else { 0.0 };
                if g > 0.006 {
                    much += (g / (r * 1.1)).min(1.0) * if g > r * 7.0 { 0.25 } else { 1.0 };
                }
            }
        }
        let asked = if pairs.is_empty() { 1.0 } else { (pairs.len() * 2) as f64 };
        (much / asked * 1.25).min(1.0)
    }

    /// Lines: where one thing stands before another, and more softly where two parts meet. How dark, 0 to 0.95.
    pub(super) fn line(&self, x: usize, y: usize, p: &Place, mpp: f64) -> f64 {
        let (l, s) = (self.layer, self.style);
        if s.edges == Edges::None {
            return 0.0;
        }
        let (w, i) = (l.gw, y * l.gw + x);
        let z = self.stands(i, p);
        let mut line = 0.0_f64;
        let (across, down) = (x > 0 && x < w - 1, y > 0 && y < l.gh - 1);
        for (inside, d, back) in [(across, 1, false), (across, 1, true), (down, w, false), (down, w, true)] {
            if !inside {
                continue;
            }
            let (to, from) = if back { (i - d, i + d) } else { (i + d, i - d) };
            let part = l.part[to];
            let dz = z - f64::from(l.z[to]);
            if part < 0 || dz <= 0.0 {
                continue;
            }
            let rise = if l.part[from] < 0 { 0.0 } else { f64::from(l.z[from]) - z };
            let jump = dz - f64::max(0.0, dz.min(rise));
            let other = part != p.part;
            let least = s.step * TALL * if p.part >= MOVING_PART || part >= MOVING_PART { 1.0 } else { 1.6 } + mpp * 0.8;
            if jump > 0.35 && other {
                line = line.max(s.outer_dark * s.outline.min(1.0));
                if s.edges != Edges::Outer {
                    line = line.max((s.inner_dark * 1.7).min(1.0));
                }
            }
            line = line.max(match s.edges {
                Edges::All if other => s.outer_dark * if jump > least { 1.0 } else { 0.7 },
                Edges::Mixed if other => s.inner_dark,
                Edges::Smart if jump > least => s.inner_dark * 1.7,
                Edges::Smart if other && jump > mpp * 0.25 => s.inner_dark * 0.6,
                _ => 0.0,
            });
        }
        (line * s.inner.min(1.0)).min(0.95)
    }

    /// The line outside: a point beside something that lives, where it stands before what is there. Gives how much it
    /// covers, 0 to 255; at 0 the colour is left as it was.
    pub(super) fn edge(&self, x: usize, y: usize, c: &mut V3) -> f64 {
        let (l, s, width) = (self.layer, self.style, self.rim_line);
        if width == 0.0 {
            return 0.0;
        }
        let (q, reach) = (l.q, width.ceil() as i64);
        let middle = |x: usize, y: usize| l.ids[(y * q + (q >> 1)) * l.w + x * q + (q >> 1)];
        let (own, here) = (middle(x, y) >= self.from, f64::from(l.z[y * l.gw + x]) + 0.03);
        let (mut much, mut of) = (0.0, None);
        for b in -reach..=reach {
            for a in -reach..=reach {
                if reach == 1 && a != 0 && b != 0 && !self.smooth || a == 0 && b == 0 {
                    continue;
                }
                let (Some(x), Some(y)) = (x.checked_add_signed(a as isize), y.checked_add_signed(b as isize)) else { continue };
                if x >= l.gw || y >= l.gh {
                    continue;
                }
                let id = middle(x, y);
                if id < self.from || !own && f64::from(l.z[y * l.gw + x]) > here {
                    continue;
                }
                let k = clamp(width + 1.0 - (a as f64).hypot(b as f64), 0.0, 1.0);
                if k > much {
                    (much, of) = (k, Some(id));
                }
            }
        }
        let Some(id) = of else { return 0.0 };
        let tint = self.tint_of(id);
        let tone = tint.tones.at(banded(s, tint.m.kind, 0.62 - 0.62 * s.outer_dark * s.contrast.max(0.5), 0, 0));
        let dim = 1.0 - 0.25 * (1.0 - self.lift) * self.sight.light.night;
        *c = std::array::from_fn(|k| mix(tone[k], LINE[k], s.ink) * dim);
        much.min(1.0) * 255.0
    }
}
