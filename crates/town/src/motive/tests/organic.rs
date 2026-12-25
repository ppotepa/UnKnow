//! Residents speaking from a shortage, hunger or habit: requests, visits, silence, determinism.

use crate::test_tongue::tongue;
use super::*;

#[test]
fn t14_shortage_motivates_a_request_stock_does_not() {
    let short = world(&[Without::Food], 30);
    let lines = short.cook_lines();
    let ask = lines.iter().find(|e| e.motive == Some(Motive::Shortage(Stuff::Flour)));
    let ask = ask.unwrap_or_else(|| panic!("the cook with no grain asks: {lines:?}"));
    assert!(ask.surface.to_lowercase().contains("flour"), "{}", ask.surface);
    assert_eq!(ask.target, SpeechTarget::Person(PersonId(short.sim.world().people.len() as u32)), "said to the one beside the cook");
    // The belief it rests on was learnt by being at the shelves, and says none is there.
    let key = place_key(Stuff::Flour, short.inn);
    assert_eq!(short.soc.minds.state(short.cook, key, short.sim.now()).and_then(|v| v.value), Some(0));
    // The control: the same town, stocked, has no reason to ask.
    let stocked = world(&[], 30);
    assert!(stocked.cook_lines().iter().all(|e| !matches!(e.motive, Some(Motive::Shortage(_)))), "{:?}", stocked.cook_lines());
    let key = place_key(Stuff::Grain, stocked.inn);
    assert!(stocked.soc.minds.state(stocked.cook, key, stocked.sim.now()).and_then(|v| v.value).is_some_and(|n| n >= 2));
}

fn check_a_shortage_is_felt_and_spoken_of(minutes: u32) {
    let count = |f: &Fix, pred: &dyn Fn(&crate::organic::SpeechEmission) -> bool| f.life.chat().emissions().iter().filter(|e| pred(e)).count();
    let (mut short, mut fed) = (world(&[Without::Food], minutes), world(&[], minutes));
    let (ts, tf) = (short.life.chat().motives().tally(), fed.life.chat().motives().tally());
    assert!(ts.felt > tf.felt, "the shortage is felt on more person-days: {} against {}", ts.felt, tf.felt);
    let asks = |e: &crate::organic::SpeechEmission| matches!(e.motive, Some(Motive::Hunger | Motive::Shortage(_))) && e.target != SpeechTarget::Open;
    assert!(count(&short, &asks) > count(&fed, &asks), "more is asked for");
    let rise = |f: &mut Fix| -> i32 {
        let anxiety = |f: &Fix| -> i32 { (0..f.sim.world().people.len()).map(|i| i32::from(f.sim.tension(PersonId(i as u32)).anxiety.0)).sum() };
        let before = anxiety(f);
        f.life.feel_shortages(&mut Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board });
        anxiety(f) - before
    };
    let (rs, rf) = (rise(&mut short), rise(&mut fed));
    assert!(rs > rf, "anxiety rises by {rs} against {rf}");
    assert!(crate::drive::hunger_need(0) == 0 && crate::drive::hunger_need(100) == 100 && crate::drive::felt_food(10, 80) > 60);
}

/// The same town free and avoiding the inn, over `minutes` minutes.
fn check_a_resident_who_avoids_the_inn(minutes: u32) {
    let mut free = Fix::new(&[]);
    assert!(inn_errand_minutes(&mut free, minutes) > 0, "control: customers walk to the inn");
    let mut f = Fix::new(&[]);
    let (inn, folk) = (f.inn, f.sim.world().people.len());
    for i in 0..folk {
        f.sim.avoid(PersonId(i as u32), inn, 100);
    }
    assert_eq!(inn_errand_minutes(&mut f, minutes), 0, "no errand to an avoided inn");
}

#[test]
fn a_resident_who_avoids_the_inn_makes_no_visit_to_it_short() {
    check_a_resident_who_avoids_the_inn(6 * 60);
}

mod slow {
    use super::*;

    /// Packet 2S8: with the food taken away, the lack is felt (the tension of who feels it rises), said (requests for bread) and acted
    /// on, more than in the stocked town of the same seed. The tension is looked at where the lack is felt: the sum of a whole
    /// town after days is moved far more by its quarrels.
    #[test]
    fn a_shortage_is_felt_and_spoken_of() {
        check_a_shortage_is_felt_and_spoken_of(4 * 1440);
    }

    /// A resident who avoids the inn is not sent there on a trip of its own; the same town, not avoiding, does send some.
    #[test]
    fn a_resident_who_avoids_the_inn_makes_no_visit_to_it() {
        check_a_resident_who_avoids_the_inn(3 * 1440);
    }
}

