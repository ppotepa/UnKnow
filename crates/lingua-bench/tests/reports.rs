//! The bench's two tests: the reports are stable, and the committed reports match the code.

use lingua_bench::{check, reports, write_reports};
use std::fs;
use std::path::{Path, PathBuf};

fn docs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs")
}

/// A fresh folder under the target directory, named for this test and process.
fn scratch(tag: &str) -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"));
    let dir = target.join("lingua-bench-tests").join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn reports_are_stable() {
    let (a, b) = (scratch("stable-a"), scratch("stable-b"));
    let first = reports(&docs()).expect("the corpus is readable");
    let second = reports(&docs()).expect("the corpus is readable");
    write_reports(&a, &first).expect("writable");
    write_reports(&b, &second).expect("writable");
    assert_eq!(first.len(), 5);
    for r in &first {
        assert!(r.text.lines().last().is_some_and(|l| !l.is_empty()), "{} has no summary", r.file);
        let x = fs::read(a.join(r.file)).expect("written");
        let y = fs::read(b.join(r.file)).expect("written");
        assert_eq!(x, y, "{} differs between two runs", r.file);
    }
    let _ = fs::remove_dir_all(&a);
    let _ = fs::remove_dir_all(&b);
}

#[test]
fn the_committed_reports_match() {
    let built = reports(&docs()).expect("the corpus is readable");
    let diffs = check(&docs().join("bench"), &built).expect("the committed reports are readable");
    let shown: Vec<String> = diffs.iter().take(20).map(ToString::to_string).collect();
    assert!(
        diffs.is_empty(),
        "{} line(s) differ from docs/bench; re-write them with `cargo run --release -p lingua-bench`:\n{}",
        diffs.len(),
        shown.join("\n")
    );
}

#[test]
fn the_lexicon_forms_are_counted_over_every_listed_form() {
    use lingua_bench::{lexicon_forms, lexicon_forms_report};
    let count = lexicon_forms();
    // 189 verbs (past and participle), 46 nouns (plural; since B06 "speech" lists none: the rules give "speeches"), 8
    // adjectives (comparative and superlative).
    assert_eq!(count.listed, 189 * 2 + 46 + 8 * 2, "the listed irregular forms");
    assert_eq!(count.listed_ok, count.listed, "the writer reads the tables: {:?}", count.failures);
    assert!(count.pairs > 0 && count.forms >= count.pairs, "{count:?}");
    assert!(count.read_ok <= count.forms);
    let text = lexicon_forms_report(&count);
    let summary = text.lines().last().expect("a summary");
    assert!(summary.starts_with("written as listed"), "{summary}");
    assert!(summary.contains(&format!("{} of {}", count.read_ok, count.forms)), "{summary}");
}

#[test]
fn the_unknown_percentage_is_computed_from_the_counts() {
    use lingua::english::LanguageContext;
    use lingua_bench::{count_unknown, per_mille, unknown_report};
    assert_eq!(per_mille(1, 3), 333);
    assert_eq!(per_mille(0, 0), 0);
    assert_eq!(per_mille(2, 100), 20);
    let lines: Vec<(String, String)> = [
        "Good morning!",
        "Zorblax frobnicates the quux.",
        "I have 3 coins, and it isn't far.",
        "My name is Anna.",
    ]
    .iter()
    .enumerate()
    .map(|(i, t)| (format!("D{:03}", i + 1), t.to_string()))
    .collect();
    let count = count_unknown(&lines, &LanguageContext::everything());
    assert_eq!(count.unknown, 3, "zorblax, frobnicates and quux are unknown: {:?}", count.words);
    assert_eq!(count.class_only, 0);
    assert_eq!(count.tokens, 18, "Good morning; Zorblax frobnicates the quux; I have 3 coins and it isn't far; My name is Anna (Anna is a name, known)");
    let text = unknown_report(&count, lines.len());
    let expected = count.unknown * 1000 / count.tokens;
    assert_eq!(count.per_mille(), expected);
    let summary = text.lines().last().expect("a summary");
    assert!(summary.contains(&format!("{expected} per mille")), "{summary}");
    assert!(summary.contains("under 2 percent: no"), "{summary}");
}
