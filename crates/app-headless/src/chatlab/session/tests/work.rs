//! A talk about work and a count of goods, end to end: what the resident says to the lines of a visitor.

use super::*;
use crate::chatlab::session::{Scene, Session};

/// What the resident said, each reply without the filler its hesitation may put first ("Well, ..."): whether one comes
/// is a draw of the turn and of the speaker's mood (`town::idiolect::hesitates`), and these tests are of what is answered.
fn said(events: &[Event]) -> Vec<String> {
    events.iter().filter_map(|e| match e { Event::Say { text, .. } => Some(unfilled(text)), _ => None }).collect()
}

/// A reply without the filler before it, its first letter a capital again.
fn unfilled(text: &str) -> String {
    let filler = |head: &str| lingua::voice::OPENERS.iter().any(|w| !w.is_empty() && head.eq_ignore_ascii_case(w));
    let Some((_, rest)) = text.split_once(", ").filter(|(head, _)| filler(head)) else { return text.to_string() };
    let mut letters = rest.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn keeper() -> Session {
    let mut s = Session::new(Scene::default()).unwrap();
    s.apply("/cast keeper");
    s
}

#[test]
fn an_offer_is_told_asked_about_and_taken_by_speech() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("/offer Bread 2 4");
    let told = said(&s.apply("I need work."));
    assert_eq!(told, ["I need two loaves at Sarner Goods for 4 coins."]);
    assert!(said(&s.apply("Who needs it?"))[0].starts_with("I need two loaves."));
    assert_eq!(said(&s.apply("Who has work?")).len(), 1);
    let taken = s.apply("I want that job.");
    assert!(said(&taken).iter().all(|t| !t.contains("mean")), "{taken:?}");
    // The one offer is now taken: the engine's own operation (`Life::accept_spoken`) did it, not the talk.
    let ops = s.town.life.opportunities().all();
    assert!(ops.iter().any(|o| matches!(o.status, town::opportunity::OpportunityStatus::Taken(_))), "{ops:?}");
    })
}

#[test]
fn the_visitor_is_told_the_price_of_a_count_across_the_shelf_and_may_name_the_count() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    let two = said(&s.apply("How much for two candles?"));
    assert_eq!(two.len(), 1);
    assert!(two[0].contains("candles") && two[0].contains("coins"), "{two:?}");
    let bought = s.apply("I'll take two.");
    assert_eq!(said(&bought), ["Here you are."]);
    })
}

#[test]
fn work_is_asked_for_in_every_form_and_gets_the_answer_of_the_plain_question() {
    crate::kept_tests::on_kept(|| {
    // With no offer standing each gets what the plain question gets (a need of the keeper is work for a visitor).
    let plain = said(&keeper().apply("Do you have work for me?"));
    assert_eq!(plain.len(), 1);
    for line in ["Can I work here?", "Can I work for you?", "I can work for you."] {
        assert_eq!(said(&keeper().apply(line)), plain, "{line}");
    }
    // With an offer of their own they tell it, as to "I need work.".
    let mut s = keeper();
    s.apply("/offer Bread 2 4");
    assert_eq!(said(&s.apply("Can I work for you?")), ["I need two loaves at Sarner Goods for 4 coins."]);
    assert_eq!(said(&s.apply("How do I get this job?")), ["You should ask me at Sarner Goods."]);
    })
}

#[test]
fn a_bare_count_after_a_price_is_requoted_and_alone_it_is_asked_about() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("How much is a candle?");
    let two = said(&s.apply("Two, please."));
    assert!(matches!(two.as_slice(), [t] if t.contains("two candles") && t.contains("coins")), "{two:?}");
    assert_eq!(s.town.life.chat().counters().sales, 0);
    assert_eq!(said(&s.apply("I'll take two.")), ["Here you are."]);
    assert_eq!(s.town.life.chat().counters().sales, 1);
    assert_eq!(said(&keeper().apply("Two, please.")), ["Which one do you mean?"]);
    })
}

