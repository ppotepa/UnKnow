//! Tests of the three tables of words, on small RON texts and on the real package.

use super::{classes, core, lists};
use crate::schema::{General, Lexicon, Lists, Morphology};
use crate::{parse, Legend, Package};
use serde::de::DeserializeOwned;
use std::{collections::BTreeMap, path::PathBuf};

fn read<T: DeserializeOwned>(file: &str, text: &str) -> T {
    parse(file, text).unwrap_or_else(|d| panic!("{d}"))
}

fn package() -> Package {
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
        grammars: Vec::new(),
        parts: Vec::new(),
        families: ("fa.ron".to_string(), read("fa.ron", "Families(items: [])")),
        sections: Vec::new(),
        morphology: None,
        general: Vec::new(),
        lists: Vec::new(),
        catalogue: Vec::new(),
        variation: None,
        acts: None,
        ui: None,
        texts: BTreeMap::new(),
    }
}

fn legend() -> Legend {
    Legend::from_text("l.tsv", "concept\tclass\tsignature\tjoins\nGo\tevent\t\t\nAvoid\tevent\t\t\nThing\tentity\t\t\n").unwrap()
}

const GENERAL: &str = r#"General(classes: [
    (name: "motion verb", cat: Verb, concept: "Go", reading: "Go", plain: ["stroll", "trot"]),
    (
        name: "avoid verb", cat: Verb, concept: "Avoid", reading: "Go",
        plain: [],
        own: [(word: "forgo", concept: "Avoid", forms: ["forwent", "forgone"]), (word: "shun")],
    ),
    (name: "size adjective", cat: Adj, concept: "Thing", own: [(word: "big", forms: ["bigger", "biggest"])]),
])"#;

#[test]
fn classes_are_written_one_a_line() {
    let mut p = package();
    p.general.push(("g.ron".to_string(), read::<General>("g.ron", GENERAL)));
    let text = classes(&p, &legend()).unwrap();
    let expected = "pub const CLASSES: &[Class] = &[\n\
\x20\x20\x20\x20Class { name: \"motion verb\", cat: Cat::Verb, concept: \"Go\", reading: Some(EConcept::Go), plain: &[\"stroll\", \"trot\"], own: &[] },\n\
\x20\x20\x20\x20Class { name: \"avoid verb\", cat: Cat::Verb, concept: \"Avoid\", reading: Some(EConcept::Go), plain: &[], own: &[(\"forgo\", \"Avoid\", &[\"forwent\", \"forgone\"]), (\"shun\", \"\", &[])] },\n\
\x20\x20\x20\x20Class { name: \"size adjective\", cat: Cat::Adj, concept: \"Thing\", reading: None, plain: &[], own: &[(\"big\", \"\", &[\"bigger\", \"biggest\"])] },\n\
];\n";
    assert_eq!(text, expected);
}

#[test]
fn a_concept_the_legend_lacks_is_a_problem() {
    let mut p = package();
    p.general.push(("g.ron".to_string(), read::<General>("g.ron", GENERAL)));
    let short = Legend::from_text("l.tsv", "concept\tclass\tsignature\tjoins\nGo\tevent\t\t\nThing\tentity\t\t\n").unwrap();
    let found = classes(&p, &short).unwrap_err();
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|d| d.message == "unknown concept Avoid"));
}

/// One rule for each paradigm: `s` for a third person or a plural, "ed", "ing"; no comparatives.
const RULES: &str = r#"Morphology(
    letters: (vowels: "aeiouy"),
    paradigms: [
        (name: "verb.third", rules: [(when: Always, then: Append("s"), example: ("x", "xs"))]),
        (name: "verb.past", rules: [(when: Always, then: Append("ed"), example: ("x", "xed"))]),
        (name: "verb.part", rules: [(when: Always, then: Append("ed"), example: ("x", "xed"))]),
        (name: "verb.ing", rules: [(when: Always, then: Append("ing"), example: ("x", "xing"))]),
        (name: "noun.plural", rules: [(when: Always, then: Append("s"), example: ("x", "xs"))]),
        (name: "adj.comparative", rules: [(when: Always, then: Nothing, example: ("x", ""))]),
        (name: "adj.superlative", rules: [(when: Always, then: Nothing, example: ("x", ""))]),
    ],
)"#;

fn with_words(text: &str) -> Package {
    let mut p = package();
    p.morphology = Some(("rules.ron".to_string(), read::<Morphology>("rules.ron", RULES)));
    p.lexicon = vec![("w.ron".to_string(), read::<Lexicon>("w.ron", text))];
    p
}

