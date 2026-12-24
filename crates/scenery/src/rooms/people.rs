//! Who is in the room: one at work, in a tavern the keeper and a guest; the walker goes round them.
use super::extent::Block;
use super::grid::Grid;
use super::{Room, Spot, Stand};
use solid::math::{fixed, round, RAD};

/// The place reached from the door that is nearest to the wished one and not close to who stands there already.
fn cell(g: &Grid, reached: &[i64], stands: &[Stand], want: Spot) -> Spot {
    let (mut best, mut b) = (want, 1e9);
    for &c in reached {
        let p = g.place(c);
        if stands.iter().any(|q| (p[0] - q.at[0]).hypot(p[1] - q.at[1]) < 0.9) {
            continue;
        }
        let far = (p[0] - want[0]).hypot(p[1] - want[1]);
        if far < b {
            b = far;
            best = p;
        }
    }
    best
}
/// One who stands at a place and looks at another.
fn stand(at: Spot, face: Spot, action: &'static str) -> Stand {
    let turn = round((face[0] - at[0]).atan2(face[1] - at[1]) / RAD);
    Stand { at: [fixed(at[0], 3), fixed(at[1], 3)], turn, action }
}

impl Room {
    /// Puts the people into the room, and moves the goals to where one can stand.
    pub fn people(&mut self) {
        let (r, f) = (&self.r, self.fire);
        let (g, reached) = self.reached();
        let mut stands = Vec::new();
        if self.d.is("trade", "tavern") {
            if let Some(c) = self.counter {
                let left = c.x < (r.x0 + r.x1) / 2.0;
                let x = if left { (c.x0 + r.x0 + 0.36) / 2.0 } else { (c.x1 + r.x1 - 0.36) / 2.0 };
                // where nothing else stands behind the counter
                let taken = |z: f64| self.boxes.iter().any(|b| b.y0 < 1.4 && x > b.x0 - 0.2 && x < b.x1 + 0.2 && z > b.z0 - 0.2 && z < b.z1 + 0.2);
                let behind = [0.0, 0.2, -0.2, 0.4, -0.4, 0.6, -0.6, 0.8, -0.8].map(|v| c.z + v).into_iter().find(|&z| z > r.z0 + 0.3 && z < r.z1 - 0.3 && !taken(z));
                stands.push(match behind {
                    Some(z) => stand([x, z], [x + if left { 2.0 } else { -2.0 }, z], "idle"),
                    None => stand(cell(&g, &reached, &stands, [c.x1 + 0.4, c.z]), [c.x, c.z], "idle"),
                });
            }
            let far = |b: &Block| (b.x - f.x).hypot(b.z - f.z1);
            let table = self.boxes.iter().filter(|b| b.kind == "table").min_by(|p, q| far(p).total_cmp(&far(q)));
            if let Some(t) = table {
                stands.push(stand(cell(&g, &reached, &stands, [t.x, t.z1 + 0.45]), [t.x, t.z], "listen"));
            }
        } else if let Some(a) = self.anvil {
            stands.push(stand(cell(&g, &reached, &stands, [a.x, a.z1 + 0.3]), [a.x, a.z], "hammer"));
        } else {
            let to = [f.x + if f.x < 0.0 { 0.35 } else { -0.35 }, f.z1 + 0.45];
            stands.push(stand(cell(&g, &reached, &stands, to), [f.x, f.z], "tend"));
        }
        for q in &stands {
            let [x, z] = q.at;
            self.boxes.push(Block { x0: x - 0.24, x1: x + 0.24, z0: z - 0.24, z1: z + 0.24, y0: 0.0, y1: 1.75, kind: "person", x, z, ..Block::default() });
        }
        self.stands = stands;
        let g = self.grid(None);
        self.goals = [self.gate, [f.x, f.z1 + 0.42]].into_iter().map(|p| g.place(g.near(p))).collect();
    }
}