#[test]
fn a_question_of_what_a_ware_is_for_is_no_offer_and_dealing_lines_are_unchanged() {
    crate::kept_tests::on_kept(|| {
    let said_of = |line: &str| said(&keeper().apply(line));
    assert_ne!(said_of("What is salt used for?"), ["Do you want the salt?"]);
    assert_eq!(said_of("Do you have salt?"), ["No."]);
    let price = said_of("How much is salt?");
    assert!(price == ["I don't have salt."] || price == ["I do not have salt."], "{price:?}");
    })
}

#[test]
fn coins_promised_after_a_ware_are_an_offer_for_it_and_alone_they_are_a_gift() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("Do you have bread?");
    s.apply("How much is it?");
    let told = said(&s.apply("I will give you one coin."));
    assert!(told == ["I don't have bread."] || told == ["I do not have bread."], "{told:?}");
    let mut s = keeper();
    s.apply("Do you have a candle?");
    s.apply("How much is it?");
    let told = said(&s.apply("I will give you one coin."));
    assert!(told.len() == 1 && told[0].contains("coins") && !told[0].contains("thanks"), "{told:?}");
    assert_eq!(said(&keeper().apply("I will give you one coin.")), ["Many thanks."]);
    })
}

#[test]
fn the_job_told_is_the_topic_of_the_talk() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("/offer Bread 2 4");
    assert_eq!(said(&s.apply("I need work.")), ["I need two loaves at Sarner Goods for 4 coins."]);
    assert_eq!(said(&s.apply("How do I get this job?")), ["You should ask me at Sarner Goods."]);
    assert_eq!(said(&s.apply("Where do I begin?")), ["The job is at Sarner Goods."]);
    assert_eq!(said(&s.apply("I want that job.")), ["Yes, of course."]);
    })
}

#[test]
fn a_need_of_a_ware_not_kept_is_denied_as_the_question_of_having_it_is() {
    crate::kept_tests::on_kept(|| {
    assert_eq!(said(&keeper().apply("I need a rope.")), said(&keeper().apply("Do you have a rope?")));
    // The steps of work and of a kept ware stay as they were.
    let work = said(&keeper().apply("I need work."));
    assert!(work[0].contains("I need timber."), "{work:?}");
    assert!(said(&keeper().apply("I need a candle."))[0].contains("costs"));
    })
}

#[test]
fn two_please_after_a_countered_price_waits_for_assent() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("Do you have candles?");
    s.apply("How much is a candle?");
    assert_eq!(said(&s.apply("I will give you one coin.")), ["The candle costs 7 coins."]);
    let two = said(&s.apply("Two, please."));
    assert!(matches!(two.as_slice(), [t] if t.contains("two candles") && t.contains("14 coins")), "{two:?}");
    assert_eq!(s.town.life.chat().counters().sales, 0);
    assert_eq!(said(&s.apply("I'll take two.")), ["Here you are."]);
    assert_eq!(s.town.life.chat().counters().sales, 1);
    })
}

#[test]
fn the_job_is_the_matter_of_the_talk_until_another_is_answered() {
    crate::kept_tests::on_kept(|| {
    let told = || {
        let mut s = keeper();
        s.apply("/offer Bread 2 4");
        s.apply("I need work.");
        s
    };
    let mut s = told();
    s.apply("Where is the inn?");
    let after = said(&s.apply("How do I get this job?"));
    assert!(!after[0].contains("You should ask me"), "{after:?}");
    assert_eq!(said(&told().apply("How do I get this job?")), ["You should ask me at Sarner Goods."]);
    })
}

#[test]
fn different_questions_of_the_job_are_never_one_answer() {
    crate::kept_tests::on_kept(|| {
    let mut s = keeper();
    s.apply("Is there any work for me?");
    let each: Vec<String> = ["Where do I begin?", "When can I start?", "How do I get this job?"].iter().map(|l| said(&s.apply(l)).join(" ")).collect();
    assert!(each.iter().all(|a| !a.contains("already")), "{each:?}");
    assert!(each[0] != each[1] && each[1] != each[2] && each[0] != each[2], "{each:?}");
    })
}
