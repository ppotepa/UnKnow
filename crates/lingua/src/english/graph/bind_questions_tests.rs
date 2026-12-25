//! Tests of the recipes of `constructions/questions-1.ron` and of the new recipe lines of round R2 (docs/lingua.md 22.22):
//! the tense of an auxiliary, a reader of entities, a fixed description, a graph with holes, an event taken from the
//! family sense of a verb. Written by reading the source; not compiled or run.

use super::super::{classify, run};
use super::graphs::GraphSpec;
use super::*;
use crate::mcl::{Attrs, IfKind, Op, Tense};

const QUESTIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/en/questions.txt"));

fn grammar() -> Grammar {
    Grammar::compile(QUESTIONS).expect("the question grammar compiles")
}

/// What the recipe of the construction `name` makes of the line.
fn by(g: &Grammar, line: &str, name: &str) -> Lowered {
    let words = classify(line);
    let out = run(g, line, &words).outcome.clone();
    let Some(p) = out.parses.iter().find(|p| g.constructions()[p.construction].name == name) else { return Lowered::NoMatch };
    let recipe = compile(&g.constructions()[p.construction]).expect("the recipe compiles").expect("the construction has a recipe");
    lower(&recipe, &p.tree, &words)
}

fn made(line: &str, name: &str) -> Message {
    match by(&grammar(), line, name) {
        Lowered::Meaning(m) => m,
        other => panic!("{line}: the recipe of {name} gave {other:?}"),
    }
}

fn root(m: &Message) -> (&'static str, Vec<(Role, NodeId)>, Attrs) {
    let Node::Ev { concept, roles, attrs } = &m.nodes[0] else { panic!("no event at the root: {}", m.spell()) };
    (legend::name_of(*concept), roles.clone(), *attrs)
}

fn filler<'a>(m: &'a Message, role: Role) -> &'a Node {
    let (_, roles, _) = root(m);
    let id = roles.iter().find(|(r, _)| *r == role).unwrap_or_else(|| panic!("no {} in {}", role.name(), m.spell())).1;
    &m.nodes[usize::from(id.0)]
}

#[test]
fn every_question_construction_but_the_one_with_a_preposition_has_a_recipe_that_checks() {
    let g = grammar();
    check(&g).expect("every recipe of the question grammar is sound");
    let with: Vec<&str> = g.constructions().iter().filter(|c| compile(c).unwrap().is_some()).map(|c| c.name.as_str()).collect();
    assert_eq!(with.len(), 37, "{with:?}");
    assert!(!with.contains(&"q-fam-did-prep"), "the preposition table is not a recipe");
}

#[test]
fn the_tense_of_the_auxiliary_is_past_for_were_and_present_for_are() {
    let now = root(&made("Where are you going?", "q-go-where")).2;
    let past = root(&made("Where were you going?", "q-go-where")).2;
    assert_eq!(now.tense, Some((Tense::Now, None)));
    assert_eq!(past.tense, Some((Tense::Past, None)));
    assert_eq!(now.aspect, Some(crate::mcl::Aspect::Ongoing));
}

#[test]
fn a_fixed_tense_and_modality_come_from_the_meaning_line_not_from_a_word() {
    let (event, _, attrs) = root(&made("Can you reach the axe?", "q-can-reach"));
    assert_eq!(event, "Take");
    assert_eq!((attrs.tense, attrs.modality), (None, crate::mcl::Modality::Can));
    assert_eq!(root(&made("Where are you going next?", "q-go-where-next")).2.tense, Some((Tense::Future, None)));
}

#[test]
fn a_name_in_a_slot_is_a_name_of_the_message_and_a_fixed_description_is_a_given_place() {
    let m = made("Is Yora here?", "q-be-here");
    assert_eq!(m.names, vec!["Yora".to_string()]);
    assert_eq!(filler(&m, Role::Theme), &Node::En(Ent::Name(0)));
    let Node::En(Ent::Desc { concept, given, .. }) = filler(&m, Role::Place) else { panic!("{}", m.spell()) };
    assert_eq!((legend::name_of(*concept), *given), ("Place", true));
}

#[test]
fn a_goal_that_is_no_place_is_no_match_and_a_place_is_a_question() {
    let g = grammar();
    assert!(matches!(by(&g, "Are you going to the mill?", "q-go-to"), Lowered::Meaning(_)));
    assert!(matches!(by(&g, "Are you going to the bread?", "q-go-to"), Lowered::NoMatch));
}

#[test]
fn a_negation_over_an_event_is_a_graph_with_its_tense_from_the_auxiliary() {
    let m = made("Is the chest open?", "q-open-state");
    let Node::Op { op: Op::Not, args } = &m.nodes[0] else { panic!("{}", m.spell()) };
    let Node::Ev { attrs, .. } = &m.nodes[usize::from(args[0].0)] else { panic!("{}", m.spell()) };
    assert_eq!(attrs.tense, Some((Tense::Now, None)));
    let past = made("Was the chest open?", "q-open-state");
    let Node::Op { args, .. } = &past.nodes[0] else { panic!("{}", past.spell()) };
    assert!(matches!(&past.nodes[usize::from(args[0].0)], Node::Ev { attrs, .. } if attrs.tense == Some((Tense::Past, None))));
}

