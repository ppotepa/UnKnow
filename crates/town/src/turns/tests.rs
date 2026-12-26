use super::*;
use crate::listening::Stakes;

const ME: PersonId = PersonId(1);
const YOU: PersonId = PersonId(9);

fn t(s: u64) -> GameTime {
    GameTime(1000 + s)
}

#[test]
fn a_busy_floor_cannot_resurrect_a_prompt_or_a_closed_topic() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Bread?", None, (20, 40));
    let prompt = x.take_due(t(20)).remove(0);
    x.put_back(prompt, t(60));
    assert_eq!(x.items().len(), 1);
    x.heard_by(ME, YOU, true, t(60));
    assert!(x.is_empty());

    x.asked(ME, YOU, t(0), 6, "Bread?", None, (20, 40));
    let due = x.take_due(t(60));
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].kind, Kind::Close);
    x.put_back(due[0].clone(), t(60 + RUN_GAP));
    assert!(x.is_empty());
}

#[test]
fn a_return_keeps_its_source_and_expires_or_settles_on_the_original_topic() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Bread?", Some(Concept::Bread), (20, 40));
    x.heard_on(ME, YOU, true, Some(Concept::Milk), t(1));
    assert_eq!(x.items()[0].because, 5);
    let mut delayed = x.clone();
    x.heard_on(ME, YOU, false, Some(Concept::Milk), t(2));
    x.heard_on(YOU, ME, true, Some(Concept::Bread), t(2));
    assert_eq!(x.items().len(), 1);
    x.heard_on(ME, YOU, true, Some(Concept::Bread), t(3));
    assert!(x.is_empty());
    delayed.heard_by(ME, YOU, true, t(8));
    assert!(delayed.take_due(t(1 + RUN_GAP)).is_empty());
}

#[test]
fn replay_digest_detects_question_topic_and_original_deadline_after_deferral() {
    let digest = |topic, wait| {
        let mut x = Turns::default();
        x.asked(ME, YOU, t(0), 5, "Which?", topic, (20, wait));
        let close = x.take_due(t(80)).remove(0);
        x.put_back(close, t(100));
        let mut h = Hash64::new();
        x.hash_into(&mut h);
        h.finish()
    };
    let bread = digest(Some(Concept::Bread), 40);
    assert_eq!(bread, digest(Some(Concept::Bread), 40));
    assert_ne!(bread, digest(Some(Concept::Milk), 40));
    assert_ne!(bread, digest(Some(Concept::Bread), 41));
}

#[test]
fn a_question_unanswered_is_prompted_then_closed_in_that_order() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "What do you need?", None, (20, 40));
    assert!(!x.due(t(19)) && x.due(t(20)));
    let first = x.take_due(t(20));
    assert_eq!(first.iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Prompt]);
    assert!(!x.due(t(59)) && x.due(t(60)));
    assert_eq!(x.take_due(t(60))[0].kind, Kind::Close);
    assert!(x.is_empty());
}

#[test]
fn an_answer_settles_the_question_and_a_question_back_cuts_it_off_once() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
    x.heard_on(ME, YOU, false, Some(Concept::Bread), t(5));
    assert!(x.is_empty(), "answered");
    x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
    x.heard_by(ME, YOU, true, t(5));
    assert_eq!(x.items().len(), 1);
    assert_eq!(x.items()[0].kind, Kind::Return);
    assert_eq!(x.items()[0].due, t(5 + RETURN_AFTER));
    x.heard_by(ME, YOU, true, t(8));
    assert_eq!(x.items().len(), 1, "a topic is returned to once: the next line does not make another return");
    // Also when the prompt has been said already and only the closing is left.
    let mut y = Turns::default();
    y.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
    y.take_due(t(20));
    y.heard_by(ME, YOU, true, t(30));
    assert_eq!(y.items().iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Return]);
    let back = x.take_due(t(100));
    assert_eq!(back[0].text, "Do you want bread?");
    assert!(x.is_empty());
}

#[test]
fn a_line_of_another_does_not_settle_what_is_owed_to_you() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Well?", None, (20, 40));
    x.heard_by(ME, PersonId(3), false, t(5));
    assert_eq!(x.items().len(), 2);
}

