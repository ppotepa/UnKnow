//! Tests of the checks of the rules of forms: one for each problem, and one on the real English rules.

use super::check;
use crate::schema::{Families, FunctionWords, Lexicon, Manifest, Morphology, Overlay};
use crate::{parse, Diag, Package};
use std::collections::BTreeMap;
use std::path::PathBuf;

const REAL: &str = include_str!("../../../../languages/en/morphology/rules.ron");
const NAMES: [&str; 7] =
    ["verb.third", "verb.past", "verb.part", "verb.ing", "noun.plural", "adj.comparative", "adj.superlative"];
const PLAIN: &str = r#"[(when: Always, then: Append("s"), example: ("walk", "walks"))]"#;

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    match parse(file, text) {
        Ok(value) => value,
        Err(diag) => panic!("{diag}"),
    }
}

/// A package whose rules are `rules` (RON) and whose lexicon is `lexicon` (RON).
fn package(rules: &str, lexicon: &str) -> Package {
    let manifest: Manifest = read(
        "manifest.ron",
        r#"(language: "en", legend: "legend.tsv", lexicon: [], overlay: "overlay.ron", valency: [], function: "function.ron", grammars: [], families: "families.ron", sections: [])"#,
    );
    let morphology: Morphology = read("rules.ron", rules);
    let words: Lexicon = read("words-1.ron", lexicon);
    let mut texts = BTreeMap::new();
    texts.insert("rules.ron".to_string(), rules.to_string());
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: vec![("words-1.ron".to_string(), words)],
        overlay: ("overlay.ron".to_string(), Overlay { verbs: Vec::new() }),
        valency: Vec::new(),
        function: ("function.ron".to_string(), FunctionWords { rows: Vec::new() }),
        grammars: Vec::new(),
        parts: Vec::new(),
        families: ("families.ron".to_string(), Families { items: Vec::new() }),
        sections: Vec::new(),
        morphology: Some(("rules.ron".to_string(), morphology)),
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        variation: None,
        acts: None,
        ui: None,
        texts,
    }
}

/// A rules text: the given letters and classes, every paradigm of `PLAIN` except `swap`, whose rules are given.
fn rules(letters: &str, classes: &str, swap: (&str, &str)) -> String {
    let mut text = format!("Morphology(\n letters: {letters},\n classes: [{classes}],\n paradigms: [\n");
    for name in NAMES {
        let body = if name == swap.0 { swap.1 } else { PLAIN };
        text.push_str(&format!("  (name: {name:?}, rules: {body}),\n"));
    }
    text.push_str(" ],\n)\n");
    text
}

fn problems(rules: &str) -> Vec<Diag> {
    problems_with(rules, "(words: [])")
}

fn problems_with(rules: &str, lexicon: &str) -> Vec<Diag> {
    let mut out = Vec::new();
    check(&package(rules, lexicon), &mut out);
    out
}

fn said(found: &[Diag]) -> String {
    found.iter().map(|d| d.to_string()).collect::<Vec<_>>().join("\n")
}

const LETTERS: &str = r#"(vowels: "aeiouy")"#;

fn sound() -> String {
    rules(LETTERS, "", ("", ""))
}

#[test]
fn morph_a_sound_package_has_no_problem() {
    let found = problems(&sound());
    assert!(found.is_empty(), "{}", said(&found));
}

#[test]
fn morph_nothing_is_checked_without_rules() {
    let mut p = package(&sound(), "(words: [])");
    p.morphology = None;
    let mut out = Vec::new();
    check(&p, &mut out);
    assert!(out.is_empty());
}

