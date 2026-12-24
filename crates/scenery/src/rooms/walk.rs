//! Where one walks: the floor cut into as many parts as the room has cameras, and a round through all of them.
use super::extent::{BODY, CELL};
use super::{Room, Spot, Zone};
use solid::math::{fixed, mix, round};

impl Room {
    /// The floor in 4, 5 (three by the fire, two by the door) or 6 parts. The cuts move a little so that there is
    /// somewhere to walk in every part.
    pub fn cut_zones(&self) -> Vec<Zone> {
        let r = &self.r;
        let along = self.wide >= self.deep * 0.85;
        let (g, reached) = self.reached();
        let free: Vec<Spot> = reached.iter().map(|&c| g.place(c)).collect();
        let layouts: &[[usize; 2]] = match self.area() {
            a if a < 30.0 => &[[2, 2], [3, 1], [1, 3]],
            a if a < 48.0 => &[[3, 2], [2, 3]],
            _ => &[[3, 3]],
        };
        let (lo, hi) = ([r.x0, r.z0], [r.x1, r.z1]);
        let (mut best, mut b) = (Vec::new(), -1e9);
        for (l, rows) in layouts.iter().enumerate() {
            // a: the axis the parts of a row lie along, first the longer one
            for (n, a) in if along { [0, 1] } else { [1, 0] }.into_iter().enumerate() {
                let c = 1 - a;
                for s in [0.5, 0.43, 0.57, 0.36, 0.64, 0.3, 0.7] {
                    for k in [1.0, 0.8, 1.2] {
                        let cut = mix(lo[c], hi[c], s);
                        let mut out = Vec::new();
                        let mut least = usize::MAX;
                        for (j, &m) in rows.iter().enumerate() {
                            for i in 0..m {
                                let p = (i as f64 / m as f64).powf(k);
                                let q = ((i + 1) as f64 / m as f64).powf(k);
                                let (mut from, mut to) = ([0.0; 2], [0.0; 2]);
                                from[a] = mix(lo[a], hi[a], p);
                                to[a] = mix(lo[a], hi[a], q);
                                (from[c], to[c]) = if j > 0 { (cut, hi[c]) } else { (lo[c], cut) };
                                let zone = Zone { x0: from[0], x1: to[0], z0: from[1], z1: to[1] };
                                least = least.min(free.iter().filter(|f| zone.holds(**f)).count());
                                out.push(zone);
                            }
                        }
                        let v = least.min(12) as f64 - (s - 0.5_f64).abs() * 6.0 - (k - 1.0_f64).abs() * 5.0 - if n == 0 { 0.0 } else { 3.0 } - if l == 0 { 0.0 } else { 2.0 };
                        if v > b {
                            b = v;
                            best = out;
                        }
                    }
                }
            }
        }
        best
    }

    /// One stop in each camera's part of the floor, and the door and the fire, gone round in order.
    pub fn round(&self) -> Vec<Spot> {
        let (r, mid) = (&self.r, self.mid());
        let (g, cells) = self.reached();
        let Some(&first) = cells.first() else {
            return Vec::new();
        };
        let near = |p: Spot| {
            let far = |c: i64| {
                let q = g.place(c);
                (q[0] - p[0]).hypot(q[1] - p[1])
            };
            cells.iter().fold(first, |best, &c| if far(c) < far(best) { c } else { best })
        };
        let mut stops: Vec<i64> = Vec::new();
        let wished = self.zones().iter().map(|z| [mix(z.mid()[0], mid[0], 0.15), mix(z.mid()[1], mid[1], 0.15)]);
        for c in wished.chain(self.goals.iter().copied()).map(near) {
            if !stops.contains(&c) {
                stops.push(c);
            }
        }
        let angle = |c: i64| (g.place(c)[1] - mid[1]).atan2(g.place(c)[0] - mid[0]);
        stops.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)));
        // whether one can go straight
        let clear = |a: Spot, b: Spot| {
            let n = ((b[0] - a[0]).hypot(b[1] - a[1]) / 0.04).ceil();
            (0..=n as i64).all(|i| {
                let t = i as f64 / n;
                let (x, z) = (mix(a[0], b[0], t), mix(a[1], b[1], t));
                g.open(round((x - r.x0 - BODY) / CELL) as i64, round((z - r.z0 - BODY) / CELL) as i64)
            })
        };
        let mut out = Vec::new();
        for (k, &s) in stops.iter().enumerate() {
            let to = stops[(k + 1) % stops.len()];
            let prev = g.search(to);
            let mut path = vec![s];
            let mut c = s;
            while c != to && prev[c as usize] >= 0 {
                c = prev[c as usize];
                path.push(c);
            }
            // straightened: only the turns that are needed
            let mut i = 0;
            while i + 1 < path.len() {
                let mut j = path.len() - 1;
                while j > i + 1 && !clear(g.place(path[i]), g.place(path[j])) {
                    j -= 1;
                }
                out.push(g.place(path[i]).map(|v| fixed(v, 3)));
                i = j;
            }
        }
        out
    }
}