#[test]
fn a_run_of_replies_counts_and_starts_over_after_a_quiet_gap_or_another_talk() {
    let mut x = Turns::default();
    assert_eq!([x.replied(ME, YOU, 1, t(0)), x.replied(ME, YOU, 1, t(10)), x.replied(ME, YOU, 1, t(20))], [1, 2, 3]);
    assert_eq!(x.replied(ME, YOU, 2, t(30)), 1, "another talk");
    assert_eq!(x.replied(ME, YOU, 2, t(30 + RUN_GAP + 1)), 1, "after a gap");
}

#[test]
fn leaving_cancels_the_old_question_only_for_the_departing_pair() {
    let mut x = Turns::default();
    for who in [ME, PersonId(8)] {
        x.asked(who, YOU, t(0), 1, "Bread?", None, (10, 30));
        x.heard_by(who, YOU, true, t(1));
    }
    x.walk_on(ME, YOU, t(3), Leaving::Work);
    x.heard_by(ME, YOU, true, t(4));
    assert_eq!(x.items().len(), 1);
    assert_eq!((x.items()[0].me, x.items()[0].kind), (PersonId(8), Kind::Return));
}

#[test]
fn a_resident_who_left_does_not_take_the_talk_up_for_a_while() {
    let mut x = Turns::default();
    x.walk_on(ME, YOU, t(WALKED_FOR), Leaving::Work);
    assert!(x.walking(ME, YOU, t(10)) && !x.walking(ME, YOU, t(WALKED_FOR)) && !x.walking(YOU, ME, t(10)));
    x.tidy(t(WALKED_FOR));
    assert!(x.is_empty());
}

#[test]
fn one_refusal_for_a_departure_not_one_for_a_line() {
    for why in [Leaving::Work, Leaving::Busy, Leaving::Bored, Leaving::Grudge, Leaving::Late, Leaving::Hunger] {
        let mut turns = Turns::default();
        turns.walk_on(ME, YOU, t(60), why);
        turns.decline_once(ME, PersonId(8), t(1), 1);
        turns.decline_once(ME, YOU, t(10), 2);
        turns.decline_once(ME, YOU, t(10), 2);
        turns.decline_once(ME, YOU, t(11), 3);
        let due = turns.take_due(t(12));
        assert_eq!(due.iter().map(|i| (i.kind, i.because)).collect::<Vec<_>>(), vec![(Kind::Decline, 2)]);
        assert!(turns.walking(ME, YOU, t(59)));
        assert!(!turns.walking(ME, YOU, t(60)));
        // A new departure owes its own refusal.
        turns.walk_on(ME, YOU, t(90), why);
        turns.decline_once(ME, YOU, t(61), 4);
        assert_eq!(turns.take_due(t(63)).len(), 1);
    }
}

#[test]
fn one_who_must_go_counts_its_replies_and_then_says_farewell() {
    let mut x = Turns::default();
    x.press(ME, YOU, Leaving::Hunger, t(0), 1);
    assert!(x.pressed(ME, YOU) && !x.pressed(YOU, ME));
    for i in 1..u64::from(PRESSED_LINES) {
        x.pressed_reply(ME, YOU, t(10), 1 + i);
        assert!(x.take_due(t(10 + WOKEN_AFTER)).is_empty());
    }
    x.pressed_reply(ME, YOU, t(20), 9);
    let due = x.take_due(t(20 + WOKEN_AFTER));
    assert_eq!(due.iter().map(|i| (i.kind, i.because)).collect::<Vec<_>>(), vec![(Kind::Farewell(Leaving::Hunger), 9)]);
    x.tidy(t(30));
    assert!(!x.pressed(ME, YOU));
}

#[test]
fn a_farewell_after_a_deferral_is_answered_with_a_parting() {
    let mut turns = Turns::default();
    turns.walk_on(ME, YOU, t(60), Leaving::Work);
    turns.decline_once(ME, YOU, t(1), 1);
    turns.part_once(ME, YOU, t(2), 2, false);
    turns.part_once(ME, YOU, t(3), 3, true);
    let due = turns.take_due(t(10));
    assert_eq!(due.iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Decline, Kind::Parting { thanks: false }, Kind::Parting { thanks: true }]);
    assert!(turns.walking(ME, YOU, t(59)));
}

