//! Tests of `audit words` on a small package of its own: a lexicon, a core table, a general part, and no grammar.

use std::fs;
use std::path::PathBuf;

use super::*;
use crate::package::fixture::check_object;

const MANIFEST: &str = r##"Manifest(
    language: "xx",
    legend: "legend.tsv",
    lexicon: ["lexicon/words-1.ron"],
    overlay: "lexicon/overlay.ron",
    valency: [],
    function: "function/classes.ron",
    grammars: [],
    families: "semantics/families.ron",
    sections: [],
    general: ["lexicon/general-1.ron"],
    core: ["lexicon/core.ron"],
)
"##;

/// `ale` is a drink in the lexicon and in the general words: two concepts. `give` is in all three places, with forms in
/// the lexicon and the core table and none in the general words. `apple` and `child` agree in two places. `lamp` is in
/// one place.
const LEXICON: &str = r##"Lexicon(words: [
    (lemma: "apple", cat: Noun, concept: "Apple", level: A1),
    (lemma: "ale", cat: Noun, concept: "Beer", level: A2),
    (lemma: "give", cat: Verb, concept: "Give", past: "gave", part: "given", level: A1),
    (lemma: "lamp", cat: Noun, concept: "Lamp", level: A1),
    (lemma: "child", cat: Noun, concept: "Child", plural: "children", level: A1),
])
"##;

const OVERLAY: &str = r##"Overlay(verbs: [])
"##;

const FUNCTION: &str = r##"FunctionWords(rows: [])
"##;

const FAMILIES: &str = r##"Families(items: [])
"##;

const GENERAL: &str = r##"General(classes: [
    (name: "drinks", cat: Noun, concept: "Drink", plain: ["ale"]),
    (name: "verbs of giving", cat: Verb, concept: "Give", plain: ["give"]),
])
"##;

const CORE: &str = r##"Core(rows: [
    (concept: "Apple", forms: ["apple"]),
    (concept: "Give", verb: true, forms: ["give", "gives", "gave", "given", "giving"]),
    (concept: "Child", forms: ["child", "children"]),
])
"##;

const FILES: &[(&str, &str)] = &[
    ("manifest.ron", MANIFEST),
    ("lexicon/words-1.ron", LEXICON),
    ("lexicon/overlay.ron", OVERLAY),
    ("lexicon/general-1.ron", GENERAL),
    ("lexicon/core.ron", CORE),
    ("function/classes.ron", FUNCTION),
    ("semantics/families.ron", FAMILIES),
];

/// Writes the fixture as `languages/xx` under a folder of its own (named by `tag`) in the temp folder.
fn write(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lingua-cli-audit-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("languages").join("xx");
    for (rel, text) in FILES {
        let path = dir.join(rel);
        fs::create_dir_all(path.parent().expect("a file has a folder")).expect("the fixture folder can be made");
        fs::write(&path, text).expect("the fixture can be written");
    }
    dir
}

