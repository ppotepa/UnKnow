//! A heard assertion is normalised once (F170): the line path and the single path give the same one claim, a quantity is the
//! one the reading carried, and a heard line with a part the reader lost keeps nothing of the rest. Typed fields only.

use super::*;
use lingua::speech_plan::LanguageContext;
use lingua::english::{Engine, LanguageEngine};

const LISTENER: PersonId = PersonId(1);
const SPEAKER: PersonId = PersonId(4);

fn known(name: &str) -> Option<PersonId> {
    match name {
        "Bran" => Some(PersonId(2)),
        "Ilse" => Some(PersonId(3)),
        _ => None,
    }
}

fn read(text: &str) -> Reading {
    Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next().expect("a reading")
}

fn hearing<'a>(known: &'a dyn Fn(&str) -> Option<PersonId>) -> Hearing<'a> {
    Hearing { listener: LISTENER, speaker: SPEAKER, trust: 0, now: GameTime(10 * GameTime::DAY), known, likely: None }
}

#[test]
fn one_assertion_is_kept_once_and_the_line_path_agrees_with_the_single_path_on_it() {
    let k = known;
    let h = hearing(&k);
    let r = read("Bran gave Ilse 5 coins.");
    let single = normalise_with(&r, &h, false, 100).expect("kept");
    let line = normalise_line(&r, &h, false, 100).expect("kept");
    assert_eq!(line.len(), 1, "one assertion, one claim");
    assert_eq!(line[0], single);
    // The amount is the one said, and listening at its full does not change what is kept, only how sure.
    assert_eq!(single.held.claim.gist().thing, world::Stuff::Coins(5));
    let faint = normalise_with(&r, &h, false, 20).expect("kept");
    assert_eq!(faint.held.claim, single.held.claim);
    assert!(faint.held.confidence < single.held.confidence, "a poorly heard line is believed less, never differently");
    // Normalising does not consume the reading: the same reading gives the same claim again.
    assert_eq!(normalise_with(&r, &h, false, 100).expect("kept"), single);
}

#[test]
fn a_reading_that_does_not_know_keeps_nothing_and_a_question_is_no_assertion() {
    let k = known;
    let h = hearing(&k);
    let mut r = read("Bran gave Ilse 5 coins.");
    r.certainty = Certainty::DontKnow;
    assert_eq!(normalise_line(&r, &h, false, 100).expect_err("refused").why, Why::DontKnow);
    let q = read("Did Bran give Ilse 5 coins?");
    assert!(normalise_line(&q, &h, false, 100).is_err(), "a question asserts nothing, so nothing is kept");
}
