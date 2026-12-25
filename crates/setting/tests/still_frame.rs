//! A picture of the street that nothing has changed is given again and not drawn anew; who moves and the wind in the
//! leaves draw it anew.
use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{yard, Kit, Styling, Take, Val, Weather, World as Solids};
use std::sync::Arc;
use std::time::Duration;
use world::{Pos, Tile, World};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [640, 480];

/// A tile that can be walked on with a wood round it.
fn wood(world: &World) -> Pos {
    let n = world.map.size();
    let trees = |p: Pos| (-5..=5).flat_map(|y| (-7..=7).map(move |x| (x, y))).filter(|(x, y)| world.map.get(Pos::new(p.x + x, p.y + y)) == Tile::Tree).count();
    (8..n - 8).flat_map(|y| (8..n - 8).map(move |x| Pos::new(x, y))).filter(|p| world.map.walkable(*p)).min_by_key(|p| trees(*p).abs_diff(70)).expect("a wood")
}
fn spot(p: Pos) -> Spot {
    Spot { floor: Floor::Out, x: p.x * 256 + 128, y: p.y * 256 + 128 }
}
/// Somebody at a spot.
fn person(s: &Setting, at: Spot) -> Arc<Solids> {
    let (mut k, mut w) = (Kit::new(), Solids::new());
    yard::walker(&mut k);
    w.take(&k.mesh, &Take { at: s.metres(at), thing: 3, ..Take::default() });
    Arc::new(w)
}
/// A setting whose picture at `eye` is whole, with every piece round it laid and the light there.
fn settled(world: &World, eye: Spot) -> Setting {
    let mut s = Setting::new(world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(SIZE[0], SIZE[1], 4);
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let done = s.wait_until_ready(eye, &moment, 120_000);
    assert!(done >= 1.0, "the picture is not whole after two minutes: {done}");
    for _ in 0..200 {
        s.work(12.0);
        std::thread::sleep(Duration::from_millis(5));
    }
    s
}

#[test]
fn still_frame_is_kept() {
    let world = common::town(1);
    let at = world.places[0].entry;
    let eye = spot(at);
    let mut s = settled(&world, eye);
    let folk = person(&s, eye);
    let first = s.draw(Some(folk.clone()), 1.0).to_vec();
    let drawn = s.live_draws();
    let again = s.draw(Some(folk.clone()), 1.0).to_vec();
    assert_eq!(s.live_draws(), drawn, "nothing has changed");
    assert_eq!(first, again);
    // within one step of the wind and of the flames
    s.draw(Some(folk), 1.1);
    assert_eq!(s.live_draws(), drawn, "the same step");

    // the person has moved: another world of the people
    let moved = person(&s, spot(Pos::new(at.x - 1, at.y)));
    let there = s.draw(Some(moved), 1.0).to_vec();
    assert_eq!(s.live_draws(), drawn + 1);
    assert_ne!(first, there, "the person is seen elsewhere");
}

#[test]
fn still_frame_with_trees_is_drawn_anew_an_eighth_of_a_second_later() {
    let world = common::town(1);
    let mut s = settled(&world, spot(wood(&world)));
    s.draw(None, 1.0);
    let drawn = s.live_draws();
    s.draw(None, 1.0);
    assert_eq!(s.live_draws(), drawn, "nothing has changed");
    s.draw(None, 1.125);
    assert_eq!(s.live_draws(), drawn + 1, "the wind has gone on");
}

#[test]
fn still_frame_kept_is_the_frame_drawn_anew() {
    let world = common::town(1);
    let eye = spot(wood(&world));
    let mut s = settled(&world, eye);
    s.draw(None, 2.0);
    // another step and back: drawn anew, the same as before
    let first = s.draw(None, 1.0).to_vec();
    let other = s.draw(None, 1.5).to_vec();
    let back = s.draw(None, 1.01).to_vec();
    assert_ne!(first, other, "the leaves have moved");
    assert_eq!(first, back);
}