/// A resident who said it should go back to work walks there, unless it avoids the place; none sets out then.
#[test]
fn a_resident_told_to_go_back_does_not_walk_to_an_avoided_place() {
    use lingua::response::Leaving;
    let mut f = Fix::new(&[]);
    let who = f.other;
    let work = f.sim.world().person(who).work;
    f.sim.end_errand(who);
    f.sim.avoid(who, work, 100);
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.go_back(who, Leaving::Work, &mut cx);
    assert!(f.sim.errand(who).is_none(), "no errand to an avoided place");
    let free = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != who && f.sim.world().person(p).work != work).expect("another resident");
    let free_work = f.sim.world().person(free).work;
    f.sim.end_errand(free);
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.go_back(free, Leaving::Work, &mut cx);
    assert_eq!(f.sim.errand(free).map(|e| e.goal), Some(sim::Goal::Place(free_work)), "control: one who avoids nothing goes");
}

#[test]
fn t16_busy_resident_may_decline_or_defer() {
    let mut f = Fix::new(&[Without::Food]);
    let (inn, now) = (f.inn, f.sim.now());
    f.sim.send(f.cook, sim::Goal::Place(inn), now.plus(2 * GameTime::HOUR));
    f.run(15);
    assert!(f.cook_lines().is_empty(), "a resident on an urgent task does not stop to ask: {:?}", f.cook_lines());
    assert!(f.life.chat().motives().tally().deferred > 0, "the line was held back, not lost");
    f.sim.end_errand(f.cook);
    f.run(15);
    assert!(f.cook_lines().iter().any(|e| matches!(e.motive, Some(Motive::Shortage(_)))), "it asks once free");
}

#[test]
fn every_organic_line_has_a_motive() {
    let mut f = world(&[Without::Food], 20);
    // A visitor asks the cook something; the reply is a line too.
    let v = PersonId(f.sim.world().people.len() as u32);
    let id = f.life.next_line_id();
    let from = f.life.chat().visitors()[0];
    let u = Utter { id, speaker: v, from, text: "Do you have bread?".into(), volume: Volume::Say, to: Some(f.cook) };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.say(u, &mut cx);
    f.run(5);
    let folk = f.sim.world().people.len() as u32;
    let said: Vec<_> = f.life.chat().emissions().iter().filter(|e| e.speaker.0 < folk).collect();
    assert!(!said.is_empty());
    assert!(said.iter().all(|e| e.motive.is_some()), "{said:?}");
    assert!(said.iter().any(|e| e.motive == Some(Motive::Question)), "the answer carries its motive");
    let t = f.life.chat().motives().tally();
    assert_eq!((t.lines, t.motived), (said.len() as u32, said.len() as u32), "the count agrees");
}

#[test]
fn a_self_started_line_carries_a_said() {
    let mut f = Fix::new(&[]);
    let me = crate::speech::resident_stands(&f.sim)[f.cook.index()];
    let v = PersonId(f.sim.world().people.len() as u32);
    let key = person_key(Stuff::Flour, f.cook);
    let cand = Candidate { id: 1, kind: CandKind::Volunteer, target: SpeechTarget::Person(v), motive: Motive::HeardNeed, evidence: Some(key), expected_cost: 0, urgency: 60, relevance: 90, plan: Some(have_plan(Concept::Flour, 3)), intent: Intent::Sincere, alt_of: None };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    assert!(f.life.chat().motives().last_answer.is_none());
    let now = cx.sim.now();
    cx.soc.minds.observe_state(f.cook, key, 3, now, now, Stability::Mutable);
    assert!(f.life.say_candidate(f.cook, &me, &cand, &mut cx));
    let (said, _) = f.life.chat().motives().last_answer.clone().expect("a said");
    // The held plan is the one converted: the certainty admit settled on is the message's, and
    // the plan beside it is the candidate's own but for that.
    assert_eq!(said.plan.utt, cand.plan.as_ref().unwrap().utt);
    assert!(matches!(said.op, lingua::mcl::Operation::Say { .. }));
    let (w, _) = said.wording();
    assert_eq!(w, said.plan, "the plan worded is equal to the held plan");
}

