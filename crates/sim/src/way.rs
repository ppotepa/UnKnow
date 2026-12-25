//! The way of a walk: stretches out of a building, over the tiles of the map and into another building. Out of doors
//! a stretch is a tile, inside it is a cell, a flight of stairs, or the way onto a seat.

use std::collections::VecDeque;

use kernel::{Hash64, PersonId, PlaceId};
use world::built::{units_of_tile, Building, Cell, Rect, CELL, UNIT};
use world::Pos;

use super::doors::DoorId;
use super::floors::{within, Floors, Node};
use super::path::{hash_floor, tile_of};
use super::spots::{Aim, Spot};
use super::{look_toward, Floor, Happening, Sim};

/// A position on a floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Point {
    pub x: i32,
    pub y: i32,
    pub floor: Floor,
}

impl Point {
    pub(super) fn tile(p: Pos) -> Point {
        let (x, y) = units_of_tile(p);
        Point { x, y, floor: Floor::Out }
    }
    pub(super) fn inside(place: PlaceId, (level, cell): Node) -> Point {
        let (x, y) = cell.middle();
        Point { x, y, floor: Floor::In { place, level } }
    }
    pub(super) fn hash_into(self, h: &mut Hash64) {
        h.i32(self.x).i32(self.y);
        hash_floor(h, self.floor);
    }
}

/// One stretch of a way: where it ends and how long it is, in units.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Leg {
    pub to: Point,
    pub long: i32,
}

impl Leg {
    /// The step onto a tile.
    pub(super) fn tile(p: Pos) -> Leg {
        Leg { to: Point::tile(p), long: UNIT }
    }
    /// A straight stretch between two positions; the length is exact when it runs along the
    /// lattice, right within a hundredth part when it runs slantwise, and in between at most a tenth too great.
    fn straight(from: Point, to: Point) -> Leg {
        let (dx, dy) = ((to.x - from.x).abs(), (to.y - from.y).abs());
        Leg { to, long: dx.max(dy) + dx.min(dy) * 27 / 64 }
    }
    /// The seconds it takes who crosses a tile in `step` seconds: a whole number, at least one.
    pub(super) fn seconds(&self, step: u32) -> u32 {
        ((self.long as u32 * step + UNIT as u32 / 2) / UNIT as u32).max(1)
    }
}

/// Somebody under way.
#[derive(Clone, Debug)]
pub(super) struct Walker {
    /// Where the stretch under way began.
    pub from: Point,
    pub path: VecDeque<Leg>,
    /// Seconds into the stretch under way.
    pub progress: u32,
    pub place: PlaceId,
    pub face: Option<Pos>,
}

impl Walker {
    /// The floor of the stretch under way. The level changes half way of a link; into a building and out of it the
    /// floor is the one the position lies on.
    pub(super) fn floor(&self, leg: &Leg, need: u32, inside: impl FnOnce(PlaceId) -> bool) -> Floor {
        match (self.from.floor, leg.to.floor) {
            (a, b) if a == b => a,
            (Floor::Out, b @ Floor::In { place, .. }) => if inside(place) { b } else { Floor::Out },
            (a @ Floor::In { place, .. }, Floor::Out) => if inside(place) { a } else { Floor::Out },
            (a, b) => if self.progress * 2 >= need { b } else { a },
        }
    }
}

/// The free cell a person in a building sets out from: the one they stand in, that of the station they use, or the
/// nearest one.
fn footing(b: &Building, floors: &Floors, level: i8, x: i32, y: i32) -> Option<Cell> {
    let l = b.level(level)?;
    if let Some(s) = l.stations.iter().find(|s| s.rest == (x, y)) {
        return Some(s.stand);
    }
    let here = Cell::of(x, y);
    if floors.free((level, here)) {
        return Some(here);
    }
    floors.lattice(level)?.nearest((x, y), l.cells, |_| true)
}

/// Adds the way between two cells of a building that goes through none of the `barred` doorways.
fn walk_in(legs: &mut Vec<Leg>, b: &Building, floors: &mut Floors, from: Node, to: Node, barred: &[(i8, Rect)]) -> Option<()> {
    let mut at = from;
    for (next, steps) in floors.way_barred(b, from, to, barred)? {
        let there = Point::inside(b.place, next);
        legs.push(if next.0 == at.0 { Leg::straight(Point::inside(b.place, at), there) } else { Leg { to: there, long: steps as i32 * CELL } });
        at = next;
    }
    Some(())
}

/// Adds the last stretch, onto the seat or the bed.
fn settle(legs: &mut Vec<Leg>, s: &Spot) {
    let stand = Point::inside(s.place, (s.level, s.stand));
    let rest = Point { x: s.rest.0, y: s.rest.1, floor: stand.floor };
    if rest != stand {
        legs.push(Leg::straight(stand, rest));
    }
}

