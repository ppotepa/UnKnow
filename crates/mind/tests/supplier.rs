//! Preregistered supplier experiment (packet L3 of docs/overmind.md).
//!
//! One person chooses between supplier A and supplier B. The reliability reverses at trial 200.
//! The protocol was fixed before the run (its document, removed on 2026-12-15, is in the git history); do not tune it after seeing results.
//! Everything is a pure function of the seed: no clock, no files, no floating point.
//! Dev seeds 1..=16 decide the hypotheses; held-out seeds 101..=116 are only reported.

use kernel::{chance, draw_below, Fx, Hash64, Unit};
use mind::{Learner, Mask, MindId, MindState, Module, Outcome, Prediction, Profile, Topology};
use std::ops::{Range, RangeInclusive};

const TRIALS: u32 = 400;
const REVERSAL: u32 = 200;
const DEV: RangeInclusive<u64> = 1..=16;
const HELD_OUT: RangeInclusive<u64> = 101..=116;
const STREAM_INPUT: u16 = 0x5349;
const STREAM_DELIVERY: u16 = 0x5344;

/// The three conditions of the protocol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cond {
    /// Frozen: `Learner::Off`, outcomes observed.
    Off,
    /// Contextual bandit at rate 1/16, outcomes observed.
    Bandit,
    /// Bandit learner, but `observe` is never called; predictions expire.
    Silent,
}

const CONDS: [Cond; 3] = [Cond::Off, Cond::Bandit, Cond::Silent];

impl Cond {
    fn learner(self) -> Learner {
        match self {
            Cond::Off => Learner::Off,
            Cond::Bandit | Cond::Silent => Learner::Bandit {
                rate: Fx::from_ratio(1, 16),
            },
        }
    }

    fn observes(self) -> bool {
        self != Cond::Silent
    }
}

/// Delivery probability of supplier `s` (0 = A, 1 = B) at trial `t`: A is 0.8 then 0.3, B the reverse.
fn p_success(s: u8, t: u32) -> Unit {
    let good = Unit::from_percent(80);
    let bad = Unit::from_percent(30);
    let before = t < REVERSAL;
    if (s == 0) == before {
        good
    } else {
        bad
    }
}

/// The supplier that really delivers more often at trial `t`.
fn better(t: u32) -> u8 {
    if t < REVERSAL {
        0
    } else {
        1
    }
}

/// Fixed context (every input 1/2) plus a small per-trial draw of at most 1/8.
fn inputs(seed: u64, t: u32, n: usize) -> Vec<Fx> {
    (0..n)
        .map(|i| {
            let noise = draw_below(seed, STREAM_INPUT, 1, t as u64, i as u64, 9) as i32 - 4;
            Fx::from_ratio(1, 2) + Fx::from_ratio(noise, 32)
        })
        .collect()
}

fn topo(seed: u64) -> Topology {
    Topology::build(Profile::P64, seed)
}

fn digest(m: &MindState) -> u64 {
    let mut h = Hash64::new();
    m.digest(&mut h);
    h.finish()
}

/// What one run did, trial by trial.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Run {
    choices: Vec<u8>,
    delivered: Vec<bool>,
    credited: u32,
}

/// One person: its seed, its mind and what it did.
#[derive(Clone, Debug)]
struct Sim {
    seed: u64,
    mind: MindState,
    run: Run,
}

impl Sim {
    fn new(t: &Topology, seed: u64, who: u32) -> Sim {
        Sim {
            seed,
            mind: MindState::new(t, seed, MindId(who)),
            run: Run::default(),
        }
    }

    /// Steps the mind, chooses (ties go to output 0) and records the prediction for the choice.
    fn decide(&mut self, t: &Topology, now: u32) -> u16 {
        self.mind.expire(now);
        let x = inputs(self.seed, now, t.profile().inputs as usize);
        self.mind.step(t, &x, &Mask::none());
        let s = self.mind.scores(t, &Mask::none());
        let k = u16::from(s[1] > s[0]);
        let ex = t.range(Module::Executive);
        let e = ex.len();
        let features = (0..e)
            .map(|j| ((k as usize * e + j) as u32, self.mind.h[ex.start + j]))
            .collect();
        self.mind.expect(Prediction {
            decision: now as u64,
            output: k,
            expect: s[k as usize],
            features,
            expires: now,
        });
        self.run.choices.push(k as u8);
        k
    }

    /// Draws the delivery of the chosen supplier and, if the person sees it, observes the outcome.
    fn resolve(&mut self, t: &Topology, now: u32, k: u16, cond: Cond) {
        let p = p_success(k as u8, now);
        let delivered = chance(self.seed, STREAM_DELIVERY, 1, now as u64, k as u64, p);
        self.run.delivered.push(delivered);
        if cond.observes() {
            let value = if delivered { Fx::ONE } else { -Fx::ONE };
            let o = Outcome {
                id: now as u64 + 1,
                decision: now as u64,
                value,
            };
            if self.mind.observe(t, &o, &cond.learner(), now).is_some() {
                self.run.credited += 1;
            }
        }
    }

