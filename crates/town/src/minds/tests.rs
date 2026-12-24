use super::*;
use crate::{Board, Ctx, Life};
use kernel::Unit;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Gist, Params, Who, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

pub(super) fn net(max: u8, mask: Mask, learner: Learner, mode: Mode) -> Config {
    Config { mode, profile: Profile::P64, learner, mask, net_max: max, weights: None }
}

pub(super) const BANDIT: Learner = Learner::Bandit { rate: Fx(1 << 14) };

/// Runs a town of 16 for whole days as the binaries do.
fn go(seed: u64, cfg: Option<Config>, days: u32) -> (u64, Vec<String>, Life) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    if let Some(c) = cfg {
        life.set_minds(Minds::new(c, seed, sim.world().people.len()));
    }
    life.record_choices(true);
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
    let records = life.take_records();
    (hash, records, life)
}

#[test]
fn rules_config_changes_nothing() {
    for seed in 1..=3 {
        let (a, ra, _) = go(seed, None, 3);
        let (b, rb, _) = go(seed, Some(Config::rules()), 3);
        assert_eq!(a, b);
        assert_eq!(ra, rb);
        assert!(!ra.is_empty());
    }
}

/// The records without their policy field.
fn bare(records: &[String]) -> Vec<String> {
    records.iter().map(|r| r.split('|').enumerate().filter(|(i, _)| *i != 1).map(|(_, f)| f).collect::<Vec<_>>().join("|")).collect()
}

#[test]
fn zero_net_equals_rules_and_compare_never_changes() {
    let (mut sum_agreed, mut sum_total) = (0, 0);
    for seed in 1..=3 {
        let (a, ra, _) = go(seed, None, 3);
        let (_, rz, lz) = go(seed, Some(net(0, Mask::none(), Learner::Off, Mode::Net)), 3);
        assert_eq!(bare(&ra), bare(&rz));
        let (agreed, total) = lz.minds.as_ref().unwrap().compare_agreement();
        assert!(total > 0 && agreed == total);
        let (_, rc, lc) = go(seed, Some(net(20, Mask::none(), Learner::Off, Mode::Compare)), 3);
        assert_eq!(ra, rc);
        let (agreed, total) = lc.minds.as_ref().unwrap().compare_agreement();
        assert!(total > 0);
        sum_agreed += agreed;
        sum_total += total;
        let _ = a;
    }
    // One town may agree on all of its decisions by chance; the three together do not.
    assert!(sum_agreed < sum_total, "{sum_agreed}/{sum_total}");
    eprintln!("compare over three seeds: {sum_agreed}/{sum_total}");
}

/// (changed, total) of weighings over seeds 1 to 3, three days each.
fn share(mask: Mask, learner: Learner) -> (u32, u32) {
    let (mut agreed, mut total) = (0, 0);
    for seed in 1..=3 {
        let (_, _, l) = go(seed, Some(net(20, mask, learner, Mode::Net)), 3);
        let (a, t) = l.minds.as_ref().unwrap().compare_agreement();
        agreed += a;
        total += t;
    }
    (total - agreed, total)
}

#[test]
fn net_changes_some_choices_and_the_executive_mask_changes_the_share() {
    let (changed, total) = share(Mask::none(), Learner::Off);
    let (masked, total_masked) = share(Mask::none().off(Module::Executive), Learner::Off);
    eprintln!("changed {changed}/{total}; with the Executive off {masked}/{total_masked}");
    assert!(changed > 0, "{changed}/{total}");
    assert_ne!(changed, masked);
}

#[test]
fn learning_runs_in_a_town_and_is_deterministic() {
    let cfg = net(20, Mask::none(), BANDIT, Mode::Net);
    let (a, ra, la) = go(2, Some(cfg), 3);
    let (b, rb, _) = go(2, Some(cfg), 3);
    assert_eq!((a, &ra), (b, &rb));
    let m = la.minds.as_ref().unwrap();
    let updates: u32 = (0..16).map(|i| m.state(PersonId(i)).unwrap().updates()).sum();
    assert!(updates > 0);
    let (c, _, _) = go(2, Some(net(20, Mask::none(), Learner::Off, Mode::Net)), 3);
    assert_ne!(a, c);
}