impl Sim {
    /// The way from a point to what a walk is for, and the spot at its end when that is in a building.
    pub(super) fn way(&mut self, who: usize, start: Point, place: PlaceId, aim: Aim) -> Option<(Vec<Leg>, Option<Spot>)> {
        let here = match start.floor {
            Floor::In { place, level } => Some((self.building_at(place), level)),
            Floor::Out => None,
        };
        let from = here.and_then(|(k, level)| Some((k, (level, footing(&self.world.built[k], &self.floors[k], level, start.x, start.y)?))));
        let at_home = from.filter(|&(k, _)| self.world.built[k].place == place).map(|(_, node)| node);
        let spot = self.choose(who, at_home, place, aim);
        let mut legs = Vec::new();
        if spot.is_some_and(|s| s.rest == (start.x, start.y) && start.floor == (Floor::In { place, level: s.level })) {
            return Some((legs, spot));
        }

        let mut tile = tile_of(start.x, start.y);
        if let Some((k, node)) = from {
            // a walk that stays in the building minds its inner doors; the way out is open to everybody
            let barred = if spot.is_some_and(|s| s.place == self.world.built[k].place) { self.barred(who, k) } else { Vec::new() };
            let (b, floors) = (&self.world.built[k], &mut self.floors[k]);
            let foot = Point::inside(b.place, node);
            if foot != start {
                legs.push(Leg::straight(start, foot));
            }
            if let Some(s) = spot.filter(|s| s.place == b.place) {
                walk_in(&mut legs, b, floors, node, (s.level, s.stand), &barred)?;
                settle(&mut legs, &s);
                return Some((legs, spot));
            }
            walk_in(&mut legs, b, floors, node, (0, b.door), &[])?;
            legs.push(Leg::straight(Point::inside(b.place, (0, b.door)), Point::tile(b.step)));
            tile = b.step;
        }

        let to = match aim {
            Aim::Tile(p) => p,
            Aim::Do { .. } | Aim::Beside { .. } => self.world.built[self.building_at(place)].step,
        };
        legs.extend(self.pathfinder.find(&self.world.map, tile, to)?.into_iter().map(Leg::tile));
        if let Some(s) = spot {
            let k = self.building_at(place);
            if !self.doors.none_shut() && !self.passes(PersonId(who as u32), DoorId::front(place, Some(&self.world.built[k]))) {
                return None;
            }
            let barred = self.barred(who, k);
            let (b, floors) = (&self.world.built[k], &mut self.floors[k]);
            let door = (0, b.door);
            legs.push(Leg::straight(Point::tile(b.step), Point::inside(b.place, door)));
            walk_in(&mut legs, b, floors, door, (s.level, s.stand), &barred)?;
            settle(&mut legs, &s);
        }
        Some((legs, spot))
    }

    /// Whether the next stretch of a walk into a building goes through a door that was shut to the walker after the
    /// way was planned.
    pub(super) fn shut_out(&self, who: usize, w: &Walker) -> bool {
        let Some(&Leg { to, .. }) = w.path.front() else { return false };
        let Floor::In { place, level } = to.floor else { return false };
        if place != w.place {
            return false;
        }
        let k = self.building_at(place);
        match w.from.floor {
            Floor::Out => !self.passes(PersonId(who as u32), DoorId::front(place, Some(&self.world.built[k]))),
            Floor::In { level: was, .. } => {
                let barred = self.barred(who, k);
                within(&barred, (level, Cell::of(to.x, to.y))) && !within(&barred, (was, Cell::of(w.from.x, w.from.y)))
            }
        }
    }

    /// Sends a person to a place. Who walks already ends the stretch they are on first. Without a way they stay with
    /// what they were doing. The spot at the end is theirs from now on, and the one they had is free.
    pub(super) fn plan(&mut self, i: usize, place: PlaceId, aim: Aim) {
        if self.defer_plan(i, place, aim) {
            return;
        }
        let b = self.bodies[i];
        let front = self.walkers[i].as_ref().map(|w| *w.path.front().expect("a walker always has a next stretch"));
        let start = front.map_or(Point { x: b.x, y: b.y, floor: b.floor }, |leg| leg.to);
        let Some((legs, spot)) = self.way(i, start, place, aim) else { return };
        self.spots[i] = spot;
        if front.is_none() && legs.is_empty() {
            self.arrive(i, place);
            return;
        }
        let stays = self.at_place[i] == Some(place) && spot.is_some_and(|s| start.floor.place() == Some(s.place));
        if !stays {
            if let Some(from) = self.at_place[i].take() {
                self.emit(Happening::Departed { who: PersonId(i as u32), place: from });
            }
        }
        if let Some(w) = &mut self.walkers[i] {
            w.path.truncate(1);
            w.path.extend(legs);
            w.place = place;
            return;
        }
        let first = legs[0].to;
        let b = &mut self.bodies[i];
        b.moving = true;
        b.facing = look_toward(first.x - b.x, first.y - b.y, b.facing);
        self.walkers[i] = Some(Walker { from: start, path: legs.into(), progress: 0, place, face: None });
    }

    pub(super) fn arrive(&mut self, i: usize, place: PlaceId) {
        if self.at_place[i] != Some(place) {
            self.at_place[i] = Some(place);
            self.emit(Happening::Arrived { who: PersonId(i as u32), place });
        }
        self.stand(i, place);
    }

    /// Puts a body where its walk ends: at its spot. Who goes to a place out of doors, or finds no free cell in
    /// a building, stays on the tile they came to.
    pub(super) fn stand(&mut self, i: usize, place: PlaceId) {
        let b = &mut self.bodies[i];
        b.moving = false;
        if let Some(s) = &self.spots[i] {
            (b.x, b.y) = s.rest;
            b.floor = Floor::In { place, level: s.level };
            b.facing = s.facing.unwrap_or(b.facing);
        }
    }
}
