//! The index of the things on each floor stays with where the things are.

use super::*;

/// What `on_floor` must say, read off every thing.
fn by_looking(t: &Things, place: PlaceId, level: i8, within: Rect) -> Vec<ThingId> {
    let here = |at: At| matches!(at, At::Floor { place: p, level: l, x, y } if p == place && l == level && within.holds(x, y));
    t.ids().into_iter().filter(|&id| t.get(id).is_some_and(|k| here(k.at))).collect()
}

fn same(t: &Things) {
    let all = Rect::new(0, 0, 1000, 1000);
    for place in [PlaceId(1), PlaceId(2)] {
        for level in [-1, 0] {
            for within in [all, Rect::new(0, 0, 20, 20)] {
                assert_eq!(t.on_floor(place, level, within), by_looking(t, place, level, within));
            }
        }
    }
    assert_eq!(t.check(), Ok(()));
}

#[test]
fn the_floor_index_follows_every_change() {
    let floor = |place: u32, level: i8, x: i32| At::Floor { place: PlaceId(place), level, x, y: 10 };
    let mut t = Things::new();
    let table = t.spawn(Kind::Table, floor(1, 0, 10), 1, Owner::Nobody).unwrap();
    let grain = t.spawn(Kind::Grain, floor(1, 0, 100), 9, Owner::Nobody).unwrap();
    same(&t);
    let part = t.split(grain, 4, floor(2, -1, 10)).unwrap();
    same(&t);
    t.move_to(table, floor(2, -1, 30)).unwrap();
    t.move_to(grain, At::On(table)).unwrap();
    same(&t);
    t.move_to(grain, floor(1, 0, 15)).unwrap();
    t.merge(part, grain).unwrap();
    same(&t);
    let mut bytes = Vec::new();
    t.encode(&mut bytes);
    same(&Things::decode(&bytes).unwrap());
    t.consume(grain, 9).unwrap();
    same(&t);
}
