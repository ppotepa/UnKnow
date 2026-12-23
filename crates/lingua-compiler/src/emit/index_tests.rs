//! Tests of `form_index.rs` for a small package: the forms, their places, the order and the limits.

use super::text;
use crate::schema::{Families, FunctionWords, Lexicon, Manifest, Morphology, Overlay};
use crate::{parse, Package};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn read<T: serde::de::DeserializeOwned>(file: &str, text: &str) -> T {
    match parse(file, text) {
        Ok(value) => value,
        Err(diag) => panic!("{diag}"),
    }
}

/// Seven paradigms of one rule each: `s` for the verb third person and the noun plural, "ed", "ing", "er", "est".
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

fn package(words: &str) -> Package {
    let manifest: Manifest = read(
        "manifest.ron",
        r#"(language: "en", legend: "legend.tsv", lexicon: [], overlay: "overlay.ron", valency: [], function: "function.ron", grammars: [], families: "families.ron", sections: [])"#,
    );
    let morphology: Morphology = read("rules.ron", RULES);
    let lexicon: Lexicon = read("words-1.ron", &format!("(words: [{words}])"));
    Package {
        root: PathBuf::new(),
        manifest,
        lexicon: vec![("words-1.ron".to_string(), lexicon)],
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
        texts: BTreeMap::new(),
    }
}

const WORDS: &str = r#"
    (lemma: "be", cat: Verb, concept: "Exist", third: "is", past: "was", part: "been", ing: "being", variants: [(Base, "am")], level: A1),
    (lemma: "person", cat: Noun, concept: "Person", plural: "people", variants: [(Plural, "persons")], level: A1),
    (lemma: "bread", cat: Noun, mass: true, level: A1),
    (lemma: "good", cat: Adj, comparative: "better", superlative: "best", level: A1),
    (lemma: "tall", cat: Adj, level: A1),
    (lemma: "many", cat: Adj, comparative: "more", superlative: "most", forms_only: true, level: A1),
    (lemma: "well", cat: Adv, level: A1),
"#;

/// The lines of one table of the text, between its opening and its closing line.
fn rows<'a>(out: &'a str, name: &str) -> Vec<&'a str> {
    let start = out.find(&format!("pub static {name}:")).expect("the table");
    out[start..].lines().skip(1).take_while(|l| *l != "];").map(str::trim).collect()
}

#[test]
fn every_form_of_every_row_is_listed_in_order() {
    let out = text(&package(WORDS)).expect("the index");
    let forms = rows(&out, "FORM_INDEX");
    // Rows of ENTRIES: be 0, person 1, bread 2, good 3, tall 4, well 5 (`many` has no row).
    // The adjective "tall" has the plain form only: its rules give `Nothing`.
    let want = [
        r#"("am", 0, 5),"#,
        r#"("been", 0, 3),"#,
        r#"("being", 0, 4),"#,
        r#"("best", 3, 2),"#,
        r#"("better", 3, 1),"#,
        r#"("be", 0, 0),"#,
    ];
    for line in want {
        assert!(forms.contains(&line), "missing {line}");
    }
    // 5 + 1 for be; 3 for person; 2 for bread; 3 for good; 1 for tall; 1 for well.
    assert_eq!(forms.len(), 6 + 3 + 2 + 3 + 1 + 1);
    assert!(forms.contains(&r#"("bread", 2, 0),"#) && forms.contains(&r#"("bread", 2, 1),"#));
    assert!(forms.contains(&r#"("tall", 4, 0),"#) && !forms.iter().any(|l| l.starts_with("(\"taller\"")));
    // Sorted by spelling bytes ("be" before "been"), then row, then place.
    let keys: Vec<&&str> = forms.iter().collect();
    let sorted = {
        let mut k = keys.clone();
        k.sort_by_key(|l| {
            let inner = l.trim_start_matches('(').trim_end_matches("),");
            let mut parts = inner.rsplitn(3, ", ");
            let at: u16 = parts.next().unwrap().parse().unwrap();
            let row: u16 = parts.next().unwrap().parse().unwrap();
            (parts.next().unwrap().to_string(), row, at)
        });
        k
    };
    assert_eq!(keys, sorted);
}

#[test]
fn the_lemma_and_the_concept_tables_are_sorted() {
    let out = text(&package(WORDS)).expect("the index");
    assert_eq!(
        rows(&out, "BY_LEMMA"),
        [r#"("be", 0),"#, r#"("bread", 2),"#, r#"("good", 3),"#, r#"("person", 1),"#, r#"("tall", 4),"#, r#"("well", 5),"#]
    );
    assert_eq!(rows(&out, "BY_CONCEPT"), [r#"("Exist", 0),"#, r#"("Person", 1),"#]);
}

#[test]
fn a_package_without_rules_gives_no_text() {
    let mut p = package(WORDS);
    p.morphology = None;
    assert_eq!(text(&p).expect("empty"), "");
}