#[test]
fn typing_puts_off_the_prompt_and_the_closing_of_the_one_who_asked() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "What do you need?", None, (PROMPT_MIN, CLOSE_MIN));
    // Another pair's question is not the typist's to hold.
    x.asked(PersonId(8), PersonId(7), t(0), 6, "Bread?", None, (PROMPT_MIN, CLOSE_MIN));
    x.typing(YOU, t(150));
    assert!(x.take_due(t(150 + PROMPT_MIN - 1)).iter().all(|i| i.me == PersonId(8)));
    assert_eq!(x.take_due(t(150 + PROMPT_MIN))[0].kind, Kind::Prompt);
    let close = x.items().iter().find(|i| i.me == ME).expect("the closing stays");
    assert_eq!((close.kind, close.due), (Kind::Close, t(150 + PROMPT_MIN + CLOSE_MIN)));
    // Typing at once keeps the prompt at PROMPT_MIN from that moment.
    let mut y = Turns::default();
    y.asked(ME, YOU, t(0), 5, "Well?", None, (PROMPT_MIN, CLOSE_MIN));
    y.typing(YOU, t(1));
    assert_eq!(y.items()[0].due, t(PROMPT_MIN + 1));
}

#[test]
fn a_woken_resident_answers_once_a_night() {
    let mut x = Turns::default();
    x.woke(ME, YOU, t(0), 7);
    x.woke(ME, YOU, t(1), 8);
    assert_eq!(x.items().len(), 1);
    assert!(x.owes());
    let i = x.take_due(t(WOKEN_AFTER)).remove(0);
    assert_eq!((i.kind, i.because), (Kind::Woken, 7));
    assert!(!x.was_woken(ME, t(5)));
    x.note_woken(ME, t(5));
    assert!(x.was_woken(ME, t(60)) && !x.was_woken(ME, t(5 + WOKEN_GAP)));
}

#[test]
fn a_pending_afterthought_is_queued_once_and_only_by_the_talkative() {
    let mut x = Turns::default();
    assert!(!x.plan_stock(ME, YOU, t(0), 1, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 0), "a silent one adds nothing");
    assert!(x.plan_stock(ME, YOU, t(0), 1, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 100));
    assert!(!x.plan_stock(ME, YOU, t(1), 2, Concept::Bread, 5, "Oh, and I have 5 loaves.".into(), 1, 100), "not twice");
    let i = &x.items()[0];
    assert!((t(AFTER_MIN)..=t(AFTER_MIN + AFTER_SPREAD)).contains(&i.due));
    // The other speaking first takes it back.
    x.heard_by(ME, YOU, false, t(2));
    assert!(x.is_empty() || x.items().iter().all(|i| i.kind != Kind::After));
}

#[test]
fn an_interrupted_count_is_unshared_and_only_the_latest_delivered_count_suppresses() {
    let mut x = Turns::default();
    let bread = Concept::Bread;
    let day = t(0).day();
    let plan = |x: &mut Turns, qty| x.plan_stock(ME, YOU, t(0), 1, bread, qty, "More bread.".into(), 1, 100);
    assert!(plan(&mut x, 5));
    assert!(!plan(&mut x, 5));
    assert!(!x.shared_stock(ME, YOU, bread, 5, day));
    x.heard_by(ME, YOU, false, t(1));
    assert!(x.is_empty());
    assert!(plan(&mut x, 5));
    assert!(plan(&mut x, 3));
    assert_eq!(x.items().iter().map(|i| i.qty).collect::<Vec<_>>(), vec![Some(3)]);
    x.take_due(t(20));
    x.note_stock(ME, YOU, bread, 3, day);
    assert!(!plan(&mut x, 3));
    assert!(plan(&mut x, 5));
    x.note_stock(ME, YOU, bread, 5, day);
    assert!(!x.shared_stock(ME, YOU, bread, 3, day));
    assert!(x.shared_stock(ME, YOU, bread, 5, day));
    assert!(!x.shared_stock(ME, YOU, bread, 5, day + 1));
    assert!(!x.shared_stock(ME, PersonId(8), bread, 5, day));
}

