use super::*;

#[test]
fn focus_helps_the_next_turn_and_memory_keeps_that_turns_attention() {
    let run = |focus| {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { focus, listening: true, ..memory_on() });
        let _ = asked(&mut f, "Do you have bread?");
        let first = f.life.chat.engagement_of(f.host, f.visitor).unwrap();
        let _ = asked(&mut f, "How much is the bread?");
        let second = f.life.chat.engagement_of(f.host, f.visitor).unwrap();
        let moves = f.life.chat.memory.of(f.host).into_iter().filter(|m| m.kind == crate::memory::Kind::Move).collect::<Vec<_>>();
        assert!(moves.iter().any(|m| m.clarity == second), "{moves:?}");
        (first, second)
    };
    let plain = run(false);
    let focused = run(true);
    assert_eq!(focused.0, plain.0, "a line cannot boost its own relevance");
    assert!(focused.1 > plain.1 && focused.1 <= plain.1 + 8, "{plain:?} / {focused:?}");
}

#[test]
fn a_recent_understood_topic_returns_to_attention_after_an_interruption() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { focus: false, ..conversation_on() });
    let bread = "Do you have bread?";
    assert!(asked(&mut f, bread).contains("bread") || f.life.chat.memory.of(f.host).iter().any(|r| r.kind == crate::memory::Kind::Move));
    assert!(asked(&mut f, "Where is the well?").contains("well"));
    let level = |f: &Fix, speaker, text: &str, now| {
        let g = Ground {
            sim: &f.sim, soc: &f.soc, living: f.life.living.as_ref(), projects: &f.life.projects,
            stands: vec![f.host_stand(), f.visitor_stand()], quote: None, requests: &[],
        };
        let a = Engine.analyze(text, &LanguageContext::everything());
        let u = Utter { id: 0, speaker, from: f.visitor_stand(), text: text.into(), volume: Volume::Say, to: Some(f.host) };
        f.life.chat.player_listening(f.host, &u, &a, true, true, &g, now)
    };
    let now = f.sim.now();
    let other = f.sim.world().people.iter().find(|p| p.id != f.host).unwrap().id;
    let remembered = level(&f, f.visitor, bread, now);
    let faded = level(&f, f.visitor, bread, GameTime(now.0 + 10 * GameTime::MINUTE));
    let unrelated = level(&f, f.visitor, "Do you have an axe?", now);
    let other_speaker = level(&f, other, bread, now);
    f.life.chat.organic.memory = false;
    let plain = level(&f, f.visitor, bread, now);
    assert!(remembered > plain && remembered - plain <= 6, "{remembered} / {plain}");
    assert_eq!(faded, plain);
    assert_eq!(unrelated, level(&f, f.visitor, "Do you have an axe?", now));
    assert_eq!(other_speaker, level(&f, other, bread, now));
}

#[test]
fn hunger_competes_with_an_open_promise_on_the_same_wood_question() {
    let run = |open, hunger| {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { focus: false, listening: true, ..memory_on() });
        let host = f.host;
        let visitor = f.visitor;
        let _ = asked(&mut f, if open { "I can bring wood tomorrow." } else { "Hi." });
        // Stay below the general low-attention threshold of 70.
        f.things().set_hunger(host, hunger);
        let line = "Do you have wood?";
        let now = f.sim.now();
        let stakes = concern(&f, visitor, line, now);
        assert_eq!(stakes.0, open);
        f.life.set_lab(true);
        let _ = only(tell_host(&mut f, line));
        assert!(f.life.take_deed_trace().is_empty());
        stakes.2
    };

    let rested = i16::from(run(true, 0)) - i16::from(run(false, 0));
    let hungry = i16::from(run(true, 69)) - i16::from(run(false, 69));
    assert!(hungry < rested && hungry > 0, "attention from the promise: {rested} / {hungry}");
}

