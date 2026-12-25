//! The light of those who move, worked out once a frame for each of them: a room may have fourteen lamps, and to ask
//! every lamp at every point of ten people takes longer than a frame has. The lamps that count most for one are asked at
//! every point; the others, and the light that walls throw back, are one soft sum that changes with the height and with
//! the way a surface looks.
use super::lit::side_of;
use crate::light::LitLamp;
use crate::math::{add, len, mix, mul, step, sub, V3};
use crate::view::Sight;
use crate::world::{Lump, World};

/// So many heights of a body are asked.
const RUNGS: usize = 4;
/// The soft edge of what stands before a lamp, in metres: about as wide as a body.
const WIDE: f64 = 0.16;

/// What a lamp gives to all sides of a round body on average: the mean of `step(-0.25, 0.6, f)` for `f` from -1 to 1.
const ROUND: f64 = 0.4125;

/// What light comes to one height of a body.
#[derive(Clone, Copy, Debug, Default)]
struct Rung {
    /// How much of the light of the sky.
    sky: f64,
    /// The light of all lamps but the strong ones on a surface that looks east, west, up, down, south, north.
    others: [V3; 6],
}
/// One of those who move.
#[derive(Clone, Debug)]
pub struct Body {
    thing: i32,
    lo: V3,
    hi: V3,
    /// Some of it stands in the sun.
    pub sunny: bool,
    /// The lamps that count most, by their numbers.
    pub strong: Vec<usize>,
    rungs: [Rung; RUNGS],
}
impl Body {
    /// How much of the sky's light comes to a height, and what the weaker lamps give there to a slope.
    pub fn at(&self, y: f64, n: V3) -> (f64, V3) {
        let v = ((y - self.lo[1]) / (self.hi[1] - self.lo[1]).max(0.01)).clamp(0.0, 1.0) * (RUNGS - 1) as f64;
        let i = (v as usize).min(RUNGS - 2);
        let (a, b, t) = (&self.rungs[i], &self.rungs[i + 1], v - i as f64);
        let mut sum = [0.0; 3];
        for axis in 0..3 {
            let (side, much) = (axis * 2 + usize::from(n[axis] < 0.0), n[axis] * n[axis]);
            for (c, sum) in sum.iter_mut().enumerate() {
                *sum += much * mix(a.others[side][c], b.others[side][c], t);
            }
        }
        (mix(a.sky, b.sky, t), sum)
    }
}

/// All who move, each with the light it stands in.
#[derive(Clone, Debug, Default)]
pub struct Crowd {
    bodies: Vec<Body>,
    /// For each lump where its triangles end, and whose it is.
    of: Vec<(usize, usize)>,
}
impl Crowd {
    /// `sun`: for each lump whether it stands in the sun; `most`: so many lamps are asked at every point of a body;
    /// `fill`: how much light comes back from walls (`Style::fill`).
    pub fn of(sight: &Sight, movers: &World, sun: &[bool], most: usize, fill: f64) -> Crowd {
        let mut out = Crowd::default();
        for (l, sunny) in movers.lumps.iter().zip(sun) {
            // the leaf of a door is thin and has a room on either side: it is lit point by point, as what stands still
            if l.useful {
                out.of.push((l.t1, usize::MAX));
                continue;
            }
            let n = out.bodies.iter().position(|b| l.thing >= 0 && b.thing == l.thing).unwrap_or_else(|| {
                out.bodies.push(Body { thing: l.thing, lo: l.lo, hi: l.hi, sunny: false, strong: Vec::new(), rungs: Default::default() });
                out.bodies.len() - 1
            });
            out.bodies[n].take(l, *sunny);
            out.of.push((l.t1, n));
        }
        let back = if sight.inside { 0.16 * fill } else { 0.0 };
        for b in &mut out.bodies {
            b.stand(sight, most, back);
        }
        out
    }
    /// Whose a triangle of those who move is; `None` for a part of a thing, which every lamp is asked for.
    pub fn who(&self, t: usize) -> Option<&Body> {
        let (_, n) = self.of.get(self.of.partition_point(|l| l.0 <= t))?;
        self.bodies.get(*n)
    }
}

/// How strong a lamp is at a place where nothing stands before it, and how much of it comes there, 0 to 1.
fn reaches(l: &LitLamp, p: V3) -> Option<(f64, f64)> {
    let to = sub(l.lamp.p, p);
    let (r, reach) = (len(to), l.lamp.reach);
    if r > reach {
        return None;
    }
    let fall = 1.0 - r * r / (reach * reach);
    let k = l.k * (fall * fall) / (1.0 + r * r * 0.16);
    let open = if l.maps.is_empty() { 1.0 } else { l.maps[side_of(to)].soft(p[0], p[1], p[2], 0.07, WIDE, 0.0) };
    (k >= 0.004).then_some((k, open))
}

