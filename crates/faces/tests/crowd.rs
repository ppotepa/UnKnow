//! What a crowd of six costs over 300 frames, by the counters of `faces::folk`, and what painting them on new threads
//! costs. One test, so that nothing else counts at the same time.

use art::people::{Action, Person};
use faces::folk::{counts, Crowd, Folk, Known, Shown};
use faces::Stance;
use std::time::Instant;

/// Six people for 300 frames at 60 a second, three new poses a frame at most, as the game asked for.
fn run(known: &[Known], action: Action) -> (u64, f64, Folk) {
    let before = counts().poses;
    let mut crowd = Crowd::new();
    let began = Instant::now();
    let mut last = None;
    for frame in 0..300_u32 {
        let passed = if action == Action::Walk { f64::from(frame) * 1.4 / 60.0 } else { 0.0 };
        let people: Vec<Shown> = known
            .iter()
            .enumerate()
            .map(|(i, who)| Shown { id: i as u32, who, stance: Stance::at(0, action), at: [i as f64 * 2.0, 0.0, passed], turn: 0.0, passed, clock: f64::from(frame) / 60.0, hauls: false, with: None, on: None })
            .collect();
        last = Some(crowd.folk(&people, 3));
    }
    (counts().poses - before, began.elapsed().as_secs_f64() * 1000.0 / 300.0, last.unwrap())
}

#[test]
fn what_a_crowd_of_six_costs() {
    let known: Vec<Known> = (0..6_u64).map(|i| Known::new(&Person::from_seed(i * 7 + 1), i)).collect();
    let (standing, ms, folk) = run(&known, Action::Idle);
    println!("standing: {standing} poses, {ms:.3} ms a frame");
    let (walking, ms, _) = run(&known, Action::Walk);
    println!("walking: {walking} poses, {ms:.3} ms a frame");
    let (before, began) = (counts(), Instant::now());
    // as the painter does: new helpers at every picture
    for _ in 0..4 {
        let mats = folk.world.mats.clone();
        std::thread::spawn(move || {
            for tex in mats.iter().filter_map(|m| m.tex.as_ref()) {
                let mut hit = solid::Hit { m: 0, l: 0.0, px: 0.01, x: 0.0, y: 0.0, z: 0.0 };
                tex(10.0, 0.5, &mut hit);
            }
        })
        .join()
        .unwrap();
    }
    let after = counts();
    let painted = began.elapsed().as_secs_f64() * 1000.0 / 24.0;
    println!("four new threads: {} figures, {painted:.3} ms each, {} style reads; all: {after:?}", after.scenes - before.scenes, after.styles - before.styles);
    // a style was once read on every new thread. Five seconds are 40 beats of each who stands, and who walks goes
    // through the 24 steps of a cycle of the legs
    assert!(standing <= 6 * 40, "standing built {standing} poses");
    assert!(walking <= 6 * 24, "walking built {walking} poses");
    // the drawings of a pose cannot go from one thread to another: every new thread makes them again
    assert!(after.scenes - before.scenes <= 24);
    assert_eq!(after.styles, 1, "the style file is read once");
}
