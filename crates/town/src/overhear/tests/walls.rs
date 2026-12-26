use super::*;

// --- What a wall, a floor and an arch do to a talk ------------------------------------------------------------

use crate::speech::Reach;
use kernel::PlaceId;
use world::built::{Building, Cell, FINE};
use world::{Place, PlaceKind};

const CORNER: Pos = Pos::new(1, 1);

/// The town with one house more, the sample house: on the ground a shop and a living room behind a door, over them a
/// bedroom and a hall joined by an arch.
fn with_house() -> (Scene, PlaceId) {
    let mut world = genesis::generate(&Params { seed: 3, size: 44, people: 16, ..Params::default() });
    let id = PlaceId(world.places.len() as u32);
    let plan = Building::sample(id, CORNER);
    world.places.push(Place { id, kind: PlaceKind::Home, name: "the sample house".to_string(), corner: CORNER, width: 6, height: 4, entry: plan.step, indoor: true });
    world.built.push(plan);
    (Scene::of(world, true), id)
}

/// Somebody in the house, on the middle of a cell counted from its corner.
fn on(who: PersonId, house: PlaceId, level: i8, x: i32, y: i32) -> Stand {
    let (x, y) = Cell::new(CORNER.x * FINE + x, CORNER.y * FINE + y).middle();
    Stand::inside(who, house, level, x, y)
}

/// Who catches a line the player says to `a`, both in the bedroom, when `b` and `c` stand where given. Everyone else is
/// far away out of doors.
fn heard(s: &mut Scene, house: PlaceId, b: Stand, c: Stand) -> Vec<PersonId> {
    let mut stands = crate::speech::resident_stands(&s.sim);
    for x in stands.iter_mut() {
        *x = Stand::outdoors(x.who, Pos::new(40, 40));
    }
    stands[s.a.index()] = on(s.a, house, 1, 8, 6);
    stands[b.who.index()] = b;
    stands[c.who.index()] = c;
    let from = on(s.player, house, 1, 10, 7);
    stands.push(from);
    let g = Ground { sim: &s.sim, soc: &s.soc, needs: None, living: None, projects: &s.projects, stands, quote: None, requests: &[] };
    let id = s.next;
    s.next += 1;
    let u = Utter { id, speaker: s.player, from, text: line(s), volume: Volume::Say, to: Some(s.a) };
    let out = s.chat.say_with(u, s.sim.now(), &g, None);
    out.iter().filter(|d| d.reach != Reach::OutOfRange).map(|d| d.listener).collect()
}

#[test]
fn a_talk_in_the_bedroom_is_heard_through_the_arch_and_not_in_the_living_room_below() {
    let (mut s, house) = with_house();
    let (a, b, c) = (s.a, s.b, s.c);
    // `b` stands in the hall behind the arch, `c` in the living room right under it.
    let ears = heard(&mut s, house, on(b, house, 1, 17, 7), on(c, house, 0, 17, 7));
    assert!(ears.contains(&a), "the one spoken to hears it: {ears:?}");
    assert!(ears.contains(&b), "an arch is always open: {ears:?}");
    assert!(!ears.contains(&c), "a floor lies between: {ears:?}");
    // In the hall but out of the line of the arch, the wall parts them, however near.
    let ears = heard(&mut s, house, on(b, house, 1, 15, 2), on(c, house, 0, 17, 7));
    assert!(!ears.contains(&b), "a wall is silence: {ears:?}");
}

#[test]
fn a_door_carries_a_talk_only_while_somebody_stands_in_it() {
    let (s, house) = with_house();
    let (shop, living, in_door) = (on(s.a, house, 0, 11, 8), on(s.b, house, 0, 17, 8), on(s.c, house, 0, 14, 7));
    let sees = |stands: &[Stand]| Sight::of(s.sim.world(), stands).together(&shop, &living, 6);
    assert!(!sees(&[shop, living]), "the door is shut");
    assert!(sees(&[shop, living, in_door]), "somebody holds it open");
    assert!(!sees(&[shop, living, Stand { level: 1, ..in_door }]), "somebody over it, a storey higher, does not");
    assert!(!sees(&[shop, living, Stand { place: None, ..in_door }]));
}
