use super::*;
use crate::context::PRINTS;
use crate::minds::{Config, Mode};
use crate::{Board, Ctx, Life};
use kernel::Unit;
use overmind::{Persona, Society};
use sim::Sim;
use std::sync::OnceLock;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

const DAY: u32 = 24 * 60;
/// The minutes the quick siblings of the `slow::` tests run their towns.
const SHORT: u32 = 3 * 60;

/// A town of 16 run for some minutes with organic speech; the contexts of its decisions are kept.
fn run(seed: u64, minutes: u32, cfg: Option<Config>) -> (u64, Vec<String>) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    soc.enable_affect();
    let mut life = Life::new(&sim, &mut soc);
    if let Some(c) = cfg {
        life.set_minds(crate::minds::Minds::new(c, seed, sim.world().people.len()));
    }
    life.record_choices(true);
    life.set_living(&sim);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        for t in &timed {
            life.happening(t, None, &mut cx);
        }
        life.tick(&mut cx);
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            life.morning(&mut cx);
        }
        life.take();
    }
    let hash = crate::domain_hash(&sim, &soc, &life, &board);
    (hash, life.take_records())
}

/// The rule decisions of the town of a seed after three days, run once for all the tests that compare with them.
fn rules_of_three_days(seed: u64) -> &'static [String] {
    static RUNS: [OnceLock<Vec<String>>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    RUNS[seed as usize - 1].get_or_init(|| run(seed, 3 * DAY, None).1)
}

/// 200 contexts: the recorded ones of a run, then the same with records dropped from the end.
fn contexts_of(minutes: u32, at_least: usize) -> Vec<Context> {
    PRINTS.with(|p| p.borrow_mut().clear());
    run(1, minutes, None);
    let rec = PRINTS.with(|p| p.borrow().clone());
    assert!(rec.len() >= at_least, "{}", rec.len());
    let mut out = rec.clone();
    let mut cut = 1;
    while out.len() < 200 {
        for c in &rec {
            if out.len() >= 200 {
                break;
            }
            let mut d = c.clone();
            d.records.truncate(d.records.len().saturating_sub(cut));
            out.push(d);
        }
        cut += 1;
    }
    out.truncate(200);
    out
}

/// The contexts of ten days, run once for all the tests that read them.
fn contexts() -> &'static [Context] {
    static TEN_DAYS: OnceLock<Vec<Context>> = OnceLock::new();
    TEN_DAYS.get_or_init(|| contexts_of(10 * DAY, 40))
}

/// The contexts of the short run of the quick tests.
fn short_contexts() -> &'static [Context] {
    static SHORT_RUN: OnceLock<Vec<Context>> = OnceLock::new();
    SHORT_RUN.get_or_init(|| contexts_of(SHORT, 1))
}

/// Old blocks of values that depend on the context, so a wrong position shows.
fn old_blocks(c: &Context) -> ([Fx; WEIGH_N], [Fx; SPEAK_N], [Fx; HEADS_N]) {
    let f = c.fingerprint();
    let v = |i: usize| Fx(((f >> (i % 40)) as i32 & 0xffff) + i as i32 + 1);
    (std::array::from_fn(v), std::array::from_fn(|i| v(i + 7)), std::array::from_fn(|i| v(i + 13)))
}

fn check_old_inputs_sit_at_their_places(all: &[Context]) {
    // The positions of the old inputs: the weighing's 39 at 0, the speak decision's 12 at 39,
    // the 18 head features at 51; the summary of the context from 69.
    assert_eq!((WEIGH_AT, SPEAK_AT, HEADS_AT, CTX_AT), (0, 39, 51, 69));
    assert_eq!(LEN, 69 + CTX_N);
    assert_eq!(all.len(), 200);
    for c in all {
        let (w, s, h) = old_blocks(c);
        let x = inputs(c, Old { weighing: Some(&w), speak: Some(&s), heads: Some(&h) });
        assert_eq!(x.len(), LEN);
        for i in 0..WEIGH_N {
            assert_eq!(x[WEIGH_AT + i], w[i], "weighing input {i}");
        }
        for i in 0..SPEAK_N {
            assert_eq!(x[SPEAK_AT + i], s[i], "speak input {i}");
        }
        for i in 0..HEADS_N {
            assert_eq!(x[HEADS_AT + i], h[i], "head input {i}");
        }
        // Blocks not given are zero, and the summary does not depend on the old blocks.
        let bare = inputs(c, Old::default());
        assert!(bare[..CTX_AT].iter().all(|v| *v == Fx::ZERO));
        assert_eq!(bare[CTX_AT..], x[CTX_AT..]);
        assert!(x[CTX_AT..].iter().all(|v| v.0 >= -65_536 && v.0 <= 65_536));
    }
    // And the weighing block is the old computation itself.
    let w = crate::minds::features(&crate::minds::tests::weighing(1));
    let x = inputs(&all[0], Old { weighing: Some(&w), ..Old::default() });
    assert_eq!(&x[..WEIGH_N], &w[..]);
}