pub(crate) fn weighing(who: u32) -> Weighing {
    let claim = know::claim::Claim::from_gist(&Gist::new("Attack").agent(Who::Someone).patient(Who::Person(PersonId(who))));
    Weighing {
        who: PersonId(who),
        claim: claim.clone(),
        press: [90, 0, 20, 30, 40],
        pressure: [50, 20, 30, 10, 60],
        vector: crate::Vector { weight: [60, 40, 50, 30, 70], bias: [0; KINDS] },
        options: vec![Intent::Warn { claim: claim.clone() }, Intent::Post { claim }, Intent::Nothing],
        own: true,
        roll: 0x1234_5678_9abc_def0,
    }
}

/// The check of the rules: the net's choice is among the options, and a refused one is the rules' own.
#[test]
fn the_net_chooses_among_the_options_and_the_rules_check_it() {
    let (mut tried, mut refused, mut differs) = (0, 0, 0);
    for seed in 1..=8u64 {
        let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), seed, 3);
        m.decide_intents(true);
        for who in 0..3u32 {
            for roll in 0..12u64 {
                let mut w = weighing(who);
                w.roll = w.roll.wrapping_mul(roll + 1).wrapping_add(roll);
                w.press[1] = (roll * 9) as u8;
                let (out, _) = m.weigh(&w, &mut Rules, 1);
                let note = m.last_intent().unwrap().clone();
                assert!(!out.is_empty());
                assert!(out.iter().chain(&note.net).all(|c| w.options.contains(&c.intent)), "an answer the rules did not propose");
                assert_eq!(out, note.taken);
                if note.fell_back {
                    refused += 1;
                    assert_eq!(out, note.rules, "a refused choice is the rules'");
                } else {
                    assert_eq!(out, note.net);
                }
                differs += (note.net != note.rules) as u32;
                tried += 1;
            }
        }
        let t = m.intent_tally();
        assert_eq!(t.decisions, 36);
    }
    assert!(differs > 0 && differs < tried, "the net should differ sometimes: {differs}/{tried}");
    assert!(refused < tried, "{refused}/{tried}");
    // Off by default: the same weighings change nothing and count nothing.
    let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 1, 3);
    m.weigh(&weighing(1), &mut Rules, 1);
    assert_eq!(m.intent_tally(), IntentTally::default());
    assert!(m.last_intent().is_none());
}

#[test]
fn the_check_refuses_idleness_against_a_strong_rule_and_a_worthless_choice() {
    let mut w = weighing(1);
    w.options = vec![Intent::Nothing, Intent::Post { claim: w.claim.clone() }];
    w.press = [100; 5];
    w.pressure = [100; 5];
    w.vector.weight = [100; 5];
    let base = Rules.choose(&w);
    let best = base[0].score;
    assert!(best >= CHECK_STRONG, "{best}");
    let mut scores = vec![Fx::ZERO; 16];
    scores[Kind::Nothing as usize] = Fx::ONE;
    let ((net, stands), refused) = decide_among(&w, &scores, &base);
    assert_eq!(net[0].intent, Intent::Nothing);
    assert!(refused && stands == base);
    // A worthless first choice is refused as well.
    w.press = [0; 5];
    w.pressure = [0; 5];
    let base = Rules.choose(&w);
    let mut scores = vec![Fx::ZERO; 16];
    scores[Kind::Post as usize] = Fx::ONE;
    let ((net, stands), refused) = decide_among(&w, &scores, &base);
    assert!(net[0].intent != Intent::Nothing && net[0].score < CHECK_MIN);
    assert!(refused && stands == base);
}

#[test]
fn compare_mode_with_the_net_deciding_changes_no_choice() {
    let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Compare), 3, 3);
    m.decide_intents(true);
    for roll in 0..20u64 {
        let mut w = weighing(1);
        w.roll ^= roll * 0x9e37;
        let (out, _) = m.weigh(&w, &mut Rules, 1);
        assert_eq!(out, Rules.choose(&w));
    }
    assert_eq!(m.intent_tally().decisions, 20);
}