#[test]
fn the_held_plan_is_the_one_converted() {
    // `Said::of` of a plan with a lowered certainty carries that certainty to the message and back.
    let mut p = have_plan(Concept::Flour, 3);
    p.certainty = Certainty::Heard;
    let said = crate::answer::Said::of(p.clone(), None);
    assert_eq!(said.plan.certainty, Certainty::Heard);
    let lingua::mcl::Operation::Say { message, .. } = &said.op else { panic!("not a Say") };
    assert_eq!(message.certainty, tongue().said(&lingua::speech_plan::SpeechPlan { certainty: Certainty::Heard, ..p.clone() }).0.certainty);
}

#[test]
fn refused_assertion_is_not_spoken() {
    let mut f = Fix::new(&[]);
    let me = crate::speech::resident_stands(&f.sim)[f.cook.index()];
    let v = PersonId(f.sim.world().people.len() as u32);
    let key = person_key(Stuff::Flour, f.cook);
    let claim = |value: Option<i32>| Candidate { id: 1, kind: CandKind::Volunteer, target: SpeechTarget::Person(v), motive: Motive::HeardNeed, evidence: Some(key), expected_cost: 0, urgency: 60, relevance: 90, plan: Some(have_plan(Concept::Flour, value.unwrap_or(0) as u32)), intent: Intent::Sincere, alt_of: None };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    assert!(!f.life.say_candidate(f.cook, &me, &claim(Some(3)), &mut cx), "no belief, no assertion");
    assert!(f.life.chat().emissions().is_empty());
    assert_eq!(f.life.chat().motives().tally().refused, 1);
    // Believing otherwise is refused too; believing it, the line goes out with its motive.
    let now = cx.sim.now();
    cx.soc.minds.observe_state(f.cook, key, 3, now, now, Stability::Mutable);
    assert!(!f.life.say_candidate(f.cook, &me, &claim(Some(5)), &mut cx));
    assert!(f.life.say_candidate(f.cook, &me, &claim(Some(3)), &mut cx));
    let e = f.life.chat().emissions().last().expect("one line");
    assert_eq!((e.speaker, e.motive), (f.cook, Some(Motive::HeardNeed)));
    assert_eq!(f.life.chat().emissions().len(), 1);
}

#[test]
fn silence_is_chosen_when_nothing_matters() {
    let f = world(&[], 40);
    assert!(f.cook_lines().is_empty(), "{:?}", f.cook_lines());
    assert!(f.life.chat().motives().tally().silent > 0, "silence was the choice, not an accident");
    // The rule score: silence is zero, idle talk at work loses to it, a real need wins.
    let greet = Candidate { id: 1, kind: CandKind::Greet, target: SpeechTarget::Open, motive: Motive::Greeting, evidence: None, expected_cost: 12, urgency: 30, relevance: 50, plan: None, intent: Intent::Sincere, alt_of: None };
    let need = Candidate { kind: CandKind::ExpressNeed, motive: Motive::Hunger, expected_cost: 5, urgency: 70, relevance: 80, ..greet.clone() };
    let at_work = ScoreState { working: true, ..ScoreState::default() };
    let keep = Candidate { kind: CandKind::KeepWorking, ..greet.clone() };
    assert!(score(&keep, &at_work) > score(&greet, &at_work));
    assert!(score(&need, &at_work) > score(&keep, &at_work));
    let wait = Candidate { kind: CandKind::Wait, ..greet.clone() };
    assert_eq!(score(&wait, &at_work), Fx::ZERO);
    // A motive that spoke a minute ago cannot speak again; a long silence helps, but only so far.
    let cooling = ScoreState { since_motive: Some(60), ..at_work };
    assert!(score(&need, &cooling) < Fx::ZERO);
    let aged = |s| score(&greet, &ScoreState { silent_for: s, ..ScoreState::default() });
    assert!(aged(AGE_STEP) > aged(0) && aged(100 * AGE_STEP) == aged(AGE_MAX as u64 * AGE_STEP));
}

#[test]
fn an_organic_run_is_deterministic_and_a_request_is_made_once_an_hour() {
    let a = world(&[Without::Food], 90);
    let b = world(&[Without::Food], 90);
    assert_eq!(a.life.chat().emissions(), b.life.chat().emissions());
    assert_eq!(a.life.hash(), b.life.hash());
    let asks = a.cook_lines().iter().filter(|e| e.motive == Some(Motive::Shortage(Stuff::Flour)) && e.surface.contains("bring me")).count();
    assert!((1..=2).contains(&asks), "one at the start and at most one an hour later: {asks}");
}

// B05B: the reason behind a decision is recorded beside it, and the decision does not read it.

