use super::*;

const ME: PersonId = PersonId(1);
const YOU: PersonId = PersonId(2);

fn turn<'a>(conv: u32, now: u64, heard: Act, said: Act, line: &'a str, text: &str) -> Turn<'a> {
    Turn { conv, me: ME, other: YOU, now: GameTime(now), place: None, seed: 0, intent: false, line, heard: Some(heard), heard_promise: None, said, said_promise: None, plain: true, mentions: Vec::new(), closed: false, haggled: 0, open_promise: false, corrected: false, met: false, cold: false, name: None, key: None, reply: None, text: text.to_string() }
}

fn day(n: u64) -> u64 {
    n * GameTime::DAY
}

#[test]
fn a_pair_keeps_a_bounded_list_and_the_oldest_goes() {
    let mut e = Episodes::default();
    for i in 0..(PER_PAIR as u32 + 3) {
        e.turn(turn(i, u64::from(i) * 10, Act::Greet, Act::Greet, "hello", "Hello."));
        e.settle(&[], GameTime(u64::from(i) * 10 + 5));
    }
    assert_eq!(e.of(ME, YOU).len(), PER_PAIR);
    assert_eq!(e.of(ME, YOU)[0].start, GameTime(30));
    assert!(e.of(YOU, ME).is_empty(), "the other side keeps its own");
}

#[test]
fn an_episode_fades_by_the_day_topics_first_then_questions_then_all() {
    let mut e = Episodes::default();
    e.turn(Turn { mentions: vec![Mention { kind: lingua::mentions::Kind::Thing, concept: Concept::Bread, name: None, id: None, coins: Some(2), plural: false, said: None, quality: None, ago: 0 }], ..turn(1, 100, Act::AskWh(lingua::acts::Wh::HowMuch), Act::Assert, "how much is the bread", "The bread costs 2 coins.") });
    e.settle(&[], GameTime(200));
    assert!(e.recent_topics(ME, YOU, GameTime(300)).is_some(), "within the day");
    assert!(e.recent_topics(ME, YOU, GameTime(day(1) + 300)).is_none(), "not after the day");
    e.settle(&[], GameTime(day(4)));
    assert!(e.of(ME, YOU)[0].topics.is_empty() && e.of(ME, YOU)[0].asked.len() == 1);
    e.settle(&[], GameTime(day(8)));
    assert!(e.of(ME, YOU)[0].asked.is_empty());
    e.settle(&[], GameTime(day(31)));
    assert!(e.of(ME, YOU).is_empty() && e.is_empty());
}

#[test]
fn a_missed_reminder_does_not_replace_the_last_shared_answer() {
    let mut e = Episodes::default();
    let line = "I won't lend you the hammer.";
    let reply = |at, input| Turn { reply: Some(12), ..turn(1, at, Act::Request, Act::Refuse, input, line) };
    assert_eq!(e.turn(reply(10, "Lend me the hammer.")), line);
    assert_eq!(e.turn(reply(20, "I need a hammer.")), format!("As I said, {line}"));
    let (words, pending) = e.word(reply(30, "May I borrow it?"));
    assert_eq!(words, format!("Like I said, {line}"));
    e.delivered(pending, false);
    assert_eq!(e.turn(reply(40, "Lend me the hammer.")), words);
}

#[test]
fn a_missed_answer_does_not_make_the_next_one_a_reminder() {
    let mut e = Episodes::default();
    let prices = |at| turn(1, at, Act::AskWh(lingua::acts::Wh::HowMuch), Act::Assert, "How much?", "It costs 2 coins.");
    let (_, pending) = e.word(prices(10));
    e.delivered(pending, false);
    assert_eq!(e.turn(prices(20)), "It costs 2 coins.");
    let (_, pending) = e.word(Turn { text: "It costs 3 coins.".into(), ..prices(30) });
    e.delivered(pending, false);
    assert_eq!(e.turn(prices(40)), "As I said, it costs 2 coins.");
}

#[test]
fn a_question_answered_the_same_is_as_said_and_a_changed_answer_is_not() {
    let mut e = Episodes::default();
    let ask = Act::AskWh(lingua::acts::Wh::HowMuch);
    let a = e.turn(turn(1, 10, ask, Act::Assert, "How much is the bread?", "The bread costs 2 coins."));
    assert_eq!(a, "The bread costs 2 coins.");
    let b = e.turn(turn(1, 20, ask, Act::Assert, "how much is the BREAD", "The bread costs 2 coins."));
    assert_eq!(b, "As I said, the bread costs 2 coins.");
    let c = e.turn(turn(1, 30, ask, Act::Assert, "How much is the bread?", "The bread costs 3 coins."));
    assert_eq!(c, "The bread costs 3 coins.", "a new answer is not as said");
    let d = e.turn(Turn { plain: false, ..turn(1, 40, ask, Act::Assert, "How much is the bread?", "What is bread?") });
    assert_eq!(d, "What is bread?", "a repair is left as it is");
}