#[test]
fn game_rows_are_full_lex_rows_in_the_order_of_their_order() {
    let p = with_words(
        r#"Lexicon(words: [
    (lemma: "want", cat: Verb, game: (concept: "Want", order: 30, gen: "Be"), level: A1),
    (lemma: "cat", cat: Noun, level: A1),
    (lemma: "person", cat: Noun, plural: "people", game: (concept: "Person", order: 10, alt_pl: ["persons"], person: true), level: A1),
    (lemma: "bread", cat: Noun, mass: true, game: (concept: "Bread", order: 20, alt: ["loaf"], gen: "Food"), level: A1),
    (lemma: "be", cat: Verb, third: "is", past: "was", part: "been", ing: "being", variants: [(Base, "am")], game: (concept: "Be", order: 40, forms: ["be", "is", "was", "been", "being"]), level: A1),
    (lemma: "iron", cat: Noun, mass: true, game: (concept: "Iron", order: 50), level: A1),
])"#,
    );
    let expected = "pub const LEX: &[Lex] = &[\n\
\x20\x20\x20\x20Lex { c: Person, verb: false, w: [\"person\", \"people\", \"\", \"\", \"\"], alt: &[], alt_pl: &[\"persons\"], gen: None, mass: false, person: true },\n\
\x20\x20\x20\x20Lex { c: Bread, verb: false, w: [\"bread\", \"bread\", \"\", \"\", \"\"], alt: &[\"loaf\"], alt_pl: &[], gen: Some(Food), mass: true, person: false },\n\
\x20\x20\x20\x20Lex { c: Want, verb: true, w: [\"want\", \"wants\", \"wanted\", \"wanted\", \"wanting\"], alt: &[], alt_pl: &[], gen: Some(Be), mass: false, person: false },\n\
\x20\x20\x20\x20Lex { c: Be, verb: true, w: [\"be\", \"is\", \"was\", \"been\", \"being\"], alt: &[], alt_pl: &[], gen: None, mass: false, person: false },\n\
\x20\x20\x20\x20Lex { c: Iron, verb: false, w: [\"iron\", \"iron\", \"\", \"\", \"\"], alt: &[], alt_pl: &[], gen: None, mass: true, person: false },\n\
];\n";
    assert_eq!(core(&p).unwrap(), expected);
}

#[test]
fn game_rows_need_the_rules_of_forms() {
    let mut p = with_words(r#"Lexicon(words: [(lemma: "cat", cat: Noun, game: (concept: "Cat", order: 10), level: A1)])"#);
    p.morphology = None;
    assert!(core(&p).is_err());
}

#[test]
fn lists_are_two_macros() {
    let mut p = package();
    let text = r#"Lists(
    words: [(name: "ONES", words: ["zero", "one"]), (name: "UNITS", words: ["notice board"])],
    pairs: [(name: "QUALITY_WORDS", rows: [("hot", "Hot"), ("closed", "Shut")])],
)"#;
    p.lists = vec![("l.ron".to_string(), read::<Lists>("l.ron", text))];
    let expected = "macro_rules! word_list {\n\
\x20\x20\x20\x20(ONES) => {\n        [\"zero\", \"one\"]\n    };\n\
\x20\x20\x20\x20(UNITS) => {\n        [\"notice board\"]\n    };\n\
}\n\n\
macro_rules! pair_list {\n\
\x20\x20\x20\x20(QUALITY_WORDS, $t:ident) => {\n        [(\"hot\", $t::Hot), (\"closed\", $t::Shut)]\n    };\n\
}\n";
    assert_eq!(lists(&p).unwrap(), expected);
}

/// The data of `languages/en` parses as the types and gives the counts the Rust tables had.
#[test]
fn the_real_data_parses() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../languages/en");
    let read_file = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    let mut classes = 0;
    for part in 1..=4 {
        let rel = format!("lexicon/general-{part}.ron");
        classes += read::<General>(&rel, &read_file(&rel)).classes.len();
    }
    assert_eq!(classes, 143);
    let mut game = 0;
    for part in 1..=2 {
        let rel = format!("lexicon/words-{part}.ron");
        game += read::<Lexicon>(&rel, &read_file(&rel)).words.iter().filter(|word| word.game.is_some()).count();
    }
    // 266, `herb` (the playtest's word, 2026-12-21), eleven nouns a player speaks of (2026-12-23), `lair`, `end` and `born`, then `breakage`, `sister`,
    // `mother` and `father` (2026-12-24)
    assert_eq!(game, 288);
    let (mut words, mut pairs) = (0, 0);
    for part in 1..=3 {
        let rel = format!("function/lists-{part}.ron");
        let lists = read::<Lists>(&rel, &read_file(&rel));
        words += lists.words.len();
        pairs += lists.pairs.len();
    }
    // 88 (the stock places became a part of the rows), `WORLDREAD_RELATIVE` (the relative words) and the seven `EDGE_*` lists of the prepositions and adverbs of
    // place and time (the talk wave, 2026-12-22)
    assert_eq!(words, 96);
    assert_eq!(pairs, 2);
}
