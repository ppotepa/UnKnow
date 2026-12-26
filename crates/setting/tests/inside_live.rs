//! The picture of a room is the same however often its world is looked up, and a picture of a moment already drawn
//! makes no solid anew. A frame of a room stays while what it is drawn from does.
use scenery::scene::misses;
use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use std::time::{Duration, Instant};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");

/// The pictures of the tavern of the town of seed 1 at three moments, each drawn twice.
fn pictures() -> Vec<Vec<u8>> {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(1152, 918, 4);
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let tavern = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("a tavern").id;
    let b = world.built.iter().find(|b| b.place == tavern).expect("its building");
    let level = b.level(0).expect("a ground floor");
    let lattice = level.lattice(i32::from(world.params.tile_cm));
    let room = level.rooms.iter().max_by_key(|r| r.cells.width() * r.cells.height()).expect("a room");
    let cell = (room.cells.y0..room.cells.y1).flat_map(|y| (room.cells.x0..room.cells.x1).map(move |x| world::built::Cell::new(x, y))).find(|c| lattice.free(*c)).expect("a free cell");
    let (x, y) = cell.middle();
    let eye = Spot { floor: Floor::In { place: tavern, level: 0 }, x, y };
    let until = Instant::now() + Duration::from_secs(120);
    let mut done = 0.0;
    while done < 1.0 && Instant::now() < until {
        s.watch(eye, &moment);
        done = s.work(12.0);
        std::thread::sleep(Duration::from_millis(4));
    }
    assert!(done >= 1.0, "the room is drawn: {done}");
    // a frame is kept while its people and the beat of the flames are the same, and drawn anew when one goes on
    let mut one = Kit::new();
    yard::walker(&mut one);
    let [mx, my, mz] = s.metres(eye);
    let people = |beside: f64| {
        let mut w = Solids::new();
        w.take(&one.mesh, &Take { at: [mx + beside, my, mz], thing: 0, ..Take::default() });
        Arc::new(w)
    };
    let (here, there) = (people(0.0), people(0.5));
    let empty = s.draw(None, 9.0).to_vec();
    let first = s.draw(Some(here.clone()), 9.0).to_vec();
    assert!(first != empty, "nobody is seen in the room");
    assert!(s.draw(Some(here.clone()), 9.01) == first, "the same people on the same beat are another frame");
    assert!(s.draw(Some(there), 9.01) != first, "other people are the frame there was");
    assert!(s.draw(Some(here), 9.02) == first, "the people who were there before are not shown again");
    assert!(s.draw(None, 9.02) == empty, "nobody is left in the frame");
    [0.0, 0.3, 5.0]
        .into_iter()
        .map(|clock| {
            let first = s.draw(None, clock).to_vec();
            let made = misses();
            let again = s.draw(None, clock);
            assert_eq!(misses(), made, "solids made by a second picture at {clock}");
            assert!(first == again, "another picture at {clock}");
            first
        })
        .collect()
}

#[test]
fn inside_live_same() {
    let (one, other) = (pictures(), pictures());
    assert!(one == other, "a fresh setting draws the same pictures");
}