#[test]
fn only_the_hearing_residents_question_changes_and_an_answer_cancels_the_return() {
    let mut x = Turns::default();
    let other = PersonId(3);
    x.asked(ME, YOU, t(0), 1, "Well?", None, (20, 40));
    x.asked(other, YOU, t(0), 2, "Well?", None, (20, 40));
    x.heard_by(ME, YOU, true, t(1));
    assert_eq!(x.items().iter().filter(|i| i.me == other).count(), 2);
    assert_eq!(x.items().iter().find(|i| i.me == ME).unwrap().kind, Kind::Return);
    x.heard_by(ME, YOU, true, t(2));
    assert_eq!(x.items().iter().filter(|i| i.me == ME).count(), 1);
    x.heard_by(ME, YOU, false, t(3));
    assert!(x.items().iter().all(|i| i.me == other));
    assert_eq!(x.items().len(), 2);
}

#[test]
fn a_state_kept_is_hashed_and_nothing_is_not() {
    let mut a = Hash64::new();
    let mut x = Turns::default();
    x.hash_into(&mut a);
    assert_eq!(a.finish(), Hash64::new().finish());
    x.walk_on(ME, YOU, t(5), Leaving::Work);
    let mut b = Hash64::new();
    x.hash_into(&mut b);
    assert_ne!(b.finish(), Hash64::new().finish());
}

#[test]
fn low_listening_waits_for_turn_six_and_leaves_bored_or_busy() {
    let mut world = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    world.people[0].character = world::Character::MID;
    let mut sim = sim::Sim::new(world);
    let hours_until_noon = (12 + 24 - sim.now().hour()) % 24;
    sim.advance(hours_until_noon * 3600);
    let h = kernel::Unit::HALF;
    let persona = overmind::Persona {
        sheet: world::Sheet::new([5; 7], [world::Skill::Speak, world::Skill::Read, world::Skill::Charm]),
        temperament: world::Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h },
    };
    let soc = overmind::Society::from_world(sim.world(), persona, sim.now());
    let mut living = crate::living::Living::seed(sim.world(), 1);
    living.set_hunger(PersonId(0), 0);
    let projects = crate::project::Projects::new();
    let g = Ground {
        sim: &sim,
        soc: &soc,
        needs: None,
        living: Some(&living),
        projects: &projects,
        stands: crate::speech::resident_stands(&sim),
        quote: None, requests: &[],
    };
    let me = PersonId(0);
    let to = PersonId(16);
    assert_eq!(leaving_with_listening(me, to, &g, 1, Some(10), Stakes::default()), None);
    assert_eq!(leaving_with_listening(me, to, &g, 5, Some(10), Stakes::default()), None);
    assert_eq!(leaving_with_listening(me, to, &g, 6, Some(20), Stakes::default()), None, "from 20 up a level does not bore");
    let sixth = leaving_with_listening(me, to, &g, 6, Some(10), Stakes::default());
    let busy = busy_toward_visitor(me, to, &g);
    // Nobody leaves to go back to the place it stands in.
    let at_work = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) == Some(sim.world().people[0].work);
    assert_eq!(sixth, if busy { (!at_work).then_some(Leaving::Busy) } else { Some(Leaving::Bored) });
    assert_eq!(destination(sim.world(), me, Leaving::Busy), Some(sim.world().people[0].work));
    assert_eq!(destination(sim.world(), me, Leaving::Bored), None);

    // Between two residents the rules of before stand: turn three at a level under 30, and the waits 14 and 20 at patience 0.
    let other = PersonId(1);
    assert!(is_visitor(to, &g) && !is_visitor(other, &g));
    assert_eq!(leaving_with_listening(me, other, &g, 2, Some(25), Stakes::default()), None);
    let third = leaving_with_listening(me, other, &g, 3, Some(25), Stakes::default());
    assert_eq!(third, if busy_toward_visitor(me, other, &g) { (!at_work).then_some(Leaving::Busy) } else { Some(Leaving::Bored) });
    let patience = reply::patience_toward(me, other, &g).clamp(0, 100) as u64;
    let hungry = reply::Mood::of(me, &g).hungry;
    let want = (14 + patience / 5, 20 + patience / 2);
    let want = if hungry { (want.0 * 3 / 4, want.1 * 3 / 4) } else { want };
    assert_eq!(waits(me, other, &g), want);
    // Toward the visitor the same resident waits for a person to type.
    let patience = reply::patience_toward(me, to, &g).clamp(0, 100) as u64;
    let want = (PROMPT_MIN + patience * 2, CLOSE_MIN + patience * 3);
    let want = if hungry { (want.0 * 3 / 4, want.1 * 3 / 4) } else { want };
    assert_eq!(waits(me, to, &g), want);
}

