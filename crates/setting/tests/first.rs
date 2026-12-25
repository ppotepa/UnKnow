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