#[test]
fn a_supposition_is_an_if_whose_two_events_share_one_theme_node() {
    let m = made("If I bought flour, would you deliver it?", "q-conditional-goods");
    let Node::Op { op: Op::If(IfKind::Unlikely), args } = &m.nodes[0] else { panic!("{}", m.spell()) };
    let theme = |i: usize| match &m.nodes[usize::from(args[i].0)] {
        Node::Ev { roles, .. } => roles.iter().find(|(r, _)| *r == Role::Theme).map(|(_, id)| *id),
        other => panic!("{other:?}"),
    };
    assert!(theme(0).is_some() && theme(0) == theme(1), "{}", m.spell());
    assert_eq!(m.names, Vec::<String>::new());
}

#[test]
fn the_graph_of_a_recipe_is_compiled_with_holes_and_refused_when_it_is_no_message() {
    let ok = GraphSpec::compile("n0 Ev Have agent:n1 theme:n2 t:@x | n1 ?a | n2 En unknown", Act::AskIf).expect("a graph with holes compiles");
    assert_eq!(ok.paths().iter().map(|p| p.join(".")).collect::<Vec<_>>(), vec!["a".to_string(), "x".to_string()]);
    for (text, why) in [
        ("n0 Ev Have agent:n1 | n1 ?a", "no message"),
        ("n0 Ev Have agent:n1 theme:n2 | n2 ?a | n1 ?b", "run n0, n1"),
        ("n0 Op Not n1 t:@x | n1 ?a", "no "),
        ("n0 Ev Have agent:n1 theme:n2 | n1 ?a:Moon | n2 ?b", "unknown class"),
    ] {
        let err = GraphSpec::compile(text, Act::AskIf).expect_err(text);
        assert!(err.contains(why), "{text}: {err}");
    }
}

#[test]
fn an_event_of_a_graph_may_be_that_of_the_verb_under_a_label() {
    let text = "n0 Op SoThat n1 n2 | n1 Ev Need agent:n3 theme:n4 t:now a:state | n2 Ev @L:verb:base agent:n3 theme:n5 t:now | n3 En speaker | n4 ?t | n5 ?o";
    let g = GraphSpec::compile(text, Act::Assert).expect("a graph with a verb compiles");
    assert_eq!(g.verbs.len(), 1);
    assert!(g.paths().iter().any(|p| p.join(".") == "L"), "the verb is a path of the graph");
    let err = GraphSpec::compile("n0 Ev @L:verb agent:n1 | n1 ?a", Act::Assert).expect_err("a view has three parts");
    assert!(err.contains("@PATH:FAMILY"), "{err}");
}

#[test]
fn a_hole_that_the_words_cannot_fill_is_no_match_and_the_message_is_never_a_text() {
    let g = grammar();
    // "anyone" is a description of a person
    assert!(matches!(by(&g, "Is anyone here?", "q-be-here"), Lowered::Meaning(_)));
    // a word that names a quality of the legend: with another class asked, "hungry" is no match
    let text = QUESTIONS.replacen("bind    quality <- q : Word(Quality)", "bind    quality <- q : Word(Place)", 1);
    let g = Grammar::compile(&text).expect("it compiles");
    assert!(matches!(by(&g, "Are you hungry?", "q-state"), Lowered::NoMatch));
}

#[test]
fn a_verb_of_the_family_gives_the_event_by_its_view_in_the_form_the_construction_asks() {
    let g = grammar();
    let m = made("Who attacked Yora?", "q-fam-who-subject");
    assert_eq!(root(&m).0, "Attack");
    assert_eq!(filler(&m, Role::Agent), &Node::En(Ent::Asked));
    assert!(matches!(by(&g, "Who attack Yora?", "q-fam-who-subject"), Lowered::NoMatch), "the base form is not the form of this construction");
    assert_eq!(filler(&made("Were you attacked?", "q-fam-passive"), Role::Agent), &Node::En(Ent::Unknown));
}

#[test]
fn a_verb_outside_the_family_has_no_view_and_the_question_is_no_match() {
    assert!(matches!(by(&grammar(), "Did you eat Yora?", "q-fam-did"), Lowered::NoMatch));
}

#[test]
fn the_new_lines_of_a_recipe_with_a_fault_are_refused_with_their_line() {
    let faults = [
        ("meaning Assert Have t=sometime", "no value of t"),
        ("meaning Assert Have a=often", "no value of a"),
        ("meaning Assert Have x=1", "unexpected 'x=1'"),
        ("fixed theme = desc Nothingness", "not a concept of the legend"),
        ("bind theme <- h : Ref(Moon)", "unknown class"),
        ("bind theme <- h : Word(Quality", "closing bracket"),
        ("meaning AskIf @v:Conflict:sideways", "not past or base"),
    ];
    for (line, why) in faults {
        let text = if line.starts_with("meaning") {
            format!("classes N END\nfeatures base\nconstruction c\n  seq \"a\" N:h END\n  {line}\n  bind agent <- h : Ref\n")
        } else {
            format!("classes N END\nfeatures base\nconstruction c\n  seq \"a\" N:h END\n  meaning Assert Have\n  {line}\n")
        };
        let g = Grammar::compile(&text).unwrap_or_else(|e| panic!("{line}: {e}"));
        let err = check(&g).expect_err(line);
        assert!(err.contains(why), "{line}: {err}");
        assert!(err.contains("c: line"), "{line}: {err}");
    }
}
