//! Tests of the emitted texts, on values read from RON with `crate::parse`.

use super::{lines, texts};
use crate::schema::{Families, FunctionWords, GrammarFile, Sections};
use crate::{parse, Grammar, Package};
use serde::de::DeserializeOwned;
use std::path::PathBuf;

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

fn grammar(emit: &str, recipes: Option<&str>, files: &[&str]) -> Grammar {
    let files = files.iter().enumerate().map(|(i, text)| (format!("{emit}-{i}.ron"), read::<GrammarFile>("g.ron", text))).collect();
    Grammar { emit: emit.to_string(), recipes: recipes.map(str::to_string), files }
}

fn package(grammars: Vec<Grammar>, sections: Vec<(String, String, Sections)>) -> Package {
    Package {
        root: PathBuf::new(),
        manifest: read(
            "manifest.ron",
            r#"Manifest(language: "en", legend: "l.tsv", lexicon: [], overlay: "o.ron", valency: [], function: "f.ron", grammars: [], families: "fa.ron", sections: [])"#,
        ),
        lexicon: Vec::new(),
        overlay: ("o.ron".to_string(), read("o.ron", "Overlay(verbs: [])")),
        valency: Vec::new(),
        function: ("f.ron".to_string(), read("f.ron", "FunctionWords(rows: [])")),
        grammars,
        parts: Vec::new(),
        families: ("fa.ron".to_string(), read("fa.ron", "Families(items: [])")),
        sections,
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        variation: None,
        acts: None,
        ui: None,
        texts: std::collections::BTreeMap::new(),
    }
}

fn text_of<'a>(all: &'a [(String, String)], name: &str) -> &'a str {
    all.iter().find(|(n, _)| n == name).map(|(_, t)| t.as_str()).unwrap_or_else(|| panic!("no text {name}"))
}

const FIRST: &str = r#"GrammarFile(
    header: (classes: ["N", "V"], features: ["base", "past"], open: ["N"]),
    items: [
        Rule(name: "Np", alts: ["N:h", "DET N:h"]),
        Template(name: "stmt", params: ["AUX", "VF"], seq: "Np:S AUX V(VF):L END", means: "clause tell", level: A2),
    ],
)"#;

const SECOND: &str = r#"GrammarFile(items: [
    Construction(name: "c-one", template: (name: "stmt", args: ["COP", "base"]), penalty: 3, examples: ["I am.", "You are."]),
    Construction(name: "c-two", seq: "N V", means: "none", level: B1, examples: ["Go."]),
])"#;

#[test]
fn two_files_give_one_header_and_every_item_in_order() {
    let g = grammar("g.txt", None, &[FIRST, SECOND]);
    let want = "\
classes  N V
features base past
open     N
rule Np := N:h | DET N:h
template stmt<AUX, VF>
  seq     Np:S AUX V(VF):L END
  means   clause tell
  level   A2
construction c-one = stmt<COP, base>
  penalty 3
  example I am.
  example You are.
construction c-two
  seq     N V
  means   none
  level   B1
  example Go.
";
    assert_eq!(super::grammar::text(&g), want);
}

#[test]
fn a_header_without_open_writes_no_open_line() {
    let g = grammar("g.txt", None, &[r#"GrammarFile(header: (classes: ["N"], features: ["base"]), items: [])"#]);
    assert_eq!(super::grammar::text(&g), "classes  N\nfeatures base\n");
}

const RECIPE: &str = r#"GrammarFile(
    header: (classes: ["WH"], features: ["base"]),
    items: [
        Construction(
            name: "ask",
            seq: "WH:w Np:a END",
            means: "clause ask",
            meaning: (
                head: "AskWh Cost t=now a=state",
                ignore: ["Cost", "buyer"],
                bind: [
                    (role: "theme", from: "a", read: "Ref"),
                    (role: "place", from: "w", read: "Ref(Place)", opt: true),
                ],
                fixed: [(role: "amount", value: "asked")],
                require: [(at: "w", words: ["where", "when"])],
                direction: Lossy("tense"),
            ),
            level: A1,
        ),
    ],
)"#;

#[test]
fn a_recipe_is_written_inside_the_block_when_the_grammar_names_no_recipe_text() {
    let g = grammar("g.txt", None, &[RECIPE]);
    let want = "\
classes  WH
features base
construction ask
  seq     WH:w Np:a END
  means   clause ask
  meaning AskWh Cost t=now a=state
  ignore  Cost buyer
  bind    theme <- a : Ref
  bind    place <- w : Ref(Place) opt
  fixed   amount = asked
  require w = \"where\"|\"when\"
  direction lossy tense
  level   A1
";
    assert_eq!(super::grammar::text(&g), want);
}

#[test]
fn a_recipe_is_a_block_of_the_recipe_text_when_the_grammar_names_one() {
    let p = package(vec![grammar("g.txt", Some("meaning.txt"), &[RECIPE])], Vec::new());
    let all = texts(&p).expect("sound package");
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["g.txt", "meaning.txt", "classes.tsv", "families.txt"]);
    let want_grammar = "\
classes  WH
features base
construction ask
  seq     WH:w Np:a END
  means   clause ask
  level   A1
";
    assert_eq!(text_of(&all, "g.txt"), want_grammar);
    let want_recipe = "\
recipe ask
  meaning AskWh Cost t=now a=state
  ignore  Cost buyer
  bind    theme <- a : Ref
  bind    place <- w : Ref(Place) opt
  fixed   amount = asked
  require w = \"where\"|\"when\"
  direction lossy tense
";
    assert_eq!(text_of(&all, "meaning.txt"), want_recipe);
}

