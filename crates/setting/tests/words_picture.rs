//! The picture as words is the picture as bytes: `draw_words` and `draw` give the same points, of the street and of a
//! room, and before anything is drawn.
use setting::{Floor, Moment, Season, Setting, Spot};
use solid::{Styling, Val, Weather};

mod common;

const STYLE: &str = include_str!("../../app-game/src/world-style.json");
const SIZE: [usize; 2] = [320, 200];

/// The words of a picture of bytes, red first.
fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|p| u32::from_be_bytes([0, p[0], p[1], p[2]])).collect()
}

/// Draws the picture at `eye` in both forms and compares them.
fn same(s: &mut Setting, eye: Spot, moment: &Moment) {
    let done = s.wait_until_ready(eye, moment, 120_000);
    assert!(done >= 1.0, "the picture is not whole after two minutes: {done}");
    let first = s.draw_words(None, 1.0).to_vec();
    assert_eq!(first.len(), SIZE[0] * SIZE[1]);
    assert!(first.iter().any(|&w| w != 0), "something is seen");
    assert!(first.iter().all(|&w| w >> 24 == 0), "nothing in the high byte");
    assert_eq!(s.words(), first);
    let bytes = s.draw(None, 1.0).to_vec();
    assert!(bytes.iter().skip(3).step_by(4).all(|&a| a == 255), "opaque");
    assert_eq!(words(&bytes), s.words(), "bytes and words of one picture");
}

#[test]
fn the_words_of_a_picture_are_its_bytes() {
    let world = common::town(1);
    let mut s = Setting::new(&world, Styling::read(&Val::parse(STYLE).expect("the style file")).expect("a styling"));
    s.size(SIZE[0], SIZE[1], 4);
    let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
    let at = world.places[0].entry;
    same(&mut s, Spot { floor: Floor::Out, x: at.x * 256 + 128, y: at.y * 256 + 128 }, &moment);

    let tavern = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("a tavern").id;
    let b = world.built.iter().find(|b| b.place == tavern).expect("its building");
    let (x, y) = b.door.middle();
    let inside = Spot { floor: Floor::In { place: tavern, level: 0 }, x, y };
    // before the room is drawn there is nothing, in either form
    s.watch(inside, &moment);
    assert!(s.draw_words(None, 1.0).iter().all(|&w| w == 0));
    assert!(s.draw(None, 1.0).iter().all(|&b| b == 0));
    same(&mut s, inside, &moment);
}