/// A candidate with the numbers of a score and nothing to say, for the decisions below.
fn cand(id: u16, kind: CandKind, motive: Motive, urgency: u8, relevance: u8, cost: u8) -> Candidate {
    Candidate { id, kind, target: SpeechTarget::Open, motive, evidence: None, expected_cost: cost, urgency, relevance, plan: None, intent: Intent::Sincere, alt_of: None }
}

/// The acting scores and the ranking of a list, with every tie draw equal.
fn ranked(cands: &[Candidate], states: &[ScoreState]) -> (Vec<Fx>, Vec<usize>) {
    let acting: Vec<Fx> = cands.iter().zip(states).map(|(c, s)| score(c, s)).collect();
    let order = scores_order(cands, &acting, &vec![0; cands.len()]);
    (acting, order)
}

fn turn_of<'a>(cands: &'a [Candidate], states: &'a [ScoreState], acting: &'a [Fx], order: &'a [usize]) -> Turn<'a> {
    Turn { who: PersonId(3), now: GameTime(0).plus(GameTime::DAY), silent_for: 0, cands, states, acting, order }
}

#[test]
fn a_decision_names_its_winner_and_the_best_alternative_with_their_score_terms() {
    let wait = cand(0, CandKind::Wait, Motive::Question, 0, 0, 0);
    let greet = cand(1, CandKind::Greet, Motive::Greeting, 30, 50, 12);
    let need = cand(2, CandKind::ExpressNeed, Motive::Hunger, 70, 80, 5);
    let cooling = ScoreState { blocked: true, since_motive: Some(60), ..ScoreState::default() };
    let cands = [wait, greet, need];
    let states = [ScoreState::default(), cooling, ScoreState::default()];
    let (acting, order) = ranked(&cands, &states);
    assert_eq!(order, vec![2, 0, 1], "the need, then silence, then the greeting that is cooling");
    let said = turn_of(&cands, &states, &acting, &order).said(2, None);
    assert_eq!(said.fate, Fate::Said);
    assert_eq!((said.winner.id, said.winner.kind, said.winner.motive), (2, CandKind::ExpressNeed, Motive::Hunger));
    assert_eq!(said.winner.terms, Terms { base: 51, age: 0, cooling: false, total: Fx::from_int(51) }, "70 x 80 / 100 less 5");
    assert_eq!(said.winner.acting, said.winner.terms.total);
    let (best, why) = said.rejected.expect("silence is always an alternative");
    assert_eq!((best.id, why, best.acting), (0, Passed::Outscored, Fx::ZERO));
    // Silence with a cooling line beside it: the line is the best alternative, and the cooldown is in the record.
    let (acting, order) = ranked(&cands[..2], &states[..2]);
    assert_eq!(order, vec![0, 1]);
    let silent = turn_of(&cands[..2], &states[..2], &acting, &order).silent(0, None);
    assert_eq!((silent.fate, silent.winner.kind), (Fate::Silence, CandKind::Wait));
    let (best, why) = silent.rejected.expect("the greeting is the alternative");
    assert_eq!((best.id, why), (1, Passed::Outscored));
    assert_eq!(best.terms, Terms { base: 3, age: 0, cooling: true, total: Fx::from_int(-97) });
    assert_eq!((best.cooldown, best.cooldown_left, best.blocked), (GameTime::DAY, GameTime::DAY - 60, true));
    assert!(best.acting <= silent.winner.acting);
}

#[test]
fn a_busy_resident_defers_and_a_refusal_leaves_the_line_unsaid() {
    let cands = [cand(0, CandKind::Wait, Motive::Question, 0, 0, 0), cand(1, CandKind::ExpressNeed, Motive::Hunger, 70, 80, 5)];
    let states = [ScoreState::default(); 2];
    let (acting, order) = ranked(&cands, &states);
    let turn = turn_of(&cands, &states, &acting, &order);
    let deferred = turn.silent(0, Some((1, Passed::Busy)));
    assert_eq!(deferred.fate, Fate::Deferred);
    assert_eq!(deferred.winner.kind, CandKind::Wait);
    let (held, why) = deferred.rejected.expect("the held line");
    assert_eq!((held.id, held.motive, why), (1, Motive::Hunger, Passed::Busy));
    assert!(held.acting > Fx::ZERO, "it was worth saying; it was held back, not lost");
    let unsaid = turn.silent(0, Some((1, Passed::Refused)));
    assert_eq!((unsaid.fate, unsaid.rejected.map(|r| r.1)), (Fate::Unsaid, Some(Passed::Refused)));
    // With nothing skipped on the way it is plain silence.
    assert_eq!(turn.silent(0, None).fate, Fate::Silence);
    assert_eq!(turn.scheduled(1, None).fate, Fate::Scheduled);
}