#[test]
fn a_recipe_with_no_head_is_an_error_beside_a_recipe_text_and_a_direction_inside_a_block() {
    let headless = r#"GrammarFile(header: (classes: ["N"], features: ["base"]), items: [
        Construction(name: "quiet", seq: "N END", meaning: (direction: Input)),
    ])"#;
    let named = package(vec![grammar("g.txt", Some("meaning.txt"), &[headless])], Vec::new());
    let diags = texts(&named).expect_err("a headless recipe cannot be a block");
    assert_eq!(diags.len(), 1);
    assert!(diags[0].message.contains("quiet"), "{}", diags[0].message);

    let inline = grammar("g.txt", None, &[headless]);
    assert_eq!(super::grammar::text(&inline), "classes  N\nfeatures base\nconstruction quiet\n  seq     N END\n  direction input\n");
}

#[test]
fn two_grammars_naming_one_recipe_text_give_one_text_in_manifest_order() {
    let first = r#"GrammarFile(header: (classes: ["N"], features: ["base"]), items: [
        Construction(name: "x", seq: "N END", means: "none", meaning: (head: "Assert Go t=now a=ong", direction: Both)),
        Construction(name: "y", seq: "N N END", means: "none"),
    ])"#;
    let second = r#"GrammarFile(header: (classes: ["N"], features: ["base"]), items: [
        Construction(name: "z", seq: "N V END", means: "none", meaning: (head: "AskIf Go t=@x a=ong", require: [(at: "a", words: ["go"], opt: true)], direction: Output)),
    ])"#;
    let sections = vec![(
        "peel.txt".to_string(),
        "peel.ron".to_string(),
        read::<Sections>("peel.ron", r#"Sections(sections: [(name: "open", lines: ["a"])])"#),
    )];
    let p = package(
        vec![grammar("a.txt", Some("r.txt"), &[first]), grammar("b.txt", Some("r.txt"), &[second])],
        sections,
    );
    let all = texts(&p).expect("sound package");
    let names: Vec<&str> = all.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["a.txt", "b.txt", "r.txt", "classes.tsv", "families.txt", "peel.txt"]);
    let want = "\
recipe x
  meaning Assert Go t=now a=ong
  direction both
recipe z
  meaning AskIf Go t=@x a=ong
  require a = \"go\" opt
  direction output
";
    assert_eq!(text_of(&all, "r.txt"), want);
}

#[test]
fn classes_rows_with_and_without_features_and_gives() {
    let rows: FunctionWords = read(
        "f.ron",
        r#"FunctionWords(rows: [
            (word: "where", class: "WH", features: ["place"]),
            (word: "is", class: "COP", features: ["pres", "3s"], gives: "be"),
            (word: "yes", class: "YES"),
        ])"#,
    );
    assert_eq!(lines::classes(&rows), "where\tWH\tplace\t\nis\tCOP\tpres 3s\tbe\nyes\tYES\t\t\n");
}

#[test]
fn each_family_record_has_its_form() {
    let f: Families = read(
        "fa.ron",
        r#"Families(items: [
            Projection(name: "immediate_transaction", events: ["Buy", "Sell"], requires: [("polarity", "positive"), ("tense", "present")]),
            Family(name: "Exchange", roles: [(name: "buyer", kind: "person"), (name: "site", kind: "place", loose: true)]),
            View(name: "Buy", family: "Exchange", event: "Buy", map: [("agent", "buyer"), ("place", "site")]),
            Converse("Buy", "Sell"),
            Sense(lemma: "buy", view: "Buy"),
            Sense(lemma: "purchase", view: "Buy", register: Formal),
            Attach(view: "Buy", prep: "from", kind: "person", role: "seller"),
        ])"#,
    );
    let want = "\
projection immediate_transaction events Buy Sell requires polarity=positive tense=present
family Exchange buyer:person site:place:loose
view Buy family Exchange event Buy agent=buyer place=site
converse Buy Sell
sense buy view Buy
sense purchase view Buy register formal
attach Buy from person seller
";
    assert_eq!(lines::families(&f), want);
}

#[test]
fn a_sections_table_keeps_the_preamble_the_sections_and_the_empty_line() {
    let s: Sections = read(
        "s.ron",
        r##"Sections(
            preamble: ["# a note", "first"],
            sections: [(name: "open", lines: ["a b", "", "c"]), (name: "intent job always", lines: ["x"])],
        )"##,
    );
    assert_eq!(lines::sections(&s), "# a note\nfirst\n[open]\na b\n\nc\n[intent job always]\nx\n");
}
