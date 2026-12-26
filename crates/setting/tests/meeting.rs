//! A talk face to face (`Setting::meet`): the picture is what the watcher's own eyes see, on the street as in a room,
//! and the street from above comes back when the talk is over.
use setting::{Eye, Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};
use std::sync::Arc;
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

/// A street at noon with the watcher two tiles before a door and another a tile nearer to it, and the watcher's eyes
/// on the other's head.
fn two_on_the_street() -> (Setting, Spot, Spot, Moment, Eye) {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(576, 459, 4);
    let door = world.places.iter().find(|p| p.indoor).expect("a house").entry;
    let unit = world::built::UNIT;
    let at = Spot { floor: Floor::Out, x: door.x * unit + unit / 2, y: (door.y + 2) * unit + unit / 2 };
    let other = Spot { y: at.y - unit, ..at };
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let head = s.metres(other);
    let (from, to) = (s.metres(at), [head[0], head[1] + 1.4, head[2]]);
    let eye = Eye { from: [from[0], from[1] + 1.58, from[2]], at: to, fov: 40.0, beside: 0.1 };
    (s, at, other, moment, eye)
}

#[test]
fn a_talk_on_the_street_is_seen_through_the_own_eyes() {
    let (mut s, at, other, moment, eye) = two_on_the_street();
    assert!(until(&mut s, at, &moment, None, |_| true), "the street from above");
    assert!(!s.through_eyes(), "nobody is met yet");
    let above = s.draw_words(None, 0.0).to_vec();
    // the picture of the talk is not whole until the one through the eyes is there, so who waits for it gets that one
    s.meet(Some(eye));
    s.watch(at, &moment);
    assert!(s.work(0.0) < 1.0 && !s.through_eyes(), "the street from above is shown until the eyes' picture is made");
    assert!(until(&mut s, at, &moment, Some(eye), |_| true), "the picture of the talk is whole");
    assert!(s.through_eyes(), "a whole picture of a talk is the one through the eyes");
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

/// The people of a talk: the watcher in dark clothes and the other in a colour no wall and no ground of the town has;
/// and the other alone, as the watcher's own eyes see the street.
fn people(s: &Setting, at: Spot, other: Spot) -> [Arc<solid::World>; 2] {
    let body = |folk: &mut solid::World, colour: &str, at: Spot, thing: i32| {
        let mut k = solid::Kit::new();
        let cloth = k.mat(colour, solid::Stuff::Cloth, None);
        k.block("body", cloth, [0.0, 0.9, 0.0], [0.5, 1.8, 0.3], Default::default());
        folk.take(&k.mesh, &solid::Take { at: s.metres(at), thing, ..solid::Take::default() });
    };
    let (mut both, mut alone) = (solid::World::new(), solid::World::new());
    body(&mut both, "#202020", at, 1);
    body(&mut both, "#d020d0", other, 2);
    body(&mut alone, "#d020d0", other, 2);
    [Arc::new(both), Arc::new(alone)]
}
/// How many points of a picture have the colour of the other's clothes, in light or in shade.
fn of_the_other(words: &[u32]) -> usize {
    words.iter().filter(|w| matches!(w.to_be_bytes().map(u32::from), [_, r, g, b] if r >= 30 && b >= 30 && 2 * g < r.min(b))).count()
}
/// So many points of the picture of the tests are a twentieth of it.
const SOME: usize = 576 * 459 / 20;

#[test]
fn who_is_met_on_the_street_keeps_the_colour_of_their_clothes() {
    let (mut s, at, other, moment, eye) = two_on_the_street();
    let [both, alone] = people(&s, at, other);
    assert!(until(&mut s, at, &moment, None, |_| true), "the street from above");
    // the street knows who is on it from its last picture
    s.draw_words(Some(both), 0.0);
    assert!(until(&mut s, at, &moment, Some(eye), Setting::through_eyes), "the picture through the eyes comes");
    let without = of_the_other(s.draw_words(None, 0.0));
    let with = of_the_other(s.draw_words(Some(alone), 0.0));
    assert!(with > without + SOME, "{with} points have the colour of the other's clothes, {without} without them");
}

#[test]
fn a_talk_that_began_before_any_picture_gets_the_colours_of_who_is_met_with_the_first_one() {
    let (mut s, at, other, moment, eye) = two_on_the_street();
    let [_, alone] = people(&s, at, other);
    // a run by turns draws nothing between two questions: the talk is on before the street has shown anybody
    assert!(until(&mut s, at, &moment, Some(eye), Setting::through_eyes), "the picture through the eyes comes");
    let first = of_the_other(s.draw_words(Some(alone.clone()), 0.0));
    assert!(first < SOME, "the palette was made before the other was known: {first}");
    // the picture is made again, and the one before it is shown until then
    let end = Instant::now() + Duration::from_secs(120);
    let mut now = first;
    while now < 2 * SOME && Instant::now() < end {
        s.meet(Some(eye));
        s.watch(at, &moment);
        s.work(12.0);
        assert!(s.through_eyes(), "the eyes stay while the picture is made again");
        now = of_the_other(s.draw_words(Some(alone.clone()), 0.0));
        std::thread::sleep(Duration::from_millis(4));
    }
    assert!(now >= 2 * SOME, "{now} points have the colour of the other's clothes, {first} at first");
}