impl Body {
    fn take(&mut self, l: &Lump, sunny: bool) {
        for a in 0..3 {
            (self.lo[a], self.hi[a]) = (self.lo[a].min(l.lo[a]), self.hi[a].max(l.hi[a]));
        }
        self.sunny |= sunny;
    }
    /// Asks the lamps and the sky at each height.
    fn stand(&mut self, sight: &Sight, most: usize, back: f64) {
        let mid = [0, 2].map(|a| (self.lo[a] + self.hi[a]) / 2.0);
        let at: [V3; RUNGS] = std::array::from_fn(|i| [mid[0], mix(self.lo[1] + 0.1, self.hi[1] - 0.05, i as f64 / (RUNGS - 1) as f64), mid[1]]);
        let lamps: Vec<[Option<(f64, f64)>; RUNGS]> = sight.lamps.iter().map(|l| at.map(|p| reaches(l, p))).collect();
        // a lamp counts by what of it comes to the body, not by what a wall keeps from it
        let much = |n: usize| -> f64 {
            let c = sight.lamps[n].lamp.color;
            lamps[n].iter().flatten().map(|(k, open)| k * open).sum::<f64>() * (c[0] * 0.35 + c[1] * 0.45 + c[2] * 0.2)
        };
        let mut order: Vec<(f64, usize)> = (0..lamps.len()).map(|n| (much(n), n)).filter(|(k, _)| *k > 0.004).collect();
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.strong = order.into_iter().take(most).map(|(_, n)| n).collect();
        for (i, p) in at.into_iter().enumerate() {
            let rung = &mut self.rungs[i];
            rung.sky = sight.sky_map.wide(p[0], p[1] + 0.05, p[2], 0.12);
            for (n, l) in sight.lamps.iter().enumerate().filter(|(n, _)| !self.strong.contains(n)) {
                let Some((k, open)) = lamps[n][i] else { continue };
                let (to, k) = (sub(l.lamp.p, p), k * (open + (1.0 - open) * back));
                let r = len(to).max(0.01);
                let falls: [f64; 6] = std::array::from_fn(|side| step(-0.25, 0.6, to[side / 2] / r * if side % 2 == 0 { 1.0 } else { -1.0 }));
                // six sides see less of a lamp straight before one of them than a round body does, and more of one between
                let even = ROUND * 6.0 / falls.iter().sum::<f64>().max(0.1);
                for (sum, f) in rung.others.iter_mut().zip(falls) {
                    *sum = add(*sum, mul(l.lamp.color, k * even * f));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::LitLamp;
    use crate::mesh::Lamp;
    use crate::{Take, View};

    #[test]
    fn the_strongest_lamps_are_asked_and_the_others_summed() {
        let mut k = crate::Kit::new();
        crate::yard::walker(&mut k);
        let mut movers = World::new();
        movers.take(&k.mesh, &Take { thing: 3, ..Take::default() });
        let mut sight = View::new(0, 0).sight;
        let lamp = |x: f64, much: f64| LitLamp { lamp: Lamp { p: [x, 1.0, 0.0], color: [1.0; 3], reach: 6.0, ..Lamp::default() }, k: much, ..LitLamp::default() };
        sight.lamps = vec![lamp(2.0, 0.1), lamp(-2.0, 1.0), lamp(20.0, 9.0), lamp(1.0, 0.8)];
        let crowd = Crowd::of(&sight, &movers, &[false], 2, 1.0);
        let body = crowd.who(0).expect("a body");
        assert_eq!(body.strong.len(), 2);
        assert!(body.strong.contains(&1) && body.strong.contains(&3));
        // the weak one stands in the east
        let (east, west) = (body.at(1.0, [1.0, 0.0, 0.0]).1, body.at(1.0, [-1.0, 0.0, 0.0]).1);
        assert!(east[0] > 0.01 && west[0] == 0.0, "{east:?} {west:?}");
        assert!(crowd.who(movers.nt()).is_none());
        movers.take(&k.mesh, &Take { thing: 4, useful: true, ..Take::default() });
        let crowd = Crowd::of(&sight, &movers, &vec![false; movers.lumps.len()], 2, 1.0);
        assert!(crowd.who(0).is_some() && crowd.who(movers.nt() - 1).is_none());
    }
}