#[test]
fn reading_the_vector_raises_the_inputs_and_is_off_by_default() {
    let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 3, 3);
    assert!(!m.reads_vector() && !m.intents_decide());
    assert_eq!(m.cfg.profile.inputs, 32);
    m.read_vector(3, 3);
    assert!(m.reads_vector());
    assert_eq!(m.cfg.profile.inputs as usize, inputs::LEN);
    assert_eq!(m.cfg.profile.units, 64);
}

#[test]
fn bandit_changes_only_the_person_who_observed() {
    let mut m = Minds::new(net(20, Mask::none(), BANDIT, Mode::Net), 5, 3);
    let (_, d1) = m.weigh(&weighing(1), &mut Rules, 1);
    let (_, d0) = m.weigh(&weighing(0), &mut Rules, 1);
    let (d1, d0) = (d1.unwrap(), d0.unwrap());
    let (before0, before2) = (m.state(PersonId(0)).unwrap().clone(), m.state(PersonId(2)).unwrap().clone());
    assert!(m.state(PersonId(1)).unwrap().deltas().is_empty());
    assert!(m.observe(PersonId(1), d1, 100, Fx::ONE, 1));
    assert!(!m.state(PersonId(1)).unwrap().deltas().is_empty());
    assert_eq!(m.state(PersonId(0)).unwrap(), &before0);
    assert_eq!(m.state(PersonId(2)).unwrap(), &before2);
    // Person 0 observing someone else's decision changes nothing.
    assert!(!m.observe(PersonId(0), d1, 101, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(0)).unwrap(), &before0);
    // The same outcome id twice changes parameters once.
    let (_, e1) = m.weigh(&weighing(1), &mut Rules, 1);
    let once = m.state(PersonId(1)).unwrap().clone();
    assert!(!m.observe(PersonId(1), e1.unwrap(), 100, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap().deltas(), once.deltas());
    assert!(m.observe(PersonId(0), d0, 102, -Fx::ONE, 1));
}

#[test]
fn a_predicted_outcome_is_credited_once_and_only_to_its_person() {
    let mut m = Minds::new(net(20, Mask::none(), BANDIT, Mode::Net), 5, 3);
    m.stir(PersonId(1));
    let id = outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 4);
    assert_eq!(id, outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 4));
    assert_ne!(id, outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 5));
    let d = m.predict(PersonId(1), Kind::Request, 60, 1, 6).unwrap();
    assert!(m.predict(PersonId(7), Kind::Request, 60, 1, 6).is_none(), "no mind, no prediction");
    let other = m.state(PersonId(2)).unwrap().clone();
    assert!(m.observe(PersonId(1), d, id, Fx::ONE, 5));
    let once = m.state(PersonId(1)).unwrap().clone();
    // A replay: the same outcome, with a fresh prediction behind it, changes nothing.
    let d2 = m.predict(PersonId(1), Kind::Request, 60, 1, 6).unwrap();
    assert!(!m.observe(PersonId(1), d2, id, Fx::ONE, 5));
    assert_eq!(m.state(PersonId(1)).unwrap().deltas(), once.deltas());
    assert_eq!(m.state(PersonId(2)).unwrap(), &other);
    // Meals: credited once per ledger entry, on the eater.
    let e = [crate::ledger::Entry::Eaten { by: PersonId(2), kind: world::things::Kind::Loaf, qty: 1 }];
    m.stir(PersonId(2));
    credit_meals(&mut m, &e, 10, 3);
    let after = m.state(PersonId(2)).unwrap().updates();
    assert_eq!(after, 1);
    credit_meals(&mut m, &e, 10, 3);
    assert_eq!(m.state(PersonId(2)).unwrap().updates(), after);
}

#[test]
fn learner_off_changes_nothing() {
    let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 5, 2);
    let (_, d) = m.weigh(&weighing(1), &mut Rules, 1);
    let before = m.state(PersonId(1)).unwrap().clone();
    assert!(!m.observe(PersonId(1), d.unwrap(), 7, Fx::ONE, 1));
    assert_eq!(m.state(PersonId(1)).unwrap(), &before);
}