#[test]
fn morph_letters_are_lower_case_and_vowels_are_given() {
    let found = problems(&rules(r#"(vowels: "aEI", never_doubled: "W")"#, "", ("", "")));
    let text = said(&found);
    assert!(text.contains("letters.vowels \"aEI\" is not ASCII lower case"), "{text}");
    assert!(text.contains("letters.never_doubled \"W\" is not ASCII lower case"), "{text}");
    let found = problems(&rules(r#"(vowels: "")"#, "", ("", "")));
    assert!(said(&found).contains("letters.vowels is empty"));
    let found = problems(&rules(r#"(vowels: "a", not_after: [("uu", "q")])"#, "", ("", "")));
    assert!(said(&found).contains("letters.not_after \"uu\" is not one ASCII lower case letter"));
}

#[test]
fn morph_a_class_is_named_once_has_words_and_has_no_at() {
    let classes = r#"(name: "a", words: ["x"]), (name: "a", words: ["y"]), (name: "@mass", words: ["z"]), (name: "b", words: [])"#;
    let text = said(&problems(&rules(LETTERS, classes, ("", ""))));
    assert!(text.contains("class a is given twice"), "{text}");
    assert!(text.contains("class @mass: a name that starts with @"), "{text}");
    assert!(text.contains("class b has no word"), "{text}");
}

#[test]
fn morph_a_class_word_is_ascii_lower_case() {
    let text = said(&problems(&rules(LETTERS, r#"(name: "a", words: ["Big", ""])"#, ("", ""))));
    assert!(text.contains("class a: word \"Big\" is not ASCII lower case"), "{text}");
    assert!(text.contains("class a: word \"\" is not ASCII lower case"), "{text}");
}

#[test]
fn morph_a_paradigm_is_one_of_seven_named_once_and_all_are_present() {
    let mut text = sound();
    text = text.replace("\"verb.ing\"", "\"verb.past\"").replace("\"adj.superlative\"", "\"adj.best\"");
    let text = said(&problems(&text));
    assert!(text.contains("paradigm verb.past is given twice"), "{text}");
    assert!(text.contains("paradigm adj.best is none of"), "{text}");
    assert!(text.contains("paradigm verb.ing is missing"), "{text}");
    assert!(text.contains("paradigm adj.superlative is missing"), "{text}");
}

#[test]
fn morph_a_rule_names_a_class_that_exists() {
    let body = r#"[(when: Any([InClass("@mass"), Not(EndsWithClass("nowhere"))]), then: Keep, example: ("a", "a"))]"#;
    let text = said(&problems(&rules(LETTERS, "", ("verb.third", body))));
    assert!(text.contains("verb.third rule 1: no class nowhere"), "{text}");
    assert!(!text.contains("@mass"), "{text}");
}

#[test]
fn morph_an_example_is_taken_by_its_own_rule() {
    let body = r#"[
        (when: EndsWith("y"), then: Replace(1, "ies"), example: ("carry", "carries")),
        (when: EndsWith("y"), then: Append("s"), example: ("carry", "carrys")),
        (when: Always, then: Append("s"), example: ("walk", "walks")),
    ]"#;
    let text = said(&problems(&rules(LETTERS, "", ("verb.third", body))));
    assert!(text.contains("verb.third rule 2: example \"carry\" is taken by rule 1"), "{text}");
    assert!(!text.contains("rule 1:"), "{text}");
    assert!(!text.contains("rule 3:"), "{text}");
}

#[test]
fn morph_an_example_gives_its_form_and_an_empty_form_means_no_form() {
    let body = r#"[
        (when: Is("left"), then: Nothing, example: ("left", "")),
        (when: Is("right"), then: Nothing, example: ("right", "rights")),
        (when: Always, then: Append("s"), example: ("walk", "walkz")),
    ]"#;
    let text = said(&problems(&rules(LETTERS, "", ("verb.third", body))));
    assert!(!text.contains("rule 1:"), "{text}");
    assert!(text.contains("rule 2: example \"right\" gives None, not Some(\"rights\")"), "{text}");
    assert!(text.contains("rule 3: example \"walk\" gives Some(\"walks\"), not Some(\"walkz\")"), "{text}");
}

#[test]
fn morph_an_example_that_no_rule_takes_is_a_problem() {
    let body = r#"[(when: Is("a"), then: Keep, example: ("b", "b"))]"#;
    let text = said(&problems(&rules(LETTERS, "", ("verb.third", body))));
    assert!(text.contains("verb.third rule 1: example \"b\" is taken by no rule"), "{text}");
}

#[test]
fn morph_a_problem_carries_the_line_of_its_rule() {
    let body = "[\n  (when: Always, then: Keep, example: (\"walk\", \"x\")),\n ]";
    let text = rules(LETTERS, "", ("verb.third", body));
    let found = problems(&text);
    assert_eq!(found.len(), 1, "{}", said(&found));
    let want = 1 + text[..text.find("example: (\"walk\", \"x\")").unwrap()].matches('\n').count() as u32;
    assert_eq!((found[0].file.as_str(), found[0].line), ("rules.ron", want));
}

#[test]
fn morph_classes_of_the_lexicon_serve_the_rules_that_ask_for_them() {
    let body = r#"[
        (when: InClass("@mass"), then: Keep, example: ("water", "water")),
        (when: InClass("@plural_forms"), then: Keep, example: ("children", "children")),
        (when: Always, then: Append("s"), example: ("cat", "cats")),
    ]"#;
    let lexicon = r#"(words: [
        (lemma: "milk", cat: Noun, mass: true, level: A1),
        (lemma: "child", cat: Noun, plural: "children", variants: [(Plural, "childs")], level: A1),
    ])"#;
    let found = problems_with(&rules(LETTERS, "", ("noun.plural", body)), lexicon);
    assert!(found.is_empty(), "{}", said(&found));
}

#[test]
fn morph_the_real_english_rules_have_no_problem_with_empty_at_classes() {
    let found = problems(REAL);
    assert!(found.is_empty(), "{}", said(&found));
}
