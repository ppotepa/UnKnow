use crate::*;
use kernel::{draw, Fx, Hash64};

const SEED: u64 = 77;

fn topo() -> Topology {
    Topology::build(Profile::P64, SEED)
}

fn input(t: &Topology) -> Vec<Fx> {
    (0..t.profile().inputs as i32).map(|i| Fx::from_ratio((i * 13) % 17 - 8, 8)).collect()
}

fn run(t: &Topology, s: &mut MindState, steps: usize, mask: &Mask) {
    let x = input(t);
    for _ in 0..steps {
        s.step(t, &x, mask);
    }
}

fn dig(s: &MindState) -> u64 {
    let mut h = Hash64::new();
    s.digest(&mut h);
    h.finish()
}

fn bytes(s: &MindState) -> Vec<u8> {
    let mut v = Vec::new();
    s.encode(&mut v);
    v
}

fn feats(t: &Topology, s: &MindState, k: usize) -> Vec<(u32, Fx)> {
    let ex = t.range(Module::Executive);
    (0..ex.len()).map(|j| ((k * ex.len() + j) as u32, s.h[ex.start + j])).collect()
}

fn pred(decision: u64, output: u16, expect: Fx, features: Vec<(u32, Fx)>, expires: u32) -> Prediction {
    Prediction { decision, output, expect, features, expires }
}

#[test]
fn same_seed_same_bytes_and_persons_differ() {
    let (a, b) = (topo(), topo());
    assert_eq!(a.hash(), b.hash());
    assert_ne!(a.hash(), Topology::build(Profile::P64, SEED + 1).hash());
    let mut x = MindState::new(&a, 5, MindId(1));
    let mut y = MindState::new(&b, 5, MindId(1));
    run(&a, &mut x, 5, &Mask::none());
    run(&b, &mut y, 5, &Mask::none());
    assert_eq!(bytes(&x), bytes(&y));
    let z = MindState::new(&a, 5, MindId(2));
    assert_ne!(MindState::new(&a, 5, MindId(1)).h, z.h);
    let mut t2 = topo();
    t2.prior[0] = t2.prior[0] + Fx(1);
    assert_ne!(t2.hash(), a.hash());
}

#[test]
fn no_shared_mutable_buffer() {
    let t = topo();
    let mut a = MindState::new(&t, 1, MindId(1));
    let b = a.clone();
    let before = dig(&b);
    run(&t, &mut a, 3, &Mask::none());
    assert_eq!(dig(&b), before);
    assert_ne!(dig(&a), before);
}

#[test]
fn golden_activations() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(9));
    run(&t, &mut s, 10, &Mask::none());
    assert!(s.h.iter().all(|v| v.abs() <= Fx::ONE));
    assert!(s.h.iter().any(|v| *v != Fx::ZERO));
    assert_eq!(t.hash(), 4189624112570682755, "topology hash pin");
    assert_eq!(dig(&s), 11913694379654403698, "state digest pin");
}

#[test]
fn masked_module_is_zero_and_executive_matters() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(3));
    let mask = Mask::none().off(Module::Emotion).off(Module::Executive);
    run(&t, &mut s, 6, &mask);
    for m in [Module::Emotion, Module::Executive] {
        assert!(t.range(m).all(|u| s.h[u] == Fx::ZERO));
    }
    assert!(s.scores(&t, &mask).iter().all(|v| *v == Fx::ZERO));
    let mut u = MindState::new(&t, 1, MindId(3));
    run(&t, &mut u, 6, &Mask::none());
    assert_ne!(u.scores(&t, &Mask::none()), u.scores(&t, &Mask::none().off(Module::Executive)));
    assert!(u.explain(&t, 2).parts.len() <= 8);
}

fn busy(t: &Topology) -> MindState {
    let mut s = MindState::new(t, 1, MindId(4));
    run(t, &mut s, 10, &Mask::none());
    s.expect(pred(1, 2, Fx::ZERO, feats(t, &s, 2), 100));
    s.expect(pred(2, 3, Fx::ONE, vec![(5, Fx::from_ratio(1, 3))], 50));
    let td = Learner::Td { rate: Fx::ONE, gamma: Fx::from_ratio(9, 10), lambda: Fx::from_ratio(9, 10) };
    s.observe(t, &Outcome { id: 11, decision: 1, value: Fx::ONE }, &td, 10).unwrap();
    s
}

