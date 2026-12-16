//! Tests of packet 5L6: sequences, choices and parts not understood.
use super::*;
use crate::english::reference::note;
use crate::english::{repair, repair_question, Engine, LanguageEngine, Repair};

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

fn read(line: &str) -> Analysis {
    Engine.analyze(line, &cx())
}

#[test]
fn the_man_with_a_telescope_gives_two() {
    let line = "I saw the man with a telescope";
    let a = read(line);
    assert_eq!(a.seq.messages.len(), 1);
    let ch = &a.seq.choices[0];
    assert_eq!(ch.alternatives.len(), 2);
    let sites: Vec<Site> = ch.alternatives.iter().map(|x| match x.feature { Feature::Attach { to, .. } => to, _ => panic!("{:?}", x.feature) }).collect();
    assert_eq!(sites, [Site::Noun, Site::Verb], "ranked: the noun first");
    // what tells them apart is the one phrase, named by its span
    let Feature::Attach { phrase, .. } = ch.alternatives[0].feature else { unreachable!() };
    assert_eq!(&line[phrase.0..phrase.1], "with a telescope");
    // the two are different readings, of the same verb
    let c = |i: usize| ch.alternatives[i].reading.utt.content.clone().unwrap();
    assert_eq!((c(0).pred, c(1).pred), (Concept::See, Concept::See));
    assert_ne!(c(0), c(1));
    // the line is read as the best one, and a tie is asked about
    assert_eq!(a.readings[0], ch.alternatives[0].reading);
    assert_eq!(repair(&a, &[]), Some(Repair::Ambiguous("Do you mean the man has a telescope, or that you used it?".to_string())));
    assert_eq!(repair_question(&repair(&a, &[]).unwrap(), line), "Do you mean the man has a telescope, or that you used it?");
}

#[test]
fn a_tool_settles_it_and_a_place_leans() {
    // "with" a tool of cutting: how it was done, so not a tie and not asked
    let a = read("I cut the bread with the knife.");
    let ch = &a.seq.choices[0];
    assert!(matches!(ch.alternatives[0].feature, Feature::Attach { to: Site::Verb, .. }));
    assert!(!ch.ask && repair(&a, &[]).is_none());
    // a place leans to the event
    let a = read("I met the smith in the forest.");
    let ch = &a.seq.choices[0];
    assert!(matches!(ch.alternatives[0].feature, Feature::Attach { to: Site::Verb, .. }));
    assert_eq!(ch.alternatives[0].reading.utt.content.as_ref().unwrap().place, Arg::Thing { concept: Concept::Forest, det: Det::The, referent: None });
    assert!(repair(&a, &[]).is_none());
    // no phrase at the end, no choice
    assert!(read("I saw the man.").seq.choices.is_empty());
}

#[test]
fn her_duck_is_a_noun_or_a_verb() {
    let line = "I saw her duck.";
    let a = read(line);
    let ch = &a.seq.choices[0];
    assert_eq!(ch.alternatives.len(), 2);
    let verbs: Vec<bool> = ch.alternatives.iter().map(|x| matches!(x.feature, Feature::Sense { verb: true, .. })).collect();
    assert_eq!(verbs, [false, true]);
    let Feature::Sense { word, .. } = ch.alternatives[0].feature else { unreachable!() };
    assert_eq!(&line[word.0..word.1], "duck");
    // as a noun she has it; as a verb she is the one seen, and does something
    let noun = ch.alternatives[0].reading.utt.content.as_ref().unwrap();
    let verb = ch.alternatives[1].reading.utt.content.as_ref().unwrap();
    assert_eq!((noun.owner.clone(), noun.patient.clone()), (Arg::Third(1), Arg::None));
    assert_eq!(verb.patient, Arg::Third(1));
    assert!(verb.link.is_some());
    assert_eq!(repair(&a, &[]), Some(Repair::Ambiguous("Do you mean the duck she has, or that you saw her duck?".to_string())));
    // the same for "watch" and another subject
    assert_eq!(read("Bran heard her drink.").seq.choices.len(), 1);
    assert!(read("I saw her house.").seq.choices.is_empty());
}

