//! A talk face to face (`Setting::meet`): the picture is what the watcher's own eyes see, on the street as in a room,
//! and the street from above comes back when the talk is over.
use setting::{Eye, Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::time::{Duration, Instant};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");

/// Works as the game does until `done` says so; false when two minutes were not enough.
fn until(s: &mut Setting, at: Spot, moment: &Moment, eye: Option<Eye>, done: impl Fn(&Setting) -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(120);
    loop {
        s.meet(eye);
        s.watch(at, moment);
        let whole = s.work(12.0) >= 1.0;
        if whole && done(s) {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

#[test]
fn a_talk_on_the_street_is_seen_through_the_own_eyes() {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(576, 459, 4);
    let door = world.places.iter().find(|p| p.indoor).expect("a house").entry;
    let unit = world::built::UNIT;
    let at = Spot { floor: Floor::Out, x: door.x * unit + unit / 2, y: (door.y + 2) * unit + unit / 2 };
    let other = Spot { y: at.y - unit, ..at };
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    assert!(until(&mut s, at, &moment, None, |_| true), "the street from above");
    assert!(!s.through_eyes(), "nobody is met yet");
    let above = s.draw_words(None, 0.0).to_vec();
    let head = s.metres(other);
    let (from, to) = (s.metres(at), [head[0], head[1] + 1.4, head[2]]);
    let eye = Eye { from: [from[0], from[1] + 1.58, from[2]], at: to, fov: 40.0, beside: 0.1 };
    assert!(until(&mut s, at, &moment, Some(eye), Setting::through_eyes), "the picture through the eyes comes");
    let met = s.draw_words(None, 0.0).to_vec();
    assert_eq!(met.len(), above.len());
    let other_points = met.iter().zip(&above).filter(|(a, b)| a != b).count();
    assert!(other_points * 2 > met.len(), "it is another picture than the one from above: {other_points} of {} points differ", met.len());
    // the middle of the picture is where the eyes look
    let seen = s.see(other, 140).expect("the place looked at is in the picture");
    assert!((seen[0] - 288.0).abs() < 120.0 && (seen[1] - 230.0).abs() < 60.0, "{seen:?}");
    // the talk is over: the street from above again, as it was
    assert!(until(&mut s, at, &moment, None, |s| !s.through_eyes()), "the eyes are given up");
    assert_eq!(s.draw_words(None, 0.0), &above[..], "the picture from above is the one before the talk");
}