#[test]
fn urgency_and_competing_work_move_the_terms_independently() {
    let need = |urgency| cand(2, CandKind::ExpressNeed, Motive::Hunger, urgency, 80, 5);
    let idle = ScoreState::default();
    let bases: Vec<i32> = [30, 60, 90].into_iter().map(|u| terms(&need(u), &idle).base).collect();
    assert_eq!(bases, vec![19, 43, 67], "urgency alone: u x 80 / 100 less 5");
    assert!(terms(&need(30), &idle).total == Fx::from_int(19) && terms(&need(90), &idle).total == Fx::from_int(67));
    // Being at work changes silence-at-work and nothing about an ask.
    let at_work = ScoreState { working: true, ..idle };
    assert_eq!(terms(&need(60), &at_work), terms(&need(60), &idle));
    let keep = cand(1, CandKind::KeepWorking, Motive::Greeting, 0, 0, 0);
    assert_eq!((terms(&keep, &at_work).total, terms(&keep, &idle).total), (Fx::from_int(8), Fx::ZERO));
    // A small greeting loses to the work at hand, and wins when there is none.
    let cands = [cand(0, CandKind::Wait, Motive::Question, 0, 0, 0), keep, cand(3, CandKind::Greet, Motive::Greeting, 30, 50, 12)];
    let busy_at_work = [at_work; 3];
    let (acting, order) = ranked(&cands, &busy_at_work);
    let kept = turn_of(&cands, &busy_at_work, &acting, &order).silent(order[0], None);
    assert_eq!((kept.fate, kept.winner.kind), (Fate::Silence, CandKind::KeepWorking));
    let (best, why) = kept.rejected.expect("the greeting");
    assert_eq!((best.kind, why, best.acting), (CandKind::Greet, Passed::Outscored, Fx::from_int(3)));
    let free = [idle; 3];
    let (acting, order) = ranked(&cands, &free);
    let greeted = turn_of(&cands, &free, &acting, &order).said(order[0], None);
    assert_eq!((greeted.fate, greeted.winner.kind), (Fate::Said, CandKind::Greet));
}

#[test]
fn the_record_is_bounded_and_in_no_hash() {
    let mut f = Fix::new(&[]);
    let cands = [cand(0, CandKind::Wait, Motive::Question, 0, 0, 0)];
    let states = [ScoreState::default()];
    let (acting, order) = ranked(&cands, &states);
    let mut d = turn_of(&cands, &states, &acting, &order).silent(0, None);
    let hash = f.life.hash();
    for n in 0..3 * TRACE_KEEP as u64 {
        d.at = GameTime(n);
        f.life.chat.motives_mut().trace.note(d);
    }
    assert_eq!(f.life.hash(), hash, "the record changes no hash");
    let trace = f.life.chat().motives().trace();
    let kept: Vec<GameTime> = trace.of(d.who).map(|x| x.at).collect();
    assert_eq!(kept.len(), TRACE_KEEP);
    assert_eq!(kept.last().copied(), Some(GameTime(3 * TRACE_KEEP as u64 - 1)), "the newest stay, oldest first");
    assert_eq!(trace.total() as usize, 3 * TRACE_KEEP, "the count keeps what the list let go");
    assert_eq!(trace.of(PersonId(999)).count(), 0);
}

#[test]
fn a_request_is_recorded_with_its_reason_and_matches_the_line_said() {
    let f = world(&[Without::Food], 30);
    let said: Vec<&Decision> = f.life.chat().motives().trace().of(f.cook).filter(|d| d.fate == Fate::Said && d.winner.motive == Motive::Shortage(Stuff::Flour) && d.winner.target != SpeechTarget::Open).collect();
    let d = said.first().unwrap_or_else(|| panic!("the cook's request is in the record: {:?}", f.life.chat().motives().trace().of(f.cook).collect::<Vec<_>>()));
    let w = &d.winner;
    assert!(w.terms.total > Fx::ZERO && !w.terms.cooling, "{w:?}");
    assert_eq!(w.terms.base, i32::from(w.urgency) * i32::from(w.relevance) / 100 - i32::from(w.cost));
    assert_eq!(w.acting, w.terms.total, "no heads: the rule score decided");
    let (best, why) = d.rejected.expect("silence was always an alternative");
    assert_ne!(best.id, w.id);
    assert!(why != Passed::Outscored || best.acting <= w.acting, "{best:?} {why:?}");
    // The line the record speaks of is the line that was said.
    assert!(f.life.chat().emissions().iter().any(|e| e.speaker == f.cook && e.motive == Some(w.motive) && e.target == w.target));
}

