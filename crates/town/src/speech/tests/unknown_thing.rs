//! A word the resident lacks does not stop the talk (decision 373): a line read whole is answered by its event, as a thing the
//! resident knows nothing of is; the question about the word is the reply of last resort. Through the real reader and the talk.

use super::*;

/// The town as the game runs it: every feature on, the world's files read.
fn full_fix() -> Fix {
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    f
}

fn said(f: &mut Fix, line: &str) -> String {
    only(f.ask_host(line).1).utter.text
}

/// Lines about a thing nobody here holds, each with its reply.
const NOBODY_HOLDS: [(&str, &str); 12] = [
    ("Do you sell maps?", "I don't have maps."),
    ("Do you buy maps?", "I don't have maps."),
    ("Who sells maps?", "I don't know who sells maps."),
    ("Do you have a saddle?", "I don't have saddles."),
    ("How much is a saddle?", "I don't have saddles."),
    ("I need a saddle.", "I don't have saddles."),
    ("Who has a saddle?", "I don't know who has saddles."),
    ("Where can I find a map?", "I don't know where maps are."),
    ("Is there any porridge?", "I don't know of any porridge here."),
    ("Do you sell zorgons?", "I don't have zorgons."),
    ("How much are zorgons?", "I don't have zorgons."),
    ("I want a zorgon.", "I don't have zorgons."),
];

fn check_nobody_holds(rows: &[(&str, &str)]) {
    for &(line, reply) in rows {
        let mut f = full_fix();
        assert_eq!(said(&mut f, line), reply, "{line}");
    }
}

#[test]
fn a_thing_nobody_here_holds_is_answered_by_the_event_of_the_line_short() {
    // A sale, a maker and a word the grammar does not know.
    check_nobody_holds(&[NOBODY_HOLDS[0], NOBODY_HOLDS[2], NOBODY_HOLDS[9]]);
}

mod slow {
    use super::*;

    /// Each row: what the line asks, and what a resident who has nothing of the thing says. The first six are words the world's
    /// files hold with no ware behind them, the last three a word nothing holds.
    #[test]
    fn a_thing_nobody_here_holds_is_answered_by_the_event_of_the_line() {
        check_nobody_holds(&NOBODY_HOLDS);
    }
}

#[test]
fn a_known_ware_in_the_place_of_the_word_is_answered_as_before() {
    for (line, reply) in [
        ("Do you have bread?", "I don't have bread."),
        ("How much is the bread?", "The bread costs 2 coins."),
    ] {
        let mut f = full_fix();
        let said = f.ask_host(line).1.first().expect("a reply").utter.text.clone();
        assert!(said == reply || !said.starts_with("What"), "{line}: {said}");
        assert!(!said.contains("map") && !said.contains("saddle"), "{said}");
    }
}

#[test]
fn a_line_that_turns_on_the_word_asks_about_it_once_a_day() {
    let mut f = full_fix();
    assert_eq!(said(&mut f, "I am a zorgon."), "What is a zorgon?");
    let again = said(&mut f, "I am a zorgon.");
    assert_ne!(again, "What is a zorgon?", "the same question is not asked twice the same day");
    assert!(!again.contains("zorgon"), "{again}");
}

#[test]
fn a_line_nothing_of_which_is_read_still_asks_about_its_only_unknown_word() {
    // a word the language holds is not asked about, whatever the line turns on
    let mut f = full_fix();
    let lost = said(&mut f, "I lost my saddle.");
    assert!(!lost.starts_with("What is") && !lost.starts_with("What do you mean,"), "{lost}");
    let mut f = full_fix();
    assert_eq!(said(&mut f, "My brother is a zorgon."), "What is a zorgon?");
}

/// The fix round: each row is one line and the exact words the resident says.
#[test]
fn a_question_of_existence_or_of_being_is_never_a_stock_denial() {
    for (line, reply) in [
        ("Is there a doctor here?", "I don't know of a doctor here."),
        ("Is there any porridge?", "I don't know of any porridge here."),
        ("Is there a healer in town?", "I don't know of a healer here."),
    ] {
        let mut f = full_fix();
        assert_eq!(said(&mut f, line), reply, "{line}");
    }
}

#[test]
fn a_span_of_several_words_is_no_thing_and_the_older_reply_stays() {
    let mut f = full_fix();
    assert_eq!(said(&mut f, "Is the lake deep?"), "What do you mean?");
}

#[test]
fn the_place_of_a_thing_keeps_its_article_and_number() {
    for (line, reply) in [
        ("Where is the barn?", "I don't know where the barn is."),
        ("Where can I find a map?", "I don't know where maps are."),
    ] {
        let mut f = full_fix();
        assert_eq!(said(&mut f, line), reply, "{line}");
    }
}

#[test]
fn a_singular_that_ends_in_s_is_pluralised_by_the_morphology() {
    let mut f = full_fix();
    assert_eq!(said(&mut f, "Do you have a glass?"), "I don't have glasses.");
}

#[test]
fn a_word_known_by_class_is_met_as_a_word_nobody_knows() {
    for (line, reply) in [
        ("Where is the harbor?", "I don't know where the harbor is."),
        ("Is there a healer in town?", "I don't know of a healer here."),
    ] {
        let mut f = full_fix();
        assert_eq!(said(&mut f, line), reply, "{line}");
    }
}

#[test]
fn where_a_thing_comes_from_is_not_a_question_of_where_it_is() {
    let mut f = full_fix();
    let reply = said(&mut f, "Where does wool come from?");
    assert!(!reply.starts_with("I don't know where wool"), "{reply}");
}
