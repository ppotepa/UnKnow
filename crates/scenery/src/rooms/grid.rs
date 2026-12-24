//! The places a person's body fits in, and which of them are reached from one.
use super::extent::{Block, BODY, CELL};
use super::{Room, Spot};

/// A net of places over the floor of a room. A cell is counted along x first; -1 is no cell.
pub struct Grid {
    pub nx: i64,
    pub nz: i64,
    pub free: Vec<bool>,
    x0: f64,
    z0: f64,
}
impl Grid {
    /// The place of a cell.
    pub fn place(&self, c: i64) -> Spot {
        [self.x0 + BODY + (c % self.nx) as f64 * CELL, self.z0 + BODY + (c / self.nx) as f64 * CELL]
    }
    /// Whether the cell in this column and row is free.
    pub fn open(&self, i: i64, j: i64) -> bool {
        usize::try_from(j * self.nx + i).ok().and_then(|c| self.free.get(c)).copied().unwrap_or(false)
    }
    /// The free cell nearest to a place.
    pub fn near(&self, p: Spot) -> i64 {
        let (mut best, mut b) = (-1, 1e9);
        for (c, _) in self.free.iter().enumerate().filter(|(_, free)| **free) {
            let q = self.place(c as i64);
            let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
            let far = dx * dx + dz * dz;
            if far < b {
                b = far;
                best = c as i64;
            }
        }
        best
    }
    /// The way from a cell to every other: for each the one before it, -1 where one does not come.
    pub fn search(&self, from: i64) -> Vec<i64> {
        const STEPS: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
        let (nx, nz) = (self.nx, self.nz);
        let mut prev = vec![-1; self.free.len()];
        if from < 0 {
            return prev;
        }
        prev[from as usize] = from;
        let mut queue = vec![from];
        let mut h = 0;
        while h < queue.len() {
            let c = queue[h];
            h += 1;
            let (i, j) = (c % nx, c / nx);
            for (a, b) in STEPS {
                let (to_i, to_j) = (i + a, j + b);
                if to_i < 0 || to_j < 0 || to_i >= nx || to_j >= nz {
                    continue;
                }
                let to = (to_j * nx + to_i) as usize;
                // not between two things that touch at their corners
                if !self.free[to] || prev[to] >= 0 || a != 0 && b != 0 && (!self.open(to_i, j) || !self.open(i, to_j)) {
                    continue;
                }
                prev[to] = c;
                queue.push(to as i64);
            }
        }
        prev
    }
}

impl Room {
    /// The free places of the room, with one more box in it if there is one.
    pub fn grid(&self, extra: Option<&Block>) -> Grid {
        let r = &self.r;
        let nx = ((r.x1 - r.x0 - 2.0 * BODY) / CELL).floor() as i64 + 1;
        let nz = ((r.z1 - r.z0 - 2.0 * BODY) / CELL).floor() as i64 + 1;
        let mut free = vec![true; (nx * nz) as usize];
        for b in self.boxes.iter().chain(extra) {
            if b.hung || b.on_wall || b.y0 > 1.45 {
                continue;
            }
            let i0 = (((b.x0 - BODY - r.x0 - BODY) / CELL).ceil() as i64).max(0);
            let i1 = (((b.x1 + BODY - r.x0 - BODY) / CELL).floor() as i64).min(nx - 1);
            let j0 = (((b.z0 - BODY - r.z0 - BODY) / CELL).ceil() as i64).max(0);
            let j1 = (((b.z1 + BODY - r.z0 - BODY) / CELL).floor() as i64).min(nz - 1);
            for j in j0..=j1 {
                for i in i0..=i1 {
                    free[(j * nx + i) as usize] = false;
                }
            }
        }
        Grid { nx, nz, free, x0: r.x0, z0: r.z0 }
    }
    /// The net of the room and the places reached from the door.
    pub fn reached(&self) -> (Grid, Vec<i64>) {
        let g = self.grid(None);
        let cells = g.search(g.near(self.gate)).iter().enumerate().filter(|(_, before)| **before >= 0).map(|(c, _)| c as i64).collect();
        (g, cells)
    }
    /// Whether every goal (door, fire, work) stays within reach with this box added.
    pub fn open(&self, b: &Block) -> bool {
        if b.y0 > 1.45 || self.goals.len() < 2 {
            return true;
        }
        let g = self.grid(Some(b));
        let from = g.near(self.gate);
        if from < 0 {
            return false;
        }
        let seen = g.search(from);
        self.goals.iter().all(|p| {
            let c = g.near(*p);
            c >= 0 && seen[c as usize] >= 0 && {
                let q = g.place(c);
                (q[0] - p[0]).hypot(q[1] - p[1]) < 0.4
            }
        })
    }
}
