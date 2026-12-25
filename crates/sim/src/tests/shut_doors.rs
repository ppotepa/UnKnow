//! Tests of shut doors and who passes them (decision 474).

use super::*;
use crate::doors::DoorId;
use crate::spots::Aim;

const AT_HOME: Aim = Aim::Do { activity: Activity::Home, salt: 0 };

fn town() -> Sim {
    Sim::new(genesis::generate(&Params { seed: 2, size: 44, people: 30, ..Params::default() }))
}

/// The first place of a kind, and somebody who neither lives nor works there.
fn place_and_stranger(sim: &Sim, kind: PlaceKind) -> (PlaceId, usize) {
    let place = sim.world().places.iter().find(|p| p.kind == kind).unwrap().id;
    let stranger = sim.world().people.iter().position(|p| p.home != place && p.work != place).unwrap();
    (place, stranger)
}

fn shut(sim: &mut Sim, place: PlaceId) {
    let id = DoorId::front(place, sim.world().building(place));
    sim.doors.set(id, true);
}

/// The tile before the door of a place.
fn before(sim: &Sim, place: PlaceId) -> Point {
    Point::tile(sim.world().building(place).unwrap().step)
}

#[test]
fn with_no_door_shut_no_walk_asks_about_doors() {
    let mut plain = town();
    let mut opened = plain.clone();
    let (home, _) = place_and_stranger(&opened, PlaceKind::Home);
    shut(&mut opened, home);
    opened.doors.set(DoorId::front(home, opened.world().building(home)), false);
    for _ in 0..144 {
        plain.advance(600);
        opened.advance(600);
        for who in 0..3 {
            assert_eq!(plain.route(PersonId(who)), opened.route(PersonId(who)));
        }
    }
    assert_eq!(plain.hash(), opened.hash());
    assert_eq!((plain.asked_doors.get(), opened.asked_doors.get()), (0, 0));
}

#[test]
fn a_shut_home_door_passes_its_resident_and_stops_a_stranger() {
    let mut sim = town();
    let (home, stranger) = place_and_stranger(&sim, PlaceKind::Home);
    let resident = sim.world().people.iter().position(|p| p.home == home).unwrap();
    let start = before(&sim, home);
    assert!(sim.way(stranger, start, home, AT_HOME).is_some(), "the door is open");
    let bare = sim.hash();
    shut(&mut sim, home);
    assert_ne!(bare, sim.hash(), "a shut door is state");
    assert!(sim.way(resident, start, home, AT_HOME).is_some());
    assert!(sim.way(stranger, start, home, AT_HOME).is_none());
    assert!(sim.asked_doors.get() > 0);
}

#[test]
fn a_shut_tavern_door_is_passed_while_the_tavern_is_open() {
    let mut sim = town();
    let (tavern, stranger) = place_and_stranger(&sim, PlaceKind::Tavern);
    shut(&mut sim, tavern);
    let start = before(&sim, tavern);
    let day = sim.now().day();
    sim.now = GameTime(day * GameTime::DAY + 12 * GameTime::HOUR);
    assert!(sim.way(stranger, start, tavern, AT_HOME).is_some(), "open at noon");
    sim.now = GameTime(day * GameTime::DAY + 3 * GameTime::HOUR);
    assert!(sim.way(stranger, start, tavern, AT_HOME).is_none(), "shut at night");
}

#[test]
fn who_is_inside_leaves_through_a_shut_door() {
    let mut sim = town();
    let (home, stranger) = place_and_stranger(&sim, PlaceKind::Home);
    let (square, _) = place_and_stranger(&sim, PlaceKind::Square);
    let door = sim.world().building(home).unwrap().door;
    let start = Point::inside(home, (0, door));
    let to = sim.world().place(square).entry;
    shut(&mut sim, home);
    assert!(sim.way(stranger, start, square, Aim::Tile(to)).is_some());
}

#[test]
fn a_door_shut_on_the_way_there_stops_a_stranger_before_it() {
    let mut sim = town();
    let (home, stranger) = place_and_stranger(&sim, PlaceKind::Home);
    let (square, _) = place_and_stranger(&sim, PlaceKind::Square);
    sim.queue.clear();
    sim.walkers.fill(None);
    let (x, y) = center(sim.world().place(square).entry);
    (sim.bodies[stranger].x, sim.bodies[stranger].y, sim.bodies[stranger].floor) = (x, y, Floor::Out);
    sim.spots[stranger] = None;
    sim.plan(stranger, home, AT_HOME);
    assert!(sim.walkers[stranger].is_some());
    shut(&mut sim, home);
    sim.advance(3 * 3600);
    assert!(sim.walkers[stranger].is_none());
    assert_eq!(sim.bodies()[stranger].floor, Floor::Out);
}
