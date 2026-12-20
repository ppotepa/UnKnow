//! The network's input vector built from the context's records (packet 5S1).
//!
//! One vector, one fixed order, integer fixed point. The first 69 places are the inputs the
//! network had before, each at a fixed position (three blocks, a block is zero when the decision
//! is not of that kind); the rest is a summary of the context's records. Every summary is a
//! count, a sum, a maximum or a minimum over the records, so the order of the records changes
//! nothing (the property the fingerprint of 3S6 has). The network does not read this vector yet:
//! 5S2 and 5S3 do; compare mode still feeds it `features_with` as before.
//!
//! | at | width | content |
//! |----|-------|---------|
//! | 0 (`WEIGH_AT`) | 39 | the weighing's inputs of `minds.rs` (`FEATURES`) |
//! | 39 (`SPEAK_AT`) | 12 | the speak decision's inputs (`SPEAK_FEATURES`) |
//! | 51 (`HEADS_AT`) | 18 | the head features of `mind::heads` (`HEAD_FEATURES`) |
//! | 69 (`CTX_AT`) | 13 | records of each kind, over the kind's cap (0..1), in the order of `context::NAMES` |
//! | +13 | 8 | relations: mean of liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion (-1..1) |
//! | +21 | 8 | relations: the same eight, largest (-1..1) |
//! | +29 | 2 | relations: least liking, least trust (-1..1); 0 with no relation |
//! | +31 | 2 | the facing: present (bit), familiarity (0..1) |
//! | +33 | 2 | near: share not busy (0..1), nearest distance over 5 tiles (1 with nobody near) |
//! | +35 | 3 | needs: strongest, mean, how many press at 50 or more over six (0..1) |
//! | +38 | 2 | feelings: strongest, mean (0..1) |
//! | +40 | 6 | open records of each kind (offer, request, question, promise, pledge, loan) over 8 |
//! | +46 | 4 | heard: addressed to me, clarity below 34, 34 to 66, 67 and over, each over 3 |
//! | +50 | 4 | recalled: sureness below 34, 34 to 66, 67 and over, and told or rumoured, each over 3 |
//! | +54 | 4 | now: minute of the day over 1440, season over 3, silence over ten minutes, cooldown over ten minutes |
//! | +58 | 3 | candidates: largest urgency, largest relevance, mean cost (0..1) |
//! | +61 | 6 | self: things held over 8, the five traits (0..1) |
//! | +67 | 2 | the place is open (bit), all records over 64 |

use kernel::fx::Fx;
use lingua::mcl::{OpenKind, Record, Source};
use lingua::mcl::Context;

use crate::context::{kind_of, CAPS, KINDS};

/// The version of the layout; a change of any position or meaning raises it.
pub const VERSION: u16 = 1;
pub const WEIGH_AT: usize = 0;
pub const WEIGH_N: usize = super::FEATURES;
pub const SPEAK_AT: usize = WEIGH_AT + WEIGH_N;
pub const SPEAK_N: usize = super::SPEAK_FEATURES;
pub const HEADS_AT: usize = SPEAK_AT + SPEAK_N;
pub const HEADS_N: usize = super::HEAD_FEATURES;
/// Where the summary of the context begins.
pub const CTX_AT: usize = HEADS_AT + HEADS_N;
/// The summary's width.
pub const CTX_N: usize = 69;
/// The length of the vector.
pub const LEN: usize = CTX_AT + CTX_N;

/// The inputs the network had before, by the decision they belong to; a block not given is zero.
#[derive(Clone, Copy, Default)]
pub struct Old<'a> {
    pub weighing: Option<&'a [Fx]>,
    pub speak: Option<&'a [Fx]>,
    pub heads: Option<&'a [Fx]>,
}

fn ratio(n: i64, d: i64) -> Fx {
    if d <= 0 {
        return Fx::ZERO;
    }
    Fx((n.clamp(0, d) * 65_536 / d) as i32)
}

/// A value from -100 to 100 as -1..1.
fn signed(v: i64) -> Fx {
    Fx((v.clamp(-100, 100) * 65_536 / 100) as i32)
}

fn band(v: u8) -> usize {
    match v {
        0..=33 => 0,
        34..=66 => 1,
        _ => 2,
    }
}

fn open_at(k: OpenKind) -> usize {
    match k {
        OpenKind::Offer => 0,
        OpenKind::Request => 1,
        OpenKind::Question => 2,
        OpenKind::Promise => 3,
        OpenKind::Pledge => 4,
        OpenKind::Loan => 5,
    }
}