    fn trial(&mut self, t: &Topology, now: u32, cond: Cond) {
        let k = self.decide(t, now);
        self.resolve(t, now, k, cond);
    }

    fn play(&mut self, t: &Topology, from: u32, to: u32, cond: Cond) {
        for now in from..to {
            self.trial(t, now, cond);
        }
    }
}

/// Whole-run measures; percentages are integers, the readout delta is in thousandths of one.
#[derive(Clone, Copy, Debug, Default)]
struct Measures {
    rate_early: i64,
    rate_late: i64,
    best_early: i64,
    best_late: i64,
    best_after: i64,
    mad_milli: i64,
    credited: i64,
    updates: i64,
}

fn delivered_in(run: &Run, r: Range<usize>) -> usize {
    r.filter(|&i| run.delivered[i]).count()
}

fn best_in(run: &Run, r: Range<usize>) -> usize {
    r.filter(|&i| run.choices[i] == better(i as u32)).count()
}

fn percent(hits: usize, total: usize) -> i64 {
    (hits * 100 / total) as i64
}

fn measure(t: &Topology, sim: &Sim) -> Measures {
    let run = &sim.run;
    let ex = t.range(Module::Executive).len();
    let size = t.profile().outputs as i64 * ex as i64;
    let total_abs: i64 = sim
        .mind
        .deltas()
        .iter()
        .map(|(_, d)| d.0.unsigned_abs() as i64)
        .sum();
    Measures {
        rate_early: percent(delivered_in(run, 100..200), 100),
        rate_late: percent(delivered_in(run, 300..400), 100),
        best_early: percent(best_in(run, 100..200), 100),
        best_late: percent(best_in(run, 300..400), 100),
        best_after: percent(best_in(run, 200..250), 50),
        mad_milli: total_abs * 1000 / (size * 65536),
        credited: run.credited as i64,
        updates: sim.mind.updates() as i64,
    }
}

/// Plays one person through all 400 trials under one condition.
fn run_cond(seed: u64, cond: Cond) -> (Sim, Measures) {
    let t = topo(seed);
    let mut s = Sim::new(&t, seed, 1);
    s.play(&t, 0, TRIALS, cond);
    let m = measure(&t, &s);
    (s, m)
}

fn mean(rows: &[Measures], f: impl Fn(&Measures) -> i64) -> i64 {
    rows.iter().map(&f).sum::<i64>() / rows.len() as i64
}

/// Prints every seed of a group and the means per condition, then the Bandit-over-Off win counts.
fn report(name: &str, seeds: RangeInclusive<u64>) -> Vec<[Measures; 3]> {
    let rows: Vec<[Measures; 3]> = seeds
        .clone()
        .map(|seed| CONDS.map(|c| run_cond(seed, c).1))
        .collect();
    for (seed, r) in seeds.zip(&rows) {
        for (c, m) in CONDS.iter().zip(r) {
            println!(
                "{name} seed={seed:3} {c:<7?} rate100={:3} rate300={:3} best100={:3} best300={:3} \
                 best200_249={:3} mad_milli={:4} credited={:3} updates={:3}",
                m.rate_early,
                m.rate_late,
                m.best_early,
                m.best_late,
                m.best_after,
                m.mad_milli,
                m.credited,
                m.updates
            );
        }
    }
    for (i, c) in CONDS.iter().enumerate() {
        let col: Vec<Measures> = rows.iter().map(|r| r[i]).collect();
        println!(
            "{name} MEAN {c:<7?} rate100={} rate300={} best100={} best300={} best200_249={} mad_milli={} credited={} updates={}",
            mean(&col, |m| m.rate_early),
            mean(&col, |m| m.rate_late),
            mean(&col, |m| m.best_early),
            mean(&col, |m| m.best_late),
            mean(&col, |m| m.best_after),
            mean(&col, |m| m.mad_milli),
            mean(&col, |m| m.credited),
            mean(&col, |m| m.updates),
        );
    }
    let wins = |f: fn(&Measures) -> i64| rows.iter().filter(|r| f(&r[1]) > f(&r[0])).count();
    println!(
        "{name} Bandit>Off seeds: rate100={} rate300={} best300={} (of {})",
        wins(|m| m.rate_early),
        wins(|m| m.rate_late),
        wins(|m| m.best_late),
        rows.len()
    );
    rows
}

#[test]
fn report_dev_and_held_out() {
    // Printed only. Held-out seeds are never used to decide any hypothesis.
    report("DEV", DEV);
    report("HELD", HELD_OUT);
}

