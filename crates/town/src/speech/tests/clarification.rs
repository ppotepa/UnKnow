use super::*;

#[test]
fn t24_unknown_item_is_asked_about_not_invented() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    // The line is read whole: it is answered as a thing nobody holds, and no word is asked about (decision 373).
    let (_, s) = f.ask_host("Do you have zorbleberries?");
    let ask = only(s);
    assert_eq!((ask.plan.utt.act, ask.plan.utt.content.is_none()), (Act::Clarify, true));
    assert_eq!(ask.utter.text, "I don't have zorbleberries.");
    assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
}

#[test]
fn an_unknown_word_is_asked_about_once_a_day_then_met_with_a_short_line() {
    let mut f = grain_fix();
    let (_, first) = f.ask_host("I am a zorbleberry.");
    assert_eq!(only(first).utter.text, "What is a zorbleberry?");
    let (_, again) = f.ask_host("I am a zorbleberry.");
    let again = only(again).utter.text;
    assert!(SHORT_LINES.contains(&again.as_str()), "the same word from the same speaker the same day is not asked twice: {again:?}");
    let (_, other) = f.ask_host("I am a quixel.");
    assert_eq!(only(other).utter.text, "What is a quixel?");
}

#[test]
fn why_not_asks_for_the_reason_of_the_last_refusal() {
    let mut f = grain_fix();
    f.ask_host("Good day.");
    let no = only(f.ask_host("Will you sell me the house?").1);
    assert_eq!(no.plan.utt.act, Act::Refuse);
    // the reason of a refusal is asked, not accepted: the villager has none to give
    let why = only(f.ask_host("Why not?").1);
    assert_eq!((why.plan.utt.act, why.utter.text.as_str()), (Act::Assert, "I don't know."));
}

#[test]
fn and_you_is_answered_as_the_question_it_repeats() {
    let mut f = grain_fix();
    let how = only(f.ask_host("How are you?").1).utter.text;
    let and = only(f.ask_host("And you?").1).utter.text;
    assert_eq!(how, and);
}

#[test]
fn a_line_cut_short_is_asked_about() {
    for (line, question) in [("Where is", "Where is what?"), ("I want", "Want what?"), ("Give me", "Give what?")] {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        assert_eq!(asked(&mut f, line), question, "{line}");
    }
}

#[test]
fn clarification_completes_the_question_but_keeps_the_players_words() {
    let mut f = at_the_counter(1);
    f.life.set_organic(grammar_on());
    // the older repair asks about a word the reader could not read: the slip of the hand is kept unread here (decision 374)
    lingua::english::read::set_respell(false);
    let q = asked(&mut f, "What is your proffession?");
    assert_eq!(q, "Did you mean my profession?");
    let answer = heard_as(&mut f, "Profession?", "What is your profession?");
    assert!(!answer.is_empty() && !answer.ends_with('?'), "{answer}");
    assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
}

#[test]
fn clarification_fills_a_slot_once_without_selling_anything() {
    for (start, fragment, whole) in [
        ("I want", "Bread.", "I want bread."),
        ("Where is the", "Inn.", "Where is the inn?"),
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        let question = asked(&mut f, start);
        assert!(question.ends_with('?'), "{question}");
        let answer = heard_as(&mut f, fragment, whole);
        assert!(!answer.is_empty() && !answer.ends_with('?'), "{whole}: {answer}");
        if fragment == "Bread." {
            assert!(answer.contains("2 coins"), "{answer}");
        }
        assert_eq!(f.life.chat.counters().sales, 0);
        assert_eq!(f.life.chat.counters().promises, 0);
        assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
    }
}

#[test]
fn clarification_is_spent_on_a_new_subject_or_another_addressee() {
    for elsewhere in [false, true] {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        assert_eq!(asked(&mut f, "I want"), "Want what?");
        assert!(f.life.chat.convs.iter().any(|c| c.clarification.is_some()));
        if elsewhere {
            let other = PersonId((f.host.0 + 1) % f.visitor.0);
            f.say("Bread.", Volume::Whisper, Some(other));
        } else {
            heard_as(&mut f, "How old are you?", "How old are you?");
        }
        assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
    }
}

