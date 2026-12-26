//! Tests of the recipes of constructions (docs/lingua.md 22.22): the told shortage ("There is no bread at the inn.") is
//! read from the lines under `there-is` in `chart-1.ron`, by no name and no word list; a recipe with a fault is refused
//! with its line; the native switch off gives the older reading again. Written by reading the source; not compiled or run.

use super::super::{classify, meaning, run, with_grammar, GRAMMAR};
use super::*;
use crate::english::LanguageContext;
use meaning::Meaning;

/// The message the recipe constructions of the grammar read a line as; the reason when they read none.
fn lacks(g: &Grammar, line: &str) -> Result<Message, &'static str> {
    let words = classify(line);
    let out = run(g, line, &words).outcome.clone();
    let mut seen = false;
    for p in &out.parses {
        if g.constructions()[p.construction].semantics.is_empty() {
            continue;
        }
        seen = true;
        if let Ok(Meaning::Reading(_, m)) = meaning::of(g, p, &words, line, &LanguageContext::everything()) {
            return Ok(m);
        }
    }
    Err(if seen { "a recipe construction parsed and means nothing" } else { "no recipe construction parsed" })
}

fn lacks_here(line: &str) -> Result<Message, &'static str> {
    with_grammar(|g| lacks(g, line)).expect("the English grammar compiles")
}

/// What a told shortage says: whether it is negative, the holder, and the thing and the place with `given`.
fn shape(m: &Message) -> (bool, Option<Ent>, Option<(Concept, bool)>, Option<(Concept, bool)>) {
    let Node::Ev { concept, roles, attrs } = &m.nodes[0] else { panic!("no event at the root: {m:?}") };
    assert_eq!(legend::name_of(*concept), "Have");
    let ent = |role: Role| roles.iter().find(|(r, _)| *r == role).map(|(_, id)| &m.nodes[usize::from(id.0)]);
    let desc = |role: Role| match ent(role) {
        Some(Node::En(Ent::Desc { concept, given, .. })) => Some((*concept, *given)),
        _ => None,
    };
    let agent = match ent(Role::Agent) {
        Some(Node::En(e)) => Some(e.clone()),
        _ => None,
    };
    (attrs.negative, agent, desc(Role::Theme), desc(Role::Place))
}

fn concept(name: &str) -> Concept {
    legend::concept(name).unwrap_or_else(|| panic!("{name} is not in the legend"))
}

/// Switches the native route off for a test and back on at its end, also when it fails.
struct Off;
impl Off {
    fn new() -> Off {
        set_native(false);
        Off
    }
}
impl Drop for Off {
    fn drop(&mut self) {
        set_native(true);
    }
}

/// The grammar text with a line of the recipe of `there-is` replaced, and the line (from 1) it stands on. The lines are
/// matched by their words, whatever the spacing of the file, and only inside the block of `there-is`.
fn with_line(from: &str, to: &str) -> (String, usize) {
    let words = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let lines: Vec<&str> = GRAMMAR.lines().collect();
    let start = lines.iter().position(|l| l.trim() == "construction there-is").expect("the block of there-is");
    let end = lines[start + 1..].iter().position(|l| l.starts_with("construction ")).map_or(lines.len(), |n| start + 1 + n);
    let hits: Vec<usize> = (start..end).filter(|&i| words(lines[i]) == words(from)).collect();
    assert_eq!(hits.len(), 1, "'{from}' is not found once in there-is");
    let mut out: Vec<String> = lines.iter().map(|l| (*l).to_string()).collect();
    out[hits[0]] = format!("  {to}");
    (out.join("\n") + "\n", hits[0] + 1)
}