#[test]
fn features_fill_the_layout() {
    let x = features(&weighing(1));
    assert_eq!(x.len(), FEATURES);
    assert_eq!(x[0], frac(90));
    assert_eq!(x[15], Fx::ONE);
    assert_eq!(x[16], Fx::ZERO);
    assert_eq!(x[17], Fx::ONE);
}

#[test]
fn version_names_the_configuration() {
    assert_eq!(Config::rules().version(), "town-rules-1");
    let v = net(20, Mask::none(), BANDIT, Mode::Net).version();
    assert!(v.starts_with("town-net-1/P64/bandit/max20/hash"), "{v}");
}

/// What `go` gave before the affect model existed, taken before that change: for seeds 1
/// to 3 over three days, the domain hash and a hash of the decision records. They are in
/// golden/town-minds.txt.
fn records_hash(r: &[String]) -> u64 {
    let mut x = Hash64::new();
    for l in r {
        x.bytes(l.as_bytes());
    }
    x.finish()
}

#[test]
fn affect_off_is_the_code_before_the_change() {
    let mut seen = String::new();
    for seed in 1..=3u64 {
        let (h, r, life) = go(seed, None, 3);
        assert!(!life.affect_on());
        let records = records_hash(&r);
        seen.push_str(&format!("seed {seed} domain {h:#018x} records {records:#018x} decisions {}\n", r.len()));
        // The same with the option set off explicitly, and with a rules config.
        let (h2, r2, _, _) = run_town(seed, Some(Config::rules()), 3, Feel::Off, false);
        assert_eq!((h2, records_hash(&r2)), (h, records), "seed {seed}");
    }
    golden::check("town-minds", &seen);
}

/// How the affect model is set in a run.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Feel {
    /// `set_affect(false)` called explicitly.
    Off,
    On,
    /// On, and everyone is held afraid and low: Fear and Sadness full, valence at the floor.
    Afraid,
}

fn afraid(soc: &Society, who: PersonId) -> overmind::affect::Feelings {
    let mut f = overmind::affect::Feelings::rest(&soc.people[who.index()].temperament);
    f.set(overmind::affect::Channel::Fear, Unit::ONE);
    f.set(overmind::affect::Channel::Sadness, Unit::ONE);
    f.valence = -Fx::ONE;
    f
}

/// Like `go`, with the affect model set, group conversations on or off, and a count of the
/// conversations each person started.
fn run_town(seed: u64, cfg: Option<Config>, days: u32, feel: Feel, groups: bool) -> (u64, Vec<String>, Life, Vec<u32>) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    if groups {
        life.enable_group_conversations();
    }
    if let Some(c) = cfg {
        life.set_minds(Minds::new(c, seed, sim.world().people.len()));
    }
    life.set_affect(feel != Feel::Off, &mut soc);
    life.record_choices(true);
    let mut starts = vec![0u32; 16];
    let mut count = |reports: &[crate::Report]| {
        for r in reports {
            if let crate::What::Group(crate::conversation::GroupEvent::Start { first, .. }) = r.what {
                starts[first.index()] += 1;
            }
        }
    };
    for _ in 0..days * 24 * 60 {
        sim.advance(60);
        if feel == Feel::Afraid {
            for i in 0..16 {
                let who = PersonId(i);
                let f = afraid(&soc, who);
                soc.set_feelings(who, f);
            }
        }
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        for t in &timed {
            let step = life.happening(t, None, &mut cx);
            count(&step.reports);
        }
        count(&life.tick(&mut cx));
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            count(&life.morning(&mut cx));
        }
        life.take();
    }
    let hash = crate::domain_hash(&sim, &soc, &life, &board);
    let records = life.take_records();
    (hash, records, life, starts)
}

