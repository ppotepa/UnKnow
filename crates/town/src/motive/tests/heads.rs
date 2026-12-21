//! The decision heads and the scheduler (packet M2), and the scheduler state in the hash (S07).

use crate::test_tongue::tongue;
use super::*;

#[test]
fn t15_recipient_follows_perceived_competence() {
    let stranger = |f: &Fix| PersonId(folk(f));
    // The rules ask whoever stands nearest.
    let mut rules = two_listeners(None);
    rules.run(30);
    let ask = first_ask(&rules).expect("the cook asks");
    assert_eq!(ask.target, SpeechTarget::Person(stranger(&rules)));
    // With the heads on, the cook asks the one it believes holds the wheat.
    let mut net = two_listeners(Some(cfg(Mode::Net, Mask::none())));
    net.run(30);
    let ask = first_ask(&net).expect("the cook asks");
    assert_eq!(ask.target, SpeechTarget::Person(PersonId(folk(&net) + 1)), "{ask:?}");
    assert!(ask.surface.to_lowercase().contains("flour"));
    let t = net.life.minds().expect("minds").head_tally();
    assert!(t.decisions > 0 && t.net_vs_rules > 0, "{t:?}");
    // Without the recipient head's module the belief and the liking no longer count.
    let mut masked = two_listeners(Some(cfg(Mode::Net, Mask::none().off(Head::Recipient.module()))));
    masked.run(30);
    let ask = first_ask(&masked).expect("the cook asks");
    assert_eq!(ask.target, SpeechTarget::Person(stranger(&masked)), "{ask:?}");
    // A stranger who is not believed to lack it, and a rival who is believed to lack it: no change.
    let mut lacks = two_listeners(Some(cfg(Mode::Net, Mask::none())));
    let (cook, acq, now) = (lacks.cook, PersonId(folk(&lacks) + 1), lacks.sim.now());
    lacks.soc.minds.observe_state(cook, person_key(Stuff::Flour, acq), 0, now, now, Stability::Mutable);
    lacks.run(30);
    assert_eq!(first_ask(&lacks).expect("asks").target, SpeechTarget::Person(stranger(&lacks)), "known to have none");
}

#[test]
fn recipient_prefers_believed_knower() {
    let flour = |f: &Fix, n: u32| PersonId(f.sim.world().people.len() as u32 + n);
    let set = |f: &mut Fix| {
        let (stranger, acq) = (visitor_at(f, 0, 1), visitor_at(f, 1, 3));
        f.life.set_visitors(vec![stranger, acq], 0);
    };
    // Nearest first when nobody is believed to know.
    let mut plain = Fix::with_minds(&[Without::Food], None);
    set(&mut plain);
    plain.run(30);
    assert_eq!(first_ask(&plain).expect("asks").target, SpeechTarget::Person(flour(&plain, 0)));
    // The cook heard the farther one say what they hold: asked first, and a wrong report undoes it.
    let know = |f: &mut Fix, bad: bool| {
        set(f);
        let (cook, acq, now) = (f.cook, flour(f, 1), f.sim.now());
        f.soc.minds.note_heard_say(cook, acq, OtherClaim::Knows(person_key(Stuff::Flour, acq)), now);
        if bad {
            for _ in 0..3 {
                f.soc.minds.note_outcome(cook, acq, TrustDomain::StockReport, false, now);
            }
        }
    };
    let mut knower = Fix::with_minds(&[Without::Food], None);
    know(&mut knower, false);
    knower.run(30);
    assert_eq!(first_ask(&knower).expect("asks").target, SpeechTarget::Person(flour(&knower, 1)), "the believed knower");
    let mut doubted = Fix::with_minds(&[Without::Food], None);
    know(&mut doubted, true);
    doubted.run(30);
    assert_eq!(first_ask(&doubted).expect("asks").target, SpeechTarget::Person(flour(&doubted, 0)), "not trusted: the nearest");
}

