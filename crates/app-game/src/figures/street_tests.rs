use super::*;
use crate::figures::{cache_state, person_of};
use world::items::Holdings;
use world::Look;

fn somebody() -> Person {
    person_of(PersonId(2), Look { skin: 0, hair: 1, hair_style: 1, cloth: 5, build: 2 }, 40, &Holdings::default())
}

fn sight(at: u64, x: i32, action: Action) -> Sight {
    Sight { at, feet: (x, 60), tile: 32, turn: 2, indoors: false, action }
}

/// The picture of a walk goes by the ground passed, not by the clock: who does not get on does not move the legs.
#[test]
fn the_legs_go_with_the_ground() {
    let who = somebody();
    let start = sight(100, 0, Action::Walk);
    let walk = |pace: i32| {
        let mut track = Track::new(&who, 3, start);
        (1..=60).map(|n| track.follow(&who, 3, sight(100 + n, n as i32 * pace, Action::Walk)).now.picture).collect::<Vec<_>>()
    };
    let (still, slow, fast) = (walk(0), walk(1), walk(2));
    assert!(still.iter().all(|p| *p == still[0]));
    assert_eq!(slow[59], fast[29], "the same place has the same picture");
    let changes = |run: &[u16]| run.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(changes(&fast) > changes(&slow) && changes(&slow) > 5);
}

/// A body turns by eighths, the short way round, and stops there.
#[test]
fn a_turn_goes_by_eighths_the_short_way() {
    let who = somebody();
    let mut track = Track::new(&who, 3, sight(100, 0, Action::Idle));
    let mut turns = vec![2];
    for at in 101..140 {
        let turn = track.follow(&who, 3, Sight { turn: 0, ..sight(at, 0, Action::Idle) }).turn;
        if turns.last() != Some(&turn) {
            turns.push(turn);
        }
    }
    assert_eq!(turns, [2, 1, 0]);
    let round: Vec<u8> = (140..160).map(|at| track.follow(&who, 3, Sight { turn: 6, ..sight(at, 0, Action::Idle) }).turn).collect();
    assert_eq!((round[0], round[19]), (7, 6));
}

/// From one action to another a person passes over; broken off half way, they go back the way they came.
#[test]
fn an_action_passes_into_the_next_and_back() {
    let who = somebody();
    let mut track = Track::new(&who, 3, sight(100, 0, Action::Idle));
    let length = faces::passing(&who, 3, Action::Idle, Action::Dig);
    let shares: Vec<Option<u8>> = (0..=length).map(|n| track.follow(&who, 3, sight(101 + n, 0, Action::Dig)).from.map(|f| f.1)).collect();
    assert_eq!((shares[0], shares[length as usize]), (Some(0), None));
    assert!(shares.windows(2).all(|w| w[1].is_none() || w[0] <= w[1]));
    let mut track = Track::new(&who, 3, sight(100, 0, Action::Idle));
    let way = (0..length / 4).map(|n| track.follow(&who, 3, sight(101 + n, 0, Action::Dig))).last().unwrap();
    let back = track.follow(&who, 3, sight(101 + length / 4, 0, Action::Idle));
    let (there, here) = (way.from.unwrap(), back.from.unwrap());
    assert_eq!((here.0.action, back.now.action), (Action::Dig, Action::Idle));
    assert!((i32::from(there.1) + i32::from(here.1) - 16).abs() <= 1, "{there:?} {here:?}");
}

/// Who comes into sight, or is somewhere else at once, begins anew instead of sweeping over.
#[test]
fn a_gap_or_a_leap_begins_anew() {
    let who = somebody();
    for now in [sight(101 + GAP, 0, Action::Dig), sight(101, 200, Action::Dig), sight(5, 0, Action::Dig)] {
        let mut track = Track::new(&who, 3, sight(100, 0, Action::Idle));
        assert_eq!(track.follow(&who, 3, now).from, None);
    }
}

fn pixels(d: &Dress, t: i32, ground: u8) -> Vec<u8> {
    let mut f = platform::Frame::new(160, 160);
    let mut c = Canvas::new(&mut f);
    c.clear(ground);
    draw(&mut c, 80, 110, t, d);
    f.pixels
}

#[test]
fn a_figure_is_drawn_once_and_keeps_its_feet() {
    let d = Dress { who: somebody(), seed: 1, stance: Stance::at(0, Action::Idle) };
    for t in [16, 32, 48] {
        let before = cache_state().1;
        let first = pixels(&d, t, pal::GRASS);
        assert_eq!(cache_state().1, before + 1, "the first draw at {t}");
        assert_eq!(first, pixels(&d, t, pal::GRASS));
        with_cell(&d, t, |cell, foot| {
            assert!((0..=3 + t / 8).contains(&(cell.h - foot.1)), "the feet moved at {t}: {foot:?} in {}", cell.h);
        });
        assert_eq!(cache_state().1, before + 1, "later draws at {t} came from the cache");
        let (x, y, w, h) = bounds(80, 110, t);
        let inside = |k: usize| (x..x + w).contains(&(k as i32 % 160)) && (y..y + h).contains(&(k as i32 / 160));
        assert!(first.iter().enumerate().all(|(k, p)| *p == pal::GRASS || inside(k)), "drawn outside the box at {t}");
    }
}

/// The shadow is the ground beneath the feet in its shadow copy (the palette darkens it).
#[test]
fn the_shadow_takes_the_colour_of_the_ground_beneath() {
    for action in [Action::Idle, Action::Sleep] {
        let d = Dress { who: somebody(), seed: 1, stance: Stance::at(0, action) };
        for ground in [pal::GRASS, pal::PATH] {
            let shaded = pixels(&d, 32, ground).iter().filter(|p| **p == ground | pal::SHADOW).count();
            assert!(shaded > 5, "{action:?} has a shadow on {ground}: {shaded}");
        }
    }
}

/// People who all move at once do not cost a frame more than its share, and nobody stands frozen for long.
#[test]
fn new_figures_are_shared_out_over_the_frames() {
    let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
    let folk: Vec<PersonId> = (0..12).map(PersonId).collect();
    let mut last = vec![(Moment { action: Action::Idle, picture: 0 }, 0u64); folk.len()];
    for n in 0..60u64 {
        g.anim = 10_000 + 2 * n;
        let before = cache_state().1;
        for (i, &who) in folk.iter().enumerate() {
            let d = dress(&g, who, sim::Facing::Right, true, (100 + 4 * n as i32, 100));
            with_cell(&d, g.tile, |_, _| ());
            if d.stance.now != last[i].0 {
                last[i] = (d.stance.now, g.anim);
            }
            assert!(n == 0 || g.anim - last[i].1 <= 8, "person {i} stands frozen");
        }
        let drawn = cache_state().1 - before;
        assert!(n == 0 || drawn <= fresh(g.tile), "{drawn} new figures in frame {n}");
    }
}
