//! `English` seen as a `Tongue` gives what the free functions give.

use crate::bridge::{Switches, Tongue, Words};
use crate::english::port::English;
use crate::english::{speech, Engine, LanguageEngine, Register};
use crate::speech_plan::LanguageContext;

const EXAMPLES: &str = include_str!("../../../languages/en/examples.tsv");

fn lines() -> Vec<&'static str> {
    let rows: Vec<&str> = EXAMPLES.lines().skip(1).filter_map(|r| r.split('\t').nth(3)).collect();
    let step = (rows.len() / 10).max(1);
    rows.into_iter().step_by(step).take(10).collect()
}

#[test]
fn english_as_a_tongue_gives_the_same_heard_said_plan_and_realize_as_the_free_functions() {
    let cx = LanguageContext::everything();
    let english = English::new(&cx);
    let tongue: &dyn Tongue = &english;
    let lines = lines();
    assert_eq!(lines.len(), 10);
    let mut planned = 0;
    for line in lines {
        let analysis = Engine.analyze(line, &cx);
        assert_eq!(tongue.analyze(line, &cx).readings.len(), analysis.readings.len(), "{line}");
        let Some(reading) = analysis.readings.first() else { continue };
        let (m, lost) = speech::heard(reading);
        assert_eq!(tongue.heard(reading), (m.clone(), lost), "{line}");
        let plan = speech::plan_of_message(&m, Register::Plain);
        assert_eq!(tongue.plan_of(&m, Register::Plain), plan, "{line}");
        if let Some(plan) = plan {
            planned += 1;
            assert_eq!(tongue.said(&plan), speech::said(&plan), "{line}");
            assert_eq!(tongue.realize(&plan, &cx).text, Engine.realize(&plan, &cx).text, "{line}");
        }
    }
    assert!(planned > 0, "no example line made a plan");
}

#[test]
fn the_switches_are_written_only_where_given() {
    let cx = LanguageContext::everything();
    let english = English::new(&cx);
    let before = english.switches();
    english.apply(&Switches::default());
    assert_eq!(english.switches(), before);
    english.apply(&Switches { peel: Some(true), ..Default::default() });
    assert_eq!(english.switches().peel, Some(true));
    assert_eq!(english.switches().worldgraph, before.worldgraph);
    english.apply(&Switches { peel: before.peel, ..Default::default() });
    assert_eq!(english.switches(), before);
}

#[test]
fn the_words_are_those_of_the_free_functions() {
    let cx = LanguageContext::everything();
    let english = English::new(&cx);
    assert_eq!(english.article("apple"), "an");
    assert_eq!(english.number(21), crate::english::say_number(21));
    assert_eq!(english.noun_of(crate::concepts::Concept::Bread), Some("bread"));
}
