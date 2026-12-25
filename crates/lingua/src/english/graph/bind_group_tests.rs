//! Whole noun groups and parts as a `bind` reads them, and a message said from the parts it was read from.

use super::{described, owned, PartValue};
use crate::english::graph::classes::{classify, Word};
use crate::mcl::{legend, Concept, Ent, Node, NodeId};

fn words(text: &str) -> Vec<Word> {
    let mut w = classify(text);
    w.pop();
    w
}

fn concept(name: &str) -> Concept {
    legend::concept(name).unwrap_or_else(|| panic!("{name} is not in the legend"))
}

#[test]
fn a_group_keeps_its_number_and_its_qualities() {
    let Some((Ent::Desc { concept: c, count, qualities, of, given }, _)) = described(&words("two old knives")) else { panic!("not read") };
    assert_eq!((c, count, qualities, of, given), (concept("Knife"), Some(2), vec![concept("Old")], None, false));
    let Some((Ent::Desc { count, qualities, given, .. }, _)) = described(&words("the good bread")) else { panic!("not read") };
    assert_eq!((count, qualities, given), (None, vec![concept("Good")], true));
    assert!(described(&words("the bread knife old")).is_none(), "a word that is no quality stands before no noun");
    assert!(described(&words("old two knives")).is_none(), "the number stands first");
}

#[test]
fn a_possessor_owns_the_whole_group() {
    let mut names = Vec::new();
    let (nodes, _) = owned(&words("my old knife"), &mut names, 3).expect("read");
    let knife = Node::En(Ent::Desc { concept: concept("Knife"), count: None, qualities: vec![concept("Old")], of: Some(NodeId(3)), given: true });
    assert_eq!(nodes, [Node::En(Ent::Speaker), knife]);
    assert!(owned(&words("my the knife"), &mut names, 1).is_none());
    assert!(owned(&words("the knife"), &mut names, 1).is_none(), "no possessor");
}

const GRAMMAR: &str = "classes PRON COP N END\nfeatures past\nrule Fresh := \"new\" \"here\" | \"just\" \"arrived\"\ngives Fresh \"new\" \"here\" = New\ngives Fresh \"just\" \"arrived\" = New\nconstruction fresh\n  seq PRON:S COP:x Fresh:p END\n  meaning Assert Be a=state t=now\n  bind theme <- S : Ref\n  bind quality <- p : Part(Quality)\n  ignore x\n  direction both\n  example I am new here.\n";

#[test]
fn a_part_stands_for_its_concept_when_read() {
    let g = grammar::Grammar::compile(GRAMMAR).expect("the grammar compiles");
    let parts = super::parts_of(&g.constructions()[0]).expect("the values are concepts");
    let value = |said: &[&str]| PartValue { rule: "Fresh".into(), words: said.iter().map(|w| w.to_string()).collect(), concept: concept("New") };
    assert_eq!(parts, [value(&["new", "here"]), value(&["just", "arrived"])]);
    assert!(super::super::compile(&g.constructions()[0]).expect("the recipe compiles").is_some());
}

#[test]
fn a_part_is_said_by_its_first_phrase_for_the_concept() {
    let g = grammar::Grammar::compile(GRAMMAR).expect("the grammar compiles");
    let recipe = super::super::compile(&g.constructions()[0]).expect("compiles").expect("a recipe");
    let spoken = super::super::spoken(&recipe).expect("the row can be said");
    assert_eq!(spoken.phrase("Fresh", concept("New")), Some(["new".to_string(), "here".to_string()].as_slice()));
    assert_eq!(spoken.phrase("Fresh", concept("Old")), None);
}

#[test]
fn a_noun_of_an_entry_stays_named() {
    crate::english::set_worldgraph(true);
    let named = |text: &str| described(&words(text)).map(|(e, _)| e).filter(|e| matches!(e, Ent::Entry(_) | Ent::Desc { .. }));
    for text in ["an ale", "cheese", "a healer", "a miller", "a thief", "bandits"] {
        assert!(named(text).is_some(), "{text} is not read");
    }
    assert!(described(&words("a zork")).is_none(), "a word of no entry is not guessed");
    crate::english::set_worldgraph(false);
}

#[test]
fn those_apples_are_these_apples_not_the_kind() {
    for text in ["these apples", "those apples"] {
        let Some((Ent::Desc { concept: c, given, qualities, .. }, _)) = described(&words(text)) else { panic!("{text}: not read") };
        assert_eq!((c, given, qualities), (concept("Apple"), true, Vec::new()), "{text}");
    }
    let Some((Ent::Desc { given, .. }, _)) = described(&words("apples")) else { panic!("not read") };
    assert!(!given, "no determiner: the kind");
}

