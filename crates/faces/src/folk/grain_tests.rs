use super::pose::{Key, Spec};
use super::*;
use art::people::{Action, Person};
use std::collections::HashSet;

/// Seconds of one frame.
const FRAME: f64 = 1.0 / 60.0;
/// One who waits for every pose, and for whom nobody is far.
const WAITS: Watch = Watch { player: 0, far: 1e9, complete: true, own_eyes: false };

fn folk_of() -> Vec<Known> {
    (0..12).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect()
}

fn shown<'a>(id: u32, who: &'a Known, action: Action) -> Shown<'a> {
    Shown { id, who, stance: Stance::at(0, action), at: [f64::from(id), 0.0, 0.0], turn: 0.0, passed: 0.0, clock: 0.0, hauls: false, with: None, on: None }
}

/// The keys of one who does something in place, frame by frame.
fn over_time(who: &Known, action: Action, frames: u32) -> Vec<Key> {
    (0..frames).map(|frame| Spec::new(&Shown { clock: f64::from(frame) * FRAME, ..shown(0, who, action) }, None, GRAIN).key()).collect()
}

/// One who walks south and turns, frame by frame.
fn walking(who: &Known, frame: u32) -> Shown<'_> {
    let passed = f64::from(frame) * 0.025;
    Shown { clock: f64::from(frame) * FRAME, passed, at: [0.0, 0.0, passed], turn: f64::from(frame) * 3.0, ..shown(0, who, Action::Walk) }
}

#[test]
fn a_cycle_of_walking_has_the_steps_of_the_grain() {
    let known = folk_of();
    let keys: HashSet<Key> = (0..4000).map(|n| Spec::new(&Shown { passed: f64::from(n) * 0.005, ..shown(0, &known[0], Action::Walk) }, None, GRAIN).key()).collect();
    assert_eq!(keys.len(), usize::from(GRAIN.stride));
}

#[test]
fn the_ground_of_a_pose_is_within_half_a_step_of_the_ground_passed() {
    /// Metres between two places looked at.
    const FINE: f64 = 0.001;
    let known = folk_of();
    for who in &known {
        let (mut before, mut changes, mut most) = (None::<Key>, Vec::new(), 0.0_f64);
        for n in 0..8000 {
            let passed = f64::from(n) * FINE;
            let spec = Spec::new(&Shown { passed, ..shown(0, who, Action::Walk) }, None, GRAIN);
            most = most.max(spec.offset.abs());
            let key = spec.key();
            if before.as_ref().is_some_and(|b| *b != key) {
                changes.push(passed);
            }
            before = Some(key);
        }
        let step = (changes[changes.len() - 1] - changes[0]) / (changes.len() - 1) as f64;
        assert!(most <= step / 2.0 + FINE, "{most} m with a step of {step} m");
    }
}

#[test]
fn who_does_something_in_place_has_another_pose_on_every_beat_and_the_same_between() {
    let known = folk_of();
    for action in [Action::Idle, Action::Talk, Action::Listen, Action::Hammer, Action::Serve] {
        for who in &known {
            let keys = over_time(who, action, 600);
            for (frame, two) in keys.windows(2).enumerate() {
                let beats = [frame, frame + 1].map(|f| GRAIN.beat(f as f64 * FRAME));
                assert_eq!(two[0] != two[1], beats[0] != beats[1], "{action:?}, frame {frame}");
            }
        }
    }
}

#[test]
fn what_is_done_in_place_comes_back_to_its_first_pose_after_its_rounds() {
    let known = folk_of();
    for action in [Action::Idle, Action::Hammer, Action::Serve] {
        let steps = usize::from(Spec::new(&shown(0, &known[0], action), None, GRAIN).steps().expect("it goes round"));
        let mut keys = over_time(&known[0], action, 3600);
        keys.dedup();
        assert_eq!(keys.iter().take(steps).collect::<HashSet<_>>().len(), steps, "{action:?}");
        assert!(keys.len() > steps && keys.iter().zip(&keys[steps..]).all(|(a, b)| a == b), "{action:?}");
    }
}

