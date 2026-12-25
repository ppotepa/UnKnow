//! The floors of one building as walkers use them: the free cells of every level, joined by the building's links,
//! and how far each cell is from a cell somebody walks to. A distance is counted in steps of a cell, a slanted step
//! as one, and a link as its own number of steps. The distances to a cell are worked out when they are first asked
//! for and kept; they follow from the plan of the building alone, so they are in no hash.

use std::collections::VecDeque;

use world::built::{Building, Cell, Lattice, Rect};

/// A cell on a level of a building.
pub type Node = (i8, Cell);

/// The distance of a cell from which no way leads.
pub(super) const FAR: u16 = u16::MAX;

/// How many fields of distance a building keeps; a walk needs two at a time.
const KEPT: usize = 64;

#[derive(Clone, Debug)]
struct Storey {
    nr: i8,
    lattice: Lattice,
    /// The number of its first cell among the cells of the building.
    first: usize,
}

/// The distances of all cells of a building to one of them.
#[derive(Clone, Debug)]
pub(super) struct Field {
    to: Node,
    far: Vec<u16>,
    /// When it was last asked for, by the count of the askings.
    used: u64,
}

/// The free cells of every level of one building, and the ways between them.
#[derive(Clone, Debug)]
pub struct Floors {
    storeys: Vec<Storey>,
    cells: usize,
    /// Sorted by the cell they lead to.
    fields: Vec<Field>,
    /// How often a field was asked for.
    asked: u64,
}

impl Floors {
    /// The floors of a building, for a tile of `tile_cm` centimetres.
    pub fn new(b: &Building, tile_cm: i32) -> Floors {
        let mut cells = 0;
        let storeys = b
            .levels
            .iter()
            .map(|l| {
                let first = cells;
                cells += (l.cells.width() * l.cells.height()).max(0) as usize;
                Storey { nr: l.nr, lattice: l.lattice(tile_cm), first }
            })
            .collect();
        Floors { storeys, cells, fields: Vec::new(), asked: 0 }
    }

    fn storey(&self, nr: i8) -> Option<&Storey> {
        self.storeys.iter().find(|s| s.nr == nr)
    }

    /// The free cells of a level.
    pub fn lattice(&self, nr: i8) -> Option<&Lattice> {
        self.storey(nr).map(|s| &s.lattice)
    }

    /// Whether a body may stand on a cell.
    pub fn free(&self, at: Node) -> bool {
        self.storey(at.0).is_some_and(|s| s.lattice.free(at.1))
    }

    /// The number of a free cell in a field.
    fn index(&self, at: Node) -> Option<usize> {
        let s = self.storey(at.0).filter(|s| s.lattice.free(at.1))?;
        let r = s.lattice.cells;
        Some(s.first + ((at.1.y - r.y0) * r.width() + (at.1.x - r.x0)) as usize)
    }

    /// The cells one step or one link away, each with its steps: the straight ones first, then the slanted ones,
    /// then the links in the building's order.
    fn beside<'a>(&'a self, b: &'a Building, at: Node, barred: &'a [(i8, Rect)]) -> impl Iterator<Item = (Node, u16)> + 'a {
        let steps = self.storey(at.0).into_iter().flat_map(move |s| s.lattice.around(at.1)).map(move |c| ((at.0, c), 1));
        let links = b.links_of(at.0).filter(move |l| l.0 == at.1).map(|(_, there, steps)| (there, steps.max(1)));
        steps.chain(links).filter(move |&(n, _)| !within(barred, n))
    }

    /// The distances of all cells to `to`. Of more than `KEPT` fields the one asked for longest ago is let go, and
    /// worked out again when it is wanted.
    pub(super) fn field(&mut self, b: &Building, to: Node) -> &Field {
        self.asked += 1;
        let k = match self.fields.binary_search_by_key(&to, |f| f.to) {
            Ok(k) => k,
            Err(mut k) => {
                if self.fields.len() >= KEPT {
                    let oldest = (0..self.fields.len()).min_by_key(|&i| self.fields[i].used).expect("there are fields");
                    self.fields.remove(oldest);
                    k -= usize::from(oldest < k);
                }
                let far = self.flood(b, to, &[]);
                self.fields.insert(k, Field { to, far, used: 0 });
                k
            }
        };
        self.fields[k].used = self.asked;
        &self.fields[k]
    }

    fn flood(&self, b: &Building, to: Node, barred: &[(i8, Rect)]) -> Vec<u16> {
        let mut far = vec![FAR; self.cells];
        let Some(start) = self.index(to).filter(|_| !within(barred, to)) else { return far };
        far[start] = 0;
        // the cells reached at the distance `now`, then at each one after it; a link lands some rings further on
        let mut rings = VecDeque::from([vec![to]]);
        let mut now = 0u16;
        while let Some(ring) = rings.pop_front() {
            for at in ring {
                if self.index(at).is_none_or(|k| far[k] != now) {
                    continue; // reached before by a shorter way
                }
                for (next, steps) in self.beside(b, at, barred) {
                    let Some(k) = self.index(next) else { continue };
                    let there = now.saturating_add(steps);
                    if there < far[k] {
                        far[k] = there;
                        while rings.len() < steps as usize {
                            rings.push_back(Vec::new());
                        }
                        rings[steps as usize - 1].push(next);
                    }
                }
            }
            now += 1;
        }
        far
    }

    /// How many bytes the kept distances take.
    #[cfg(test)]
    pub(super) fn bytes(&self) -> usize {
        self.fields.iter().map(|f| std::mem::size_of::<Field>() + 2 * f.far.len()).sum()
    }

    /// How far a cell is from the cell a field leads to.
    pub(super) fn steps(&self, field: Node, at: Node) -> u16 {
        let known = self.fields.binary_search_by_key(&field, |f| f.to).ok();
        known.and_then(|k| Some(self.fields[k].far[self.index(at)?])).unwrap_or(FAR)
    }

    /// The shortest way from one cell to another without the first: each cell with the steps to it from the one
    /// before. Of ways as short the straight step is taken before the slanted one.
    pub fn way(&mut self, b: &Building, from: Node, to: Node) -> Option<Vec<(Node, u16)>> {
        self.field(b, to);
        self.down(b, from, to, &[], |n| self.steps(to, n))
    }

    /// `way` for somebody who may not go through some doorways. Who stands in one of them may still leave it. The
    /// distances are worked out for this walk alone, so the kept ones never know of a door.
    pub(super) fn way_barred(&mut self, b: &Building, from: Node, to: Node, barred: &[(i8, Rect)]) -> Option<Vec<(Node, u16)>> {
        if barred.is_empty() {
            return self.way(b, from, to);
        }
        let barred: Vec<_> = barred.iter().copied().filter(|&d| !within(&[d], from)).collect();
        let far = self.flood(b, to, &barred);
        self.down(b, from, to, &barred, |n| self.index(n).map_or(FAR, |k| far[k]))
    }

    /// Goes down the distances to `to`, one step or link at a time.
    fn down(&self, b: &Building, from: Node, to: Node, barred: &[(i8, Rect)], far: impl Fn(Node) -> u16) -> Option<Vec<(Node, u16)>> {
        let mut left = far(from);
        if left == FAR {
            return None;
        }
        let (mut at, mut way) = (from, Vec::new());
        while at != to {
            let next = self.beside(b, at, barred).find(|&(n, steps)| left >= steps && far(n) == left - steps)?;
            way.push(next);
            (at, left) = (next.0, left - next.1);
        }
        Some(way)
    }
}

