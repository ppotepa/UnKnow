//! Which door is meant when two are near.

use super::*;

#[test]
fn the_door_whose_step_the_player_stands_on_wins_over_a_neighbours_entry() {
    // The first door's entry is within one of the player, who stands on the second door's step.
    let doors = [(1, Pos::new(4, 5), Some(Pos::new(4, 6))), (2, Pos::new(5, 5), Some(Pos::new(5, 6)))];
    assert_eq!(door_for(doors.into_iter(), Pos::new(5, 6)), Some((2, true)));
    assert_eq!(door_for(doors.into_iter(), Pos::new(3, 5)), Some((1, false)));
    assert_eq!(door_for(doors.into_iter(), Pos::new(20, 20)), None);
}