#[test]
fn round_trip_and_errors() {
    let t = topo();
    let s = busy(&t);
    assert!(s.pending_len() == 1 && !s.trace().is_empty() && !s.credited().is_empty());
    let b = bytes(&s);
    assert_eq!(MindState::decode(&b).unwrap(), s);
    assert_eq!(MindState::decode_for(&b, &t).unwrap(), s);
    let other = Topology::build(Profile::P128, SEED);
    assert_eq!(MindState::decode_for(&b, &other), Err(Bad::Corrupt));
    let mut invalid = s.clone();
    invalid.delta = vec![(u32::MAX, Fx::ONE)];
    assert_eq!(MindState::decode_for(&bytes(&invalid), &t), Err(Bad::Corrupt));
    for n in 0..b.len() {
        assert_eq!(MindState::decode(&b[..n]), Err(Bad::Short), "{n}");
    }
    let mut v = b.clone();
    v[0] ^= 1;
    assert_eq!(MindState::decode(&v), Err(Bad::Version));
    let mut v = b.clone();
    v.push(0);
    assert_eq!(MindState::decode(&v), Err(Bad::Corrupt));
    let mut v = b.clone();
    v[4 + 3] = 0x7f;
    assert_eq!(MindState::decode(&v), Err(Bad::Corrupt));
}

#[test]
fn off_and_frozen_never_change_parameters() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(1));
    run(&t, &mut s, 10, &Mask::none());
    let f = feats(&t, &s, 1);
    s.expect(pred(1, 1, Fx::ZERO, f.clone(), 9));
    let before = bytes(&s);
    let o = Outcome { id: 1, decision: 1, value: Fx::ONE };
    assert!(s.observe(&t, &o, &Learner::Off, 0).is_none());
    assert_eq!(bytes(&s), before);
    let bandit = Learner::Bandit { rate: Fx::ONE };
    let u = s.observe_masked(&t, &o, &bandit, 0, &Mask::none().freeze(Module::Executive)).unwrap();
    assert!(u.applied.is_empty() && s.deltas().is_empty());
}

#[test]
fn bandit_moves_scores_and_back() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(1));
    run(&t, &mut s, 10, &Mask::none());
    let l = Learner::Bandit { rate: Fx::ONE };
    let k = 4;
    let mut id = 0;
    for target in [Fx::from_ratio(1, 2), Fx::from_ratio(-1, 2)] {
        let start = (s.scores(&t, &Mask::none())[k] - target).abs();
        for _ in 0..50 {
            id += 1;
            let e = s.scores(&t, &Mask::none())[k];
            s.expect(pred(id, k as u16, e, feats(&t, &s, k), 1000));
            assert!(s.observe(&t, &Outcome { id, decision: id, value: target }, &l, 1).is_some());
        }
        let end = (s.scores(&t, &Mask::none())[k] - target).abs();
        assert!(end < start, "{end:?} {start:?}");
        println!("bandit {start:?} -> {end:?}");
    }
}

#[test]
fn duplicate_and_expired_outcomes() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(1));
    run(&t, &mut s, 10, &Mask::none());
    let l = Learner::Bandit { rate: Fx::from_ratio(1, 2) };
    s.expect(pred(1, 1, Fx::ZERO, feats(&t, &s, 1), 10));
    s.expect(pred(2, 1, Fx::ZERO, feats(&t, &s, 1), 10));
    let o = Outcome { id: 7, decision: 1, value: Fx::ONE };
    assert!(s.observe(&t, &o, &l, 1).is_some());
    let once = bytes(&s);
    assert!(s.observe(&t, &o, &l, 1).is_none());
    assert!(s.observe(&t, &Outcome { id: 7, decision: 2, value: Fx::ONE }, &l, 1).is_none());
    assert_eq!(bytes(&s), once);
    assert_eq!(s.expire(11), 1);
    assert!(s.observe(&t, &Outcome { id: 8, decision: 2, value: Fx::ONE }, &l, 11).is_none());
    assert_eq!(bytes(&s), {
        let mut c = s.clone();
        c.expire(11);
        bytes(&c)
    });
}

