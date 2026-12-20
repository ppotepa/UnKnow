use super::*;
use lingua::english::{Arg, Time, Concept, Content, Engine, LanguageContext, LanguageEngine, Register, SpeechPlan};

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

/// D09: `acknowledgement` restates a denial only when the denial is the plain one it words; a denial about another time,
/// with a reason, a place or a named thing meets the plain acknowledgement.
#[test]
fn a_typed_denial_about_another_time_is_not_restated_as_earlier() {
    let c = typed("I will not steal it tomorrow.");
    assert_ne!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}

#[test]
fn a_denial_with_another_time_or_more_roles_gets_the_plain_acknowledgement() {
    for time in [Time::Tomorrow, Time::Yesterday, Time::Now, Time::Later] {
        let mut c = by_speaker(Concept::Steal, true);
        c.time = time;
        assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    }
    let mut c = by_speaker(Concept::Steal, true);
    c.place = Arg::Third(2);
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    let mut c = by_speaker(Concept::Steal, true);
    c.thing = Arg::Thing { concept: Concept::Bread, det: lingua::english::Det::The, referent: None };
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    let mut c = by_speaker(Concept::Steal, true);
    c.reason = Some(Box::new(by_speaker(Concept::Be, false)));
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    // The plain denial of the past is still restated.
    let mut c = by_speaker(Concept::Steal, true);
    c.time = Time::Earlier;
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}