#[test]
fn a_pronoun_with_two_things_gives_each_and_the_old_question() {
    let mut cx = cx();
    let thing = |c, id| Arg::Thing { concept: c, det: Det::The, referent: Some(id) };
    for (c, id) in [(Concept::Bread, 1), (Concept::Axe, 2)] {
        let mut k = Content::new(Concept::Cost);
        k.thing = thing(c, id);
        k.coins = Some(4);
        note(&mut cx.mentions, &Utterance { act: Act::Assert, content: Some(k), cue: None });
    }
    let a = Engine.analyze("I'll take it.", &cx);
    assert!(a.ambiguous_ref);
    let ch = &a.seq.choices[0];
    assert_eq!(ch.alternatives.len(), 2);
    let is: Vec<Arg> = ch.alternatives.iter().map(|x| match &x.feature { Feature::Referent { is, .. } => is.clone(), f => panic!("{f:?}") }).collect();
    assert_eq!(is, [thing(Concept::Axe, 2), thing(Concept::Bread, 1)]);
    assert_eq!(repair(&a, &[]), Some(Repair::AmbiguousReferent));
    assert_eq!(ch.question, "Which one do you mean?");
}

#[test]
fn a_question_that_is_a_request_gives_both_and_asks_nothing() {
    let a = read("Could you pass the salt?");
    let ch = &a.seq.choices[0];
    let acts: Vec<Feature> = ch.alternatives.iter().map(|x| x.feature.clone()).collect();
    assert_eq!(acts, [Feature::Force(Act::Request), Feature::Force(Act::AskIf)]);
    assert!(!ch.ask);
}

#[test]
fn three_sentences_give_three_messages_in_order_with_spans() {
    let line = "Hello! How much is a loaf of bread? Do you have eggs?";
    let a = read(line);
    let spans: Vec<&str> = a.seq.messages.iter().map(|m| &line[m.span.0..m.span.1]).collect();
    assert_eq!(spans, ["Hello!", "How much is a loaf of bread?", "Do you have eggs?"]);
    let acts: Vec<Act> = a.seq.messages.iter().map(|m| m.reading.as_ref().unwrap().utt.act).collect();
    assert_eq!(acts, [Act::Greet, Act::AskWh(Wh::HowMuch), Act::AskIf]);
    assert!(a.seq.messages.iter().all(|m| m.clear()) && a.seq.choices.is_empty());
    assert!(a.seq.unread().is_empty() && a.seq.did_not_understand(line).is_none());
}

#[test]
fn an_unread_middle_clause_keeps_its_span_while_the_others_read() {
    let line = "I need bread, zorbleberry fnorf the glorp, and I will pay.";
    let a = read(line);
    let spans: Vec<&str> = a.seq.messages.iter().map(|m| &line[m.span.0..m.span.1]).collect();
    assert_eq!(spans, ["I need bread", "zorbleberry fnorf the glorp", "I will pay."]);
    let read_ok: Vec<bool> = a.seq.messages.iter().map(|m| m.clear()).collect();
    assert_eq!(read_ok, [true, false, true]);
    assert_eq!(a.seq.messages[0].reading.as_ref().unwrap().utt.content.as_ref().unwrap().pred, Concept::Need);
    assert_eq!(a.seq.messages[2].reading.as_ref().unwrap().utt.act, Act::Promise);
    assert_eq!(a.seq.unread().len(), 1);
    assert_eq!(a.seq.did_not_understand(line).as_deref(), Some("I did not understand \"zorbleberry fnorf the glorp\"."));
    // a line nothing of which is read names nothing: the whole repair stands
    assert!(read("Zorbleberry fnorf the glorp.").seq.did_not_understand("Zorbleberry fnorf the glorp.").is_none());
}