#[test]
fn affect_on_is_deterministic_and_changes_the_digest() {
    let cfg = net(20, Mask::none(), Learner::Off, Mode::Net);
    for c in [None, Some(cfg)] {
        let (a, ra, la, _) = run_town(2, c, 3, Feel::On, true);
        let (b, rb, _, _) = run_town(2, c, 3, Feel::On, true);
        assert_eq!((a, &ra), (b, &rb));
        assert!(la.affect_on());
        let (off, _, _, _) = run_town(2, c, 3, Feel::Off, true);
        assert_ne!(a, off, "the feelings are in the digest when on");
    }
}

#[test]
fn affect_on_enables_the_features_and_bumps_the_version() {
    let cfg = net(20, Mask::none(), Learner::Off, Mode::Net);
    let mut m = Minds::new(cfg, 5, 3);
    assert!(m.version().starts_with("town-net-1/P64/"));
    m.enable_affect(5, 3);
    assert!(m.version().starts_with("town-net-2/P128/"), "{}", m.version());
    let w = weighing(1);
    let a = overmind::affect::Affect::from_tension(world::Tension::ZERO);
    let x = features_with(&w, Some(&feel_features(&a)));
    assert_eq!(x.len(), FEATURES);
    assert_eq!(&x[..32], &features(&w)[..32]);
    assert!(features(&w)[32..].iter().all(|v| *v == Fx::ZERO));
    // A person's affect is what the net sees.
    let mut soc = Society::new(vec![persona(); 2]);
    soc.enable_affect();
    let mut f = afraid(&soc, PersonId(0));
    f.arousal = Fx::ONE;
    soc.set_feelings(PersonId(0), f);
    let a = soc.affect_of(PersonId(0), world::Tension::ZERO).unwrap();
    let v = feel_features(&a);
    assert_eq!((v[0], v[1]), (-Fx::ONE, Fx::ONE));
    assert!(v[4] == Fx::ONE && v[6] == Fx::ONE && v[3] != v[5], "Fear and Sadness are the top two: {v:?}");
}

#[test]
fn a_frightened_town_starts_fewer_conversations_than_the_paired_run() {
    let (mut normal, mut scared) = (0u32, 0u32);
    for seed in 1..=3 {
        let (_, _, _, a) = run_town(seed, None, 2, Feel::On, true);
        let (_, _, _, b) = run_town(seed, None, 2, Feel::Afraid, true);
        normal += a.iter().sum::<u32>();
        scared += b.iter().sum::<u32>();
    }
    eprintln!("conversations started over seeds 1-3, two days: at rest {normal}, held afraid {scared}");
    assert!(normal > 0, "the paired run has conversations to lose");
    assert!(scared < normal);
}

#[test]
fn affect_on_starts_a_few_fewer_conversations_than_off_since_quarrels_count() {
    // A person at rest is always in the mood, so the gate costs nothing until feelings move. Since W10
    // quarrels move them (an insult each), so the town with affect starts a few fewer, never more,
    // and not much fewer.
    let (_, _, _, off) = run_town(1, None, 2, Feel::Off, true);
    let (_, _, _, on) = run_town(1, None, 2, Feel::On, true);
    let (off, on) = (off.iter().sum::<u32>(), on.iter().sum::<u32>());
    assert!(on <= off && on * 4 >= off * 3, "off {off}, on {on}");
}

/// One organic town for `days` days with the given minds; the domain hash and the totals of
/// what the residents predicted and learned.
fn organic(seed: u64, cfg: Config, days: u32) -> (u64, predict::Stats, u32) {
    let world = genesis::generate(&Params { seed, ..Params::default() });
    let mut board = Board::on_square(&world);
    let mut sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_minds(Minds::new(cfg, seed, sim.world().people.len()));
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
    let m = life.minds().expect("minds");
    let mut total = predict::Stats::default();
    let mut learned = 0;
    for i in 0..sim.world().people.len() {
        let p = m.predictor(PersonId(i as u32)).expect("predictor");
        let s = p.stats();
        total.opened += s.opened;
        total.success += s.success;
        total.failure += s.failure;
        total.censored += s.censored;
        total.cancelled += s.cancelled;
        total.duplicates += s.duplicates;
        total.trained += s.trained;
        total.brier_n += s.brier_n;
        learned += u32::from(p.learned());
    }
    (hash, total, learned)
}