#[test]
fn a_refusal_ends_the_talk_as_refused_or_a_quarrel() {
    let mut e = Episodes::default();
    e.turn(turn(1, 10, Act::Request, Act::Refuse, "give me bread", "No."));
    e.turn(Turn { haggled: 2, ..turn(2, 20, Act::Request, Act::Refuse, "give me bread", "No.") });
    e.settle(&[], GameTime(100));
    let ends: Vec<Ending> = e.of(ME, YOU).iter().map(|x| x.ending).collect();
    assert_eq!(ends, vec![Ending::Refused, Ending::Quarrel]);
}

#[test]
fn a_talk_the_resident_ended_is_left_and_one_it_never_spoke_in_is_kept() {
    let mut e = Episodes::default();
    e.turn(turn(1, 10, Act::Greet, Act::Greet, "hello", "Hello."));
    e.left(1, ME);
    e.heard(2, ME, PersonId(3), GameTime(20), &[]);
    e.settle(&[], GameTime(100));
    assert_eq!(e.of(ME, YOU)[0].ending, Ending::Left);
    assert_eq!(e.of(ME, PersonId(3))[0].ending, Ending::WalkedAway);
    assert!(e.of(ME, PersonId(3))[0].asked.is_empty());
}

#[test]
fn two_partners_interleaved_keep_their_own_topics_and_each_lapses_at_its_own_day() {
    // F162 / S3 investigation 2: the same goods at two prices with two partners; recall is per pair, exact at the day's edge.
    let mut e = Episodes::default();
    let ask = Act::AskWh(lingua::acts::Wh::HowMuch);
    let mention = |coins| Mention { kind: lingua::mentions::Kind::Thing, concept: Concept::Bread, name: None, id: None, coins: Some(coins), plural: false, said: None, quality: None, ago: 0 };
    let (other, sweep_one, sweep_two) = (PersonId(3), GameTime(200), GameTime(day(1) / 2 + 200)); // settle times only: a talk ends at its last turn (100, day/2 + 100)
    e.turn(Turn { mentions: vec![mention(2)], ..turn(1, 100, ask, Act::Assert, "how much is the bread", "The bread costs 2 coins.") });
    e.turn(Turn { other, mentions: vec![mention(5)], ..turn(2, day(1) / 2 + 100, ask, Act::Assert, "how much is the bread", "The bread costs 5 coins.") });
    e.settle(&[], sweep_one);
    e.settle(&[], sweep_two);
    let coins = |with: PersonId, now: GameTime| e.recent_topics(ME, with, now).map(|t| t.iter().map(|m| m.coins).collect::<Vec<_>>());
    assert_eq!(coins(YOU, GameTime(300)), Some(vec![Some(2)]));
    assert_eq!(coins(other, GameTime(300)), Some(vec![Some(5)]));
    // The first pair's talk is a day old at its end plus a day, and the second pair's is still fresh.
    let edge = GameTime(e.of(ME, YOU)[0].end.0 + day(1));
    assert_eq!(coins(YOU, edge), Some(vec![Some(2)]), "still within the day at the edge");
    assert_eq!(coins(YOU, GameTime(edge.0 + 1)), None, "lapsed one second after");
    assert_eq!(coins(other, GameTime(edge.0 + 1)), Some(vec![Some(5)]), "the other pair's recall is its own");
    assert!(e.recent_topics(PersonId(9), YOU, GameTime(300)).is_none(), "a third person holds no recall of either");
}

#[test]
fn a_courtesy_of_meeting_is_no_repeated_greeting() {
    let mut e = Episodes::default();
    e.turn(Turn { closed: true, ..turn(1, 10, Act::Greet, Act::Greet, "Hello.", "Hello.") });
    let line = "Nice to meet you.";
    let (said, _) = e.word(Turn { met: true, ..turn(2, 60, Act::Greet, Act::Greet, line, "Nice to meet you too.") });
    assert_eq!(said, "Nice to meet you too.");
    let (said, _) = e.word(turn(3, 90, Act::Greet, Act::Greet, "Hello.", "Hello."));
    assert_ne!(said, "Hello.", "a plain greeting again knows the other");
}

#[test]
fn two_different_questions_with_the_same_answer_are_not_as_said() {
    let mut e = Episodes::default();
    let answer = "I am a farmer.";
    let ask = |at, act, line| Turn { reply: Some(7), ..turn(1, at, act, Act::Assert, line, answer) };
    let open = Act::AskWh(lingua::acts::Wh::What);
    assert_eq!(e.turn(ask(10, open, "What is your trade?")), answer);
    assert_eq!(e.turn(ask(20, open, "What do you grow?")), answer);
    // a yes-or-no question after an open one only checks what was told
    assert_eq!(e.turn(ask(30, Act::AskIf, "Are you a farmer?")), format!("As I said, {answer}"));
    assert_eq!(e.turn(ask(40, Act::AskIf, "Do you farm?")), answer);
}

#[test]
fn a_line_with_a_lead_of_its_own_gets_no_second_one() {
    let mut e = Episodes::default();
    for text in ["Well, I will not.", "Like I said, I will not.", "You asked me that before. I will not."] {
        let line = |at| Turn { reply: Some(9), ..turn(1, at, Act::Request, Act::Refuse, "lend me the hammer", text) };
        e.turn(line(10));
        assert_eq!(e.turn(line(20)), text);
    }
}