fn argv(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

/// Runs `audit` with the options after it, on the fixture.
fn ask(tag: &str, options: &[&str]) -> String {
    let package = lingua_compiler::load(&write(tag)).expect("the fixture loads");
    let request = parse(&argv(options)).expect("the options parse");
    answer(&package, &request).expect("the audit answers")
}

#[test]
fn a_key_in_one_place_is_one() {
    let text = ask("one", &["words"]);
    assert!(text.lines().any(|line| line == "lamp\tnoun\tL\tL=Lamp\tone"), "{text}");
}

#[test]
fn places_that_agree_are_same_and_different_concepts_are_concept() {
    let text = ask("agree", &["words"]);
    assert!(text.lines().any(|line| line == "apple\tnoun\tLC\tL=Apple C=Apple\tsame"), "{text}");
    assert!(text.lines().any(|line| line == "child\tnoun\tLC\tL=Child C=Child\tsame"), "{text}");
    assert!(text.lines().any(|line| line == "ale\tnoun\tLG\tL=Beer G=Drink\tconcept"), "{text}");
}

#[test]
fn a_place_without_forms_beside_places_with_them_is_forms_missing() {
    let text = ask("forms", &["words"]);
    assert!(text.lines().any(|line| line == "give\tverb\tLCG\tL=Give C=Give G=Give\tforms-missing"), "{text}");
}

#[test]
fn the_keys_come_in_key_order_before_the_counts() {
    let text = ask("order", &["words"]);
    let keys: Vec<&str> = text.lines().filter(|line| !line.starts_with("count\t")).map(|line| &line[..line.find('\t').unwrap_or(line.len())]).collect();
    assert_eq!(keys, ["ale", "apple", "child", "give", "lamp"]);
}

#[test]
fn the_summary_counts_the_places_pairs_and_verdicts() {
    let text = ask("counts", &["words"]);
    let counts: Vec<&str> = text.lines().filter(|line| line.starts_with("count\t")).collect();
    let expected = [
        "count\tkeys\t5",
        "count\tplace-L\t5",
        "count\tplace-C\t3",
        "count\tplace-G\t2",
        "count\tverdict-one\t1",
        "count\tverdict-same\t2",
        "count\tverdict-concept\t1",
        "count\tverdict-forms\t0",
        "count\tverdict-forms-missing\t1",
        "count\tverdict-concept+forms\t0",
        "count\tverdict-concept+forms-missing\t0",
        "count\tpair-L-C\t3",
        "count\tpair-L-G\t2",
        "count\tpair-C-G\t1",
    ];
    assert_eq!(counts, expected);
}

#[test]
fn only_keeps_the_lines_of_one_verdict_and_the_whole_summary() {
    let text = ask("only", &["words", "--only", "same"]);
    let keys: Vec<&str> = text.lines().filter(|line| !line.starts_with("count\t")).map(|line| &line[..line.find('\t').unwrap_or(line.len())]).collect();
    assert_eq!(keys, ["apple", "child"]);
    assert!(text.contains("count\tkeys\t5\n"), "{text}");
}

#[test]
fn json_is_one_object_with_the_same_lines_and_counts() {
    let text = ask("json", &["words", "--json", "--only", "concept"]);
    check_object(&text, &["lines", "counts", "keys", "pair-L-C"]);
    assert!(text.contains("\"spelling\":\"ale\",\"category\":\"noun\",\"places\":\"LG\""), "{text}");
    assert!(!text.contains("\"spelling\":\"lamp\""), "{text}");
}

#[test]
fn the_options_are_read_and_a_bad_one_is_an_error() {
    assert_eq!(parse(&argv(&["words"])), Ok(Request::default()));
    assert_eq!(
        parse(&argv(&["words", "--only", "same", "--json"])),
        Ok(Request { only: Some("same".to_string()), json: true })
    );
    assert!(parse(&argv(&["words", "--only", "nonsense"])).is_err());
    assert!(parse(&argv(&["words", "--only"])).is_err());
    assert!(parse(&argv(&["lists"])).is_err());
    assert!(parse(&argv(&[])).is_err());
}

#[test]
fn the_regular_forms_are_not_special() {
    assert!(is_regular("city", "noun", "cities", None));
    assert!(is_regular("stop", "verb", "stopped", None));
    assert!(is_regular("stop", "verb", "stopping", None));
    assert!(is_regular("big", "adjective", "bigger", None));
    assert!(is_regular("give", "verb", "gives", None));
    assert!(is_regular("look up", "verb", "looked up", None));
    assert!(!is_regular("give", "verb", "gave", None));
    assert!(!is_regular("child", "noun", "children", None));
    assert!(!is_regular("good", "adjective", "better", None));
}

#[test]
fn a_noun_form_equal_to_its_base_is_not_special() {
    let forms = argv(&["sheep"]);
    assert!(special_forms("sheep", "noun", &forms, None).is_empty());
    let forms = argv(&["children"]);
    assert_eq!(special_forms("child", "noun", &forms, None), BTreeSet::from(["children".to_string()]));
}