fn check_speak_and_head_blocks_are_the_real_functions(all: &[Context]) {
    use crate::minds::{speak_input, LineKind, SpeakFeatures};
    use mind::heads::{self, at, Feats};
    let kinds = [LineKind::Greeting, LineKind::Question, LineKind::Request, LineKind::Other];
    for (i, c) in all.iter().enumerate() {
        let sf = SpeakFeatures { willing: (i * 7 % 101) as u8, familiarity: (i * 13 % 101) as u8, addressed: i % 2 == 0, kind: kinds[i % 4], arousal: (i * 3 % 101) as u8, hunger: (i * 11 % 101) as u8, work_pressing: i % 3 == 0, since_secs: (i % 5 != 0).then(|| (i * 97 % 900) as u32) };
        let speak = speak_input(&sf);
        assert_eq!(speak.len(), crate::minds::SPEAK_FEATURES);
        let a = Feats::new().set(at::AVAILABLE, Fx::from_ratio((i % 7) as i32, 8)).set(at::COOLDOWN, Fx::from_ratio((i % 3) as i32, 4));
        let b = Feats::new().set(at::NEARNESS, Fx::from_ratio(-((i % 5) as i32), 8)).set(at::COOLDOWN, Fx::from_ratio(1, 2)).unknown(at::AVAILABLE);
        let head = heads::context(&[a, b]);
        assert_eq!(head.len(), crate::minds::HEAD_FEATURES);
        let x = inputs(c, Old { weighing: None, speak: Some(&speak), heads: Some(&head) });
        assert_eq!(&x[SPEAK_AT..SPEAK_AT + SPEAK_N], &speak[..], "speak block {i}");
        assert_eq!(&x[HEADS_AT..HEADS_AT + HEADS_N], &head[..], "head block {i}");
        assert!(x[..WEIGH_N].iter().all(|v| *v == Fx::ZERO));
        assert_eq!(x[CTX_AT..], inputs(c, Old::default())[CTX_AT..]);
    }
    // The decisions that fill the blocks are the ones the net reads: a mind steps on the head context.
    let h = heads::context(&[Feats::new().set(at::AVAILABLE, Fx::ONE)]);
    assert_eq!(h[at::AVAILABLE], Fx::ONE);
}

fn check_reordering_records_changes_no_input(all: &[Context]) {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) as usize) % n
    };
    for c in all {
        let (w, s, h) = old_blocks(c);
        let old = Old { weighing: Some(&w), speak: Some(&s), heads: Some(&h) };
        let base = inputs(c, old);
        let mut rev = c.clone();
        rev.records.reverse();
        assert_eq!(inputs(&rev, old), base);
        for _ in 0..3 {
            let mut m = c.clone();
            for k in (1..m.records.len()).rev() {
                let j = next(k + 1);
                m.records.swap(k, j);
            }
            assert_eq!(m.fingerprint(), c.fingerprint());
            assert_eq!(inputs(&m, old), base);
        }
    }
}

/// Two runs of one town, made apart.
fn check_vector_is_deterministic(a: &[Context], b: &[Context]) {
    assert_eq!(a, b);
    for (c, d) in a.iter().zip(b) {
        assert_eq!(inputs(c, Old::default()), inputs(d, Old::default()));
    }
    // The summary says something: not all contexts give one vector, and a vector has nonzero places.
    let first = inputs(&a[0], Old::default());
    assert!(a.iter().any(|c| inputs(c, Old::default()) != first));
    assert!(first[CTX_AT..].iter().any(|v| *v != Fx::ZERO));
    assert_eq!(VERSION, 1);
}

fn run_wide(seed: u64, minutes: u32, mode: Mode, intents: bool) -> (u64, Vec<String>, crate::minds::IntentTally, (u32, u32)) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    soc.enable_affect();
    let mut life = Life::new(&sim, &mut soc);
    let mut m = crate::minds::Minds::new(Config::with(mode, false), seed, sim.world().people.len());
    m.read_vector(seed, sim.world().people.len());
    m.decide_intents(intents);
    life.set_minds(m);
    life.record_choices(true);
    life.set_living(&sim);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        for t in &timed {
            life.happening(t, None, &mut cx);
        }
        life.tick(&mut cx);
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            life.morning(&mut cx);
        }
        life.take();
    }
    let hash = crate::domain_hash(&sim, &soc, &life, &board);
    let (tally, agree) = { let m = life.minds.as_ref().unwrap(); (m.intent_tally(), m.compare_agreement()) };
    (hash, life.take_records(), tally, agree)
}

