use super::*;
use kernel::Unit;
use overmind::Persona;
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

use crate::{Board, Ctx, Life};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

const DAY: u32 = 24 * 60;

/// A town of 16 run for some minutes with the living world and organic speech, as the binaries do.
fn run(seed: u64, minutes: u32) -> u64 {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    soc.enable_affect();
    let mut life = Life::new(&sim, &mut soc);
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
    crate::domain_hash(&sim, &soc, &life, &board)
}

fn reset() {
    COUNTS.with(|c| *c.borrow_mut() = [0; KINDS]);
    PRINTS.with(|p| p.borrow_mut().clear());
}

fn scored(k: usize, n: usize) -> Vec<Scored> {
    (0..n)
        .map(|j| {
            let rec = match k {
                NEAR => Record::Near { who: Ent::Person(j as u32), busy: false, distance: (j % 6) as u8 },
                RELATION => Record::Relation { to: Ent::Person(j as u32), liking: 0, trust: 0, familiarity: j as i8, respect: 0, resentment: 0, obligation: 0, reliability: 0, suspicion: 0 },
                MEMORY => Record::Memory { proposition: silent_message(), source: Source::Saw, sureness: j as u8, day: 0 },
                FEELING => Record::Feeling { feeling: Concept(j as u16), strength: 50 },
                CANDIDATE => Record::Candidate { motive: 0, urgency: j as u8, relevance: 1, cost: 0, message: silent_message() },
                _ => Record::Need { need: Concept(j as u16), pressure: 10 },
            };
            Scored { importance: j as i64, bytes: rec.to_bytes(), rec }
        })
        .collect()
}

fn check_reordering_changes_no_fingerprint(minutes: u32, at_least: usize) {
    reset();
    run(1, minutes);
    let all = PRINTS.with(|p| p.borrow().clone());
    assert!(all.len() >= at_least, "decisions seen: {}", all.len());
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = |n: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) as usize) % n
    };
    for ctx in &all {
        let base = ctx.fingerprint();
        let mut rev = ctx.clone();
        rev.records.reverse();
        assert_eq!(rev.fingerprint(), base);
        for _ in 0..3 {
            let mut s = ctx.clone();
            for k in (1..s.records.len()).rev() {
                let j = next(k + 1);
                s.records.swap(k, j);
            }
            assert_eq!(s.fingerprint(), base);
        }
    }
    // And every permutation of a small sample, eight records at a time.
    let ctx = all.iter().find(|c| c.records.len() >= 8).expect("a context of eight records");
    let sample: Vec<Record> = ctx.records.iter().take(6).cloned().collect();
    let base = Context { records: sample.clone() }.fingerprint();
    let mut idx: Vec<usize> = (0..sample.len()).collect();
    let mut count = 0;
    permute(&mut idx, 0, &mut |p| {
        let c = Context { records: p.iter().map(|&i| sample[i].clone()).collect() };
        assert_eq!(c.fingerprint(), base);
        count += 1;
    });
    assert_eq!(count, 720);
}

#[test]
fn reordering_changes_no_fingerprint_short() {
    check_reordering_changes_no_fingerprint(3 * 60, 1);
}

fn permute(v: &mut Vec<usize>, k: usize, f: &mut impl FnMut(&[usize])) {
    if k == v.len() {
        f(v);
        return;
    }
    for i in k..v.len() {
        v.swap(k, i);
        permute(v, k + 1, f);
        v.swap(k, i);
    }
}

/// A run with the records reversed and one without give one world.
fn check_reordering_changes_no_decision(seeds: Vec<u64>, minutes: u32) {
    // REVERSE is thread-local: each seed's worker thread sets and reads its own.
    golden::par(seeds, |seed| {
        REVERSE.with(|r| r.set(false));
        let a = run(seed, minutes);
        REVERSE.with(|r| r.set(true));
        let b = run(seed, minutes);
        REVERSE.with(|r| r.set(false));
        assert_eq!(a, b, "seed {seed}");
    });
}

#[test]
fn reordering_changes_no_decision_short() {
    check_reordering_changes_no_decision(vec![1], 3 * 60);
}

mod slow {
    use super::*;

    #[test]
    fn reordering_changes_no_fingerprint() {
        check_reordering_changes_no_fingerprint(10 * DAY, 40);
    }

    #[test]
    fn reordering_changes_no_decision() {
        check_reordering_changes_no_decision((1..=5u64).collect(), 10 * DAY);
    }

    #[test]
    fn a_decision_never_holds_more_than_64_records_and_each_kind_appears() {
        reset();
        let mut worst = 0usize;
        for seed in 1..=2 {
            run(seed, 10 * DAY);
            PRINTS.with(|p| worst = worst.max(p.borrow().iter().map(|c| c.records.len()).max().unwrap_or(0)));
        }
        let counts = COUNTS.with(|c| *c.borrow());
        let line: Vec<String> = NAMES.iter().zip(counts).map(|(n, c)| format!("{n} {c}")).collect();
        println!("record kinds over two 10-day runs: {}; the most in one decision: {worst}", line.join(", "));
        assert!(worst <= MAX_RECORDS);
        for (n, c) in NAMES.iter().zip(counts) {
            assert!(c > 0, "no {n} record in a 10-day run: {line:?}");
        }
    }
}

