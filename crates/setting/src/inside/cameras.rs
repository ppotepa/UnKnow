//! The set cameras of a level: every room of the plan is cut into zones, and each zone has an eye in its room that sees
//! who walks there. The mock-up's rules for the one room of a storey, for a rectangle of the plan.

use super::level::Level;
use crate::plan::{Span, Town};
use scenery::plan::PlanRoom;
use scenery::rooms::{covered, eye_of, net_of, Block, Eye};
use solid::math::{RAD, V3};
use solid::Camera;
use world::built::{Cell, Rect, RoomUse};

/// An eye keeps so far from walls, from things and from the ceiling, in metres.
const OFF: f64 = 0.3;
const CLEAR: f64 = 0.16;
const UNDER: f64 = 0.42;
/// So many of the best places are looked at closely.
const CLOSELY: usize = 40;
/// What a place counts against an eye when whoever stands there is out of its picture.
const LOST: f64 = 4.0;

/// A set camera and the part of a room it belongs to.
#[derive(Clone, Debug)]
pub(crate) struct Shot {
    /// The room on its level.
    pub room: usize,
    /// The zone, in cells.
    pub zone: Rect,
    pub camera: Camera,
}

/// The parts a room is cut into: one for a small one, up to four for a large one. They tile it.
pub(crate) fn zones(room: Rect, cell: f64) -> Vec<Rect> {
    let (w, h) = (room.width(), room.height());
    let area = f64::from(w * h) * cell * cell;
    let count = if area < 9.0 {
        1
    } else if area < 16.0 {
        2
    } else if area < 24.0 {
        3
    } else {
        4
    };
    let aspect = f64::from(w.max(h)) / f64::from(w.min(h));
    let (across, down) = match (count, w >= h) {
        (4, _) if aspect < 1.7 => (2, 2),
        (n, true) => (n, 1),
        (n, false) => (1, n),
    };
    let cut = |from: i32, long: i32, n: i32, of: i32| from + (long * n + of / 2) / of;
    let mut out = Vec::new();
    for j in 0..down {
        for i in 0..across {
            out.push(Rect::new(cut(room.x0, w, i, across), cut(room.y0, h, j, down), cut(room.x0, w, i + 1, across), cut(room.y0, h, j + 1, down)));
        }
    }
    out
}

/// The shot whose zone a cell is in; for one in a doorway the nearest, where `now` wins if it is as near.
pub(crate) fn shot_at(shots: &[Shot], c: Cell, now: Option<usize>) -> Option<usize> {
    let far = |r: &Rect| {
        let (dx, dy) = ((r.x0 - c.x).max(c.x - r.x1 + 1).max(0), (r.y0 - c.y).max(c.y - r.y1 + 1).max(0));
        dx * dx + dy * dy
    };
    let least = shots.iter().map(|s| far(&s.zone)).min()?;
    // a doorway has a room on both sides: who comes through keeps the camera until they stand in the next room
    let on = |n: &usize| shots.get(*n).is_some_and(|s| far(&s.zone) <= if least == 0 { 0 } else { 4 });
    now.filter(on).or_else(|| shots.iter().position(|s| far(&s.zone) == least))
}