#[test]
fn bounds_hold_over_random_updates() {
    let t = topo();
    let mut s = MindState::new(&t, 1, MindId(1));
    run(&t, &mut s, 10, &Mask::none());
    let size = t.profile().outputs as u64 * t.range(Module::Executive).len() as u64;
    let step = Fx::from_ratio(1, 16);
    for n in 0..10_000u64 {
        let l = if n % 2 == 0 {
            Learner::Bandit { rate: Fx::ONE }
        } else {
            Learner::Td { rate: Fx::ONE, gamma: Fx::from_ratio(9, 10), lambda: Fx::from_ratio(1, 2) }
        };
        let r = |a| draw(3, 9, n, a, 0);
        let features: Vec<(u32, Fx)> =
            (0..4).map(|a| ((r(a) % size) as u32, Fx(((r(a + 10) >> 48) as i32 - 32768) * 2))).collect();
        s.expect(pred(n, 0, Fx(((r(20) >> 48) as i32 - 32768) * 2), features, n as u32 + 5));
        let value = Fx(((r(21) >> 48) as i32 - 32768) * 4);
        if let Some(u) = s.observe(&t, &Outcome { id: n, decision: n, value }, &l, n as u32) {
            assert!(u.applied.iter().all(|(_, d)| d.abs() <= step));
        }
        if n % 50 == 0 {
            s.relax(Fx::from_ratio(1, 8));
        }
        assert!(s.deltas().iter().all(|(i, d)| (*i as u64) < size && d.abs() <= Fx::from_ratio(1, 2)));
        assert!(s.credited().len() <= 64 && s.trace().len() <= 64);
    }
    assert!(s.credited_evicted() > 0);
    assert!(MindState::decode(&bytes(&s)).is_ok());
}

#[test]
fn cost_counter() {
    for p in [Profile::P64, Profile::P128, Profile::P256] {
        let t = Topology::build(p, 1);
        assert_eq!(t.edges(), p.units as usize * p.degree as usize);
        let total: usize = Module::ALL.iter().map(|m| t.range(*m).len()).sum();
        assert_eq!(total, t.units());
        println!("N={} d={} N*d={}", p.units, p.degree, t.edges());
    }
}

mod train_tests {
    use crate::train::*;
    use crate::{Profile, Topology};
    use kernel::Fx;

    fn profile() -> Profile {
        Profile { inputs: 138, ..Profile::P64 }
    }

    /// A data set where the reward depends on the option and one input: learnable.
    fn data(people: u32) -> Dataset {
        let mut d = Dataset::default();
        for who in 0..people {
            let mut records = Vec::new();
            for day in 0..30u32 {
                let level = ((who * 7 + day * 13) % 10) as i32;
                let kind = ((who + day) % 3) as u16;
                let sign = if kind == 0 { 1 } else { -1 };
                let reward = Fx(sign * (level - 4) * 4000);
                records.push(Record { x: vec![(104, Fx(level * 6000)), (105 + kind, Fx(30000))], kind, reward });
            }
            d.sequences.push(Sequence { who, records });
        }
        d
    }

    fn settings() -> Settings {
        Settings { profile: profile(), seed: 7, epochs: 6, rate: Fx(1 << 11) }
    }

    #[test]
    fn same_data_and_seed_give_the_same_weights() {
        let (a, _) = train(&settings(), &data(12));
        let (b, _) = train(&settings(), &data(12));
        assert_eq!(a, b);
        assert_eq!(a.hash(), b.hash());
        let (c, _) = train(&Settings { seed: 8, ..settings() }, &data(12));
        assert_ne!(a.hash(), c.hash(), "another seed, another table");
    }

    #[test]
    fn training_lowers_the_error_on_held_out_people() {
        let (tr, held) = data(16).split();
        assert!(!held.sequences.is_empty() && !tr.sequences.is_empty());
        let (w, curve) = train(&settings(), &tr);
        assert!(curve.last().unwrap().sq_err < curve[0].sq_err, "train error falls");
        let t = Topology::build(w.profile, w.seed);
        let before = evaluate(&t, w.seed, &held, t.readout());
        let after = evaluate(&t, w.seed, &held, &w.prior);
        assert!(after.sq_err < before.sq_err, "held out: {} -> {}", before.sq_err, after.sq_err);
    }

