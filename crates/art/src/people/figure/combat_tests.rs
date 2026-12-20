use super::super::{Action, Mood, Person};
use super::*;

fn doing(seed: u64, action: Action) -> Person {
    Person { action, mood: Mood::Neutral, ..Person::from_seed(seed) }
}

/// The box of the drawn pixels of a cell: (left, top, right, bottom).
fn extent(c: &Cell) -> (i32, i32, i32, i32) {
    let (mut x0, mut y0, mut x1, mut y1) = (c.w, c.h, -1, -1);
    for y in 0..c.h {
        for x in 0..c.w {
            if c.get(x, y) != crate::cell::CLEAR {
                x0 = x0.min(x);
                y0 = y0.min(y);
                x1 = x1.max(x);
                y1 = y1.max(y);
            }
        }
    }
    (x0, y0, x1, y1)
}

/// A sleeper and a dead body lie: wider than they are tall, low in the cell, on the ground where the feet
/// stand; the head is on the left, and a facing to the right is the mirror.
#[test]
fn the_sleeping_and_the_dead_lie_on_the_ground() {
    for size in [16, 32, 48] {
        for seed in 1..=12u64 {
            for action in [Action::Sleep, Action::Death] {
                for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
                    let c = draw(&doing(seed, action), facing, 0, seed, size);
                    let (x0, y0, x1, y1) = extent(&c);
                    assert!((x1 - x0 + 1) * 3 >= (y1 - y0 + 1) * 4, "{action:?} {facing:?} seed {seed} size {size}: {x0},{y0},{x1},{y1}");
                    assert!(y0 >= c.h / 2 - 1, "{action:?}: lying low, from row {y0} of {}", c.h);
                    assert!(y1 <= foot_row(c.h) + 1, "{action:?} size {size}: on the ground, bottom {y1} feet {}", foot_row(c.h));
                }
                let left = draw(&doing(seed, action), Facing::Left, 1, seed, size);
                assert_eq!(left, draw(&doing(seed, action), Facing::Right, 1, seed, size).mirrored());
            }
        }
    }
}

/// A sleeper breathes (the frames differ); the dead lie still (every frame the same) and differ from a sleeper.
#[test]
fn sleepers_breathe_and_the_dead_do_not() {
    for seed in 1..=8u64 {
        let sleep: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, Action::Sleep), Facing::Down, f, seed, 32)).collect();
        let dead: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, Action::Death), Facing::Down, f, seed, 32)).collect();
        assert_ne!(sleep[0].px, sleep[2].px, "seed {seed}: the chest moves");
        assert!(dead.iter().all(|c| c.px == dead[0].px), "seed {seed}: the dead are still");
        assert_ne!(sleep[0].px, dead[0].px, "seed {seed}: sleep and death differ");
    }
}

/// The fighting poses differ from standing and from each other in every facing, and each moves over its frames.
#[test]
fn attack_defend_hit_and_stunned_are_four_different_poses() {
    let fight = [Action::Attack, Action::Defend, Action::Hit, Action::Stunned];
    for seed in 1..=8u64 {
        for facing in [Facing::Down, Facing::Right, Facing::Up] {
            let idle = draw(&doing(seed, Action::Idle), facing, 0, seed, 32);
            for (i, a) in fight.into_iter().enumerate() {
                let frames: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, a), facing, f, seed, 32)).collect();
                assert!(frames.iter().all(|c| c.px != idle.px), "{a:?} {facing:?} seed {seed}: some frame is idle");
                assert!(frames.iter().any(|c| c.px != frames[0].px), "{a:?} {facing:?} seed {seed}: it does not move");
                for b in fight.into_iter().skip(i + 1) {
                    assert_ne!(frames[0].px, draw(&doing(seed, b), facing, 0, seed, 32).px, "{a:?} and {b:?} look alike");
                }
            }
        }
    }
}