/// The cameras of all rooms of a level.
pub(crate) fn shots(town: &Town, level: &Level) -> Vec<Shot> {
    let Some(plan) = town.level(level.place, level.nr) else { return Vec::new() };
    let lattice = plan.lattice(town.tile_cm);
    let blocks = level.blocks(town, plan);
    let solid: Vec<Block> = blocks.iter().filter(|b| !b.on_wall).copied().collect();
    let swings = level.swings(town, plan);
    let (floor, high) = (level.house.floor(level.nr), level.house.high(level.nr));
    let cell = f64::from(world::built::CELL) * town.m();
    let mut out = Vec::new();
    for (n, room) in plan.rooms.iter().enumerate() {
        let within = town.span(room.cells.in_units());
        let own = |r: &Rect| -> Vec<[f64; 2]> {
            let cells = (r.y0..r.y1).flat_map(|y| (r.x0..r.x1).map(move |x| Cell::new(x, y)));
            cells.filter(|c| lattice.free(*c)).map(|c| town.span(Rect::new(c.x, c.y, c.x + 1, c.y + 1).in_units()).mid()).collect()
        };
        let search = Search {
            room: PlanRoom { storey: 0, y: 0.0, h: high, x0: within.x0, x1: within.x1, z0: within.z0, z1: within.z1, r#use: String::new() },
            within,
            blocks: &blocks,
            solid: &solid,
            swings: &swings,
            bright: level.bright(town, plan, n),
            store: room.purpose == RoomUse::Store,
        };
        let mut taken: Vec<V3> = Vec::new();
        for zone in zones(room.cells, cell) {
            let mut places = own(&zone);
            if places.is_empty() {
                places.push(town.span(zone.in_units()).mid());
            }
            let eye = search.best(&places, &taken);
            taken.push(eye.0.e);
            let (e, d) = eye;
            let at: V3 = std::array::from_fn(|a| e.e[a] + e.f[a] * d + if a == 1 { floor } else { 0.0 });
            let camera = Camera { at, eye: Some([e.e[0], e.e[1] + floor, e.e[2]]), fov: e.fov, roll: e.roll, ..Camera::default() };
            out.push(Shot { room: n, zone, camera });
        }
    }
    out
}

/// What an eye for a zone of a room is looked for with; heights over the floor.
struct Search<'a> {
    room: PlanRoom,
    within: Span,
    /// What an eye keeps away from, and what of it covers who walks.
    blocks: &'a [Block],
    solid: &'a [Block],
    swings: &'a [Span],
    bright: Vec<(V3, f64)>,
    store: bool,
}
impl Search<'_> {
    /// Whether an eye can be here: in no thing and in no leaf's way.
    fn open(&self, [x, y, z]: V3, clear: f64) -> bool {
        let thing = self.blocks.iter().any(|b| x > b.x0 - clear && x < b.x1 + clear && z > b.z0 - clear && z < b.z1 + clear && y > b.y0 - clear && y < b.y1 + clear);
        !thing && !self.swings.iter().any(|s| s.within(-0.05).holds(x, z))
    }
    /// The places for an eye: along the walls, at the heights of an eye and over the heads.
    fn eyes(&self) -> Vec<V3> {
        let s = self.within;
        let off = OFF.min(s.wide() / 2.5).min(s.deep() / 2.5);
        let r = s.within(off);
        let steps = |long: f64| (long / 0.4).ceil().max(1.0) as usize;
        let (nx, nz) = (steps(r.wide()), steps(r.deep()));
        let mut foot = Vec::new();
        for i in 0..=nx {
            let x = r.x0 + r.wide() * i as f64 / nx as f64;
            foot.extend([[x, r.z0], [x, r.z1]]);
        }
        for i in 1..nz {
            let z = r.z0 + r.deep() * i as f64 / nz as f64;
            foot.extend([[r.x0, z], [r.x1, z]]);
        }
        let top = self.room.h - UNDER;
        let at = |clear: f64| -> Vec<V3> { foot.iter().flat_map(|q| [1.62, 1.95, top].map(|y| [q[0], y.min(top), q[1]])).filter(|p| self.open(*p, clear)).collect() };
        // a room full of things leaves only the places over them
        let mut out = at(CLEAR);
        if out.is_empty() {
            out = at(0.02);
        }
        if out.is_empty() {
            out.push([s.mid()[0], top, s.mid()[1]]);
        }
        out
    }
    /// The share of the picture a wall right beside the eye takes, a nearer one counting more.
    fn walls_near(&self, eye: &Eye) -> f64 {
        let (r, n) = (&self.within, 16);
        let mut near = 0.0;
        for i in 0..n * n {
            let a = (f64::from(i % n) + 0.5) / f64::from(n) * 2.0 - 1.0;
            let b = (f64::from(i / n) + 0.5) / f64::from(n) * 2.0 - 1.0;
            let d: V3 = std::array::from_fn(|q| eye.f[q] + (eye.r[q] * a * 1.6 + eye.u[q] * b) * eye.k);
            let to = |o: f64, d: f64, lo: f64, hi: f64| if d > 0.0 { (hi - o) / d } else { (lo - o) / d };
            let wall = to(eye.e[0], d[0], r.x0, r.x1).min(to(eye.e[2], d[2], r.z0, r.z1));
            let flat = to(eye.e[1], d[1], 0.0, self.room.h);
            // the nearer the more: from the middle of a passage both walls are farther than one is from its side
            near += if wall < flat { (1.0 - wall / 1.5).max(0.0) } else { 0.0 };
        }
        near / f64::from(n * n)
    }
    /// The best eye for who walks at `places`, and how far away their middle is. Another camera at a place in `taken`
    /// is worth less: two zones of a room are not seen the same way.
    fn best(&self, places: &[[f64; 2]], taken: &[V3]) -> (Eye, f64) {
        let n = places.len() as f64;
        let mid = [places.iter().map(|p| p[0]).sum::<f64>() / n, places.iter().map(|p| p[1]).sum::<f64>() / n];
        // enough of the places, evenly
        let step = places.len().div_ceil(24);
        let some: Vec<[f64; 2]> = places.iter().copied().step_by(step).collect();
        let mut all: Vec<(f64, Eye, bool)> = Vec::new();
        for e in self.eyes() {
            let shut: Vec<bool> = some.iter().map(|p| covered(e, *p, self.solid)).collect();
            let (dx, dz) = (mid[0] - e[0], mid[1] - e[2]);
            let far = dx.hypot(dz);
            let yaw = if far < 0.05 { (self.within.mid()[0] - e[0]).atan2(self.within.mid()[1] - e[2]) } else { dx.atan2(dz) };
            let down = (e[1] - 0.95).atan2(far.max(1.2));
            // a lantern right before the eye fills the picture
            let lamp: f64 = self.blocks.iter().filter(|b| b.on_wall).map(|b| (1.5 - (b.x - e[0]).hypot(b.z - e[2])).max(0.0) * 2.0).sum();
            let twice = taken.iter().any(|t| (t[0] - e[0]).hypot(t[2] - e[2]) < 0.8);
            for turn in [-14.0, 0.0, 14.0] {
                for pitch in [down - 0.1, down + 0.06] {
                    for fov in [48.0, 58.0, 68.0, 78.0, 90.0] {
                        let eye = eye_of(e, yaw + turn * RAD, pitch, fov, 0.0);
                        let mut seen = 0.0;
                        let mut large = 0.0_f64;
                        let lost = lost(&eye, places);
                        for (p, shut) in some.iter().zip(&shut) {
                            // head and hips count when the feet are cut off
                            let whole = eye.whole(*p);
                            let framed = whole || framed(&eye, *p);
                            if *shut {
                                continue;
                            }
                            seen += if whole { 1.0 } else if framed { 0.6 } else { 0.0 };
                            large = large.max(eye.tall(*p).min(2.0));
                        }
                        let seen = seen / some.len() as f64;
                        let bright: f64 = self.bright.iter().filter(|(b, _)| eye.see(*b).is_some_and(|q| q[0].abs() < 1.4 && q[1].abs() < 0.9)).map(|(_, w)| w).sum();
                        let worth = seen * 10.0 - lost + (bright.min(3.0)) * 0.7 - (fov - 58.0_f64).max(0.0) * 0.035 - if far < 1.5 { (1.5 - far) * 2.0 } else { 0.0 } - if twice { 1.0 } else { 0.0 } - (large - 1.0).max(0.0) - lamp;
                        all.push((worth, eye, lost == 0.0));
                    }
                }
            }
        }
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        // the closer look counts what fills the picture; one place of an eye does not take all the turns
        let mut from: Vec<(V3, usize)> = Vec::new();
        // an eye that has every place in its picture goes before one that has not, whatever else they are worth
        let mut best: Option<(bool, f64, Eye)> = None;
        let mut looked = 0;
        for (worth, eye, whole) in all {
            match from.iter_mut().find(|(e, _)| *e == eye.e) {
                Some((_, n)) if *n >= 3 => continue,
                Some((_, n)) => *n += 1,
                None => from.push((eye.e, 1)),
            }
            let net = net_of(&eye, self.solid, &self.room);
            let spare = if self.store { 0.5 } else { 1.0 };
            let worth = worth - net.close * 12.0 - net.front * 5.0 - (net.floor - 0.4).max(0.0) * 6.0 * spare - (net.ceil - 0.12).max(0.0) * 8.0 - (self.walls_near(&eye) - 0.03).max(0.0) * 30.0;
            if best.is_none_or(|b| (whole, worth) > (b.0, b.1)) {
                best = Some((whole, worth, eye));
            }
            looked += 1;
            if looked >= CLOSELY {
                break;
            }
        }
        let eye = best.map_or_else(|| eye_of([mid[0], 1.6, mid[1]], 0.0, 0.3, 70.0, 0.0), |b| b.2);
        (eye, (mid[0] - eye.e[0]).hypot(mid[1] - eye.e[2]).max(0.8))
    }
}

