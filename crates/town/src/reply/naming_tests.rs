//! Asking for a name (RAPORT A3). Written by reading the source; not compiled or run.

use super::*;

#[test]
fn the_name_question_is_a_question_for_one_role_the_thing_asked() {
    let plan = ask_name(Register::Plain);
    assert_eq!(plan.utt.act, Act::AskWh(Wh::What));
    let c = plan.utt.content.expect("a clause");
    assert_eq!((c.pred, c.thing, c.owner), (Concept::Name, Arg::Asked, Arg::Addressee));
}

#[test]
fn not_a_name_says_so_and_asks_again_with_the_question_as_the_main_part() {
    let turn = not_a_name(Register::Plain, 2);
    assert_eq!(turn.parts.len(), 2);
    assert_eq!(turn.main, 1);
    assert!(turn.parts[0].said.plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Be && c.neg));
    assert!(matches!(turn.parts[1].said.plan.utt.act, Act::AskWh(_)));
}

#[test]
fn an_introduction_with_no_name_is_told_from_one_that_has_it() {
    let mut c = Content::new(Concept::Name);
    c.owner = Arg::Speaker;
    let without = lingua::speech_plan::Analysis {
        readings: vec![lingua::speech_plan::Reading { utt: lingua::speech_plan::Utterance { act: Act::Assert, content: Some(c.clone()), cue: None }, confidence: 90, certainty: Certainty::Sure }],
        ..Default::default()
    };
    assert!(introduction_without_name(&without));
    c.thing = Arg::Name("Tom".to_string());
    let with = lingua::speech_plan::Analysis { readings: vec![lingua::speech_plan::Reading { utt: lingua::speech_plan::Utterance { act: Act::Assert, content: Some(c), cue: None }, confidence: 90, certainty: Certainty::Sure }], ..Default::default() };
    assert!(!introduction_without_name(&with));
}
