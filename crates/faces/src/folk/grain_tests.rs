use super::grain::{Grain, FAR, NEAR};
use super::pose::{Key, Spec};
use super::*;
use art::people::{Action, Person};
use std::collections::HashSet;

/// Seconds of one frame.
const FRAME: f64 = 1.0 / 60.0;

fn folk_of() -> Vec<Known> {
    (0..12).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect()
}

fn shown<'a>(id: u32, who: &'a Known, action: Action) -> Shown<'a> {
    Shown { id, who, stance: Stance::at(0, action), at: [f64::from(id), 0.0, 0.0], turn: 0.0, passed: 0.0, clock: 0.0, hauls: false, with: None, on: None }
}

/// The keys of one who stands, frame by frame.
fn over_time(who: &Known, action: Action, grain: Grain, frames: u32) -> Vec<Key> {
    (0..frames).map(|frame| Spec::new(&Shown { clock: f64::from(frame) * FRAME, ..shown(0, who, action) }, None, grain).key()).collect()
}

#[test]
fn a_cycle_of_walking_has_the_poses_of_its_grain() {
    let known = folk_of();
    for (grain, poses) in [(NEAR, 24), (FAR, 12)] {
        let keys: HashSet<Key> = (0..4000).map(|n| Spec::new(&Shown { passed: f64::from(n) * 0.005, ..shown(0, &known[0], Action::Walk) }, None, grain).key()).collect();
        assert_eq!(keys.len(), poses);
    }
}

#[test]
fn the_ground_of_a_pose_is_within_half_a_step_of_the_ground_passed() {
    /// Metres between two places looked at.
    const FINE: f64 = 0.001;
    let known = folk_of();
    for who in &known {
        for grain in [NEAR, FAR] {
            let (mut before, mut changes, mut most) = (None::<Key>, Vec::new(), 0.0_f64);
            for n in 0..8000 {
                let passed = f64::from(n) * FINE;
                let spec = Spec::new(&Shown { passed, ..shown(0, who, Action::Walk) }, None, grain);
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
}

#[test]
fn who_stands_near_changes_pose_often_and_far_seldom_but_still_does() {
    let known = folk_of();
    // ten seconds; people have their own tempo, so the rate is asked of all of them together and less of each
    for (grain, all, each) in [(NEAR, 40, 25), (FAR, 10, 6)] {
        let mut sum = 0;
        for who in &known {
            let keys = over_time(who, Action::Idle, grain, 600);
            let changes = keys.windows(2).filter(|two| two[0] != two[1]).count();
            assert!(changes >= each, "{changes} changes in ten seconds");
            sum += changes;
        }
        assert!(sum >= all * known.len(), "{sum} changes of {} people in ten seconds", known.len());
    }
}

#[test]
fn a_loop_comes_back_to_its_first_pose_after_its_rounds() {
    let known = folk_of();
    for grain in [NEAR, FAR] {
        for (action, poses) in [(Action::Idle, grain.still * grain.rounds), (Action::Hammer, grain.looped), (Action::Serve, grain.looped * 4)] {
            let mut keys = over_time(&known[0], action, grain, 3600);
            keys.dedup();
            let poses = usize::from(poses);
            assert_eq!(keys.iter().take(poses).collect::<HashSet<_>>().len(), poses, "{action:?}");
            assert!(keys.len() > poses && keys.iter().zip(&keys[poses..]).all(|(a, b)| a == b), "{action:?}");
        }
    }
}

#[test]
fn a_near_and_a_far_pose_of_one_moment_have_different_keys() {
    let known = folk_of();
    for action in [Action::Idle, Action::Walk, Action::Hammer] {
        let one = shown(0, &known[0], action);
        assert!(Spec::new(&one, None, NEAR).key() != Spec::new(&one, None, FAR).key(), "{action:?}");
    }
}

#[test]
fn who_walks_alone_has_the_next_step_wished_for_and_who_walks_in_company_has_not() {
    let known = folk_of();
    let waits = Watch { player: 0, far: 1e9, near: 1e9, complete: true };
    let goes = Watch { complete: false, ..waits };
    let wished = |people: &[Shown]| {
        let mut crowd = Crowd::new();
        crowd.folk_for(people, &waits);
        crowd.worker.as_ref().unwrap().hold(true);
        crowd.folk_for(people, &goes);
        crowd.worker.as_ref().unwrap().queued()
    };
    let alone = shown(0, &known[0], Action::Walk);
    let next = Spec::new(&alone, None, NEAR).ahead().expect("who walks has a next step").key();
    assert!(wished(std::slice::from_ref(&alone)) == [next]);
    let company = [0, 1].map(|id| Shown { with: Some(With { id: id ^ 1, bond: Bond::default(), share: 1.0 }), ..shown(id, &known[id as usize], Action::Walk) });
    assert!(Spec::new(&company[0], Some(&company[1]), NEAR).ahead().is_none());
    assert!(wished(&company).is_empty());
}
