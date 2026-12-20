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