fn bare(r: &[String]) -> Vec<String> {
    r.iter().map(|l| l.split('|').enumerate().filter(|(i, _)| *i != 1).map(|(_, f)| f).collect::<Vec<_>>().join("|")).collect()
}

fn check_compare_reads_the_vector(seed: u64, minutes: u32, rules: &[String]) {
    let (_, cmp, tally, (agreed, total)) = run_wide(seed, minutes, Mode::Compare, true);
    assert_eq!(bare(rules), bare(&cmp), "seed {seed}");
    assert!(tally.decisions > 0 && tally.decisions == total, "{tally:?} {total}");
    assert!(agreed <= total);
}

mod slow {
    use super::*;

    #[test]
    fn old_inputs_sit_at_their_places() {
        check_old_inputs_sit_at_their_places(contexts());
    }

    /// The speak and head blocks are what the real functions give, not arrays made up for the test.
    #[test]
    fn speak_and_head_blocks_are_the_real_functions() {
        check_speak_and_head_blocks_are_the_real_functions(contexts());
    }

    #[test]
    fn reordering_records_changes_no_input() {
        check_reordering_records_changes_no_input(contexts());
    }

    #[test]
    fn vector_is_deterministic() {
        check_vector_is_deterministic(contexts(), &contexts_of(10 * DAY, 40));
    }

    /// The choices are record ids; the same records in another order choose the same records.
    #[test]
    fn speech_pointers_choose_record_ids_and_not_by_order() {
        check_speech_pointers(contexts());
    }

    /// Compare mode with the net reading the whole vector and deciding: counted, never taken.
    #[test]
    fn compare_mode_reads_the_vector_and_changes_no_rule_decision() {
        golden::par(vec![1u64, 2, 3], |seed| check_compare_reads_the_vector(seed, 3 * DAY, rules_of_three_days(seed)));
    }

    #[test]
    fn compare_mode_runs() {
        golden::par(vec![1u64, 2, 3], |seed| check_compare_mode_runs(seed, 3 * DAY, rules_of_three_days(seed)));
    }

    /// In play, pointing is counted and changes nothing; off, it counts nothing.
    #[test]
    fn speech_pointing_in_play_changes_nothing_and_is_counted() {
        golden::par(vec![1u64, 2], |seed| check_speech_pointing_in_play(seed, 3 * DAY));
    }

    /// The net decides in play on 5 seeds: deterministic, healthy, with the differences counted.
    #[test]
    fn the_net_decides_in_a_town_and_the_differences_are_counted() {
        let days: u32 = std::env::var("S2_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
        // The seeds are independent whole-town runs; each worker thread owns its thread-locals.
        let report = golden::par((1..=5u64).collect(), |seed| {
            let (h1, r1, t1, _) = run_wide(seed, days * DAY, Mode::Net, true);
            let (h2, r2, t2, _) = run_wide(seed, days * DAY, Mode::Net, true);
            assert_eq!((h1, &r1, t1), (h2, &r2, t2), "seed {seed} is not deterministic");
            let (_, rules) = run(seed, days * DAY, None);
            assert!(!r1.is_empty() && !rules.is_empty());
            assert!(t1.decisions > 0, "seed {seed}: the net decided nothing");
            assert!(t1.fell_back < t1.decisions, "seed {seed}: the rules refused every choice");
            format!("seed {seed}: decisions {} differs {} fell_back {} records net {} rules {}", t1.decisions, t1.differs, t1.fell_back, r1.len(), rules.len())
        });
        println!("{}", report.join("\n"));
    }
}

fn check_compare_mode_runs(seed: u64, minutes: u32, rules: &[String]) {
    let (_, cmp) = run(seed, minutes, Some(Config::with(Mode::Compare, false)));
    assert!(!rules.is_empty());
    let bare = |r: &[String]| r.iter().map(|l| l.split('|').enumerate().filter(|(i, _)| *i != 1).map(|(_, f)| f).collect::<Vec<_>>().join("|")).collect::<Vec<_>>();
    assert_eq!(bare(rules), bare(&cmp), "seed {seed}: compare mode changed a rule decision");
}

/// A town run with the speech pointers on or off; the hash, the records and what was counted.
fn run_pointing(seed: u64, minutes: u32, on: bool) -> (u64, Vec<String>, crate::minds::speech::PickTally, Option<crate::minds::speech::PickNote>) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    soc.enable_affect();
    let mut life = Life::new(&sim, &mut soc);
    let mut m = crate::minds::Minds::new(Config::with(Mode::Compare, false), seed, sim.world().people.len());
    m.point_speech(on);
    life.set_minds(m);
    life.record_choices(true);
    life.set_living(&sim);
    life.set_speech_mode(crate::organic::SpeechMode::Organic);
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        for t in &timed {
            life.happening(t, None, &mut cx);
        }
        life.tick(&mut cx);
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            life.morning(&mut cx);
        }
        life.take();
    }
    let hash = crate::domain_hash(&sim, &soc, &life, &board);
    let (t, n) = { let m = life.minds.as_ref().unwrap(); (m.pick_tally(), m.last_pick()) };
    (hash, life.take_records(), t, n)
}