#[test]
fn a_question_about_the_thing_just_asked_is_not_returned_to() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Do you want bread?", Some(Concept::Bread), (20, 40));
    x.heard_on(ME, YOU, true, Some(Concept::Bread), t(5));
    assert!(x.items().is_empty(), "the question about the bread closes the expectation");
    x.asked(ME, YOU, t(10), 6, "Do you want bread?", Some(Concept::Bread), (20, 40));
    x.heard_on(ME, YOU, true, Some(Concept::Milk), t(15));
    assert_eq!(x.items().iter().map(|i| i.kind).collect::<Vec<_>>(), vec![Kind::Return], "another topic is returned to");
}

#[test]
fn a_flour_question_stays_open_after_a_digression_and_a_bare_count_fills_it_without_a_purchase() {
    let mut x = Turns::default();
    x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
    // A question about another thing (the age or the name) cuts it off once; the flour role is kept.
    x.heard_on(ME, YOU, true, Some(Concept::Name), t(5));
    assert_eq!(x.items().len(), 1);
    assert_eq!(x.items()[0].kind, Kind::Return);
    assert_eq!(x.items()[0].open.len(), 1);
    assert_eq!((x.items()[0].open[0].topic, x.items()[0].open[0].slot), (Some(Concept::Flour), Slot::Quantity));
    // A statement with no topic closes no role that has one.
    x.heard_on(ME, YOU, false, None, t(6));
    assert_eq!(x.items().len(), 1);
    // "Five bags.": the count and its unit go to the flour role, which is then closed.
    assert_eq!(
        x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None),
        QuantityBinding::Bound { topic: Some(Concept::Flour), qty: 5, unit: Some(Concept::Bag) }
    );
    assert!(x.items().is_empty());
    assert_eq!(x.bound(), &[BoundQuantity { me: ME, to: YOU, topic: Some(Concept::Flour), qty: 5, unit: Some(Concept::Bag) }]);
    assert_eq!(x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None), QuantityBinding::NoRole);
    x.ask_which(ME, YOU, t(7), 9);
    x.ask_which(ME, YOU, t(8), 10);
    let due = x.take_due(t(7 + WOKEN_AFTER));
    assert_eq!((due.len(), due[0].kind, due[0].text.as_str()), (1, Kind::Which, WHICH_PRODUCT));
}

#[test]
fn a_line_closes_only_the_roles_it_answers() {
    let mut x = Turns::default();
    x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
    x.asked_quantity(ME, YOU, t(1), 6, "How many loaves?", Some(Concept::Bread), (20, 40));
    assert!(x.items().iter().all(|i| i.open.len() == 2), "two roles under one deadline, not one pair expectation");
    x.heard_on(ME, YOU, false, Some(Concept::Bread), t(5));
    assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Flour)));
    assert!(x.items().iter().all(|i| i.topic == Some(Concept::Flour)));
    x.heard_on(ME, YOU, false, Some(Concept::Flour), t(6));
    assert!(x.items().is_empty());
}

