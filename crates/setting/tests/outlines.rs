//! The points of a thing, for its outline, are asked of its own box of the screen only: they must be every point of the
//! picture that shows it, as asking point by point finds them.
use setting::{Floor, Moment, Pick, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use std::time::Instant;
use world::{Params, PlaceKind, Pos, Tile, World};

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [1152, 918];

fn setting(world: &World) -> Setting {
    let mut s = Setting::new(world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(SIZE[0], SIZE[1], 4);
    s
}
fn noon() -> Moment {
    Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 }
}
/// Draws the picture to its end with people at some spots, numbered from 7 on.
fn drawn(s: &mut Setting, eye: Spot, people: &[Spot]) {
    let done = s.wait_until_ready(eye, &noon(), 120_000);
    assert!(done >= 1.0, "the picture was not whole within 120 s: {done} of it was");
    let (mut k, mut w) = (Kit::new(), Solids::new());
    yard::walker(&mut k);
    for (n, at) in people.iter().enumerate() {
        w.take(&k.mesh, &Take { at: s.metres(*at), thing: 7 + n as i32, ..Take::default() });
    }
    s.draw(Some(Arc::new(w)), 1.0);
}
/// The points of the screen that pass, as runs, found by asking every one.
fn asked(of: impl Fn(f64, f64) -> bool) -> Vec<(u32, u32, u32)> {
    let mut out: Vec<(u32, u32, u32)> = Vec::new();
    for y in 0..SIZE[1] {
        for x in 0..SIZE[0] {
            if of(x as f64 + 0.5, y as f64 + 0.5) {
                match out.last_mut() {
                    Some(r) if r.0 == y as u32 && r.2 + 1 == x as u32 => r.2 = x as u32,
                    _ => out.push((y as u32, x as u32, x as u32)),
                }
            }
        }
    }
    out
}
/// The runs of a thing are those that asking every point finds; how many points it has.
fn same(s: &Setting, picks: &[Pick]) -> usize {
    let t = Instant::now();
    let runs = s.runs_of(picks);
    let took = t.elapsed();
    let all = asked(|x, y| s.pick(x, y).is_some_and(|p| picks.contains(&p)));
    println!("{picks:?}: {} runs in {took:?}", runs.len());
    assert_eq!(runs, all, "{picks:?}");
    runs.iter().map(|r| (r.2 + 1 - r.1) as usize).sum()
}
fn beside(at: Spot, dx: i32, dy: i32) -> Spot {
    Spot { floor: at.floor, x: at.x + dx, y: at.y + dy }
}

#[test]
fn the_outline_of_a_thing_of_the_street_is_all_of_it() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
    let step = world.built.iter().find(|b| b.place == tavern).expect("a building").step;
    let eye = Spot { floor: Floor::Out, x: step.x * 256 + 128, y: step.y * 256 + 128 };
    // one in the middle, one behind them, one at the side of the picture and one far out of it
    drawn(&mut s, eye, &[eye, beside(eye, 40, -200), beside(eye, 256 * 6, 0), beside(eye, 256 * 40, 0)]);
    assert!(same(&s, &[Pick::Person(7)]) > 0);
    same(&s, &[Pick::Person(8)]);
    same(&s, &[Pick::Person(9)]);
    assert_eq!(same(&s, &[Pick::Person(10)]), 0);
    assert!(same(&s, &[Pick::Person(7), Pick::Person(9)]) > 0);
    let found = |want: &dyn Fn(&Pick) -> bool| (0..SIZE[1]).step_by(4).flat_map(|y| (0..SIZE[0]).step_by(4).map(move |x| (x, y))).filter_map(|(x, y)| s.pick(x as f64, y as f64)).find(|p| want(p));
    let door = found(&|p| matches!(p, Pick::Door { .. })).expect("a door in the picture");
    assert!(same(&s, &[door]) > 0);
    // a tree: what shows it away from its own tile's ground is in its runs
    let tree = found(&|p| matches!(p, Pick::Tile(t) if world.map.get(*t) == Tile::Tree));
    if let Some(Pick::Tile(t)) = tree {
        let runs = s.runs(&Pick::Tile(t));
        let inside = |r: &(u32, u32, u32), x: f64, y: f64| r.0 == y as u32 && (r.1..=r.2).contains(&(x as u32));
        let away = asked(|x, y| s.pick(x, y) == Some(Pick::Tile(t)) && s.floor_at(x, y).is_some_and(|(at, _)| Pos::new(at.x.div_euclid(256), at.y.div_euclid(256)) != t));
        for r in &away {
            for x in r.1..=r.2 {
                assert!(runs.iter().any(|k| inside(k, f64::from(x), f64::from(r.0))), "point {x} {} of the tree at {t:?} is not in its runs", r.0);
            }
        }
    }
}

#[test]
fn the_outline_of_a_person_in_a_room_is_all_of_them() {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let mut s = setting(&world);
    let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("a tavern").id;
    let level = world.built.iter().find(|b| b.place == tavern).and_then(|b| b.level(0)).expect("a ground floor");
    let room = level.rooms.iter().max_by_key(|r| r.cells.width() * r.cells.height()).expect("a room");
    let (x, y) = world::built::Cell::new((room.cells.x0 + room.cells.x1) / 2, (room.cells.y0 + room.cells.y1) / 2).middle();
    let eye = Spot { floor: Floor::In { place: tavern, level: 0 }, x, y };
    drawn(&mut s, eye, &[eye, beside(eye, 150, -90)]);
    assert!(same(&s, &[Pick::Person(7)]) > 0);
    same(&s, &[Pick::Person(8)]);
    assert_eq!(same(&s, &[Pick::Person(9)]), 0);
}
