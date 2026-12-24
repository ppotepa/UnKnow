//! A building in the hash of the world: every field, in a fixed order, each list after its length.

use super::{Building, Cell, Level, Rect};
use kernel::Hash64;

fn cell(h: &mut Hash64, c: Cell) {
    h.i32(c.x).i32(c.y);
}

fn rect(h: &mut Hash64, r: Rect) {
    h.i32(r.x0).i32(r.y0).i32(r.x1).i32(r.y1);
}

impl Level {
    fn hash_into(&self, h: &mut Hash64) {
        h.u8(self.nr as u8);
        rect(h, self.cells);
        h.u32(self.rooms.len() as u32);
        for r in &self.rooms {
            rect(h, r.cells);
            h.u8(r.purpose as u8);
        }
        h.u32(self.openings.len() as u32);
        for o in &self.openings {
            h.u8(o.kind as u8);
            rect(h, o.cells);
            h.u8(o.out.map_or(0, |s| 1 + s as u8));
        }
        h.u32(self.fixtures.len() as u32);
        for f in &self.fixtures {
            h.u8(f.kind as u8);
            rect(h, f.floor);
            h.u8(f.facing as u8).u16(f.seed);
        }
        h.u32(self.stations.len() as u32);
        for s in &self.stations {
            h.u16(s.fixture).u8(s.task as u8);
            cell(h, s.stand);
            h.u8(s.facing as u8).i32(s.rest.0).i32(s.rest.1);
        }
    }
}

impl Building {
    /// Feeds every field of the building into a hash.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.place.0).u32(self.levels.len() as u32);
        for l in &self.levels {
            l.hash_into(h);
        }
        h.u32(self.links.len() as u32);
        for l in &self.links {
            for (nr, c) in [l.low, l.high] {
                h.u8(nr as u8);
                cell(h, c);
            }
            h.u16(l.steps);
        }
        cell(h, self.door);
        h.i32(self.step.x).i32(self.step.y);
    }
}
