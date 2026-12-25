use super::*;
use lingua::concepts::Concept;
use lingua::marks::{Time, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, LanguageContext, SpeechPlan};
use crate::test_tongue::tongue;

fn said(plan: &SpeechPlan) -> String {
    tongue().realize(plan, &LanguageContext::everything()).text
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
    let a = tongue().analyze(line, &LanguageContext::everything());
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
    c.thing = Arg::Thing { concept: Concept::Bread, det: lingua::marks::Det::The, referent: None };
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    let mut c = by_speaker(Concept::Steal, true);
    c.reason = Some(Box::new(by_speaker(Concept::Be, false)));
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.");
    // The plain denial of the past is still restated.
    let mut c = by_speaker(Concept::Steal, true);
    c.time = Time::Earlier;
    assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "You say that you didn't steal it earlier.");
}

/// D45: the frame says what `time` does not. A built clause with `Time::None` and a future (or modal, or habitual) frame
/// is no plain denial of the past; the same clause with a past frame, or none, still is.
#[test]
fn a_denial_whose_frame_is_not_the_plain_past_is_not_restated_as_earlier() {
    use lingua::speech_plan::Frame;
    use lingua::mcl::{Aspect, Modality, Tense};
    let framed = |tense, aspect, modality| {
        let mut c = by_speaker(Concept::Steal, true);
        c.time = Time::None;
        c.frame = Some(Frame { tense, aspect, modality, act: None, message: None });
        c
    };
    let restated = "You say that you didn't steal it earlier.";
    for (name, c) in [
        ("future", framed(Some(Tense::Future), None, Modality::None)),
        ("present", framed(Some(Tense::Now), None, Modality::None)),
        ("habit", framed(Some(Tense::Now), Some(Aspect::Habit), Modality::None)),
        ("ongoing", framed(Some(Tense::Past), Some(Aspect::Ongoing), Modality::None)),
        ("can", framed(None, None, Modality::Can)),
        ("must", framed(None, None, Modality::Must)),
    ] {
        assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), "I see.", "{name}");
    }
    for (name, c) in [
        ("past", framed(Some(Tense::Past), Some(Aspect::Done), Modality::None)),
        ("bare", framed(None, None, Modality::None)),
        ("none", by_speaker(Concept::Steal, true)),
    ] {
        assert_eq!(said(&acknowledgement(Some(&c), Register::Plain)), restated, "{name}");
    }
}

/// The lines as typed, with the parser's first reading of each recorded in the failure message. "I did not steal it." keeps
/// its restatement; the other three are not the plain past and are not restated as earlier.
#[test]
fn typed_denials_with_another_tense_or_modality_are_not_restated_as_earlier() {
    let restated = "You say that you didn't steal it earlier.";
    for (line, plain) in [("I did not steal it.", true), ("I will not steal it.", false), ("I cannot steal it.", false), ("I do not steal it.", false)] {
        let a = tongue().analyze(line, &LanguageContext::everything());
        let Some(c) = a.readings.first().and_then(|r| r.utt.content.clone()) else {
            panic!("{line:?}: the parser gave no content: {a:?}");
        };
        let frame = c.frame.clone();
        let text = said(&acknowledgement(Some(&c), Register::Plain));
        println!("{line:?}: time {:?}, frame {frame:?}, said {text:?}", c.time);
        assert_eq!(text == restated, plain, "{line:?}: time {:?}, frame {frame:?}, said {text:?}", c.time);
    }
}

#[test]
fn what_is_made_is_said_beside_the_first_no_of_a_talk_alone() {
    let beside = std::cell::RefCell::new(None);
    let mut ctx = Context::new(1);
    let mut no = || {
        let plan = pricing::none_but_makes(Concept::Wheat, Register::Plain, Some(&beside), &mut ctx);
        assert_eq!(said(&plan), "I don't have wheat.");
        beside.borrow_mut().take().map_or(0, |b| b.more.len())
    };
    assert_eq!((no(), no()), (1, 0));
}
