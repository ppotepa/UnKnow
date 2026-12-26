//! Tests of `kinds`: the lines of the packet's table, read by the reader, answered from the files and worded by the writer.

use super::*;
use crate::test_tongue::tongue;
use lingua::speech_plan::LanguageContext;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// The writer and the reader with the switch `worldgraph` on, as the full profile has them.
fn on() {
    let _ = crate::answer::old_composer();
    tongue().apply(&lingua::bridge::Switches { worldgraph: Some(true), ..Default::default() });
}

/// What the reader makes of a line.
fn read_line(line: &str) -> Option<Message> {
    on();
    tongue().analyze(line, &cx()).readings.first().map(|r| tongue().heard(r).0)
}

/// The text of the answer to a line: its sentences in order, or none.
fn said(line: &str) -> Option<String> {
    said_of(&read_line(line)?)
}

fn said_of(m: &Message) -> Option<String> {
    let (first, more, _) = read_reply(m, Register::Plain)?;
    let text = |p: &SpeechPlan| tongue().realize(p, &cx()).text;
    Some(std::iter::once(&first).chain(more.iter()).map(text).collect::<Vec<_>>().join(" "))
}

#[test]
fn what_a_kind_is_says_the_kind_above_it_and_what_is_telling_of_it() {
    assert_eq!(said("What is a wolf?").as_deref(), Some("A wolf is an animal. Wolves are dangerous."));
    assert_eq!(said("What is a baker?").as_deref(), Some("A baker is a person. Bakers make bread."));
}

#[test]
fn the_meaning_of_a_parent_kind_is_never_the_definition_of_the_child() {
    // "a story" and "a god" are ideas: no line says what an idea is as if it were their own
    assert_eq!(said("What is a god?").as_deref(), Some("A god lives in heaven."));
    assert!(said("What is a story?").is_none_or(|t| !t.contains("thought")));
}

#[test]
fn whether_it_is_a_kind_of_something_is_yes_or_no_from_its_ancestors() {
    assert_eq!(said("Is a wolf an animal?").as_deref(), Some("A wolf is an animal."));
    assert_eq!(said("Is a baker a person?").as_deref(), Some("A baker is a person."));
    assert_eq!(said("Is a smith a baker?").as_deref(), Some("A smith isn't a baker."));
}

#[test]
fn whether_it_has_a_quality_is_yes_at_fifty_no_for_another_value_and_nothing_else() {
    assert_eq!(said("Are wolves dangerous?").as_deref(), Some("Wolves are dangerous."));
    assert_eq!(said("Are boars small?").as_deref(), Some("Boars aren't small."));
    // a dimension the kind holds no value of is not settled by the files
    let g = graph();
    let wolf = g.look("wolf").expect("wolf");
    let value = g.feat("wealth:rich").expect("a value of wealth");
    assert_eq!(holds(g, wolf, value), None);
}

#[test]
fn what_it_does_to_what_names_the_values_of_the_highest_weights() {
    // the values of one relation are one sentence, as the writer joins them (`Plans::joined_values`)
    assert_eq!(said("What do boars eat?").as_deref(), Some("Boars eat cabbages, mushrooms and plants."));
    assert_eq!(said("What does a shopkeeper sell?").as_deref(), Some("A shopkeeper sells candles, notebooks and supplies."));
    // what a beast eats includes what it hunts, and "hunts" and "uses" were not sayable before
    assert_eq!(said("What do wolves eat?").as_deref(), Some("Wolves hunt deer and sheep."));
    assert_eq!(said("What does a smith use?").as_deref(), Some("A smith uses hammers, iron and charcoal."));
    assert_eq!(said("Where do wolves live?").as_deref(), Some("Wolves live in forests."));
    assert_eq!(said("Who sells candles?").as_deref(), Some("Shopkeepers sell candles. Clerks sell candles."));
}

#[test]
fn what_it_does_and_telling_about_it_say_the_most_telling_relations() {
    let smith = said("What does a smith do?").expect("an answer");
    assert!(smith.starts_with("A smith makes "), "{smith}");
    assert_eq!(said("Tell me about wolves.").as_deref(), Some("Wolves are dangerous. Wolves hunt deer and sheep."));
}

