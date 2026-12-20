//! Residents speaking from a shortage, hunger or habit: requests, visits, silence, determinism.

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

/// Packet 2S8: with the food taken away, hunger is felt (tension rises), said (requests for bread) and acted on, more than in the stocked town of the same seed.
#[test]
fn a_shortage_is_felt_and_spoken_of() {
    let count = |f: &Fix, pred: &dyn Fn(&crate::organic::SpeechEmission) -> bool| f.life.chat().emissions().iter().filter(|e| pred(e)).count();
    let tension = |f: &Fix| -> u32 { (0..f.sim.world().people.len()).map(|i| u32::from(f.sim.tension(PersonId(i as u32)).irritability.0)).sum() };
    let (short, fed) = (world(&[Without::Food], 4 * 1440), world(&[], 4 * 1440));
    let (ts, tf) = (short.life.chat().motives().tally(), fed.life.chat().motives().tally());
    assert!(ts.felt > tf.felt, "the shortage is felt on more person-days: {} against {}", ts.felt, tf.felt);
    assert!(tension(&short) > tension(&fed), "irritability {} against {}", tension(&short), tension(&fed));
    let asks = |e: &crate::organic::SpeechEmission| matches!(e.motive, Some(Motive::Hunger | Motive::Shortage(_))) && e.target != SpeechTarget::Open;
    assert!(count(&short, &asks) > count(&fed, &asks), "more is asked for");
    assert!(crate::drive::hunger_need(0) == 0 && crate::drive::hunger_need(100) == 100 && crate::drive::felt_food(10, 80) > 60);
}

/// A resident who avoids the inn is not sent there on a trip of its own; the same town, not avoiding, does send some.
#[test]
fn a_resident_who_avoids_the_inn_makes_no_visit_to_it() {
    let mut free = Fix::new(&[]);
    assert!(inn_errand_minutes(&mut free, 3) > 0, "control: customers walk to the inn");
    let mut f = Fix::new(&[]);
    let (inn, folk) = (f.inn, f.sim.world().people.len());
    for i in 0..folk {
        f.sim.avoid(PersonId(i as u32), inn, 100);
    }
    assert_eq!(inn_errand_minutes(&mut f, 3), 0, "no errand to an avoided inn");
}

/// A resident who said it should go back to work walks there, unless it avoids the place; none sets out then.
#[test]
fn a_resident_told_to_go_back_does_not_walk_to_an_avoided_place() {
    use lingua::english::lead::Leaving;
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
    assert_eq!(message.certainty, lingua::english::speech::said(&lingua::english::SpeechPlan { certainty: Certainty::Heard, ..p.clone() }).0.certainty);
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
