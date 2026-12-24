//! The width of a tile is a parameter of the world: a save carries it and a resume builds the same world.

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

#[test]
fn a_world_of_another_tile_width_round_trips_through_a_save() {
    let wide = Params { tile_cm: 150, ..params(1, Scenario::Town) };
    let o = opts("rules", "off", false, true);
    let mut s = Session::new(&wide, &o, false).unwrap();
    s.input(say(at(0, 7, 30, 0), None, "Good day."));
    s.advance_to(at(0, 8, 0, 0));
    let save = s.save();
    let text = save.encode();
    assert!(text.lines().any(|l| l == "tile_cm=150"), "{text}");
    let read = Save::decode(&text).unwrap();
    assert_eq!(read, save);
    assert_eq!(read.params.tile_cm, 150);
    let resumed = resume(&read, false).unwrap();
    assert_eq!(resumed.save().state, save.state);
}
