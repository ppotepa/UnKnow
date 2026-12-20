use super::*;
use lingua::english::{Arg, Concept, Content, Engine, LanguageContext, LanguageEngine, Register, SpeechPlan};

fn said(plan: &SpeechPlan) -> String {
    Engine.realize(plan, &LanguageContext::everything()).text
}

fn by_speaker(pred: Concept, neg: bool) -> Content {
    let mut c = Content::new(pred);
    c.agent = Arg::Speaker;
    c.neg = neg;
    c
}

#[test]
fn a_denied_theft_is_answered_by_naming_the_denial() {
    let c = by_speaker(Concept::Steal, true);
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}

#[test]
fn an_asserted_theft_is_still_answered_as_before() {
    let c = by_speaker(Concept::Steal, false);
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
}

/// The content of the first reading of a typed line, as the chat reads it.
fn typed(line: &str) -> Content {
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.readings.first().and_then(|r| r.utt.content.clone()).expect("a typed line with a content")
}

#[test]
fn a_typed_denial_of_a_theft_is_restated_from_the_sentence_to_the_final_text() {
    let c = typed("I did not steal it.");
    assert_eq!((c.pred, c.agent.clone(), c.neg), (Concept::Steal, Arg::Speaker, true));
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}

/// D09: `acknowledgement` tests the predicate, the speaker and the negation only, so a denial about another time is
/// restated as one about an earlier time. Left ignored until the semantics are fixed in a commit of their own.
#[test]
#[ignore = "D09: a denial of a theft at another time is restated as earlier"]
fn a_typed_denial_about_another_time_is_not_restated_as_earlier() {
    let c = typed("I will not steal it tomorrow.");
    assert_ne!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}
