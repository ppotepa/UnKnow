//! The first picture of a street comes without anybody drawing: the game shows the dark until the picture is whole,
//! and asks for it every frame with a budget shorter than a frame.
use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::time::{Duration, Instant};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");

#[test]
fn the_first_picture_of_the_street_is_whole_before_it_is_drawn() {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(1152, 918, 4);
    let at = world.places[0].entry;
    let eye = Spot { floor: Floor::Out, x: at.x * 256 + 128, y: at.y * 256 + 128 };
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let until = Instant::now() + Duration::from_secs(120);
    let mut done = 0.0;
    while done < 1.0 && Instant::now() < until {
        s.watch(eye, &moment);
        done = s.work(12.0);
        std::thread::sleep(Duration::from_millis(4));
    }
    assert!(done >= 1.0, "the picture is whole without a call of draw: {done}");
}

/// Works as the game does, a budget shorter than a frame and no call of `draw`, until the picture is whole.
fn whole(s: &mut Setting, eye: Spot, moment: &Moment) -> f64 {
    let until = Instant::now() + Duration::from_secs(120);
    let mut done = 0.0;
    while done < 1.0 && Instant::now() < until {
        s.watch(eye, moment);
        done = s.work(12.0);
        std::thread::sleep(Duration::from_millis(4));
    }
    done
}

#[test]
fn a_room_left_and_entered_again_is_drawn_again() {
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
    let inside = Spot { floor: Floor::In { place: tavern, level: 0 }, x, y };
    let at = world.places[0].entry;
    let outside = Spot { floor: Floor::Out, x: at.x * 256 + 128, y: at.y * 256 + 128 };
    assert!(whole(&mut s, inside, &moment) >= 1.0, "the room the first time");
    assert!(whole(&mut s, outside, &moment) >= 1.0, "the street");
    assert!(whole(&mut s, inside, &moment) >= 1.0, "the room again, at the same place in the same light");
}