#[test]
fn compare_mode_records_what_the_heads_would_choose_and_changes_nothing() {
    let rules = two_listeners(Some(cfg(Mode::Rules, Mask::none())));
    let mut rules = rules;
    rules.run(40);
    let mut cmp = two_listeners(Some(cfg(Mode::Compare, Mask::none())));
    cmp.run(40);
    assert_eq!(rules.life.chat().emissions(), cmp.life.chat().emissions());
    assert_eq!(first_ask(&cmp).expect("asks").target, SpeechTarget::Person(PersonId(folk(&cmp))), "the rules' choice stands");
    let t = cmp.life.minds().expect("minds").head_tally();
    assert!(t.net_vs_rules > 0 && t.differs[Head::Recipient as usize] > 0, "the heads would have chosen the acquaintance: {t:?}");
    assert_eq!(rules.life.minds().expect("minds").head_tally().decisions, 0, "rules mode counts nothing");
    // Rules configuration and no minds speak alike.
    let mut none = two_listeners(None);
    none.run(40);
    assert_eq!(none.life.chat().emissions(), rules.life.chat().emissions());
}

#[test]
fn net_mode_is_deterministic() {
    let run = || {
        let mut f = two_listeners(Some(cfg(Mode::Net, Mask::none())));
        f.run(90);
        (f.life.chat().emissions().to_vec(), f.life.hash(), f.life.chat().motives().scheduler().log().to_vec())
    };
    let (a, b) = (run(), run());
    assert!(!a.0.is_empty() && !a.2.is_empty());
    assert_eq!(a, b);
}

#[test]
fn masked_head_changes_the_act() {
    let (cands, feats) = greeting_fixture();
    let st = ScoreState::default();
    let rule: Vec<Fx> = cands.iter().map(|c| score(c, &st)).collect();
    // The rules alone would greet.
    assert!(rule[1] > rule[0]);
    let mut flips = 0;
    for seed in 1..=8 {
        let full = taken(seed, Mask::none(), &cands, &feats, &rule);
        let no_inhibit = taken(seed, Mask::none().off(Head::Inhibit.module()), &cands, &feats, &rule);
        // Late and tiring, the inhibit head holds the greeting back; without it the greeting is said.
        assert_eq!(full, CandKind::Wait, "seed {seed}");
        assert_eq!(no_inhibit, CandKind::Greet, "seed {seed}");
        flips += 1;
        // Irrelevant: the recipient head reads nothing of a line said to no one in particular.
        let no_recipient = taken(seed, Mask::none().off(Head::Recipient.module()), &cands, &feats, &rule);
        assert_eq!(no_recipient, full, "seed {seed}");
    }
    assert_eq!(flips, 8);
}

#[test]
fn t19_greeting_to_goodbye_releases() {
    let mut f = Fix::with_minds(&[], Some(cfg(Mode::Net, Mask::none())));
    let (v, cook) = (PersonId(folk(&f)), f.cook);
    let say = |f: &mut Fix, text: &str| {
        let id = f.life.next_line_id();
        let from = f.life.chat().visitors()[0];
        let u = Utter { id, speaker: v, from, text: text.into(), volume: Volume::Say, to: Some(cook) };
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.say(u, &mut cx);
    };
    say(&mut f, "Hello");
    f.run(3);
    assert_eq!(f.life.chat().engaged(v), Some(cook), "the greeting holds the cook's attention");
    assert!(f.cook_lines().iter().any(|e| e.motive == Some(Motive::Question)), "and is answered");
    say(&mut f, "Goodbye.");
    f.run(3);
    assert_eq!(f.life.chat().engaged(v), None, "released at goodbye");
    assert_eq!(f.sim.bodies()[cook.index()].activity, Activity::Work, "the cook is at work again");
    assert!(!f.life.chat().motives().scheduler().waiting_for(cook), "nothing is still waiting");
}

#[test]
fn attention_to_a_request_survives_a_detour_and_matters_before_the_reply_closes_it() {
    let run = |ask: bool| {
        let mut f = Fix::new(&[]);
        f.life.set_organic(crate::features::Organic { native_vocab: true, listening: true, ..Default::default() });
        let from = f.life.chat().visitors()[0];
        let (who, other) = (f.cook, from.who);
        if ask {
            let mut c = ask_of(&f, CandKind::ExpressNeed, other);
            c.motive = Motive::Shortage(Stuff::Wood);
            c.plan = Some(need_plan(Concept::Wood, 2));
            f.life.chat.motives_mut().said(who, &c, 2, f.sim.now());
        }
        let mut levels = Vec::new();
        for text in ["I have two loaves.", "I have no wood."] {
            let u = Utter { id: f.life.next_line_id(), speaker: other, from, text: text.into(), volume: Volume::Say, to: Some(who) };
            let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
            let heard = f.life.say(u, &mut cx);
            assert!(heard.iter().any(|d| d.listener == who && d.understood), "{text}: {heard:?}");
            let chat = f.life.chat();
            levels.push(chat.engagement_of(who, other).unwrap());
            if ask {
                let a = chat.motives().asked(who, other, Stuff::Wood).unwrap();
                assert_eq!(a.answer, if levels.len() == 1 { None } else { Some(Answer::NoStock) });
            }
        }
        levels
    };
    let (plain, pending) = (run(false), run(true));
    assert_eq!(pending[0], plain[0]);
    assert!(pending[1] > plain[1], "{plain:?} / {pending:?}");
}

