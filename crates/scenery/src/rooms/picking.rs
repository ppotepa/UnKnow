//! The set of cameras of a room: one for each part of the floor, unlike its neighbours, and all kinds among them.
use super::rating::Candidate;
use super::{Room, Spot, Zone};
use solid::math::{dot, mix, unit, RAD, V3};

/// Where the walker goes from one part of the floor into another, and which way.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    /// The part that is left; `None` before the walker has been in one.
    a: Option<usize>,
    /// The part that is entered.
    pub b: usize,
    dir: V3,
}

impl Room {
    /// The cuts of one round.
    pub fn cuts(&self) -> Vec<Cut> {
        let walk = self.walk();
        let part = |p: Spot| self.zones().iter().position(|z: &Zone| z.holds(p));
        let mut cuts = Vec::new();
        let mut last = walk.first().and_then(|p| part(*p));
        for (i, a) in walk.iter().enumerate() {
            let b = walk[(i + 1) % walk.len()];
            let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.15).ceil();
            for j in 1..=n as usize {
                let t = j as f64 / n;
                let z = part([mix(a[0], b[0], t), mix(a[1], b[1], t)]);
                if let Some(to) = z.filter(|_| z != last) {
                    cuts.push(Cut { a: last, b: to, dir: unit([b[0] - a[0], 0.0, b[1] - a[1]]) });
                    last = z;
                }
            }
        }
        cuts
    }
}

/// How a set of cameras is judged.
pub struct Judge<'a> {
    pub cuts: &'a [Cut],
    /// The fire: where a camera near it counts as one by the fire.
    pub fire: Spot,
}
impl Judge<'_> {
    /// Two cameras in a row must differ in their way of looking or in their height.
    fn apart(p: &Candidate, q: &Candidate) -> f64 {
        let y = |c: &Candidate| c.eye.f[0].atan2(c.eye.f[2]);
        let turn = y(p) - y(q);
        let d = turn.sin().atan2(turn.cos()).abs() / RAD;
        if d >= 32.0 || (p.h - q.h).abs() >= 0.7 {
            0.0
        } else {
            4.0
        }
    }
    /// The walker should not go left in one picture and right in the next.
    fn flip(p: &Candidate, q: &Candidate, dir: V3) -> f64 {
        let (a, b) = (dot(p.eye.r, dir), dot(q.eye.r, dir));
        if a * b < 0.0 {
            a.abs().min(b.abs()) * 5.0
        } else {
            0.0
        }
    }
    /// What speaks against these two cameras for the parts i and j.
    fn pair(&self, i: usize, p: &Candidate, j: usize, q: &Candidate) -> f64 {
        let mut s = 0.0;
        for c in self.cuts {
            if c.a == Some(i) && c.b == j || c.a == Some(j) && c.b == i {
                s += Self::apart(p, q) + Self::flip(p, q, c.dir) / 2.0;
            }
        }
        s * 1.5 + if p.name == q.name { 7.0 } else { 0.0 }
    }
    /// A set wants one camera low by the floor, one under the beams and one by the fire.
    fn roles<'c>(&self, list: impl Iterator<Item = &'c Candidate> + Clone) -> f64 {
        let has = |f: &dyn Fn(&Candidate) -> bool, w: f64| if list.clone().any(f) { w } else { 0.0 };
        has(&|c| c.h < 0.9, 9.0) + has(&|c| c.h > 2.1, 6.0) + has(&|c| (c.eye.e[0] - self.fire[0]).hypot(c.eye.e[2] - self.fire[1]) < 2.0, 13.0)
    }
    /// What a camera for the part i brings to those already picked.
    fn gain(&self, pick: &[Option<Candidate>], i: usize, c: &Candidate) -> f64 {
        let others = pick.iter().enumerate().map(|(j, q)| if j == i { Some(c) } else { q.as_ref() });
        let mut v = c.v + self.roles(others.flatten());
        for (j, q) in pick.iter().enumerate() {
            if let (Some(q), true) = (q, j != i) {
                v -= self.pair(i, c, j, q);
            }
        }
        v
    }
    /// The best set: one of each pool.
    pub fn choose(&self, pools: &[Vec<Candidate>]) -> Vec<Candidate> {
        let n = pools.len();
        let (mut top, mut top_v) = (Vec::new(), -1e9);
        for first in 0..n {
            let mut pick: Vec<Option<Candidate>> = vec![None; n];
            for i in (0..n).map(|k| (first + k) % n).chain((0..3).flat_map(|_| 0..n)) {
                let best = pools[i].iter().copied().reduce(|a, c| if self.gain(&pick, i, &c) > self.gain(&pick, i, &a) { c } else { a });
                pick[i] = best;
            }
            let set: Vec<Candidate> = pick.into_iter().flatten().collect();
            let mut v = self.roles(set.iter());
            for (i, p) in set.iter().enumerate() {
                v += p.v;
                for (j, q) in set.iter().enumerate().skip(i + 1) {
                    v -= self.pair(i, p, j, q);
                }
            }
            if v > top_v {
                top_v = v;
                top = set;
            }
        }
        top
    }
}
