use super::*;
use crate::cell::CLEAR;
use present::palette::emissive;

const ALL: [Furn; 9] = [Furn::Counter, Furn::Shelf, Furn::Table, Furn::Bench, Furn::Bed, Furn::Hearth, Furn::Barrel, Furn::Altar, Furn::Anvil];

fn spec(kind: Furn, seed: u64) -> Spec<'static> {
    Spec { kind, seed, left: false, right: false, column: 0, wares: None, flame: None, lit: false }
}

#[test]
fn every_piece_draws_at_every_size_and_the_same_twice() {
    for t in [16, 32, 56, 64, 96] {
        for kind in ALL {
            let (a, (fx, fy)) = draw(&spec(kind, 3), t);
            assert_eq!((a.w, fx), (t, t / 2), "{kind:?} at {t}");
            assert_eq!(fy, a.h);
            assert!(a.visible() > (t * t / 4) as usize, "{kind:?} at {t} is nearly empty");
            assert_eq!(a, draw(&spec(kind, 3), t).0);
            assert!(!a.px.iter().any(|&p| p != CLEAR && emissive(p)), "{kind:?} burns unlit");
        }
    }
}

#[test]
fn neighbours_differ_and_joined_ends_reach_the_edge() {
    for kind in ALL {
        if kind != Furn::Bench {
            assert_ne!(draw(&spec(kind, 1), 64).0, draw(&spec(kind, 2), 64).0, "{kind:?}");
        }
    }
    for kind in [Furn::Counter, Furn::Shelf, Furn::Table, Furn::Bench] {
        let joined = draw(&Spec { left: true, right: true, ..spec(kind, 1) }, 64).0;
        let alone = draw(&spec(kind, 1), 64).0;
        let edge = |c: &Cell| (0..c.h).filter(|&y| c.get(0, y) != CLEAR).count();
        assert!(edge(&joined) > edge(&alone), "{kind:?}");
    }
}

#[test]
fn lights_are_on_flames() {
    for t in [16, 32, 64] {
        let burning = |kind, flame, lit| draw(&Spec { flame, lit, ..spec(kind, 5) }, t);
        let on = |(c, (_, fy)): &(Cell, (i32, i32)), (x, y): (i32, i32)| emissive(c.get(x, y + fy - t));
        for k in 0..4 {
            assert!(on(&burning(Furn::Hearth, Some(Flame::Burning(k)), false), flame_point(t)), "frame {k} at {t}");
        }
        assert!(on(&burning(Furn::Hearth, Some(Flame::Embers), false), ember_point(t)), "embers at {t}");
        for kind in [Furn::Table, Furn::Altar] {
            let cell = burning(kind, None, true);
            assert!(candle_points(kind, t).iter().all(|&p| on(&cell, p)), "{kind:?} at {t}");
        }
    }
}

#[test]
fn a_floor_and_its_walls_fill_every_tile() {
    for stone in [false, true] {
        let plan = floor::Plan { w: 9, h: 7, door: 4, seed: 9, stone, counters: vec![(2, 2)] };
        for t in [16, 64] {
            let strip = walls::back(&plan, t);
            assert_eq!((strip.w, strip.h, strip.visible()), (9 * t, t, (9 * t * t) as usize));
            for (tx, ty) in [(0, 1), (1, 1), (4, 5), (4, 6), (8, 3)] {
                assert_eq!(floor::tile(&plan, tx, ty, t).visible(), (t * t) as usize);
            }
        }
    }
}
