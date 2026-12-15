//! The cost of reading what a mind holds (docs/lingua.md 13.9 section 4, steps 4L1p and 4L1b).
//! Before 4L1b `all_held` converted every belief of a mind from its frame to a claim at each
//! call (258 to 468 microseconds over 200 beliefs); since 4L1b the store holds `Held`, a read
//! borrows (`held_of`, `with_held`) and `all_held` is a clone. Ignored by default; run in release:
//! `cargo test --release -p know --test bench_all_held -- --ignored --nocapture`.
use kernel::{GameTime, PersonId, Unit};
use know::claim::Claim;
use know::{Held, Minds};
use world::{Evidence, Frame, Ref, Verb, When};

fn mind_of(n: u32) -> Minds {
    let mut m = Minds::new(2);
    let who = PersonId(0);
    for i in 0..n {
        let frame = Frame::new(Verb::Flee).agent(Ref::Person(PersonId(i % 40 + 1))).on(When::Day(i));
        m.learn_held(who, Held { claim: Claim::from_frame(&frame), confidence: Unit::from_percent(80), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(u64::from(i) * 60), worn: 0 });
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
fn the_borrowed_read_and_the_copy_give_every_belief_in_the_same_order() {
    let m = mind_of(200);
    let who = PersonId(0);
    let held = m.all_held(who);
    assert_eq!(held.len(), m.held_of(who).len());
    assert_eq!(held, m.held_of(who));
    assert_eq!(m.with_held(who, |h| h.len()), held.len());
    assert!(held.len() >= 100, "the mind holds many beliefs: {}", held.len());
}

#[test]
#[ignore]
fn reads_timed_over_a_mind_of_200_beliefs() {
    let m = mind_of(200);
    let who = PersonId(0);
    let n = m.held_of(who).len();
    let mut sink = 0usize;
    let all = median(1000, || sink += m.all_held(who).len());
    let borrowed = median(1000, || sink += m.held_of(who).len());
    let with = median(1000, || sink += m.with_held(who, |h| h.iter().filter(|b| b.hops == 1).count()));
    eprintln!("a mind of {n} beliefs, median of 1000 calls: all_held (a clone) {all} ns ({} ns a belief), held_of().len() {borrowed} ns, with_held scanning every belief {with} ns", all / n.max(1) as u128);
    assert!(sink > 0);
}