/// The input vector of a decision: the old blocks at their places, then the summary of `ctx`.
pub fn inputs(ctx: &Context, old: Old) -> Vec<Fx> {
    let mut x = vec![Fx::ZERO; LEN];
    for (at, n, block) in [(WEIGH_AT, WEIGH_N, old.weighing), (SPEAK_AT, SPEAK_N, old.speak), (HEADS_AT, HEADS_N, old.heads)] {
        if let Some(b) = block {
            debug_assert_eq!(b.len(), n);
            x[at..at + n.min(b.len())].copy_from_slice(&b[..n.min(b.len())]);
        }
    }
    let mut count = [0i64; KINDS];
    let (mut rel_n, mut rel_sum, mut rel_max) = (0i64, [0i64; 8], [i64::MIN; 8]);
    let (mut min_like, mut min_trust) = (i64::MAX, i64::MAX);
    let (mut facing, mut fam) = (false, 0i64);
    let (mut near_free, mut near_nearest) = (0i64, i64::MAX);
    let (mut need_max, mut need_sum, mut need_hard) = (0i64, 0i64, 0i64);
    let (mut feel_max, mut feel_sum) = (0i64, 0i64);
    let mut open = [0i64; 6];
    let (mut heard_addr, mut heard_band) = (0i64, [0i64; 3]);
    let (mut mem_band, mut mem_told) = ([0i64; 3], 0i64);
    let (mut minute, mut season, mut silence, mut cooldown) = (0i64, 0i64, 0i64, 0i64);
    let (mut urg, mut rel, mut cost_sum) = (0i64, 0i64, 0i64);
    let (mut holds, mut traits) = (0i64, [0i64; 5]);
    let mut place_open = false;
    for r in &ctx.records {
        count[kind_of(r)] += 1;
        match r {
            Record::SelfRec { holds: h, traits: t, .. } => {
                holds = h.len() as i64;
                traits = t.map(i64::from);
            }
            Record::Facing { familiarity, .. } => {
                facing = true;
                fam = i64::from(*familiarity);
            }
            Record::Near { busy, distance, .. } => {
                near_free += i64::from(!*busy);
                near_nearest = near_nearest.min(i64::from(*distance));
            }
            Record::Place { open, .. } => place_open |= *open,
            Record::Heard { clarity, addressed, .. } => {
                heard_addr += i64::from(*addressed);
                heard_band[band(*clarity)] += 1;
            }
            Record::Memory { sureness, source, .. } => {
                mem_band[band(*sureness)] += 1;
                mem_told += i64::from(matches!(source, Source::Told(_) | Source::Rumour));
            }
            Record::Relation { liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion, .. } => {
                rel_n += 1;
                for (i, v) in [liking, trust, familiarity, respect, resentment, obligation, reliability, suspicion].into_iter().enumerate() {
                    let v = i64::from(*v);
                    rel_sum[i] += v;
                    rel_max[i] = rel_max[i].max(v);
                }
                min_like = min_like.min(i64::from(*liking));
                min_trust = min_trust.min(i64::from(*trust));
            }
            Record::Open { kind, .. } => open[open_at(*kind)] += 1,
            Record::Need { pressure, .. } => {
                let p = i64::from(*pressure);
                need_max = need_max.max(p);
                need_sum += p;
                need_hard += i64::from(p >= 50);
            }
            Record::Feeling { strength, .. } => {
                feel_max = feel_max.max(i64::from(*strength));
                feel_sum += i64::from(*strength);
            }
            Record::Now { minute: m, season: s, silence: si, cooldown: c, .. } => {
                minute = i64::from(*m);
                season = i64::from(*s);
                silence = i64::from(*si);
                cooldown = i64::from(*c);
            }
            Record::Candidate { urgency, relevance, cost, .. } => {
                urg = urg.max(i64::from(*urgency));
                rel = rel.max(i64::from(*relevance));
                cost_sum += i64::from(*cost);
            }
            Record::Thing { .. } => {}
        }
    }
    let mut at = CTX_AT;
    let mut put = |v: Fx| {
        x[at] = v;
        at += 1;
    };
    for k in 0..KINDS {
        put(ratio(count[k], CAPS[k] as i64));
    }
    for i in 0..8 {
        put(if rel_n > 0 { signed(rel_sum[i] / rel_n) } else { Fx::ZERO });
    }
    for i in 0..8 {
        put(if rel_n > 0 { signed(rel_max[i]) } else { Fx::ZERO });
    }
    put(if rel_n > 0 { signed(min_like) } else { Fx::ZERO });
    put(if rel_n > 0 { signed(min_trust) } else { Fx::ZERO });
    put(if facing { Fx::ONE } else { Fx::ZERO });
    put(ratio(fam, 100));
    let near_n = count[2];
    put(ratio(near_free, near_n));
    put(if near_n > 0 { ratio(near_nearest, 5) } else { Fx::ONE });
    put(ratio(need_max, 100));
    put(ratio(need_sum, 100 * count[9].max(1)));
    put(ratio(need_hard, 6));
    put(ratio(feel_max, 100));
    put(ratio(feel_sum, 100 * count[10].max(1)));
    for n in open {
        put(ratio(n, 8));
    }
    put(ratio(heard_addr, 3));
    for n in heard_band {
        put(ratio(n, 3));
    }
    for n in mem_band {
        put(ratio(n, 3));
    }
    put(ratio(mem_told, 3));
    put(ratio(minute, 1440));
    put(ratio(season, 3));
    put(ratio(silence, 10));
    put(ratio(cooldown, 10));
    put(ratio(urg, 100));
    put(ratio(rel, 100));
    put(ratio(cost_sum, 100 * count[12].max(1)));
    put(ratio(holds, 8));
    for t in traits {
        put(ratio(t, 100));
    }
    put(if place_open { Fx::ONE } else { Fx::ZERO });
    put(ratio(ctx.records.len() as i64, 64));
    debug_assert_eq!(at, LEN);
    x
}

