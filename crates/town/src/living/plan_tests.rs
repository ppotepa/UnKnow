//! Things stand where the plan of a building has them, and who can lay a hand on them.

use super::tests::town;
use super::*;
use crate::handle::{act, stand_at, visible, Deed, Why};
use world::built::{Building, Level, Task};
use world::things::{reachable, Stand};

/// The level a thing on a floor lies on, with its building and its position.
fn lies(w: &World, at: At) -> Option<(&Building, &Level, (i32, i32))> {
    let At::Floor { place, level, x, y } = at else { return None };
    let b = w.building(place)?;
    Some((b, b.level(level)?, (x, y)))
}

#[test]
fn every_chest_of_a_home_stands_at_a_chest_fixture_and_every_household_has_one() {
    let (mut homes, mut bare) = (0, 0);
    for seed in 1..=12 {
        let w = town(seed);
        let l = Living::seed(&w, seed);
        for home in w.places.iter().filter(|p| p.kind == PlaceKind::Home && w.people.iter().any(|x| x.home == p.id)) {
            let plan = w.building(home.id).expect("a plan");
            let planned: usize = plan.levels.iter().map(|v| v.fixtures_of(FixtureKind::Chest).count()).sum();
            let chests: Vec<At> = l.things.ids().into_iter().filter_map(|i| l.things.get(i)).filter(|t| t.kind == Kind::Chest && lies_at(&w, &l.things, t.id) == Some(home.id)).map(|t| t.at).collect();
            homes += 1;
            bare += usize::from(planned == 0);
            assert_eq!(chests.len(), planned.max(1), "seed {seed}, home {}: a chest for every fixture, and one at least", home.id.0);
            for at in chests.into_iter().filter(|_| planned > 0) {
                let (_, level, (x, y)) = lies(&w, at).expect("on a floor");
                assert_eq!(level.fixture_at(x, y).map(|f| level.fixtures[f].kind), Some(FixtureKind::Chest), "seed {seed}, {at:?}");
            }
        }
    }
    println!("{bare} of {homes} homes have no chest in their plan");
    assert!(bare * 4 < homes, "{bare} of {homes} homes have no chest in their plan");
}

#[test]
fn a_counter_stands_between_the_keeper_and_the_buyer() {
    let mut seen = 0;
    for seed in 1..=4 {
        let w = town(seed);
        let l = Living::seed(&w, seed);
        for t in l.things.ids().into_iter().filter_map(|i| l.things.get(i)).filter(|t| t.kind == Kind::Counter) {
            let Some((b, level, (x, y))) = lies(&w, t.at) else { continue };
            let counter = level.fixture_at(x, y).expect("a fixture");
            let of = |task: Task| level.stations_of(task).filter(|(_, s)| usize::from(s.fixture) == counter).map(|(_, s)| s.stand.middle()).collect::<Vec<_>>();
            let (serve, buy) = (of(Task::Serve), of(Task::Buy));
            assert!(!serve.is_empty() && !buy.is_empty(), "seed {seed}, place {}", b.place.0);
            for &k in &serve {
                for &c in &buy {
                    assert_eq!(level.fixture_between(FixtureKind::Counter, k, c), Some(counter), "seed {seed}, place {}: keeper at {k:?}, buyer at {c:?}", b.place.0);
                }
            }
            seen += 1;
        }
    }
    assert!(seen >= 4, "{seen} counters");
}

#[test]
fn a_thing_in_the_cellar_is_not_reached_from_the_taproom_over_it() {
    let w = town(1);
    let mut l = Living::seed(&w, 1);
    let inn = l.ovens[0];
    let barrel = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Barrel && matches!(t.at, At::Floor { place, level: -1, .. } if place == inn))).expect("a barrel in the cellar");
    let who = PersonId(w.people.len() as u32);
    let below = stand_at(who, l.things.get(barrel).unwrap().at);
    let above = Stand { level: 0, ..below };
    // The same spot of the ground plan, a storey apart.
    assert!(reachable(&w, &l.things, &below, barrel));
    assert!(!reachable(&w, &l.things, &above, barrel));
    assert!(visible(&w, &l.things, &below, &[]).iter().any(|v| v.0 == barrel));
    assert!(visible(&w, &l.things, &above, &[]).iter().all(|v| v.0 != barrel));
    assert_eq!(act(&w, &mut l.things, &above, &[], &Deed::Open(barrel)), Err(Why::NotSeen));
    // Whose it is and what the place has is still a matter of the whole house.
    assert_eq!(lies_at(&w, &l.things, barrel), Some(inn));
}

#[test]
fn an_answer_about_a_thing_says_on_which_level_it_lies() {
    use crate::sight::{storey, Storey};
    assert_eq!([storey(0, 0), storey(0, 1), storey(1, 0), storey(0, -1), storey(1, -1), storey(-1, 0)], [Storey::Here, Storey::Upstairs, Storey::Downstairs, Storey::InTheCellar, Storey::InTheCellar, Storey::Upstairs]);
    let mut f = crate::graph_view::fixture::fx();
    let l = Living::seed(f.sim.world(), 1);
    // The one who asks stands on the ground floor, beside a thing there; the other thing is in the same building.
    let on = |level: i8, place: Option<PlaceId>| {
        l.things.ids().into_iter().filter_map(|i| l.things.get(i)).find_map(|t| match t.at {
            At::Floor { place: p, level: v, .. } if v == level && place.is_none_or(|q| q == p) => Some((t.id, p, t.at)),
            _ => None,
        })
    };
    let me = PersonId(0);
    for (level, storey) in [(1, Storey::Upstairs), (-1, Storey::InTheCellar)] {
        let (there, place, _) = on(level, None).expect("a thing on the level");
        let (here, _, at) = on(0, Some(place)).expect("a thing on the ground floor");
        *f.stands.iter_mut().find(|s| s.who == me).unwrap() = stand_at(me, at);
        let g = crate::speech::Ground { living: Some(&l), ..f.ground() };
        let storey_of = |id| crate::answers::reach::reach(PersonId(1), me, crate::answers::reach::Target::Thing(id), &g).storey;
        assert_eq!([storey_of(there), storey_of(here)], [Some(storey), Some(Storey::Here)]);
    }
}