mod slow {
    use super::*;

    #[test]
    fn organic_net_with_learning_is_deterministic_and_learns_from_observed_outcomes() {
        let cfg = || Config::with(Mode::Net, true);
        // Two independent runs in parallel; each builds its own town on its own thread.
        let mut both = golden::par(vec![0, 1], |_| organic(201, cfg(), 4)).into_iter();
        let (h1, s1, l1) = both.next().unwrap();
        let (h2, s2, _) = both.next().unwrap();
        assert_eq!(h1, h2);
        assert_eq!(s1, s2);
        eprintln!("opened {} success {} failure {} censored {} cancelled {} duplicates {} trained {} residents learned {l1}", s1.opened, s1.success, s1.failure, s1.censored, s1.cancelled, s1.duplicates, s1.trained);
        assert!(s1.opened > 0, "lines were said with predictions");
        // Nothing trains that was not observed, and an outcome trains once.
        assert!(s1.trained <= s1.success + s1.failure - s1.duplicates);
        assert!(s1.trained > 0 && l1 > 0, "something was observed and learned");
    }

    #[test]
    fn organic_compare_records_predictions_and_learns_nothing() {
        // Two independent runs in parallel; each builds its own town on its own thread.
        let runs = golden::par(vec![Config::with(Mode::Compare, true), Config::with(Mode::Net, false)], |cfg| organic(201, cfg, 4));
        // The second case: Net with no learner records too and does not learn.
        for (_, s, learned) in runs {
            assert!(s.opened > 0);
            assert_eq!((s.trained, learned), (0, 0));
        }
    }
}


/// Seeds 201 to 203: after a warm-up of three days (with learning on or off), three days in
/// which each head is left out in turn; the share of decisions it changes. Run with
/// `--ignored --nocapture`.
#[test]
#[ignore = "a measurement: prints the per-head ablation shares with and without learning"]
fn ablation_share_with_learning() {
    for learning in [false, true] {
        let (mut total, mut differs, mut net_vs_rules) = (0u32, [0u32; HEADS], 0u32);
        let (mut opened, mut labels, mut trained, mut brier, mut brier_n, mut wins) = (0u32, 0u32, 0u32, 0i64, 0u32, 0u32);
        for seed in 201..=203u64 {
            let world = genesis::generate(&Params { seed, ..Params::default() });
            let mut board = Board::on_square(&world);
            let mut sim = Sim::new(world);
            let mut soc = Society::from_world(sim.world(), persona(), sim.now());
            let mut life = Life::new(&sim, &mut soc);
            life.set_minds(Minds::new(Config::with(Mode::Net, learning), seed, sim.world().people.len()));
            life.set_living(&sim);
            life.set_speech_mode(crate::organic::SpeechMode::Organic);
            let mut warm = HeadTally::default();
            for step in 0..6 * 24 * 60 {
                if step == 3 * 24 * 60 {
                    warm = life.minds().expect("minds").head_tally();
                }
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
            let m = life.minds().expect("minds");
            let t = m.head_tally();
            total += t.decisions - warm.decisions;
            net_vs_rules += t.net_vs_rules - warm.net_vs_rules;
            for h in 0..HEADS {
                differs[h] += t.differs[h] - warm.differs[h];
            }
            for i in 0..sim.world().people.len() {
                let s = m.predictor(PersonId(i as u32)).expect("predictor").stats();
                opened += s.opened;
                labels += s.success + s.failure;
                wins += s.success;
                trained += s.trained;
                brier += s.brier_sum;
                brier_n += s.brier_n;
            }
        }
        eprintln!("learning {learning}: decisions {total} net!=rules {net_vs_rules} | predictions opened {opened} labels {labels} (successes {wins}) trained {trained} brier mean {}/65536 over {brier_n}", brier / i64::from(brier_n.max(1)));
        for h in Head::ALL {
            eprintln!("  {:14} differs {:5} = {} per 10000 decisions", h.name(), differs[h as usize], differs[h as usize] * 10000 / total.max(1));
        }
    }
}
