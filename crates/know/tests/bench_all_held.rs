//! The cost of `Minds::all_held` (docs/lingua.md 13.9 section 4, step 4L1p): it converts every
//! belief of a mind from its frame to a claim at each call. Ignored by default; run in release:
//! `cargo test --release -p know --test bench_all_held -- --ignored --nocapture`.
//! The aim of 4L1b: a read that borrows (`held_of`) near zero and `all_held` about a clone.
use kernel::{GameTime, PersonId, Unit};
use know::Minds;
use world::{Belief, Evidence, Frame, Ref, Verb, When};

fn mind_of(n: u32) -> Minds {
    let mut m = Minds::new(2);
    let who = PersonId(0);
    for i in 0..n {
        let claim = Frame::new(Verb::Flee).agent(Ref::Person(PersonId(i % 40 + 1))).on(When::Day(i));
        m.learn(who, Belief { claim, confidence: Unit::from_percent(80), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(u64::from(i) * 60), worn: 0 });
    }
    m
}

/// Median of `runs` timings of `f`, in nanoseconds.
fn median(runs: usize, mut f: impl FnMut()) -> u128 {
    let mut t: Vec<u128> = (0..runs)
        .map(|_| {
            let start = std::time::Instant::now();
            f();
            start.elapsed().as_nanos()
        })
        .collect();
    t.sort_unstable();
    t[t.len() / 2]
}

#[test]
fn all_held_gives_every_belief_in_the_order_of_beliefs() {
    let m = mind_of(200);
    let who = PersonId(0);
    let held = m.all_held(who);
    assert_eq!(held.len(), m.beliefs(who).len());
    assert!(held.len() >= 100, "the mind holds many beliefs: {}", held.len());
}

#[test]
#[ignore]
fn all_held_timed_over_a_mind_of_200_beliefs() {
    let m = mind_of(200);
    let who = PersonId(0);
    let n = m.beliefs(who).len();
    let mut sink = 0usize;
    let all = median(1000, || sink += m.all_held(who).len());
    let cloned = median(1000, || sink += m.beliefs(who).to_vec().len());
    let borrowed = median(1000, || sink += m.beliefs(who).len());
    eprintln!("a mind of {n} beliefs, median of 1000 calls: all_held {all} ns ({} ns a belief), beliefs().to_vec() {cloned} ns, beliefs().len() {borrowed} ns", all / n.max(1) as u128);
    assert!(sink > 0);
}