#[test]
fn a_kind_the_files_lack_and_a_named_person_are_not_answered_here() {
    for line in ["What is a xyzzy?", "Who is the smith?", "Where does a clerk work?", "Hello there."] {
        assert_eq!(said(line), None, "{line}");
    }
}

#[test]
fn a_story_is_told_as_hearsay_and_rests_on_the_canon() {
    let m = read_line("What is a dragon?").expect("a reading");
    let told = read(&m, &|_| true).expect("an answer");
    assert!(matches!(told.basis, Basis::Canon(_)), "{:?}", told.basis);
    assert!(told.sentences.iter().flatten().all(|s| s.source == MSource::Legend && s.certainty == MCertainty::Heard));
    assert!(said_of(&m).is_some_and(|t| t.starts_with("I heard that")));
}

#[test]
fn a_kind_of_the_town_rests_on_the_world() {
    let m = read_line("What is a wolf?").expect("a reading");
    assert_eq!(read(&m, &|_| true).map(|t| t.basis), Some(Basis::World("kinds")));
}

#[test]
fn the_same_question_twice_is_answered_the_same() {
    assert_eq!(said("What does a shopkeeper sell?"), said("What does a shopkeeper sell?"));
}

#[test]
fn each_row_of_the_table_has_its_event_in_the_legend_and_its_relation_in_the_schema() {
    let schema = include_str!("../../../../world/schema.txt");
    for row in &ROWS {
        assert!(legend::concept(row.event).is_some(), "{} is not in the legend", row.event);
        let line = schema
            .lines()
            .find(|l| l.strip_prefix("relation ").and_then(|r| r.split(':').next()) == Some(row.rel))
            .unwrap_or_else(|| panic!("{} is not in the schema", row.rel));
        let dim = line.split(" as ").nth(1).map_or(row.rel, str::trim);
        assert_eq!(dim, row.dim, "the dimension of {}", row.rel);
    }
}

#[test]
fn a_past_question_is_not_a_question_of_a_kind() {
    assert_eq!(said("Did anybody get hurt?"), None);
}

#[test]
fn what_a_thing_is_made_of_or_used_for_comes_from_the_links_of_the_files() {
    let answer = |line: &str| {
        let m = read_line(line)?;
        let (plan, basis) = linked_reply(&m, Register::Plain)?;
        Some((tongue().realize(&plan, &cx()).text, basis))
    };
    let (bread, basis) = answer("What is bread made of?").expect("bread is made of flour");
    assert!(bread.to_lowercase().contains("flour"), "{bread}");
    assert_eq!(basis, Basis::World("kinds"));
    let (hoe, _) = answer("What is a hoe used for?").expect("a hoe is used for work");
    assert!(hoe.to_lowercase().contains("hoe"), "{hoe}");
    // no other question of the same events is taken
    assert!(answer("Who sells candles?").is_none());
}

#[test]
fn every_village_noun_has_a_kind_above_it() {
    let lexicon = include_str!("../../../../languages/en/lexicon/words-4.ron");
    let g = graph();
    for row in lexicon.lines().filter(|l| l.contains("cat: Noun") && !l.contains("concept:")) {
        let word = row.split('"').nth(1).expect("a lemma");
        let found = g.words.find(word).iter().any(|h| h.whole && g.node(g.words.lexeme(h.lexeme).concept).parent.is_some());
        assert!(found, "{word} has no kind");
    }
}

#[test]
fn a_village_thing_is_told_of_from_the_files() {
    for line in ["What is a mallet?", "What is a pitchfork?", "What is a brick?", "What is a jar?"] {
        assert!(said(line).is_some(), "{line}");
    }
    for line in ["What is a harrow used for?", "What is a tray used for?", "What is rye used for?"] {
        let m = read_line(line).expect(line);
        assert!(linked_reply(&m, Register::Plain).is_some() || said_of(&m).is_some(), "{line}");
    }
    for line in ["Do you have cabbages?", "Do you have a pitchfork?", "Do you have dumplings?"] {
        let m = read_line(line).expect(line);
        assert!(m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Entry(_) | Ent::Kind(_) | Ent::Desc { .. }))), "{line}: {m:?}");
    }
}