#[test]
fn attention_to_a_category_requires_a_single_recent_compatible_request() {
    let mut f = Fix::new(&[]);
    let (who, other, now) = (f.cook, f.life.chat().visitors()[0].who, f.sim.now());
    let mut c = ask_of(&f, CandKind::ExpressNeed, other);
    let m = f.life.chat.motives_mut();
    m.said(who, &c, 2, now);
    let food = Concept::Food.mcl();
    assert_eq!(m.awaiting(who, other, food, now), Some(Stuff::Flour));
    assert_eq!(m.awaiting(who, other, food, now.plus(HEARD_FOR + 1)), None);
    assert_eq!(m.awaiting(who, other, Concept::Bread.mcl(), now), None);
    c.motive = Motive::Hunger;
    m.said(who, &c, 1, now);
    assert_eq!(m.awaiting(who, other, food, now), None);
    assert_eq!(m.awaiting(who, other, Concept::Bread.mcl(), now), Some(Stuff::Loaf));
    let report = tongue().analyze("I have no food.", &LanguageContext::everything());
    let before = m.learn.len();
    m.note_heard(who, other, Some(who), &report, now);
    assert_eq!(m.learn.len(), before, "no specific item was identified");
    m.note_heard(who, other, Some(who), &tongue().analyze("I have no bread.", &LanguageContext::everything()), now);
    m.note_heard(who, other, Some(who), &report, now);
    assert_eq!(m.asked(who, other, Stuff::Flour).unwrap().answer, Some(Answer::NoStock));
    assert!(m.learn.iter().any(|e| matches!(e, Learn::Told { key, value: Some(0), .. } if *key == person_key(Stuff::Flour, other))));
}

#[test]
fn a_denial_can_inform_bystanders_but_settles_only_one_request_once() {
    let mut f = Fix::new(&[]);
    let (who, other, now) = (f.cook, f.life.chat().visitors()[0].who, f.sim.now());
    let mut c = ask_of(&f, CandKind::ExpressNeed, other);
    c.motive = Motive::Hunger;
    let m = f.life.chat.motives_mut();
    m.said(who, &c, 1, now);
    let denial = tongue().analyze("I have no bread.", &LanguageContext::everything());
    m.note_heard(who, other, Some(f.other), &denial, now);
    assert!(m.learn.iter().any(|e| matches!(e, Learn::Told { value: Some(0), .. })));
    assert_eq!(m.asked(who, other, Stuff::Loaf).unwrap().answer, None);
    assert!(m.outcomes().is_empty());
    for _ in 0..2 {
        m.note_heard(who, other, Some(who), &denial, now);
    }
    assert_eq!(m.outcomes().len(), 1);
    let price = tongue().analyze("Two loaves cost three coins.", &LanguageContext::everything());
    m.note_heard(who, other, Some(who), &price, now.plus(GameTime::DAY));
    assert_eq!(m.asked(who, other, Stuff::Loaf).unwrap().answer, Some(Answer::NoStock));
}

// Path relative to this file: the S07 tests stay beside `motive.rs`.
include!("../../motive_sched_state_tests.rs");