#[test]
fn a_figure_is_another_on_every_beat_and_the_same_between() {
    let known = folk_of();
    let mut crowd = Crowd::new();
    let mut before = None;
    for frame in 0..120 {
        let folk = crowd.folk_for(&[walking(&known[0], frame)], &WAITS);
        let now = (GRAIN.beat(f64::from(frame) * FRAME), folk.anchors[0]);
        if let Some((beat, anchors)) = before {
            assert_eq!(anchors != now.1, beat != now.0, "frame {frame}");
        }
        before = Some(now);
    }
}

#[test]
fn who_jumps_is_shown_at_once_and_a_figure_that_is_not_planted_goes_on_between_beats() {
    let known = folk_of();
    // where the head is, east and south
    let head = |crowd: &mut Crowd, one: Shown| {
        let anchors = crowd.folk_for(&[one], &WAITS).anchors[0];
        [anchors.head[0], anchors.head[2]]
    };
    let mut crowd = Crowd::new();
    let first = head(&mut crowd, walking(&known[0], 0));
    // within the same beat, ten metres to the east
    let jumped = head(&mut crowd, Shown { at: [10.0, 0.0, 0.0], ..walking(&known[0], 1) });
    assert!((jumped[0] - first[0] - 10.0).abs() < 0.5, "{first:?} to {jumped:?}");
    let mut crowd = Crowd::new();
    crowd.grain = Grain { planted: false, ..GRAIN };
    let first = head(&mut crowd, walking(&known[0], 0));
    let next = head(&mut crowd, walking(&known[0], 1));
    assert!((next[1] - first[1] - 0.025).abs() < 1e-9, "{first:?} to {next:?}");
}

#[test]
fn who_is_alone_has_the_poses_ahead_wished_for_and_who_is_in_company_has_not() {
    let known = folk_of();
    let goes = Watch { complete: false, ..WAITS };
    let wished = |people: &[Shown]| {
        let mut crowd = Crowd::new();
        crowd.folk_for(people, &WAITS);
        crowd.worker.as_ref().unwrap().hold(true);
        crowd.folk_for(people, &goes);
        crowd.worker.as_ref().unwrap().queued()
    };
    let ahead = |one: &Shown, reach: u16| -> Vec<Key> { (1..=reach).map(|by| Spec::new(one, None, GRAIN).ahead(by).expect("a pose ahead").key()).collect() };
    let walks = shown(0, &known[0], Action::Walk);
    assert!(wished(std::slice::from_ref(&walks)) == ahead(&walks, u16::from(GRAIN.stride / 3)));
    let stands = shown(0, &known[0], Action::Idle);
    assert!(wished(std::slice::from_ref(&stands)) == ahead(&stands, 1));
    let company = [0, 1].map(|id| Shown { with: Some(With { id: id ^ 1, bond: Bond::default(), share: 1.0, met: false }), ..shown(id, &known[id as usize], Action::Walk) });
    assert!(Spec::new(&company[0], Some(&company[1]), GRAIN).ahead(1).is_none());
    assert!(wished(&company).is_empty());
}

#[test]
fn two_who_stand_turned_to_each_other_have_the_pose_of_the_next_beat_ahead() {
    let known = folk_of();
    let talk = |clock: f64| [0, 1].map(|id| Shown { clock, with: Some(With { id: id ^ 1, bond: Bond::default(), share: 1.0, met: false }), ..shown(id, &known[id as usize], Action::Talk) });
    let (now, next) = (talk(0.0), talk(1.0 / f64::from(GRAIN.fps)));
    for side in 0..2 {
        let ahead = Spec::new(&now[side], Some(&now[1 - side]), GRAIN).ahead(1).expect("two who stand together");
        assert!(ahead.pair.is_some());
        assert!(ahead.key() == Spec::new(&next[side], Some(&next[1 - side]), GRAIN).key(), "side {side}");
    }
    // while they still turn to each other the next pose is not known
    let turning = [0, 1].map(|id| Shown { with: Some(With { id: id ^ 1, bond: Bond::default(), share: 0.5, met: false }), ..shown(id, &known[id as usize], Action::Talk) });
    assert!(Spec::new(&turning[0], Some(&turning[1]), GRAIN).ahead(1).is_none());
}
