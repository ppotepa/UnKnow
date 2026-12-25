//! A question about the last picture is answered about that picture, also when `work` has laid a piece since: those who
//! moved in it are still found.
use setting::{Floor, Lies, Lying, Moment, Pick, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use std::time::{Duration, Instant};
use world::Pos;

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");

#[test]
fn change_questions_after_work_see_people() {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(640, 480, 4);
    let here = world.places[0].entry;
    let eye = Spot { floor: Floor::Out, x: here.x * 256 + 128, y: here.y * 256 + 128 };
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    assert!(s.wait_until_ready(eye, &moment, 120_000) >= 1.0, "the first picture");
    let (mut kit, mut folk) = (Kit::new(), Solids::new());
    yard::walker(&mut kit);
    folk.take(&kit.mesh, &Take { at: s.metres(eye), thing: 7, ..Take::default() });
    s.draw(Some(Arc::new(folk)), 1.0);
    let person = Pick::Person(7);
    let runs = s.runs(&person);
    let (y, x0, x1) = runs[runs.len() / 2];
    let at = [f64::from(x0 + x1) / 2.0, f64::from(y)];
    assert_eq!(s.pick(at[0], at[1]), Some(person.clone()), "as drawn");
    let (seen, extent) = (s.see(eye, 90), s.extent(&person));

    // a barrel beside them: the piece it stands on is drawn anew and laid by `work`
    let beside = Pos::new(here.x + 2, here.y);
    s.lay(&[Lying { id: 1, kind: world::things::Kind::Barrel, count: 1, lies: Lies::Tile(beside) }]);
    assert!(s.ready() < 1.0, "a piece in view has to be drawn anew");
    let until = Instant::now() + Duration::from_secs(120);
    while s.ready() < 1.0 && Instant::now() < until {
        s.watch(eye, &moment);
        s.work(12.0);
        std::thread::sleep(Duration::from_millis(4));
    }
    assert!(s.ready() >= 1.0, "the piece has not come");

    assert_eq!(s.pick(at[0], at[1]), Some(person.clone()), "after the piece was laid");
    assert_eq!(s.runs(&person), runs);
    assert_eq!((s.see(eye, 90), s.extent(&person)), (seen, extent));
}