#[test]
fn a_resident_on_an_urgent_task_is_recorded_as_deferring_not_as_silent() {
    let mut f = Fix::new(&[Without::Food]);
    let (inn, now) = (f.inn, f.sim.now());
    f.sim.send(f.cook, sim::Goal::Place(inn), now.plus(2 * GameTime::HOUR));
    f.run(15);
    let held: Vec<Decision> = f.life.chat().motives().trace().of(f.cook).copied().collect();
    let deferred: Vec<&Decision> = held.iter().filter(|d| d.fate == Fate::Deferred).collect();
    assert!(!deferred.is_empty(), "{held:?}");
    for d in &deferred {
        assert!(d.winner.kind.silent());
        let (line, why) = d.rejected.expect("the line that was held back");
        assert_eq!(why, Passed::Busy);
        assert!(!line.kind.silent() && line.acting > Fx::ZERO, "{line:?}");
    }
    assert!(held.iter().all(|d| d.fate != Fate::Said || d.winner.target == SpeechTarget::Open), "no request is put on the way: {held:?}");
    f.sim.end_errand(f.cook);
    f.run(15);
    assert!(f.life.chat().motives().trace().of(f.cook).any(|d| d.fate == Fate::Said && matches!(d.winner.motive, Motive::Shortage(_))), "it asks once free");
}

#[test]
fn a_sort_of_line_is_never_said_again_inside_its_cooldown_and_the_record_replays() {
    let go = || {
        let f = world(&[Without::Food], 90);
        let trace = f.life.chat().motives().trace();
        (trace.of(f.cook).copied().collect::<Vec<Decision>>(), trace.total(), f.life.hash())
    };
    let (a, b) = (go(), go());
    assert_eq!(a, b, "a replay keeps the same record");
    let said: Vec<&Decision> = a.0.iter().filter(|d| d.fate == Fate::Said).collect();
    assert!(said.iter().any(|d| matches!(d.winner.motive, Motive::Shortage(_))), "{said:?}");
    for (i, x) in said.iter().enumerate() {
        for y in &said[i + 1..] {
            if x.winner.tag == y.winner.tag {
                assert!(y.at.since(x.at) >= x.winner.cooldown, "tag {:#x} said again inside its cooldown: {x:?} {y:?}", x.winner.tag);
            }
        }
    }
}

#[test]
fn a_neighbour_believed_ignorant_is_told_in_full_and_what_it_really_holds_changes_nothing() {
    let mut f = Fix::new(&[]);
    let (cook, other) = (f.cook, f.other);
    f.soc.minds.adjust(cook, other, 40, 30, 0);
    f.run(1);
    let (now, inn) = (f.sim.now(), f.inn);
    perceive(cook, inn, f.sim.world(), f.life.living().expect("living"), &mut f.soc.minds, now, None);
    let before = candidates_beside(&mut f, cook, other);
    // The news of the shelf rests on a state seen; a deed of a neighbour may be told beside it.
    let news: Vec<&Candidate> = before.iter().filter(|c| c.kind == CandKind::Tell && c.evidence.is_some() && c.target == SpeechTarget::Person(other)).collect();
    assert_eq!(news.len(), 1, "something seen at the work is news to a liked neighbour: {before:?}");
    let key = news[0].claim().expect("a claim").key;
    assert_eq!(news[0].relevance, 60, "believed ignorant: told in full");
    // The neighbour's own beliefs about the same thing, set either way, are not the speaker's to read.
    for value in [0, 7] {
        f.soc.minds.observe_state(other, key, value, now, now, Stability::Mutable);
        assert_eq!(candidates_beside(&mut f, cook, other), before, "the neighbour holds {value}");
    }
    // What the speaker itself saw of the neighbour does matter: it was seen informed, so there is nothing to tell.
    f.soc.minds.note_saw_observe(cook, other, key, now);
    let after = candidates_beside(&mut f, cook, other);
    assert!(after.iter().all(|c| c.claim().map(|x| x.key) != Some(key) || c.kind != CandKind::Tell), "{after:?}");
}