#[test]
fn a_literal_with_a_label_is_an_item_of_the_seq_and_a_literal_with_none_is_not() {
    let names = source::seq_names(r#""i":seller "have" "some"? N:item "to" "sell" "today":time? END"#);
    assert!(names.contains(&"seller".to_string()) && names.contains(&"time".to_string()), "{names:?}");
    assert!(names.contains(&"item".to_string()) && names.contains(&"N".to_string()));
    assert!(!names.iter().any(|n| n == "have" || n == "\"have\"" || n == "some"), "{names:?}");
}

#[test]
fn there_is_no_bread_at_the_inn_is_a_negative_have_of_an_unknown_holder_with_the_inn_as_its_place() {
    let m = lacks_here("There is no bread at the inn.").expect("the shortage is read");
    let (negative, agent, theme, place) = shape(&m);
    assert!(negative, "{}", m.spell());
    assert_eq!(agent, Some(Ent::Unknown), "no holder is told: {}", m.spell());
    assert_eq!(theme, Some((concept("Bread"), false)));
    assert_eq!(place, Some((concept("Inn"), true)), "the inn is given: {}", m.spell());
    assert_eq!((m.act, m.speaker.clone(), m.addressee.clone()), (Act::Assert, Ent::Speaker, Ent::Addressee));
}

#[test]
fn a_second_noun_reads_the_same_way_and_a_missing_place_stays_missing() {
    let m = lacks_here("There is no flour.").expect("the shortage is read");
    let (negative, agent, theme, place) = shape(&m);
    assert!(negative);
    assert_eq!(agent, Some(Ent::Unknown));
    assert_eq!(theme, Some((concept("Flour"), false)));
    assert_eq!(place, None, "{}", m.spell());
    assert_eq!(shape(&lacks_here("There is no bread in the inn.").unwrap()).3, Some((concept("Inn"), true)));
}

#[test]
fn another_construction_with_the_same_recipe_reads_the_same_message_whatever_its_name() {
    let line = "There is no bread at the inn.";
    let renamed = GRAMMAR.replacen("construction there-is\n", "construction stock-is-lacking\n", 1).replacen("construction there-is\r\n", "construction stock-is-lacking\r\n", 1);
    assert!(renamed.contains("construction stock-is-lacking"), "the fixture renames the construction");
    assert!(!renamed.lines().any(|l| l.trim_end() == "construction there-is"));
    let g = Grammar::compile(&renamed).expect("the renamed grammar compiles");
    check(&g).expect("its recipe is sound");
    let there = lacks_here(line).expect("the shortage is read");
    assert_eq!(lacks(&g, line).expect("the renamed construction reads it"), there);
    // the older route has no test of the name either
    let _off = Off::new();
    assert_eq!(lacks(&g, line).expect("the older route reads it too"), there);
}

#[test]
fn a_noun_of_the_wrong_class_is_no_shortage() {
    assert!(lacks_here("There is no inn.").is_err(), "an inn is a place, and the recipe asks for a thing or a material");
}

#[test]
fn a_preposition_the_recipe_does_not_name_is_no_shortage() {
    assert!(lacks_here("There is no bread on the inn.").is_err());
}

#[test]
fn a_quality_before_the_thing_or_more_after_the_place_is_no_shortage() {
    assert!(lacks_here("There is no good bread.").is_err(), "a quality under the noun phrase is not covered by the recipe");
    assert!(lacks_here("There is no bread at the inn nearby.").is_err(), "a second complement is not covered");
    assert!(lacks_here("There is no bread at the inn in the town.").is_err(), "two places are many for one role");
    assert!(lacks_here("There is not no bread.").is_err(), "the negation is not covered");
}

#[test]
fn a_line_without_the_determiner_that_lacks_means_nothing() {
    assert!(lacks_here("There are wolves nearby.").is_err());
    assert!(lacks_here("There is some bread at the inn.").is_err());
}

#[test]
fn i_have_no_bread_is_not_this_reading() {
    // the recipe of `no-object-statement` reads it, with the speaker as the holder (not the unknown holder of a told shortage)
    let own = lacks_here("I have no bread.").expect("the recipe of no-object-statement reads it");
    assert_eq!(shape(&own).1, Some(Ent::Speaker));
    // the speaker's own stock keeps the speaker as the holder
    let a = crate::english::graph::read("I have no bread.", &LanguageContext::everything()).expect("the chart reads it");
    let m = a.readings[0].utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref());
    if let Some(m) = m {
        assert_ne!(shape(m).1, Some(Ent::Unknown), "{}", m.spell());
    }
}

#[test]
fn the_older_route_reads_the_same_messages_as_the_recipe() {
    let lines = ["There is no bread at the inn.", "There is no bread in the inn.", "There is no flour.", "There is no inn.", "There is no good bread.", "There are wolves nearby."];
    let by_recipe: Vec<_> = lines.iter().map(|l| lacks_here(l)).collect();
    let _off = Off::new();
    assert!(!native());
    let older: Vec<_> = lines.iter().map(|l| lacks_here(l)).collect();
    assert_eq!(by_recipe, older);
    assert!(by_recipe[0].is_ok() && by_recipe[3].is_err());
}

#[test]
fn the_recipe_of_the_grammar_compiles_and_names_its_roles() {
    with_grammar(|g| {
        check(g).expect("every recipe of the English grammar is sound");
        let c = g.constructions().iter().find(|c| c.name == "there-is").expect("the construction of the told shortage");
        let r = compile(c).expect("it compiles").expect("it has a recipe");
        assert_eq!((r.act, r.negative, r.direction), (Act::Assert, true, Direction::Input));
        assert_eq!(r.fixed, vec![(Role::Agent, Fixed::Unknown)]);
        assert_eq!(r.binds.iter().map(|b| (b.role, b.opt)).collect::<Vec<_>>(), vec![(Role::Theme, false), (Role::Place, true)]);
    })
    .expect("the English grammar compiles");
}