#[test]
fn two_goods_waiting_for_a_count_tie_and_bind_nothing() {
    let mut x = Turns::default();
    x.asked_quantity(ME, YOU, t(0), 5, "How many bags of flour?", Some(Concept::Flour), (20, 40));
    x.asked_quantity(ME, YOU, t(1), 6, "How many loaves?", Some(Concept::Bread), (20, 40));
    let before = x.items().to_vec();
    assert_eq!(
        x.bind_quantity(ME, YOU, 5, Some(Concept::Bag), None),
        QuantityBinding::Tie(vec![Some(Concept::Flour), Some(Concept::Bread)])
    );
    assert_eq!(x.items(), &before[..], "nothing bound, nothing closed");
    // Naming the good picks its role and leaves the other one open.
    assert_eq!(
        x.bind_quantity(ME, YOU, 2, None, Some(Concept::Bread)),
        QuantityBinding::Bound { topic: Some(Concept::Bread), qty: 2, unit: None }
    );
    assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Flour)));
    // Another pair is untouched.
    assert_eq!(x.bind_quantity(ME, PersonId(3), 1, None, None), QuantityBinding::NoRole);
}

#[test]
fn a_bare_yes_or_no_answers_the_oldest_role_only() {
    let mut x = Turns::default();
    x.asked_quantity(ME, YOU, t(0), 5, "Flour?", Some(Concept::Flour), (20, 40));
    x.asked_quantity(ME, YOU, t(1), 6, "Bread?", Some(Concept::Bread), (20, 40));
    x.heard_line(ME, YOU, Heard { understood: true, asks: false, replies: true, topic: None }, t(5));
    assert!(x.items().iter().all(|i| i.open.len() == 1 && i.open[0].topic == Some(Concept::Bread)));
    x.heard_line(ME, YOU, Heard { understood: false, asks: false, replies: true, topic: None }, t(6));
    assert_eq!(x.items().len(), 1, "an unclear line closes nothing; the open Bread role is kept in its return");
    assert_eq!(x.items()[0].open.len(), 1);
}

#[test]
fn a_question_of_what_was_meant_is_not_returned_to() {
    let mut x = Turns::default();
    x.asked(ME, YOU, t(0), 5, "Which item do you mean?", None, (20, 40));
    x.meant(ME, YOU);
    x.heard_by(ME, YOU, true, t(5));
    assert!(x.items().is_empty(), "{:?}", x.items());
}

#[test]
fn an_apology_ends_a_talk_left_for_a_grudge() {
    let mut turns = Turns::default();
    turns.walk_on(ME, YOU, t(60), Leaving::Grudge);
    assert!(turns.shuns(ME, YOU, t(1)));
    turns.forgive(ME, YOU);
    assert!(!turns.walking(ME, YOU, t(1)));
}

#[test]
fn hunger_is_not_announced_while_a_question_is_open() {
    let mut x = Turns::default();
    x.plan_leave(ME, YOU, t(0), 1, Leaving::Hunger);
    x.heard_by(ME, YOU, true, t(1));
    assert!(x.items().is_empty(), "the leave planned is put off by a question");
    x.plan_leave(ME, YOU, t(2), 2, Leaving::Hunger);
    assert!(x.items().is_empty(), "and none is planned while it is open");
    x.plan_leave(ME, YOU, t(3), 3, Leaving::Grudge);
    assert_eq!(x.items().len(), 1, "a grudge does not wait");
    let mut y = Turns::default();
    y.heard_by(ME, YOU, false, t(4));
    y.plan_leave(ME, YOU, t(5), 4, Leaving::Hunger);
    assert_eq!(y.items().len(), 1);
}

#[test]
fn a_return_is_not_said_beside_a_question_a_miss_or_a_not_known_answer() {
    use crate::basis::Basis;
    use lingua::marks::Certainty;
    use lingua::say::Say;
    let tells = Say::bare(lingua::acts::Act::Assert).plan();
    let asks = Say::bare(lingua::acts::Act::AskIf).plan();
    let unknown = Say::bare(lingua::acts::Act::Assert).certainty(Certainty::DontKnow).plan();
    assert!(return_fits(&[(&tells, Basis::Formula)], false, true));
    assert!(!return_fits(&[(&tells, Basis::Formula), (&asks, Basis::Formula)], false, false));
    assert!(!return_fits(&[(&tells, Basis::Inferred("missed"))], false, false));
    assert!(!return_fits(&[(&tells, Basis::Formula)], true, false));
    assert!(!return_fits(&[(&unknown, Basis::Formula)], false, true));
    assert!(return_fits(&[(&unknown, Basis::Formula)], false, false));
}