/// Whether the head and the hips of whoever stands at a place are in the picture of an eye.
fn framed(eye: &Eye, p: [f64; 2]) -> bool {
    [1.68, 0.95].iter().all(|y| eye.see([p[0], *y, p[1]]).is_some_and(|q| q[0].abs() < 1.2 && q[1].abs() < 0.95))
}

/// What the places out of the picture count against an eye.
fn lost(eye: &Eye, places: &[[f64; 2]]) -> f64 {
    places.iter().filter(|p| !framed(eye, **p)).count() as f64 * LOST
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zones_tile_a_room_and_a_doorway_keeps_the_camera() {
        for (w, h, n) in [(8, 9, 1), (12, 12, 2), (20, 12, 3), (20, 20, 4), (9, 40, 4)] {
            let room = Rect::new(3, 5, 3 + w, 5 + h);
            let zones = zones(room, 0.3);
            assert_eq!(zones.len(), n, "{w} by {h}");
            for y in room.y0..room.y1 {
                for x in room.x0..room.x1 {
                    assert_eq!(zones.iter().filter(|z| z.holds(x, y)).count(), 1);
                }
            }
        }
        let shot = |room, zone| Shot { room, zone, camera: Camera::default() };
        let shots = [shot(0, Rect::new(1, 1, 5, 5)), shot(1, Rect::new(6, 1, 9, 5))];
        assert_eq!(shot_at(&shots, Cell::new(2, 2), Some(1)), Some(0));
        assert_eq!(shot_at(&shots, Cell::new(5, 2), Some(1)), Some(1));
        assert_eq!(shot_at(&shots, Cell::new(5, 2), None), Some(0));
    }

    /// The frame of a camera cuts nobody off who stands in its zone.
    #[test]
    fn a_camera_has_all_of_its_zone_in_the_picture() {
        let world = genesis::generate(&world::Params { seed: 1, ..world::Params::default() });
        let town = Town::of(&world);
        let (mut all, mut cut) = (0, 0);
        for b in &town.built {
            let house = std::sync::Arc::new(crate::plan::house_of(&town, b.place).expect("a house"));
            for plan in &b.levels {
                let Some(level) = Level::new(&town, house.clone(), plan.nr, &[]) else { continue };
                let lattice = plan.lattice(town.tile_cm);
                for (n, shot) in shots(&town, &level).iter().enumerate() {
                    let lens = solid::Lens::of(&shot.camera, 1152.0, 918.0, 1.0);
                    let z = shot.zone;
                    let free: Vec<Cell> = (z.y0..z.y1).flat_map(|y| (z.x0..z.x1).map(move |x| Cell::new(x, y))).filter(|c| lattice.free(*c)).collect();
                    let framed = |c: &&Cell| {
                        let [x, z] = town.span(Rect::new(c.x, c.y, c.x + 1, c.y + 1).in_units()).mid();
                        [0.95, 1.6].iter().all(|y| lens.see([x, level.house.floor(level.nr) + y, z]).is_some_and(|q| q[0] > 0.0 && q[0] < 1152.0 && q[1] > 0.0 && q[1] < 918.0))
                    };
                    let lost = free.len() - free.iter().filter(framed).count();
                    (all, cut) = (all + free.len(), cut + lost);
                    if lost > 0 {
                        println!("{:?} {} camera {n}, a {:?} of {} by {} cells: {lost} of {} places out of the picture", b.place, plan.nr, plan.rooms[shot.room].purpose, z.width(), z.height(), free.len());
                    }
                }
            }
        }
        println!("{cut} of {all} places out of the picture of their camera");
        assert!(cut == 0, "{cut} of {all}");
    }
}