#[test]
fn t20_scheduled_answer_cancelled_when_speaker_leaves() {
    let make = || {
        let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
        let v = visitor_at(&f, 0, 1);
        f.life.set_visitors(vec![v], 0);
        let (cook, now) = (f.cook, f.sim.now());
        let work = f.sim.world().person(cook).work;
        perceive(cook, work, f.life.living().expect("living"), &mut f.soc.minds, now, None);
        let c = ask_of(&f, CandKind::Answer, v.who);
        let id = schedule(&mut f, c, 120);
        (f, v, id)
    };
    // Control: nothing changes, and the line goes out when it is due, not before.
    let (mut f, _, id) = make();
    f.run(1);
    assert!(f.cook_lines().is_empty(), "not yet due");
    f.run(3);
    assert_eq!(f.life.chat().motives().scheduler().history(id), vec![State::Proposed, State::Scheduled, State::Revalidated, State::Emitted]);
    assert_eq!(f.cook_lines().len(), 1);
    // The listener walks out of hearing before it is due: the line is not said.
    let (mut f, v, id) = make();
    let far = Stand { who: v.who, place: None, tile: Pos::new(-900, -900) };
    f.life.set_visitors(vec![far], 0);
    f.run(4);
    assert!(f.cook_lines().is_empty(), "{:?}", f.cook_lines());
    assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::Left)));
    // The need goes away before it is due: the line is dropped as no longer relevant.
    let mut f = Fix::with_minds(&[], Some(cfg(Mode::Net, Mask::none())));
    let v = visitor_at(&f, 0, 1);
    f.life.set_visitors(vec![v], 0);
    let c = ask_of(&f, CandKind::ExpressNeed, v.who);
    let id = schedule(&mut f, c, 120);
    f.run(4);
    assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::NoLongerRelevant)));
    assert!(f.cook_lines().is_empty());
}

#[test]
fn t21_others_continue_when_player_leaves() {
    let make = |keep_other: bool| {
        let mut f = Fix::with_minds(&[Without::Food], Some(cfg(Mode::Net, Mask::none())));
        let (player, other) = (visitor_at(&f, 0, 1), visitor_at(&f, 1, 2));
        f.life.set_visitors(vec![player, other], 0);
        let c = ask_of(&f, CandKind::ExpressNeed, player.who);
        let id = schedule(&mut f, c, 120);
        // The player leaves; the other stays or not.
        let gone = Stand { who: player.who, place: None, tile: Pos::new(-900, -900) };
        f.life.set_visitors(if keep_other { vec![gone, other] } else { vec![gone] }, 0);
        f.run(4);
        (f, other, id)
    };
    let (f, other, id) = make(true);
    let lines = f.cook_lines();
    assert_eq!(lines.len(), 1, "the talk goes on without the player: {lines:?}");
    assert_eq!(lines[0].target, SpeechTarget::Person(other.who));
    let h = f.life.chat().motives().scheduler().history(id);
    assert_eq!(h.last(), Some(&State::Replanned));
    assert!(f.life.chat().motives().scheduler().log().iter().any(|e| e.state == State::Emitted));
    // With nobody else there, it is cancelled instead.
    let (f, _, id) = make(false);
    assert!(f.cook_lines().is_empty());
    assert_eq!(f.life.chat().motives().scheduler().history(id).last(), Some(&State::Cancelled(Reason::Left)));
}

/// Seeds 201 to 203, three days, `--living on --will net --speech organic`: how often leaving a
/// head out changes the chosen kind or listener. Run with `--ignored --nocapture` for the numbers.
#[test]
#[ignore = "a measurement: prints the per-head ablation shares"]
fn ablation_share_per_head() {
    let (mut total, mut differs, mut net_vs_rules, mut lines, mut cancelled) = (0u32, [0u32; HEADS], 0u32, 0usize, 0u32);
    for seed in 201..=203u64 {
        let world = genesis::generate(&Params { seed, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_minds(Minds::new(crate::minds::Config::with(Mode::Net, false), seed, sim.world().people.len()));
        life.set_living(&sim);
        life.set_speech_mode(SpeechMode::Organic);
        for _ in 0..3 * 24 * 60 {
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
        let t = life.minds().expect("minds").head_tally();
        let folk = sim.world().people.len() as u32;
        let own = life.chat().emissions().iter().filter(|e| e.speaker.0 < folk && e.motive.is_some_and(|m| m != Motive::Question)).count();
        let (_, c, _) = life.chat().motives().scheduler().totals();
        eprintln!("seed {seed}: decisions {} differs {:?} net!=rules {} own lines {own} cancelled {c}", t.decisions, t.differs, t.net_vs_rules);
        total += t.decisions;
        net_vs_rules += t.net_vs_rules;
        lines += own;
        cancelled += c;
        for (a, b) in differs.iter_mut().zip(t.differs) {
            *a += b;
        }
    }
    eprintln!("all: decisions {total} net!=rules {net_vs_rules} own lines {lines} cancelled {cancelled}");
    for h in Head::ALL {
        eprintln!("  {:14} differs {:5} = {} per 10000 decisions", h.name(), differs[h as usize], differs[h as usize] * 10000 / total.max(1));
    }
    assert!(total > 0);
}