#[test]
fn attention_to_a_promise_tracks_delivery_then_the_personal_outcome() {
    let run = |keep: bool, memory: bool| {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { focus: false, listening: true, memory, ..memory_on() });
        let (who, other) = (f.host, f.visitor);
        let wood = "Do you have wood?";
        let plain = concern(&f, other, wood, f.sim.now());
        let _ = asked(&mut f, "I can bring wood tomorrow.");
        assert_eq!(f.life.chat.counters().promises, 1);
        let now = f.sim.now();
        let open = concern(&f, other, wood, now);
        assert!(open.0 && open.1 == 0 && open.2 > plain.2, "{plain:?} / {open:?}");
        assert!(!concern(&f, other, "Do you have bread?", now).0);
        if keep {
            let l = f.life.living.as_mut().unwrap();
            let id = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(other), Owner::Person(other)).unwrap();
            l.ledger.sell(f.sim.world(), &mut l.things, id, 2, other, who, 0, 0).unwrap();
            let mut bytes = Vec::new();
            l.ledger.encode(&mut bytes);
            l.ledger = crate::ledger::Ledger::decode(&bytes).unwrap();
            l.ledger.discard(&mut l.things, id, 2).unwrap();
            assert!(l.things.get(id).is_none());
            assert!(!concern(&f, other, wood, now).0, "delivered before the deadline");
        }
        f.later(3);
        assert_eq!(f.life.chat.counters().promises_kept, u32::from(keep));
        assert_eq!(f.life.chat.counters().promises_broken, u32::from(!keep));
        let settled = now.plus(3 * GameTime::DAY);
        let result = concern(&f, other, wood, settled);
        assert!(!result.0);
        assert_eq!(concern(&f, other, "Do you have bread?", settled).1, 0);
        assert_eq!(concern(&f, PersonId((who.0 + 1) % 16), wood, settled).1, 0);
        assert_eq!(concern(&f, other, wood, now).1, 0);
        let half = concern(&f, other, wood, settled.plus(GameTime::DAY / 2));
        let gone = concern(&f, other, wood, settled.plus(GameTime::DAY));
        assert_eq!((half.1, gone.1), (result.1 / 2, 0));
        assert_eq!(result.2 > gone.2, memory, "{result:?} / {gone:?}");
        result.1
    };
    let (kept, broken) = (run(true, true), run(false, true));
    assert!((8..=14).contains(&kept) && (8..=14).contains(&broken));
    assert_eq!(run(false, false), 0);
}

#[test]
fn a_wheat_promise_can_be_met_with_the_crop_but_not_with_flour() {
    for kind in [Kind::Grain, Kind::Flour] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let (who, other) = (f.host, f.visitor);
        let _ = asked(&mut f, "I can bring wheat tomorrow.");
        assert_eq!(f.life.chat.counters().promises, 1);
        assert!(concern(&f, other, "Do you have wheat?", f.sim.now()).0);
        f.life.note_delivery(other, who, crate::concepts::mcl_of_thing(kind), f.sim.now());
        f.later(3);
        assert_eq!(f.life.chat.counters().promises_kept, u32::from(kind == Kind::Grain));
    }
}

#[test]
fn attention_to_a_category_promise_allows_a_matching_delivery_without_an_item_reminder() {
    for kind in [Kind::Grain, Kind::Flour, Kind::Wood] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let (who, other) = (f.host, f.visitor);
        let _ = asked(&mut f, "I can bring food tomorrow.");
        assert_eq!(f.life.chat.counters().promises, 1);
        assert!(!concern(&f, other, "Do you have food?", f.sim.now()).0);
        f.life.note_delivery(other, who, crate::concepts::mcl_of_thing(kind), f.sim.now());
        f.later(3);
        assert_eq!(f.life.chat.counters().promises_kept, u32::from(kind != Kind::Wood));
    }
}

#[test]
fn attention_to_a_gift_requires_a_successful_transfer_to_the_listener() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    let (who, other) = (f.host, f.visitor);
    let _ = asked(&mut f, "I can bring bread tomorrow.");
    let now = f.sim.now();
    let bread = "Do you have bread?";
    let mut done = overmind::Done {
        op: overmind::Op::Give { from: other, to: who, item: world::items::Item::Bread, n: 1 },
        note: overmind::Note::Dropped, change: None, told: None,
    };
    f.life.observe_gift(&done, &f.sim, &f.soc);
    let rejected = concern(&f, other, bread, now);
    assert!(rejected.0 && rejected.1 == 0, "{rejected:?}");
    done.note = overmind::Note::Done;
    f.life.observe_gift(&done, &f.sim, &f.soc);
    let given = concern(&f, other, bread, now);
    assert!(!given.0 && given.1 > 0, "{given:?}");
    assert_eq!(concern(&f, other, "Do you have wood?", now).1, 0);
    f.later(3);
    assert_eq!(f.life.chat.counters().promises_kept, 1);
}

