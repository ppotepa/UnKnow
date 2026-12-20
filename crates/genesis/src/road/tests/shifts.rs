//! Card W05: the two shifts of a workplace and the index that picks their trades. `folk::jobs` staffs the first and
//! the later shift of each place; `commuters` gives a moved person the later shift of the place they move to. Both pick
//! the pair of the nth place of a kind with `folk::nth_of_kind`. Written without a run: none of these has been run yet.

use super::*;
use crate::folk::{jobs, nth_of_kind};
use world::roster;

/// Worlds of every scenario the generator makes, over a few seeds.
fn worlds() -> Vec<World> {
    let mut out = Vec::new();
    for seed in 1..=8 {
        for scenario in [Scenario::Town, Scenario::Road, Scenario::Towns] {
            out.push(crate::generate(&Params { seed, scenario, ..Params::default() }));
        }
    }
    out
}

#[test]
fn a_place_is_numbered_by_its_position_so_the_index_by_position_and_by_id_agree() {
    for w in worlds() {
        for (i, p) in w.places.iter().enumerate() {
            assert_eq!(p.id.index(), i, "scenario {:?} seed {}", w.params.scenario, w.params.seed);
            let by_id = w.places.iter().filter(|q| q.kind == p.kind && q.id <= p.id).count() - 1;
            assert_eq!(nth_of_kind(&w.places, i), by_id, "{} ({:?})", p.name, p.kind);
        }
    }
}

#[test]
fn the_commuters_later_trade_is_the_later_shift_the_jobs_list_gives_the_same_place() {
    for w in worlds() {
        for j in jobs(&w.places).iter().filter(|j| j.kind != PlaceKind::Square) {
            assert_eq!(later_trade(&w.places, w.place(j.place)), j.later, "{:?} at place {}", j.kind, j.place.index());
        }
    }
}

#[test]
fn the_first_and_the_next_workshop_take_the_pairs_in_turn_and_a_second_square_adds_no_job() {
    let w = crate::generate(&params(1));
    let place_of = |kind: PlaceKind| w.places.iter().find(|p| p.kind == kind).expect("a place of the kind").clone();
    let mut places = vec![place_of(PlaceKind::Square), place_of(PlaceKind::Workshop)];
    let mut second_workshop = place_of(PlaceKind::Workshop);
    second_workshop.id = PlaceId(places.len() as u32);
    places.push(second_workshop);
    let mut second_square = place_of(PlaceKind::Square);
    second_square.id = PlaceId(places.len() as u32);
    places.push(second_square);
    for (i, p) in places.iter_mut().enumerate() {
        p.id = PlaceId(i as u32);
    }
    let list = jobs(&places);
    let of = |kind: PlaceKind| list.iter().filter(|j| j.kind == kind).map(|j| (j.first, j.later)).collect::<Vec<_>>();
    assert_eq!(of(PlaceKind::Square), vec![("stallkeeper", "stallkeeper")], "one stall, the lone square's");
    assert_eq!(of(PlaceKind::Workshop), vec![("smith", "smith"), ("carpenter", "carpenter")]);
    assert_eq!((nth_of_kind(&places, 1), nth_of_kind(&places, 2)), (0, 1));
    assert_eq!(later_trade(&places, &places[2]), "carpenter");
}

#[test]
fn a_kind_the_pack_gives_no_pair_is_no_job_and_the_home_trades_are_never_empty() {
    let w = crate::generate(&params(1));
    let unpaired: Vec<Place> = w.places.iter().filter(|p| roster::workplace(p.kind, 0).is_none()).cloned().collect();
    assert!(!unpaired.is_empty(), "the town has places of kinds without a workplace (the homes)");
    assert!(jobs(&unpaired).is_empty());
    assert!(!roster::home_trades().is_empty(), "a person with no workplace takes a home trade, drawn from this list");
}