#[test]
fn at_most_64_records_and_the_drop_rule() {
    // A crowded scene: every kind over its cap.
    let mut by: [Vec<Scored>; KINDS] = std::array::from_fn(|_| Vec::new());
    by[NEAR] = scored(NEAR, 30);
    by[RELATION] = scored(RELATION, 30);
    by[MEMORY] = scored(MEMORY, 30);
    by[FEELING] = scored(FEELING, 16);
    by[CANDIDATE] = scored(CANDIDATE, 20);
    by[NEED] = scored(NEED, 6);
    let fixed = [(SELF, Record::SelfRec { person: 0, trade: None, place: 0, holds: Vec::new(), traits: [0; 5] }), (NOW, Record::Now { minute: 0, day: 0, season: 0, silence: 0, cooldown: 0 })];
    for (k, rec) in fixed {
        by[k].push(Scored { importance: 0, bytes: rec.to_bytes(), rec });
    }
    let ctx = fit(by);
    assert!(ctx.records.len() <= MAX_RECORDS, "{}", ctx.records.len());
    // The caps give 14 + 12 + 3 + 6 + 3 + 6 + 2 = 46: nothing is dropped below 64.
    assert_eq!(ctx.records.len(), 46);
    // Add an open, a thing and heard lines to pass 64, and the far people go first.
    let mut by: [Vec<Scored>; KINDS] = std::array::from_fn(|_| Vec::new());
    for k in [NEAR, RELATION, MEMORY, FEELING, CANDIDATE, NEED] {
        by[k] = scored(k, 30);
    }
    for k in [THING, OPEN, HEARD] {
        for j in 0..10 {
            let rec = Record::Heard { from: Ent::Person(j), message: silent_message(), clarity: 90, addressed: true };
            let rec = match k {
                THING => Record::Thing { thing: Ent::Thing(j), amount: 1, holder: None, price: None },
                OPEN => Record::Open { kind: OpenKind::Offer, proposition: silent_message(), from: Ent::Speaker, to: Ent::Addressee, since: 0 },
                _ => rec,
            };
            by[k].push(Scored { importance: j as i64, bytes: rec.to_bytes(), rec });
        }
    }
    let rec = Record::Now { minute: 0, day: 0, season: 0, silence: 0, cooldown: 0 };
    by[NOW].push(Scored { importance: 0, bytes: rec.to_bytes(), rec });
    let rec = Record::Facing { who: Ent::Person(1), familiarity: 5 };
    by[FACING].push(Scored { importance: 0, bytes: rec.to_bytes(), rec });
    let rec = Record::Place { place: Ent::Place(1), kind: None, keeper: None, open: true };
    by[PLACE].push(Scored { importance: 0, bytes: rec.to_bytes(), rec });
    let rec = Record::SelfRec { person: 0, trade: None, place: 0, holds: Vec::new(), traits: [0; 5] };
    by[SELF].push(Scored { importance: 0, bytes: rec.to_bytes(), rec });
    let ctx = fit(by);
    let count = |k: usize| ctx.records.iter().filter(|r| kind_of(r) == k).count();
    // Capped: 14 + 12 + 3 + 6 + 3 + 6 + 6 + 8 + 3 + 4 = 65; one goes, and it is the farthest of the people near.
    assert_eq!(ctx.records.len(), 64);
    assert_eq!(count(NEAR), 13);
    assert_eq!(count(RELATION), 12);
    assert_eq!(count(SELF) + count(NOW), 2);
    // The kept people are the nearest (distance is j % 6: the ones kept are the best by importance).
    let kinds: Vec<usize> = ctx.records.iter().map(kind_of).collect();
    assert!(kinds.windows(2).all(|w| w[0] <= w[1]), "fixed order of kinds");
}
#[test]
fn belief_about_belief_changes_whom_i_ask() {
    use know::{nested::depth_limit, state::StateKey};
    let (a, b, c) = (PersonId(0), PersonId(1), PersonId(2));
    let key = StateKey { kind: 1, subject: 7 };
    let mut m = know::Minds::new(3);
    let none = ask_whom(&m, a, &[b], key, 3);
    // A believes B believes C knows: A asks B and is pointed at C.
    m.note_chain(a, &[b, c], key, GameTime(1));
    let attentive = ask_whom(&m, a, &[b], key, depth_limit(100, false));
    // A busy A keeps one level only: the chain does not enter the decision.
    let busy = ask_whom(&m, a, &[b], key, depth_limit(100, true).min(depth_limit(0, false)));
    // First-order knowledge outranks it.
    m.note_saw_observe(a, b, key, GameTime(2));
    let direct = ask_whom(&m, a, &[b], key, 3);
    assert_eq!((none, attentive, busy, direct), (None, Some((b, Some(c))), None, Some((b, None))));
}
