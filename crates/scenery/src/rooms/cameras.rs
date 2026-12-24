//! The set cameras of a room.
//!
//! Each part of the floor gets a camera of its own kind, searched among the places an eye may be: a walker there must
//! be seen from head to foot, large enough and uncovered; something dark stands near, something bright far off.
use super::eye::eye_of;
use super::picking::Judge;
use super::rating::Candidate;
use super::{Room, RoomCamera, Zone};
use solid::math::{add, dot, fixed, mul, sub, unit, RAD};
use std::collections::HashMap;

impl Room {
    /// For a part no place is found for: from high by the far corner.
    fn corner_camera(&self, z: &Zone) -> Candidate {
        let (r, mid, zm) = (&self.r, self.mid(), z.mid());
        let e = [if zm[0] < mid[0] { r.x1 - 0.42 } else { r.x0 + 0.42 }, r.h - 0.45, if zm[1] < mid[1] { r.z1 - 0.42 } else { r.z0 + 0.42 }];
        let d = (zm[0] - e[0]).hypot(zm[1] - e[2]);
        let eye = eye_of(e, (zm[0] - e[0]).atan2(zm[1] - e[2]), (e[1] - 0.9).atan2(d), 55.0, 0.0);
        Candidate::plain("corner", eye, -200.0, d)
    }

    /// One camera for each part of the floor: first a good picture with the fire in it, then as the walker comes to
    /// them.
    pub fn set_cameras(&self) -> Vec<RoomCamera> {
        let (f, y, zones, cuts) = (&self.fire, self.r.y, self.zones(), self.cuts());
        let mut pools = self.candidates();
        for (pool, z) in pools.iter_mut().zip(zones) {
            if pool.is_empty() {
                pool.push(self.corner_camera(z));
            }
        }
        let top = Judge { cuts: &cuts, fire: [f.x, f.z1] }.choose(&pools);
        let place = |q: [f64; 3]| [fixed(q[0], 3), fixed(y + q[1], 3), fixed(q[2], 3)];
        let cams: Vec<(RoomCamera, f64)> = top
            .iter()
            .zip(zones)
            .map(|(c, z)| (RoomCamera { name: c.name.to_string(), eye: place(c.eye.e), at: place(add(c.eye.e, mul(c.eye.f, c.d))), fov: c.eye.fov, roll: c.eye.roll, zone: *z }, c.v))
            .collect();
        let value = |(c, worth): &(RoomCamera, f64)| {
            let (ahead, to) = (unit(sub(c.at, c.eye)), unit(sub([f.x, y + 0.55, f.z1], c.eye)));
            let fire = if dot(ahead, to) > (c.fov * RAD * 0.55).cos() { 1.0 } else { 0.0 };
            worth + fire * 6.0 - if c.name == "low" || c.name == "corner" { 2.0 } else { 0.0 }
        };
        let first = (0..cams.len()).reduce(|a, c| if value(&cams[c]) > value(&cams[a]) { c } else { a });
        let mut order: Vec<usize> = Vec::new();
        for i in first.into_iter().chain(cuts.iter().map(|c| c.b)).chain(0..cams.len()) {
            if !order.contains(&i) {
                order.push(i);
            }
        }
        let mut had: HashMap<String, usize> = HashMap::new();
        let mut out = Vec::new();
        for i in order {
            let mut c = cams[i].0.clone();
            let n = had.entry(c.name.clone()).or_default();
            *n += 1;
            if *n > 1 {
                c.name = format!("{} {n}", c.name);
            }
            out.push(c);
        }
        out
    }
}