#[test]
fn h1_off_and_unobserved_change_nothing_and_choose_alike() {
    for seed in DEV {
        let (off, _) = run_cond(seed, Cond::Off);
        let (silent, _) = run_cond(seed, Cond::Silent);
        assert!(
            off.mind.deltas().is_empty(),
            "seed {seed}: Off changed a readout delta"
        );
        assert!(
            silent.mind.deltas().is_empty(),
            "seed {seed}: unobserved run changed a readout delta"
        );
        assert_eq!(off.mind.updates(), 0, "seed {seed}");
        assert_eq!(silent.mind.updates(), 0, "seed {seed}");
        assert_eq!(off.run.credited, 0, "seed {seed}");
        assert_eq!(silent.run.credited, 0, "seed {seed}");
        assert_eq!(
            off.run.choices, silent.run.choices,
            "seed {seed}: choices differ"
        );
        assert_eq!(
            off.run.delivered, silent.run.delivered,
            "seed {seed}: deliveries differ"
        );
    }
}

#[test]
#[ignore = "hypothesis failed: Bandit beats Off on 7 of 16 dev seeds (needs 12); frozen Off already picks the better supplier on 9 seeds"]
fn h2_bandit_delivers_more_than_off_before_reversal() {
    let wins = DEV
        .filter(|&seed| {
            let (_, b) = run_cond(seed, Cond::Bandit);
            let (_, o) = run_cond(seed, Cond::Off);
            b.rate_early > o.rate_early
        })
        .count();
    println!("H2 dev: Bandit delivery 100-199 above Off on {wins} of 16 seeds");
    assert!(
        wins >= 12,
        "Bandit beats Off on only {wins} of 16 dev seeds"
    );
}

#[test]
fn h3_bandit_recovers_the_better_supplier_after_reversal() {
    let (mut late, mut after) = (0usize, 0usize);
    for seed in DEV {
        let (s, _) = run_cond(seed, Cond::Bandit);
        late += best_in(&s.run, 300..400);
        after += best_in(&s.run, 200..250);
    }
    // Shares over 16 seeds: late / (16 * 100) against after / (16 * 50), compared exactly.
    println!(
        "H3 dev: better-supplier share pooled: trials 200-249 {}%, trials 300-399 {}%",
        after * 100 / 800,
        late * 100 / 1600
    );
    assert!(late * 800 > after * 1600, "share 300-399 not above 200-249");
}

#[test]
fn h4_personal_learning_stays_personal() {
    for seed in DEV {
        let t = topo(seed);
        // Two minds from one topology, interleaved trial by trial. Only A may observe.
        let run_pair = |a_cond: Cond| {
            let mut a = Sim::new(&t, seed, 1);
            let mut b = Sim::new(&t, seed, 2);
            for now in 0..TRIALS {
                a.trial(&t, now, a_cond);
                b.trial(&t, now, Cond::Silent);
            }
            (a, b)
        };
        let (_, b_control) = run_pair(Cond::Off);
        let (a_learns, b_treated) = run_pair(Cond::Bandit);
        assert!(
            !a_learns.mind.deltas().is_empty(),
            "seed {seed}: the learning mind did not learn"
        );
        assert_eq!(
            digest(&b_treated.mind),
            digest(&b_control.mind),
            "seed {seed}: the other mind changed"
        );
        assert!(
            b_treated.mind.deltas().is_empty(),
            "seed {seed}: the other mind has a delta"
        );
    }
}

#[test]
fn h5_save_and_resume_matches_uninterrupted_run() {
    const SAVE_AT: u32 = 150;
    for seed in DEV {
        let t = topo(seed);
        let mut full = Sim::new(&t, seed, 1);
        full.play(&t, 0, TRIALS, Cond::Bandit);

        // Save at trial 150 after the choice and before the outcome, so a pending prediction is saved.
        let mut first = Sim::new(&t, seed, 1);
        first.play(&t, 0, SAVE_AT, Cond::Bandit);
        let k = first.decide(&t, SAVE_AT);
        let mut bytes = Vec::new();
        first.mind.encode(&mut bytes);
        let restored = MindState::decode_for(&bytes, &t).expect("decode for the experiment topology");
        assert_eq!(
            restored, first.mind,
            "seed {seed}: round trip changed the mind"
        );
        let mut resumed = Sim {
            seed,
            mind: restored,
            run: first.run.clone(),
        };
        resumed.resolve(&t, SAVE_AT, k, Cond::Bandit);
        resumed.play(&t, SAVE_AT + 1, TRIALS, Cond::Bandit);

        assert_eq!(resumed.run, full.run, "seed {seed}: resumed run differs");
        assert_eq!(resumed.mind, full.mind, "seed {seed}: resumed mind differs");
        assert_eq!(
            digest(&resumed.mind),
            digest(&full.mind),
            "seed {seed}: digest differs"
        );
    }
}