#[cfg(test)]
mod hidden_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::PRINTS;
    use crate::minds::{Config, Mode};
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Params, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    /// A town of 16 run for whole days with organic speech; the contexts of its decisions are kept.
    fn run(seed: u64, days: u32, cfg: Option<Config>) -> (u64, Vec<String>) {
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
        for _ in 0..days * 24 * 60 {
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

    /// 200 contexts: the recorded ones of a run, then the same with records dropped from the end.
    fn contexts() -> Vec<Context> {
        PRINTS.with(|p| p.borrow_mut().clear());
        run(1, 10, None);
        let rec = PRINTS.with(|p| p.borrow().clone());
        assert!(rec.len() >= 40, "{}", rec.len());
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

    /// Old blocks of values that depend on the context, so a wrong position shows.
    fn old_blocks(c: &Context) -> ([Fx; WEIGH_N], [Fx; SPEAK_N], [Fx; HEADS_N]) {
        let f = c.fingerprint();
        let v = |i: usize| Fx(((f >> (i % 40)) as i32 & 0xffff) + i as i32 + 1);
        (std::array::from_fn(v), std::array::from_fn(|i| v(i + 7)), std::array::from_fn(|i| v(i + 13)))
    }

    #[test]
    fn old_inputs_sit_at_their_places() {
        // The positions of the old inputs: the weighing's 39 at 0, the speak decision's 12 at 39,
        // the 18 head features at 51; the summary of the context from 69.
        assert_eq!((WEIGH_AT, SPEAK_AT, HEADS_AT, CTX_AT), (0, 39, 51, 69));
        assert_eq!(LEN, 69 + CTX_N);
        let all = contexts();
        assert_eq!(all.len(), 200);
        for c in &all {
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

    /// The speak and head blocks are what the real functions give, not arrays made up for the test.
    #[test]
    fn speak_and_head_blocks_are_the_real_functions() {
        use crate::minds::{speak_input, LineKind, SpeakFeatures};
        use mind::heads::{self, at, Feats};
        let all = contexts();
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

    #[test]
    fn reordering_records_changes_no_input() {
        let mut state = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |n: usize| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 33) as usize) % n
        };
        for c in contexts() {
            let (w, s, h) = old_blocks(&c);
            let old = Old { weighing: Some(&w), speak: Some(&s), heads: Some(&h) };
            let base = inputs(&c, old);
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

    #[test]
    fn vector_is_deterministic() {
        let a = contexts();
        let b = contexts();
        assert_eq!(a, b);
        for (c, d) in a.iter().zip(&b) {
            assert_eq!(inputs(c, Old::default()), inputs(d, Old::default()));
        }
        // The summary says something: not all contexts give one vector, and a vector has nonzero places.
        let first = inputs(&a[0], Old::default());
        assert!(a.iter().any(|c| inputs(c, Old::default()) != first));
        assert!(first[CTX_AT..].iter().any(|v| *v != Fx::ZERO));
        assert_eq!(VERSION, 1);
    }

    fn run_wide(seed: u64, days: u32, mode: Mode, intents: bool) -> (u64, Vec<String>, crate::minds::IntentTally, (u32, u32)) {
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
        for _ in 0..days * 24 * 60 {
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

    /// Compare mode with the net reading the whole vector and deciding: counted, never taken.
    #[test]
    fn compare_mode_reads_the_vector_and_changes_no_rule_decision() {
        for seed in 1..=3 {
            let (_, rules) = run(seed, 3, None);
            let (_, cmp, tally, (agreed, total)) = run_wide(seed, 3, Mode::Compare, true);
            assert_eq!(bare(&rules), bare(&cmp), "seed {seed}");
            assert!(tally.decisions > 0 && tally.decisions == total, "{tally:?} {total}");
            assert!(agreed <= total);
        }
    }

    mod slow {
        use super::*;

        /// The net decides in play on 5 seeds: deterministic, healthy, with the differences counted.
        #[test]
        fn the_net_decides_in_a_town_and_the_differences_are_counted() {
            let days: u32 = std::env::var("S2_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(5);
            // The seeds are independent whole-town runs; each worker thread owns its thread-locals.
            let report = golden::par((1..=5u64).collect(), |seed| {
                let (h1, r1, t1, _) = run_wide(seed, days, Mode::Net, true);
                let (h2, r2, t2, _) = run_wide(seed, days, Mode::Net, true);
                assert_eq!((h1, &r1, t1), (h2, &r2, t2), "seed {seed} is not deterministic");
                let (_, rules) = run(seed, days, None);
                assert!(!r1.is_empty() && !rules.is_empty());
                assert!(t1.decisions > 0, "seed {seed}: the net decided nothing");
                assert!(t1.fell_back < t1.decisions, "seed {seed}: the rules refused every choice");
                format!("seed {seed}: decisions {} differs {} fell_back {} records net {} rules {}", t1.decisions, t1.differs, t1.fell_back, r1.len(), rules.len())
            });
            println!("{}", report.join("\n"));
        }
    }

    #[test]
    fn compare_mode_runs() {
        for seed in 1..=3 {
            let (_, rules) = run(seed, 3, None);
            let (_, cmp) = run(seed, 3, Some(Config::with(Mode::Compare, false)));
            assert!(!rules.is_empty());
            let bare = |r: &[String]| r.iter().map(|l| l.split('|').enumerate().filter(|(i, _)| *i != 1).map(|(_, f)| f).collect::<Vec<_>>().join("|")).collect::<Vec<_>>();
            assert_eq!(bare(&rules), bare(&cmp), "seed {seed}: compare mode changed a rule decision");
        }
    }

    /// A town run with the speech pointers on or off; the hash, the records and what was counted.
    fn run_pointing(seed: u64, days: u32, on: bool) -> (u64, Vec<String>, crate::minds::speech::PickTally, Option<crate::minds::speech::PickNote>) {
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
        for _ in 0..days * 24 * 60 {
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

    /// The choices are record ids; the same records in another order choose the same records.
    #[test]
    fn speech_pointers_choose_record_ids_and_not_by_order() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = |n: usize| {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 33) as usize) % n
        };
        let mut m = crate::minds::Minds::new(Config::with(Mode::Compare, false), 3, 16);
        let (mut acts, mut tos, mut abouts, mut speaks) = (0, 0, 0, 0);
        for (n, c) in contexts().into_iter().enumerate() {
            let who = kernel::PersonId((n % 16) as u32);
            let feats = [mind::heads::Feats::new().set(mind::heads::at::URGENCY, Fx::from_ratio((n % 9) as i32, 10))];
            m.head_scores(who, &feats, 1);
            let p = m.pick_speech(who, &c);
            assert_eq!(p, m.pick_speech(who, &c), "not deterministic");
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

    /// In play, pointing is counted and changes nothing; off, it counts nothing.
    #[test]
    fn speech_pointing_in_play_changes_nothing_and_is_counted() {
        for seed in 1..=2 {
            let (h0, r0, t0, n0) = run_pointing(seed, 3, false);
            let (h1, r1, t1, n1) = run_pointing(seed, 3, true);
            let (h2, r2, t2, _) = run_pointing(seed, 3, true);
            assert_eq!(t0, Default::default());
            assert!(n0.is_none());
            assert_eq!((h0, &r0), (h1, &r1), "seed {seed}: pointing moved the run");
            assert_eq!((h1, &r1, t1), (h2, &r2, t2), "seed {seed}: not deterministic");
            assert!(t1.picks > 0 && t1.with_listener <= t1.picks && n1.is_some(), "{t1:?}");
            println!("seed {seed}: {t1:?}");
        }
    }
}