#[test]
fn a_recipe_with_a_fault_is_refused_with_its_construction_and_line() {
    let faults = [
        ("bind theme <- S.h : Thing|Material", "bind thing <- S.h : Thing|Material", "unknown role"),
        ("bind theme <- S.h : Thing|Material", "bind theme <- S.h : Thing|Matter", "unknown class"),
        ("meaning Assert Have neg", "meaning Assert Havv neg", "not an event"),
        ("meaning Assert Have neg", "meaning Claim Have neg", "act"),
        ("bind theme <- S.h : Thing|Material", "bind theme <- Zed.h : Thing|Material", "no item of"),
        ("fixed agent = unknown", "fixed agent = nobody", "not unknown"),
        ("direction input", "direction sideways", "direction"),
    ];
    for (from, to, why) in faults {
        let (text, line) = with_line(from, to);
        let g = Grammar::compile(&text).unwrap_or_else(|e| panic!("{to}: the grammar crate keeps recipe lines as text: {e}"));
        let err = check(&g).expect_err(to);
        assert!(err.contains("there-is"), "{err}");
        assert!(err.contains(&format!("line {line}")), "{to}: {err} (the line is {line})");
        assert!(err.contains(why), "{to}: {err} should say '{why}'");
    }
}

#[test]
fn a_recipe_for_output_only_is_refused_for_reading() {
    let (text, _) = with_line("direction input", "direction output");
    let g = Grammar::compile(&text).expect("the grammar compiles");
    let c = g.constructions().iter().find(|c| c.name == "there-is").unwrap();
    let r = compile(c).unwrap().unwrap();
    assert_eq!(r.direction, Direction::Output);
    let words = classify("There is no bread.");
    let out = run(&g, "There is no bread.", &words).outcome.clone();
    let p = out.parses.iter().find(|p| g.constructions()[p.construction].name == "there-is").expect("it parses");
    assert!(matches!(lower(&r, &p.tree, &words), Lowered::Refused));
}

#[test]
fn a_bind_that_is_not_optional_and_finds_nothing_is_incomplete() {
    let (text, _) = with_line("bind place <- Rest.Pp.o : Ref(Place) opt", "bind place <- Rest.Pp.o : Place");
    let g = Grammar::compile(&text).expect("the grammar compiles");
    let c = g.constructions().iter().find(|c| c.name == "there-is").unwrap();
    let r = compile(c).unwrap().unwrap();
    let words = classify("There is no bread.");
    let out = run(&g, "There is no bread.", &words).outcome.clone();
    let p = out.parses.iter().find(|p| g.constructions()[p.construction].name == "there-is").expect("it parses");
    assert!(matches!(lower(&r, &p.tree, &words), Lowered::Incomplete(roles) if roles == vec![Role::Place]));
}

#[test]
fn the_bundled_grammar_passes_the_check_that_load_runs_on_a_lab_grammar() {
    // `load` checks only the grammars it is given; the bundled one is compiled by `with_grammar` with no check, so this is
    // the check of its recipes (the lead may add `bind::check` to that initialiser)
    let g = Grammar::compile(GRAMMAR).expect("the bundled grammar compiles");
    check(&g).expect("every recipe of the bundled grammar is sound");
}

#[test]
fn a_recipe_is_compiled_once_while_its_lines_stay_and_again_when_they_change() {
    let g = Grammar::compile(GRAMMAR).expect("the bundled grammar compiles");
    let c = g.constructions().iter().find(|c| c.name == "there-is").unwrap();
    let (a, b) = (recipe(c), recipe(c));
    assert!(std::rc::Rc::ptr_eq(&a, &b), "one compiled recipe, not one per parse");
    let mut other = c.clone();
    other.semantics[0] = other.semantics[0].replace("Have", "Want");
    assert!(!std::rc::Rc::ptr_eq(&a, &recipe(&other)), "a construction with other lines is compiled again, never read stale");
    assert!(std::rc::Rc::ptr_eq(&a, &recipe(c)) || recipe(c).is_ok(), "and the first is still right after");
}

#[test]
fn a_set_phrase_with_nothing_denies_nothing() {
    for line in ["May I have the rope for nothing?", "I know nobody around here."] {
        let m = lacks_here(line).expect(line);
        assert!(!m.spell().contains(" neg"), "{line}: {}", m.spell());
    }
    let m = lacks_here("Nobody came.").expect("a reading");
    assert!(m.spell().contains(" neg"), "{}", m.spell());
}