#[test]
fn equal_scores_break_by_tie_draw_then_id_and_a_loser_added_later_moves_nobody() {
    let alike: Vec<Candidate> = (0..4).map(|id| cand(id, CandKind::Remark, Motive::Greeting, 50, 100, 0)).collect();
    let even = vec![Fx::from_int(50); 4];
    assert_eq!(scores_order(&alike, &even, &[5, 3, 3, 9]), vec![1, 2, 0, 3], "the lower tie draw first, then the lower id");
    assert_eq!(scores_order(&alike, &even, &[0; 4]), vec![0, 1, 2, 3], "all equal: the order of the ids");
    assert_eq!(scores_order(&alike, &even, &[5, 3, 3, 9]), scores_order(&alike, &even, &[5, 3, 3, 9]), "the same input is the same order");
    // A higher score beats a lower tie draw.
    let mut scores = even.clone();
    scores[3] = Fx::from_int(51);
    assert_eq!(scores_order(&alike, &scores, &[5, 3, 3, 9]), vec![3, 1, 2, 0]);
    // A proposal added later that scores lower leaves the order of the others as it was.
    let mut more = alike.clone();
    more.push(cand(4, CandKind::Remark, Motive::Greeting, 10, 100, 0));
    let mut more_scores = even;
    more_scores.push(Fx::from_int(10));
    let order = scores_order(&more, &more_scores, &[5, 3, 3, 9, 0]);
    assert_eq!(order.iter().copied().filter(|&i| i < 4).collect::<Vec<_>>(), vec![1, 2, 0, 3], "the old proposals keep their order");
    assert_eq!(order[4], 4, "and the newcomer comes last");
}

#[test]
fn a_refused_line_is_not_said_marked_said_or_taken_from_the_pending_ones() {
    let mut f = Fix::new(&[]);
    let me = crate::speech::resident_stands(&f.sim)[f.cook.index()];
    let v = PersonId(f.sim.world().people.len() as u32);
    let key = person_key(Stuff::Flour, f.cook);
    let plan = have_plan(Concept::Flour, 3);
    let waiting = crate::player_facts::Pending::Voice { subject: v, index: 0, plan: plan.clone() };
    f.life.chat.facts_mut().set_pending(f.cook, waiting.clone());
    let cand = Candidate { id: 1, kind: CandKind::Volunteer, target: SpeechTarget::Person(v), motive: Motive::HeardNeed, evidence: Some(key), expected_cost: 0, urgency: 60, relevance: 90, plan: Some(plan.clone()), intent: Intent::Sincere, alt_of: None };
    let (totals, said_at, by_motive) = (f.life.chat().totals(), f.life.chat().motives().last_said.clone(), f.life.chat().motives().by_motive.clone());
    let refused = f.life.chat().motives().tally().refused;
    {
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        assert!(!f.life.say_candidate(f.cook, &me, &cand, &mut cx), "no belief, no assertion");
    }
    assert_eq!(f.life.chat().motives().tally().refused, refused + 1, "the refusal is counted");
    assert_eq!(f.life.chat().totals(), totals, "no emission and no delivery was made");
    assert!(f.life.chat().motives().last_answer.is_none(), "nothing was kept as the last answer");
    assert_eq!(f.life.chat().motives().last_said, said_at, "the resident did not take its turn");
    assert_eq!(f.life.chat().motives().by_motive, by_motive, "the sort of line has no cooldown running");
    assert_eq!(f.life.chat.facts_mut().take_pending(f.cook, &plan), Some(waiting), "the waiting guess is still waiting, not marked said");
}

#[test]
fn a_line_refused_on_the_way_is_the_reason_recorded_for_the_one_said_after_it() {
    let cands = [cand(0, CandKind::Wait, Motive::Question, 0, 0, 0), cand(1, CandKind::ExpressNeed, Motive::Hunger, 70, 80, 5), cand(2, CandKind::ExpressNeed, Motive::Shortage(Stuff::Flour), 50, 80, 5)];
    let states = [ScoreState::default(); 3];
    let (acting, order) = ranked(&cands, &states);
    assert_eq!(order, vec![1, 2, 0]);
    let d = turn_of(&cands, &states, &acting, &order).said(2, Some((1, Passed::Refused)));
    assert_eq!((d.fate, d.winner.id), (Fate::Said, 2));
    let (first, why) = d.rejected.expect("the line passed over is named");
    assert_eq!((first.id, why), (1, Passed::Refused), "the first loss and its reason, not just the next in the ranking");
    assert_eq!(first.terms.total, Fx::from_int(51));
}