#[test]
fn a_private_aside_does_not_settle_another_listeners_question() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
    let other = PersonId((f.host.0 + 1) % f.visitor.0);
    let now = f.sim.now();
    f.life.chat.turns.asked(f.host, f.visitor, now, 12, "Do you want bread?", Some(Concept::Bread), (20, 40));
    let delivered = f.say("How old are you?", Volume::Whisper, Some(other));
    assert!(delivered.iter().any(|d| d.listener == f.host && d.reach == Reach::OutOfRange));
    let owed = f.life.chat.turns.items();
    assert_eq!(owed.len(), 2);
    assert!(owed.iter().all(|i| i.me == f.host && i.kind != crate::turns::Kind::Return));
    f.say("Yes.", Volume::Say, Some(f.host));
    assert!(f.life.chat.turns.items().iter().all(|i| i.me != f.host));
}

#[test]
fn a_partly_audible_reply_defers_once_without_teaching_a_fact() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
    let at = f.host_stand();
    f.place_visitor(at.place, Some(Pos::new(at.tile.x + 5, at.tile.y)));
    f.life.chat.turns.asked(f.host, f.visitor, f.sim.now(), 12, "Do you want bread?", Some(Concept::Bread), (20, 40));
    let delivered = f.say(LONG, Volume::Say, Some(f.host));
    let d = delivered.iter().find(|d| d.listener == f.host).unwrap();
    assert!(d.heard.contains("...") && d.heard.chars().any(char::is_alphabetic), "{d:?}");
    assert!(!d.understood);
    let pending = f.life.chat.turns.items().iter().filter(|i| i.me == f.host).collect::<Vec<_>>();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].kind, crate::turns::Kind::Return);
    assert_eq!(pending[0].topic, Some(Concept::Bread));
    f.place_visitor(at.place, Some(at.tile));
    f.say("Yes.", Volume::Say, Some(f.host));
    assert!(f.life.chat.turns.items().iter().all(|i| i.me != f.host));
}

#[test]
fn a_closed_exchange_leaves_no_active_referent_when_episodes_are_off() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { episodes: false, ..grammar_on() });
    let _ = asked(&mut f, "How much is the bread?");
    let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    assert!(f.life.chat.convs[ci].last.is_some());
    f.life.chat.convs[ci].closed = true;
    f.life.chat.set_lab(true);
    f.say("How much is it?", Volume::Say, Some(f.host));
    let trace = f.life.chat.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
    assert!(trace.cx.last.is_none() && trace.cx.mentions.is_empty() && trace.cx.referents.is_empty());
}

#[test]
fn clarification_does_not_prompt_again_after_a_change_of_topic() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
    assert_eq!(asked(&mut f, "I want"), "Want what?");
    let _ = asked(&mut f, "How old are you?");
    assert!(f.wait(90).iter().all(|s| !s.utter.text.contains("Want what?")));
}

#[test]
fn a_stock_count_given_with_a_price_is_not_an_afterthought() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
    let line = asked(&mut f, "Do you have bread?");
    assert!(line.contains("eight loaves") && line.contains("2 coins"), "{line}");
    assert_eq!(line.matches("eight loaves").count(), 1);
    assert!(f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Bread, 8, f.sim.now().day()));
}

#[test]
fn a_clear_no_stock_answer_supersedes_a_previous_count() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { turns: true, ..grammar_on() });
    let day = f.sim.now().day();
    f.life.chat.turns.note_stock(f.host, f.visitor, Concept::Hammer, 2, day);
    let said = asked(&mut f, "Do you have a hammer?");
    assert!(f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Hammer, 0, day), "{said}");
    assert!(!f.life.chat.turns.shared_stock(f.host, f.visitor, Concept::Hammer, 2, day));
}

#[test]
fn clarification_does_not_survive_expiry_or_a_disabled_reader() {
    let mut f = at_the_counter(1);
    f.life.set_organic(grammar_on());
    assert_eq!(asked(&mut f, "I want"), "Want what?");
    assert!(f.life.chat.convs.iter().any(|c| c.clarification.is_some()));
    f.life.chat.expire(f.sim.now().plus(STALE + 1));
    assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
    f.life.set_organic(crate::features::Organic { grammar: false, ..grammar_on() });
    let _ = asked(&mut f, "What is your proffession?");
    assert!(f.life.chat.convs.iter().all(|c| c.clarification.is_none()));
}

#[test]
fn with_grammar_off_a_line_cut_short_is_answered_as_before() {
    for (line, question) in [("Where is", "Where is what?"), ("I want", "Want what?"), ("Give me", "Give what?")] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { grammar: false, ..grammar_on() });
        let said = asked(&mut f, line);
        assert_ne!(said, question, "{line}");
    }
}