fn check_speech_pointers(all: &[Context]) {
    let mut state = 0x2545_f491_4f6c_dd1du64;
    let mut next = |n: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) as usize) % n
    };
    let mut m = crate::minds::Minds::new(Config::with(Mode::Compare, false), 3, 16);
    let (mut acts, mut tos, mut abouts, mut speaks) = (0, 0, 0, 0);
    for (n, c) in all.iter().enumerate() {
        let who = kernel::PersonId((n % 16) as u32);
        let feats = [mind::heads::Feats::new().set(mind::heads::at::URGENCY, Fx::from_ratio((n % 9) as i32, 10))];
        m.head_scores(who, &feats, 1);
        let p = m.pick_speech(who, c);
        assert_eq!(p, m.pick_speech(who, c), "not deterministic");
        // Ids are records of the kind the head points at.
        let kind = |id: Option<u8>| id.map(|i| crate::context::kind_of(&c.records[i as usize]));
        assert!(kind(p.act).is_none_or(|k| k == 12), "act is not a candidate");
        assert!(kind(p.to).is_none_or(|k| k == 1 || k == 2), "to is not a person");
        assert!(kind(p.about).is_none_or(|k| matches!(k, 3 | 5 | 6 | 8 | 9)), "about is not a thing to speak of");
        assert_eq!(p.act.is_none(), !c.records.iter().any(|r| matches!(r, Record::Candidate { .. })));
        acts += p.act.is_some() as u32;
        tos += p.to.is_some() as u32;
        abouts += p.about.is_some() as u32;
        speaks += p.whether as u32;
        let bytes = |id: Option<u8>| id.map(|i| c.records[i as usize].to_bytes());
        let mut d = c.clone();
        for k in (1..d.records.len()).rev() {
            let j = next(k + 1);
            d.records.swap(k, j);
        }
        let q = m.pick_speech(who, &d);
        let bytes_d = |id: Option<u8>| id.map(|i| d.records[i as usize].to_bytes());
        assert_eq!((bytes(p.act), bytes(p.to), bytes(p.about), p.whether, p.when), (bytes_d(q.act), bytes_d(q.to), bytes_d(q.about), q.whether, q.when), "context {n}");
    }
    assert!(acts > 20 && tos > 20 && abouts > 20 && speaks > 0, "{acts} {tos} {abouts} {speaks}");
}

fn check_speech_pointing_in_play(seed: u64, minutes: u32) {
    let (h0, r0, t0, n0) = run_pointing(seed, minutes, false);
    let (h1, r1, t1, n1) = run_pointing(seed, minutes, true);
    let (h2, r2, t2, _) = run_pointing(seed, minutes, true);
    assert_eq!(t0, Default::default());
    assert!(n0.is_none());
    assert_eq!((h0, &r0), (h1, &r1), "seed {seed}: pointing moved the run");
    assert_eq!((h1, &r1, t1), (h2, &r2, t2), "seed {seed}: not deterministic");
    assert!(t1.picks > 0 && t1.with_listener <= t1.picks && n1.is_some(), "{t1:?}");
    println!("seed {seed}: {t1:?}");
}

// The quick siblings: the same properties on a town run for some hours.

#[test]
fn old_inputs_sit_at_their_places_short() {
    check_old_inputs_sit_at_their_places(short_contexts());
}

#[test]
fn speak_and_head_blocks_are_the_real_functions_short() {
    check_speak_and_head_blocks_are_the_real_functions(short_contexts());
}

#[test]
fn reordering_records_changes_no_input_short() {
    check_reordering_records_changes_no_input(short_contexts());
}

#[test]
fn vector_is_deterministic_short() {
    check_vector_is_deterministic(short_contexts(), &contexts_of(SHORT, 1));
}

#[test]
fn speech_pointers_choose_record_ids_and_not_by_order_short() {
    check_speech_pointers(short_contexts());
}

#[test]
fn compare_mode_reads_the_vector_and_changes_no_rule_decision_short() {
    check_compare_reads_the_vector(1, SHORT, &run(1, SHORT, None).1);
}

#[test]
fn compare_mode_runs_short() {
    check_compare_mode_runs(1, SHORT, &run(1, SHORT, None).1);
}

#[test]
fn speech_pointing_in_play_changes_nothing_and_is_counted_short() {
    check_speech_pointing_in_play(1, SHORT);
}
