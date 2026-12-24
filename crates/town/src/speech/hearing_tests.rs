//! What a listener binds of a bare count depends on the words that reached it, not on the words said (card D01).

use super::*;
use kernel::Unit;

/// Every listener's draw is a pure function of the id, so a run over many ids meets every pattern of loss.
fn each_loss(said: &str, mut check: impl FnMut(&str, bool)) {
    for id in 0..4000u64 {
        let (heard, lost) = delivery::perceive(said, Unit(8192), 7, SpeechId(id), PersonId(3));
        check(&heard, lost);
    }
}

/// The old route read `Chat::bare_quantity(&u.text)`: the full line, whatever the listener caught. For a line that
/// lost its number or its good, that bound five bags (or asked "Which?") from words that were never heard.
#[test]
fn a_count_or_a_good_lost_on_the_way_binds_nothing() {
    let said = "Five bags.";
    let full = Chat::bare_quantity(crate::test_tongue::tongue(), said).expect("the line is a count in a container");
    let (mut intact, mut no_number, mut no_unit) = (0, 0, 0);
    each_loss(said, |heard, lost| {
        let got = Chat::heard_quantity(crate::test_tongue::tongue(), said, heard);
        if !lost {
            assert_eq!(got, Some(full), "an intact line binds as before");
            intact += 1;
            return;
        }
        // Two words, one or both lost: whatever is missing, no count is bound.
        assert_eq!(got, None, "{heard}");
        assert_eq!(Chat::bare_quantity(crate::test_tongue::tongue(), said), Some(full), "the old reading of the full text still bound it");
        let words: Vec<&str> = heard.split_whitespace().collect();
        if words[0] == "..." {
            no_number += 1;
        } else {
            no_unit += 1;
        }
    });
    assert!(intact > 0 && no_number > 0 && no_unit > 0, "the draws must meet all three cases: {intact} {no_number} {no_unit}");
}

#[test]
fn a_good_named_by_a_lost_word_binds_nothing_and_a_lone_number_needs_its_word() {
    for said in ["Five loaves.", "Five."] {
        let full = Chat::bare_quantity(crate::test_tongue::tongue(), said).expect("a count");
        let (mut intact, mut lost_some) = (0, 0);
        each_loss(said, |heard, lost| {
            let got = Chat::heard_quantity(crate::test_tongue::tongue(), said, heard);
            if lost {
                assert_eq!(got, None, "{said} heard as {heard}");
                lost_some += 1;
            } else {
                assert_eq!(got, Some(full), "{said}");
                intact += 1;
            }
        });
        assert!(intact > 0 && lost_some > 0, "{said}: {intact} {lost_some}");
    }
}

#[test]
fn a_line_that_is_no_count_stays_no_count() {
    assert_eq!(Chat::heard_quantity(crate::test_tongue::tongue(), "Some flour.", "Some flour."), None);
    assert_eq!(Chat::heard_quantity(crate::test_tongue::tongue(), "Some flour.", "Some ..."), None);
}

// --- D02: a line not understood keeps the ban on deeds ------------------------------------------

#[test]
fn a_pending_reply_to_a_line_not_understood_keeps_only_the_ban_on_deeds() {
    use interpret::{Before, Binding};
    let mut before = Before::default();
    before.information_only = true;
    before.binding = Some(Binding::Quote);
    before.greet = true;
    let kept = before.for_delivery(false);
    // The old code replaced the whole of it by `Before::default()`, whose `information_only` is false.
    assert!(kept.information_only, "the ban on deeds survives");
    assert!(kept.binding.is_none() && kept.sale.is_none() && !kept.greet && kept.question.is_none());
}

#[test]
fn a_line_understood_keeps_its_whole_reading_and_a_free_one_stays_free() {
    use interpret::{Before, Binding};
    let mut before = Before::default();
    before.binding = Some(Binding::Quote);
    before.greet = true;
    let kept = before.for_delivery(true);
    assert!(!kept.information_only && kept.binding.is_some() && kept.greet);
    assert!(!Before::default().for_delivery(false).information_only, "no ban is made up for a line that had none");
}