#[test]
fn a_record_already_full_changes_no_line_and_no_hash() {
    let go = |prefill: bool| {
        let mut f = Fix::new(&[Without::Food]);
        if prefill {
            let cands = [cand(0, CandKind::Wait, Motive::Question, 0, 0, 0)];
            let states = [ScoreState::default()];
            let (acting, order) = ranked(&cands, &states);
            let mut d = turn_of(&cands, &states, &acting, &order).silent(0, None);
            d.who = f.cook;
            for n in 0..2 * TRACE_KEEP as u64 {
                d.at = GameTime(n);
                f.life.chat.motives_mut().trace.note(d);
            }
        }
        f.run(90);
        let lines: Vec<_> = f.life.chat().emissions().iter().map(|e| (e.speaker, e.target, e.motive, e.surface.clone())).collect();
        (lines, f.life.hash(), f.life.chat().motives().tally().lines)
    };
    let (empty, full) = (go(false), go(true));
    assert!(!empty.0.is_empty(), "the run has lines to compare");
    assert_eq!(empty, full, "what the record held beforehand moves no draw, no line and no hash");
}

#[test]
fn initiation_follows_hunger_the_time_since_the_last_reply_and_the_cooldown_and_not_the_task_load() {
    let ask = |urgency| cand(1, CandKind::ExpressNeed, Motive::Hunger, urgency, 80, 5);
    let idle = ScoreState::default();
    // Hunger (the urgency of the ask): none presses nothing, much presses.
    assert!(terms(&ask(0), &idle).total < Fx::ZERO, "no hunger, no reason to ask");
    assert!(terms(&ask(70), &idle).total > Fx::ZERO);
    // The time since the last reply: a credit of one point a step, bounded.
    let aged = |silent_for| terms(&ask(70), &ScoreState { silent_for, ..idle });
    assert_eq!(aged(AGE_STEP - 1).age, 0);
    assert_eq!(aged(3 * AGE_STEP).age, 3);
    assert_eq!(aged(1000 * AGE_STEP).age, AGE_MAX, "the credit never grows past its bound");
    assert_eq!(aged(1000 * AGE_STEP).total, Fx::from_int(aged(0).base + AGE_MAX));
    // The task load: being at work changes nothing about an ask.
    assert_eq!(terms(&ask(70), &ScoreState { working: true, ..idle }), terms(&ask(70), &idle));
    // The cooldown of the sort: at one second short it still blocks, at the exact span and after it does not.
    let cooldown = cooldown_of(&ask(70));
    assert!(cooldown > 0);
    let since = |s: Option<u64>| terms(&ask(70), &ScoreState { since_motive: s, silent_for: 3 * AGE_STEP, ..idle });
    assert!(since(Some(cooldown - 1)).cooling && since(Some(cooldown - 1)).age == 0, "cooling: no credit for the silence");
    assert!(!since(Some(cooldown)).cooling && !since(Some(cooldown + 1)).cooling && !since(None).cooling);
    // Hunger cannot override the cooldown: the hungriest ask still loses while it cools.
    assert!(terms(&ask(100), &ScoreState { since_motive: Some(cooldown - 1), ..idle }).total < Fx::ZERO);
    assert!(terms(&ask(70), &ScoreState { blocked: true, ..idle }).cooling, "a repeat of the same content blocks too");
}

#[test]
fn a_request_without_new_facts_is_put_at_most_twice_a_day_to_one_person_and_a_new_fact_lifts_it() {
    let (who, to, other) = (PersonId(1), PersonId(2), PersonId(3));
    let now = GameTime(0).plus(GameTime::DAY);
    let flour = |target| Candidate { target: SpeechTarget::Person(target), ..cand(1, CandKind::ExpressNeed, Motive::Shortage(Stuff::Flour), 70, 80, 5) };
    let mut m = Motives::default();
    assert!(!m.blocked(who, to, Stuff::Flour, 2, now), "nothing asked yet");
    m.said(who, &flour(to), 2, now);
    assert!(!m.blocked(who, to, Stuff::Flour, 2, now), "put once, unanswered: it may be put again");
    m.said(who, &flour(to), 2, now.plus(GameTime::HOUR));
    assert!(m.blocked(who, to, Stuff::Flour, 2, now.plus(2 * GameTime::HOUR)), "put twice with no news: the initiative stops");
    assert!(!m.blocked(who, to, Stuff::Flour, 3, now.plus(2 * GameTime::HOUR)), "a larger lack is a new fact");
    assert!(!m.blocked(who, other, Stuff::Flour, 2, now.plus(2 * GameTime::HOUR)), "another person is not the one asked");
    assert!(!m.blocked(who, to, Stuff::Flour, 2, now.plus(GameTime::DAY)), "a new day lifts it");
    assert_eq!(m.asked(who, to, Stuff::Flour).map(|a| a.tries), Some(2));
}
