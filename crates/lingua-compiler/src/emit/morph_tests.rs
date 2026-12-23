//! Tests of `morph_rules.rs`: the exact text for a small package, and the problems that stop it.

use super::text;
use crate::schema::{Families, FunctionWords, Lexicon, Manifest, Morphology, Overlay};
use crate::{parse, Package};
use std::collections::BTreeMap;
use std::path::PathBuf;

const REAL: &str = include_str!("../../../../languages/en/morphology/rules.ron");

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    match parse(file, text) {
        Ok(value) => value,
        Err(diag) => panic!("{diag}"),
    }
}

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

const LETTERS: &str = r#"(vowels: "aeiouy", not_after: [("u", "q")], not_first: "y", silent_final: "e", silent_kept_after: "l", never_doubled: "wxy")"#;

const LEXICON: &str = r#"(words: [
    (lemma: "water", cat: Noun, mass: true, level: A1),
    (lemma: "run", cat: Verb, mass: true, level: A1),
    (lemma: "kid", cat: Noun, level: A1),
    (lemma: "child", cat: Noun, plural: "children", variants: [(Plural, "kids"), (Plural, "children")], level: A1),
    (lemma: "go", cat: Verb, third: "goes", level: A1),
])"#;

#[test]
fn morph_the_text_of_a_two_rule_paradigm_is_pinned() {
    let rules = format!(
        r#"Morphology(
    letters: {LETTERS},
    classes: [(name: "es_o", words: ["tomato", "hero", "hero"])],
    paradigms: [
        (name: "noun.plural", rules: [
            (when: All([EndsWith("o"), Not(InClass("@mass"))]), then: Append("es"), example: ("hero", "heroes")),
            (when: Always, then: Append("s"), example: ("cat", "cats")),
        ]),
    ],
)"#
    );
    let made = text(&package(&rules, LEXICON)).expect("no problem");
    let want = r#"pub static MORPH: Tables = Tables {
    letters: Letters { vowels: "aeiouy", not_after: &[(b'u', b'q')], not_first: "y", silent_final: "e", silent_kept_after: "l", never_doubled: "wxy" },
    classes: &[
        &["hero", "tomato"], // es_o
        &["water"], // @mass
        &["children", "kids"], // @plural_forms
    ],
    paradigms: &[
        &[
            Rule { when: Cond::All(&[Cond::EndsWith("o"), Cond::Not(&Cond::InClass(1))]), then: Op::Append("es") },
            Rule { when: Cond::Always, then: Op::Append("s") },
        ],
    ],
};

pub const NOUN_PLURAL: usize = 0;

pub const MORPH_EXAMPLES: &[(usize, &str, &str)] = &[
    (0, "hero", "heroes"),
    (0, "cat", "cats"),
];
"#;
    assert_eq!(made, want);
}

#[test]
fn morph_a_class_of_the_file_is_numbered_by_its_place_and_the_lexicon_classes_follow() {
    let rules = format!(
        r#"Morphology(
    letters: {LETTERS},
    classes: [(name: "a", words: ["x"]), (name: "b", words: ["y"])],
    paradigms: [
        (name: "verb.past", rules: [
            (when: Any([InClass("b"), EndsWithClass("a"), InClass("@plural_forms"), InClass("@mass")]), then: Nothing, example: ("y", "")),
        ]),
        (name: "adj.comparative", rules: [
            (when: Syllables(2), then: Replace(1, "ier"), example: ("happy", "happier")),
            (when: Cvc, then: Double("er"), example: ("big", "bigger")),
            (when: ConsonantBefore("y"), then: Keep, example: ("sky", "sky")),
            (when: EndsWithAny(["s", "x"]), then: Append("\"es"), example: ("box", "box\"es")),
        ]),
    ],
)"#
    );
    let made = text(&package(&rules, LEXICON)).expect("no problem");
    assert!(
        made.contains(
            r#"Rule { when: Cond::Any(&[Cond::InClass(1), Cond::EndsWithClass(0), Cond::InClass(3), Cond::InClass(2)]), then: Op::Nothing },"#
        ),
        "{made}"
    );
    for line in [
        r#"Rule { when: Cond::Syllables(2), then: Op::Replace(1, "ier") },"#,
        r#"Rule { when: Cond::Cvc, then: Op::Double("er") },"#,
        r#"Rule { when: Cond::ConsonantBefore("y"), then: Op::Keep },"#,
        r#"Rule { when: Cond::EndsWithAny(&["s", "x"]), then: Op::Append("\"es") },"#,
        "pub const VERB_PAST: usize = 0;",
        "pub const ADJ_COMPARATIVE: usize = 1;",
        r#"    (1, "box", "box\"es"),"#,
    ] {
        assert!(made.contains(line), "missing {line}\n{made}");
    }
}

#[test]
fn morph_a_rule_that_names_no_class_is_a_problem_with_its_line() {
    let rules = format!(
        "Morphology(\n    letters: {LETTERS},\n    paradigms: [\n        (name: \"verb.past\", rules: [\n            (when: InClass(\"nowhere\"), then: Keep, example: (\"a\", \"a\")),\n        ]),\n    ],\n)"
    );
    let found = text(&package(&rules, "(words: [])")).expect_err("a problem");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].to_string(), "rules.ron:5: verb.past rule 1: no class nowhere");
}

#[test]
fn morph_a_letter_pair_must_be_two_letters() {
    let letters = r#"(vowels: "a", not_after: [("uu", "q")])"#;
    let rules = format!("Morphology(\n    letters: {letters},\n    paradigms: [],\n)");
    let found = text(&package(&rules, "(words: [])")).expect_err("a problem");
    assert!(found[0].message.contains("not two ASCII lower case letters"), "{}", found[0]);
}

#[test]
fn morph_the_real_english_rules_make_one_row_for_each_rule() {
    let p = package(REAL, "(words: [])");
    let made = text(&p).expect("no problem");
    let rules = p.morphology.as_ref().map(|(_, m)| m.paradigms.iter().map(|d| d.rules.len()).sum::<usize>()).unwrap_or(0);
    assert_eq!(made.matches("            Rule { when:").count(), rules);
    assert_eq!(made.matches("\n    (").count(), rules);
    assert!(made.contains("pub const ADJ_SUPERLATIVE: usize = 6;"));
    assert!(made.contains("Cond::Not(&Cond::EndsWith(\"parallel\"))"));
}