/// What `route` delivers and what `reaches` says is one answer (card D42): a reply is checked against the way it is
/// delivered, never against the older `hearing`, which carries a line across a whole room.
mod reaches {
    use super::*;
    use crate::delivery::{self, TownTopology};
    use crate::handle::Stand;
    use kernel::PlaceId;
    use world::built::{Building, Cell, Level, Rect, Room, RoomUse, UNIT};
    use world::Pos;

    fn stand(who: u32, place: Option<PlaceId>, x: i32) -> Stand {
        match place {
            Some(p) => Stand::inside(PersonId(who), p, 0, x * UNIT + 300, 300),
            None => Stand::outdoors(PersonId(who), Pos::new(x, 0)),
        }
    }

    /// A building of one long room, and next to it another of the same kind.
    fn halls() -> Vec<Building> {
        let cells = Rect::new(0, 0, 80, 8);
        let level = Level { nr: 0, cells, rooms: vec![Room { cells: Rect::new(1, 1, 79, 7), purpose: RoomUse::Hall }], openings: Vec::new(), fixtures: Vec::new(), stations: Vec::new() };
        [1, 2].map(|p| Building { place: PlaceId(p), levels: vec![level.clone()], links: Vec::new(), door: Cell::new(1, 7), step: Pos::new(0, 2) }).to_vec()
    }

    fn reaches(from: &Stand, to: &Stand, v: Volume, mode: SpeechMode) -> bool {
        super::reaches(&Sight { built: &halls(), stands: &[], player: None }, from, to, v, mode)
    }

    fn delivered(from: &Stand, to: &Stand, v: Volume) -> bool {
        delivery::clarity(v, from, to, &TownTopology(Sight { built: &halls(), stands: &[], player: None }), delivery::noise_at(from, to), delivery::sensitivity_of(to.who)).0 > 0
    }

    #[test]
    fn the_check_agrees_with_delivery_at_every_distance_and_volume() {
        for place in [None, Some(PlaceId(1))] {
            for v in [Volume::Whisper, Volume::Say, Volume::Call] {
                for d in 0..=16 {
                    let (a, b) = (stand(0, place, 0), stand(1, place, d));
                    assert_eq!(reaches(&a, &b, v, SpeechMode::Organic), delivered(&a, &b, v), "{place:?} {v:?} {d}");
                    assert_eq!(reaches(&a, &b, v, SpeechMode::Organic), reaches(&b, &a, v, SpeechMode::Organic), "symmetric {v:?} {d}");
                }
            }
        }
    }

    #[test]
    fn the_edges_are_those_of_delivery_in_a_room_and_in_the_open() {
        for place in [None, Some(PlaceId(1))] {
            let at = |v, d| reaches(&stand(0, place, 0), &stand(1, place, d), v, SpeechMode::Organic);
            // Say carries 6 tiles, call 12, a whisper 2 (delivery::reach): the next tile is out of range, a room or not.
            assert!(at(Volume::Say, 6) && !at(Volume::Say, 7), "{place:?}");
            assert!(at(Volume::Call, 12) && !at(Volume::Call, 13) && !at(Volume::Call, 14), "{place:?}");
            assert!(at(Volume::Whisper, 2) && !at(Volume::Whisper, 3), "{place:?}");
        }
    }

    #[test]
    fn a_wall_stops_a_reply_and_the_original_hearing_mode_keeps_its_own_rule() {
        let (a, b) = (stand(0, Some(PlaceId(1)), 0), stand(1, Some(PlaceId(2)), 0));
        assert!(!reaches(&a, &b, Volume::Call, SpeechMode::Organic), "another room is a wall");
        assert!(!reaches(&a, &b, Volume::Call, SpeechMode::Old));
        // The original mode: indoors a line is heard by everybody in sight, a whisper only within one tile.
        let room = Some(PlaceId(1));
        assert!(reaches(&stand(0, room, 0), &stand(1, room, 9), Volume::Say, SpeechMode::Old));
        assert!(!reaches(&stand(0, room, 0), &stand(1, room, 9), Volume::Say, SpeechMode::Organic));
        assert!(reaches(&stand(0, None, 0), &stand(1, None, 1), Volume::Whisper, SpeechMode::Old));
        assert!(!reaches(&stand(0, None, 0), &stand(1, None, 2), Volume::Whisper, SpeechMode::Old));
    }
}
