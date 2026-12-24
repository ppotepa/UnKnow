use super::*;
use crate::cell::{Cell, CLEAR};

fn every(seed: u64, size: i32) -> Vec<(&'static str, Cell)> {
    vec![
        ("fence", fence(seed, size, [true; 4])),
        ("gate", gate(seed, size, false, false)),
        ("gate turned", gate(seed, size, true, true)),
        ("well", well(seed, size)),
        ("stall", stall(seed, size)),
        ("rock", rock(seed, size)),
        ("bridge", bridge(seed, size)),
    ]
}

#[test]
fn every_thing_is_a_square_cell_that_stands_on_its_foot_at_any_size() {
    for size in [1, 16, 32, 48, 64, 96] {
        for seed in 0..6 {
            for (name, c) in every(seed, size) {
                assert_eq!((c.w, c.h), (size.max(1), size.max(1)), "{name} at {size}");
                if size >= 16 {
                    assert!(c.visible() > 0, "{name} at {size} is empty");
                    let foot = (c.h * 7 / 8..c.h).any(|y| (c.w / 4..c.w * 3 / 4).any(|x| c.get(x, y) != CLEAR));
                    assert!(foot, "{name} at {size} has nothing at its foot");
                }
            }
        }
    }
}

#[test]
fn a_thing_is_the_same_for_a_seed_and_differs_between_seeds() {
    for ((name, a), (_, b)) in every(1, 64).into_iter().zip(every(1, 64)) {
        assert_eq!(a, b, "{name}");
    }
    for ((name, a), (_, b)) in every(1, 64).into_iter().zip(every(2, 64)) {
        assert_ne!(a, b, "{name} has one look only");
    }
}

#[test]
fn fences_reach_each_joined_edge() {
    for mask in 0..16 {
        let sides = [mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0];
        let c = fence(1, 64, sides);
        let edge = [(32, 1), (62, 33), (32, 62), (1, 33)];
        for (k, (x, y)) in edge.into_iter().enumerate() {
            let alone = fence(1, 64, [false; 4]);
            assert_eq!(c.get(x, y) != alone.get(x, y), sides[k], "mask {mask} side {k}");
        }
    }
}
