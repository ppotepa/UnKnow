use super::super::layers::shifted;
use super::super::{Action, Mood, Person};
use super::*;

/// A standing person breathes in: the upper body (the skin, the face, the garment) rises a pixel
/// and the legs stay where they are.
#[test]
fn a_breath_lifts_the_upper_body_one_pixel_and_not_the_legs() {
    for seed in 1..=32u64 {
        let who = Person::from_seed(seed);
        let (size, breathing) = (64, Person { breath: true, ..who });
        let out = layers(&who, Facing::Down, 0, seed, size);
        let rose = layers(&breathing, Facing::Down, 0, seed, size);
        assert_eq!(rose[0].1, shifted(&out[0].1, -1), "seed {seed}: the skin rises a pixel");
        let (clothing, risen) = (&out[4].1, &rose[4].1);
        let feet = foot_row(super::super::figure_size(size).1) - 2;
        assert_eq!(clothing.h, risen.h);
        for y in feet.max(0)..clothing.h {
            for x in 0..clothing.w {
                assert_eq!(clothing.get(x, y), risen.get(x, y), "seed {seed}: the legs moved at ({x},{y})");
            }
        }
        assert_ne!(clothing.px, risen.px, "seed {seed}: the garment rises");
    }
}

const MOODS: [Mood; 5] = [Mood::Neutral, Mood::Smile, Mood::Frown, Mood::Surprise, Mood::Wary];

/// The person of a seed doing an action, in every frame what the action needs (an axe to chop).
fn doing(seed: u64, action: Action, carrying: bool) -> Person {
    Person { action, carrying, mood: Mood::Neutral, held: if action == Action::Chop { super::super::Held::Axe } else { Person::from_seed(seed).held }, ..Person::from_seed(seed) }
}

/// Every action has its frames, and they differ from the idle figure in every facing; the frames of an
/// action that moves are not all the same.
#[test]
fn every_action_differs_from_idle_in_every_facing_and_moves() {
    for size in [16, 32] {
        for seed in 1..=8u64 {
            for facing in [Facing::Down, Facing::Up, Facing::Left, Facing::Right] {
                let idle = draw(&doing(seed, Action::Idle, false), facing, 0, seed, size);
                for action in super::super::ACTIONS.into_iter().filter(|a| *a != Action::Idle) {
                    let frames: Vec<Cell> = (0..4).map(|f| draw(&doing(seed, action, false), facing, f, seed, size)).collect();
                    assert!(frames.iter().any(|c| c.px != idle.px), "{action:?} {facing:?} seed {seed} size {size}: no frame differs from idle");
                    let mut distinct = frames.clone();
                    distinct.dedup();
                    assert!(action == Action::Death || frames.iter().any(|c| c.px != frames[0].px), "{action:?} {facing:?} seed {seed} size {size}: the frames do not move");
                }
                let load = draw(&doing(seed, Action::Walk, true), facing, 0, seed, size);
                let bare = draw(&doing(seed, Action::Walk, false), facing, 0, seed, size);
                assert!(facing == Facing::Up || load.px != bare.px || size < 0, "carrying shows in the figure");
            }
        }
    }
}

/// A frame is a function of the description, the facing, the frame number, the seed and the size: the
/// same arguments draw the same cell.
#[test]
fn frames_are_deterministic_for_a_seed_and_a_frame() {
    for seed in [3u64, 11, 29] {
        for action in super::super::ACTIONS {
            for f in 0..4u8 {
                let who = doing(seed, action, f == 2);
                assert_eq!(draw(&who, Facing::Right, f, seed, 32), draw(&who, Facing::Right, f, seed, 32));
                assert_eq!(draw(&who, Facing::Left, f, seed, 16), draw(&who, Facing::Right, f, seed, 16).mirrored());
            }
        }
    }
}

/// No layer above the face covers the eyes in any frame of any action, at the world's sizes, in every
/// view that shows a face. The eye pixels are the face layer's own in the eye rows beside each eye's
/// column (as `head::face` draws them, the head moved by the nod and the upper body by the sway).
#[test]
fn no_layer_covers_the_eyes_in_any_frame() {
    let mut checked = 0;
    for size in [16, 32, 48] {
        for seed in 1..=48u64 {
            for action in super::super::ACTIONS {
                for carrying in [false, true] {
                    for facing in [Facing::Down, Facing::Right] {
                        for f in 0..4u8 {
                            let mood = MOODS[(seed as usize + f as usize) % 5];
                            let who = Person { blink: f == 3 && seed % 2 == 0, mood, breath: action == Action::Idle && f >= 2, ..doing(seed, action, carrying) };
                            let parts = layers(&who, facing, f, seed, size);
                            let face = &parts.iter().find(|(l, _)| *l == Layer::Face).unwrap().1;
                            let out = layers::compose(&parts, face.w, face.h);
                            let sh = shape(&who, size);
                            for (x, y) in eye_cells(&who, &sh, view_of(facing), f, face.w, face.h) {
                                let v = face.get(x, y);
                                if v != crate::cell::CLEAR {
                                    checked += 1;
                                    assert_eq!(out.get(x, y), v, "{action:?} carrying {carrying} {facing:?} frame {f} seed {seed} size {size}: a layer covers the eye at ({x},{y})");
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(checked > 10_000, "the eyes were checked: {checked}");
}

/// The expression is a layer of its own, over the face and under the hair.
#[test]
fn the_expression_is_drawn_over_the_face_and_is_its_own_layer() {
    let who = Person { mood: Mood::Smile, ..Person::from_seed(3) };
    let parts = layers(&who, Facing::Down, 0, 3, 48);
    let order: Vec<Layer> = parts.iter().map(|(l, _)| *l).collect();
    assert_eq!(order.iter().position(|l| *l == Layer::Expression), Some(2), "over the face (index 1), under the hair");
}