/// Whether a cell lies in one of the doorways.
pub(super) fn within(doorways: &[(i8, Rect)], at: Node) -> bool {
    doorways.iter().any(|d| d.0 == at.0 && d.1.holds(at.1.x, at.1.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use world::Pos;

    fn sample() -> (Building, Floors) {
        let b = Building::sample(PlaceId(0), Pos::new(0, 0));
        let f = Floors::new(&b, 120);
        (b, f)
    }

    #[test]
    fn a_way_goes_through_the_doorway_and_over_the_link() {
        let (b, mut f) = sample();
        let door = (0, b.door);
        let bed = (1, b.level(1).unwrap().stations[0].stand);
        let way = f.way(&b, door, bed).unwrap();
        assert_eq!(way.last().unwrap().0, bed);
        assert_eq!(way.iter().map(|w| w.1).sum::<u16>(), f.steps(bed, door));
        // through the doorway between the rooms, up the stairs, through the arch
        assert!(way.iter().any(|w| w.0 == (0, Cell::new(14, 7))) && way.iter().any(|w| w.0 == (1, Cell::new(14, 7))));
        assert!(way.contains(&((1, Cell::new(21, 3)), 12)));
        assert!(way.iter().all(|w| f.free(w.0)));
        // as long the other way, and none out of a wall
        f.field(&b, door);
        assert_eq!(f.steps(door, bed), f.steps(bed, door));
        assert!(f.way(&b, (0, Cell::new(0, 0)), door).is_none());
        assert_eq!(f.way(&b, door, door), Some(Vec::new()));
    }

    #[test]
    fn only_so_many_fields_are_kept_and_a_way_is_the_same_after() {
        let (b, mut f) = sample();
        let door = (0, b.door);
        let bed = (1, b.level(1).unwrap().stations[0].stand);
        let first = f.way(&b, door, bed);
        let all: Vec<Node> = b.levels.iter().flat_map(|l| l.cells.cells().map(move |c| (l.nr, c))).filter(|&at| f.free(at)).collect();
        assert!(all.len() > KEPT);
        for &to in &all {
            f.field(&b, to);
            assert_eq!(f.steps(to, to), 0);
            assert!(f.fields.len() <= KEPT);
        }
        assert!(f.fields.windows(2).all(|w| w[0].to < w[1].to));
        // the last asked for are the ones kept
        assert_eq!(f.steps(all[all.len() - KEPT], all[all.len() - KEPT]), 0);
        assert_eq!(f.steps(all[0], all[0]), FAR);
        assert_eq!(f.way(&b, door, bed), first);
    }

    #[test]
    fn every_step_of_a_field_leads_one_nearer() {
        let (b, mut f) = sample();
        let to = (-1, b.level(-1).unwrap().stations[0].stand);
        f.field(&b, to);
        for l in &b.levels {
            for y in l.cells.y0..l.cells.y1 {
                for x in l.cells.x0..l.cells.x1 {
                    let at = (l.nr, Cell::new(x, y));
                    let far = f.steps(to, at);
                    if far == FAR {
                        assert!(!f.free(at), "{at:?} is free and cut off");
                    } else if at != to {
                        let best = f.beside(&b, at, &[]).map(|(n, steps)| f.steps(to, n).saturating_add(steps)).min();
                        assert_eq!(best, Some(far), "{at:?}");
                    }
                }
            }
        }
    }
}