#[test]
fn a_wish_for_a_thing_the_host_sells_is_answered_as_a_wish_to_buy() {
    for (wish, buy) in [("I want bread.", "Can I buy bread?"), ("I would like two loaves.", "Can I buy two loaves?")] {
        let mut a = at_the_counter(1);
        a.life.set_organic(grammar_on());
        let mut b = at_the_counter(1);
        b.life.set_organic(grammar_on());
        assert_eq!(asked(&mut a, wish), asked(&mut b, buy), "{wish}");
    }
}

#[test]
fn with_intent_off_the_wish_is_answered_as_before() {
    for (wish, buy) in [("I want bread.", "Can I buy bread?"), ("I would like two loaves.", "Can I buy two loaves?")] {
        let off = crate::features::Organic { intent: false, ..grammar_on() };
        let mut a = at_the_counter(1);
        a.life.set_organic(off);
        let mut b = at_the_counter(1);
        b.life.set_organic(off);
        assert_ne!(asked(&mut a, wish), asked(&mut b, buy), "{wish}");
    }
}

#[test]
fn a_whole_line_is_not_asked_about() {
    for line in ["Hello.", "How are you?", "Do you have bread?", "Where is the well?"] {
        let mut f = at_the_counter(1);
        f.life.set_organic(grammar_on());
        let said = asked(&mut f, line);
        assert!(!said.ends_with(" what?"), "{line}: {said}");
    }
}

/// The host's question "What do you have?" as an open question to `to`, put into the talk of the host with the visitor.
fn put_open(f: &mut Fix, to: PersonId) -> usize {
    let question = lingua::mcl::Message::parse(
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En asked",
    ).expect("a valid question");
    let ci = f.life.chat.conv_of(f.host, f.visitor).expect("a talk");
    let open = expect::Open::of(&question, f.sim.now(), f.host, to).expect("a question for one role");
    f.life.chat.convs[ci].opens.push(open);
    ci
}

fn have_lines(f: &Fix) -> usize {
    use crate::memory::{Ev, Kind};
    f.life.chat().memory().of(f.host).into_iter().filter(|m| m.kind == Kind::Move && m.ev == Ev::Heard
        && matches!(m.msg.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == "Have")).count()
}

#[test]
fn a_bare_answer_completes_only_the_question_the_resident_put_to_that_visitor_and_does_nothing_else() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let _ = asked(&mut f, "Hello.");
    let visitor = f.visitor;
    let ci = put_open(&mut f, visitor);
    let _ = asked(&mut f, "Bread.");
    let ci2 = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    assert_eq!(ci, ci2);
    assert!(f.life.chat.convs[ci].opens.is_empty(), "the question of the pair is answered and taken off");
    assert_eq!((f.life.chat.counters().sales, f.life.chat.counters().promises), (0, 0), "an answer is no deed");
    assert!(f.life.take_deed_trace().iter().all(|d| d.outcome != DeedOutcome::Applied));
}

#[test]
fn a_bare_answer_does_not_complete_a_question_put_to_somebody_else() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Hello.");
    let other = PersonId((f.host.0 + 1) % f.visitor.0);
    let ci = put_open(&mut f, other);
    let before = have_lines(&f);
    let _ = asked(&mut f, "Bread.");
    assert_eq!(f.life.chat.convs[ci].opens.len(), 1, "the question of another pair is neither taken nor changed");
    assert_eq!(f.life.chat.convs[ci].opens[0].addressee, other);
    assert_eq!(have_lines(&f), before, "no completed line was heard");
    assert_eq!((f.life.chat.counters().sales, f.life.chat.counters().promises), (0, 0));
}

#[test]
fn a_bare_answer_after_the_question_expired_completes_nothing_and_the_question_is_dropped() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Hello.");
    let visitor = f.visitor;
    let ci = put_open(&mut f, visitor);
    assert_eq!(f.life.chat.convs[ci].opens.len(), 1);
    // Six minutes: past the wait for an answer, inside the life of the talk.
    f.sim.advance(6 * 60);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    let before = have_lines(&f);
    let _ = asked(&mut f, "Bread.");
    assert!(f.life.chat.convs.iter().all(|c| c.opens.is_empty()), "an expired question is dropped, not answered");
    assert_eq!(have_lines(&f), before);
    assert_eq!((f.life.chat.counters().sales, f.life.chat.counters().promises), (0, 0));
}