#[test]
fn attention_to_a_loan_ends_on_return_and_only_the_lender_remembers_the_outcome() {
    let mut f = at_the_counter(7);
    f.place_visitor(Some(f.inn), None);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    let (who, other) = (f.host, f.visitor);
    let l = f.things();
    let id = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
    f.soc.minds.adjust(who, other, 60, 40, 40);
    let answer = asked(&mut f, "Can I borrow your axe until tomorrow?");
    let now = f.sim.now();
    assert_eq!(f.life.chat.counters().loans, 1, "{answer}");
    let loan = f.life.chat.loans.iter().find(|loan| loan.thing == id).unwrap();
    assert_eq!((loan.lender, loan.borrower, loan.due_day), (who, other, now.day() as u32 + 1));
    let living = f.life.living.as_mut().unwrap();
    let held = living.things.get(id).unwrap();
    assert_eq!((held.at, held.owner), (At::Held(other), Owner::Person(who)));
    let mark = living.ledger.entries().len();
    assert_eq!(living.ledger.sell(f.sim.world(), &mut living.things, id, 1, other, who, 1, 0), Err(crate::ledger::No::NotYours));
    assert_eq!(living.ledger.entries().len(), mark);
    let mut gift = at_the_counter(7);
    let l = gift.things();
    let same = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
    assert_eq!(same, id);
    let l = gift.life.living.as_mut().unwrap();
    let moved = l.ledger.gift(gift.sim.world(), &mut l.things, same, 1, who, other).unwrap();
    let received = l.things.get(moved).unwrap();
    assert_eq!((received.at, received.owner), (At::Held(other), Owner::Person(other)));
    assert!(gift.life.chat.loans.is_empty());
    let axe = "Do you have an axe?";
    assert!(concern(&f, other, axe, now).0);
    f.things().things.move_to(id, At::Held(who)).unwrap();
    assert!(!concern(&f, other, axe, now).0);
    f.later(3);
    assert_eq!(f.life.chat.counters().loans_returned, 1);
    let settled = now.plus(3 * GameTime::DAY);
    assert!(concern(&f, other, axe, settled).1 > 0);
    f.host = PersonId((who.0 + 1) % 16);
    assert_eq!(concern(&f, other, axe, settled).1, 0);
}

#[test]
fn equal_recall_weights_favour_the_question_in_the_current_exchange() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    let _ = asked(&mut f, "How old are you?");
    let original = asked(&mut f, "Do you have wood?");
    let recalled = asked(&mut f, "What did I ask you?");
    assert!(recalled.contains("wood") || recalled.contains("timber"), "{original} | {recalled}");
    let answer = asked(&mut f, "And what did you say?");
    assert_eq!(answer, lingua::english::lead::reported_answer(&original));
}

#[test]
fn a_recalled_question_can_be_followed_by_its_answer_without_a_new_offer() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let price = asked(&mut f, "Can I buy some bread?");
    assert!(price.contains("2 coins"), "{price}");
    let question = asked(&mut f, "What did I ask you?");
    assert!(question.contains("about bread"), "{question}");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    f.life.chat.convs[i].open.clear();
    f.life.chat.convs[i].quote = None;
    let answer = asked(&mut f, "And what did you say?");
    assert_eq!(answer, lingua::english::lead::reported_answer(&price));
    assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
}

#[test]
fn a_request_to_repeat_the_recall_repeats_the_question_not_its_price() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let _ = asked(&mut f, "Can I buy some bread?");
    let prior = asked(&mut f, "What did I ask you?");
    let again = asked(&mut f, "I didn't hear you.");
    assert_eq!(again, prior);
    assert!(asked(&mut f, "And what did you say?").contains("2 coins"));
}

#[test]
fn a_new_subject_breaks_the_link_to_a_recalled_answer() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let _ = asked(&mut f, "Can I buy some bread?");
    let _ = asked(&mut f, "What did I ask you?");
    let _ = asked(&mut f, "How old are you?");
    let answer = asked(&mut f, "And what did you say?");
    assert!(!answer.contains("2 coins"), "{answer}");
}

#[test]
fn a_digression_leaves_an_open_promise_as_it_was_and_adds_no_deed() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { focus: false, listening: true, ..memory_on() });
    f.life.set_lab(true);
    let (host, visitor) = (f.host, f.visitor);
    let _ = asked(&mut f, "I can bring wood tomorrow.");
    assert_eq!(f.life.chat.counters().promises, 1);
    let open = |f: &Fix| f.life.chat.promised.iter().map(|p| (p.id, p.me, p.speaker, p.item, p.due_day, p.delivered)).collect::<Vec<_>>();
    let before = open(&f);
    assert_eq!(before.len(), 1, "the promise is open");
    assert_eq!((before[0].1, before[0].2), (host, visitor), "made to the host by the visitor");
    let _ = f.life.take_deed_trace();
    // The talk turns to something else: the promise is neither renewed nor changed, and nothing is done.
    let digression = asked(&mut f, "Where is the inn?");
    assert!(!digression.is_empty());
    assert_eq!(open(&f), before);
    assert_eq!(f.life.chat.counters().promises, 1, "no second promise is made by turning aside");
    assert!(f.life.take_deed_trace().is_empty());
    // Coming back to it by what was handed over settles that same promise, once.
    let l = f.life.living.as_mut().unwrap();
    let id = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
    l.ledger.sell(f.sim.world(), &mut l.things, id, 2, visitor, host, 0, 0).unwrap();
    f.later(3);
    let c = f.life.chat().counters();
    assert_eq!((c.promises_kept, c.promises_broken), (1, 0));
    assert!(f.life.chat.promised.is_empty());
}