    #[test]
    fn weights_round_trip_and_load_into_a_topology() {
        let (w, _) = train(&settings(), &data(8));
        let text = w.encode();
        assert_eq!(Weights::decode(&text).unwrap(), w);
        let t = Topology::with_weights(&w).unwrap();
        assert_eq!(t.readout(), &w.prior[..]);
        assert_ne!(t.hash(), Topology::build(w.profile, w.seed).hash(), "the trained table changes the topology's hash");
        let flipped = text.replacen('1', "2", 3);
        assert!(Weights::decode(&flipped).is_err() || flipped == text);
        assert!(Weights::decode(&text.replace("UKW 1", "UKW 2")).is_err());
        let bad = Weights { seed: w.seed + 1, ..w.clone() };
        assert!(Weights::decode(&text.replace(&format!("seed {}", w.seed), &format!("seed {}", bad.seed))).is_err(), "checksum covers the seed");
    }

    #[test]
    fn a_table_of_the_wrong_size_is_refused() {
        let (w, _) = train(&settings(), &data(4));
        let small = Weights { prior: w.prior[1..].to_vec(), ..w };
        assert!(Topology::with_weights(&small).is_err());
    }

    #[test]
    fn data_round_trips_and_bad_lines_are_refused() {
        let d = data(3);
        assert_eq!(Dataset::decode(&d.encode()).unwrap(), d);
        assert!(Dataset::decode("R 1 2\n").is_err());
        assert!(Dataset::decode("S 1\nR x 2\n").is_err());
        assert!(Dataset::decode("X\n").is_err());
    }

    #[test]
    fn a_trained_table_scores_differently_from_the_prior_in_a_running_mind() {
        use crate::{Mask, MindId, MindState};
        let (w, _) = train(&settings(), &data(8));
        let (t0, t1) = (Topology::build(w.profile, w.seed), Topology::with_weights(&w).unwrap());
        let (mut a, mut b) = (MindState::new(&t0, w.seed, MindId(1)), MindState::new(&t1, w.seed, MindId(1)));
        let x: Vec<Fx> = (0..138).map(|i| Fx(if i == 104 { 40000 } else { 0 })).collect();
        for _ in 0..4 {
            a.step(&t0, &x, &Mask::none());
            b.step(&t1, &x, &Mask::none());
        }
        assert_eq!(a.h, b.h, "the recurrence is untouched");
        assert_ne!(a.scores(&t0, &Mask::none()), b.scores(&t1, &Mask::none()));
    }

    #[test]
    fn small_steps_are_not_biased_one_way() {
        // Equal and opposite errors must move a weight equal and opposite amounts.
        let (r, h) = (Fx(64), Fx(3000));
        let up = super::super::train::step_of_for_tests(r, Fx(900), h);
        let down = super::super::train::step_of_for_tests(r, Fx(-900), h);
        assert_eq!(up.0, -down.0);
    }

    #[test]
    fn weights_for_another_profile_or_seed_are_refused() {
        let (w, _) = train(&settings(), &data(4));
        assert!(Topology::load_for(w.profile, w.seed, &w).is_ok());
        assert!(Topology::load_for(w.profile, w.seed + 1, &w).is_err());
        assert!(Topology::load_for(Profile::P128, w.seed, &w).is_err());
    }

    #[test]
    fn a_hostile_header_is_refused_without_allocating() {
        let t = "UKW 1\nprofile 64 8 138 16\nseed 1\ncount 18446744073709551615\nhash 0\n";
        assert!(Weights::decode(t).is_err());
        assert!(Weights::decode("UKW 1\nprofile 70000 8 138 16\nseed 1\ncount 1\n1\nhash 0\n").is_err());
        assert!(Weights::decode("UKW 1\nprofile 64 300 138 16\nseed 1\ncount 1\n1\nhash 0\n").is_err());
    }

    #[test]
    fn the_score_does_not_saturate_on_a_large_data_set() {
        let sc = Score { records: 4_000_000_000, sq_err: 4_000_000_000u128 << 30, sq_zero: 4_000_000_000u128 << 31 };
        assert_eq!(sc.mse_micro(), 250_000);
        assert_eq!(sc.zero_micro(), 500_000);
    }
}
