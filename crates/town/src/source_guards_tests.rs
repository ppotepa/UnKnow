//! Completeness checks for the tests that read source text, so that a later split of a file cannot silently
//! empty them (refactor batch, card A01): `pin_heard` reads the development corpus out of
//! `lingua/src/english/b2c1.rs`, `admit` searches `organic.rs` for the listener's struct, and `speech/tests/mod.rs`
//! pulls `h3_tests.rs` into its test module with `include!`, which resolves relative to the including file.
//! These tests only read files of the checkout, at test time; the simulation reads none.

use std::path::{Path, PathBuf};

/// The `.rs` files below `dir`, in sorted order.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).expect("source folder is readable").map(|e| e.expect("entry").path()).collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|e| e == "rs") {
            out.push(p);
        }
    }
}

fn files_of(rel: &str) -> Vec<(PathBuf, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let mut paths = Vec::new();
    rust_files(&root, &mut paths);
    assert!(!paths.is_empty(), "no source files under {rel}: the guard would check nothing");
    paths.into_iter().map(|p| { let s = std::fs::read_to_string(&p).expect("source is readable"); (p, s) }).collect()
}

/// Corpus entries in `l("` lines, as `pin_heard` counts them.
const CORPUS_LINES: usize = 347;

#[test]
fn every_corpus_line_of_the_development_corpus_is_in_the_one_file_pin_heard_reads() {
    let mut per_file = Vec::new();
    for (path, text) in files_of("../lingua/src/english") {
        let n = text.lines().filter(|l| l.starts_with("    l(\"")).count();
        if n > 0 {
            per_file.push((path.file_name().unwrap().to_string_lossy().into_owned(), n));
        }
    }
    assert_eq!(
        per_file,
        [("b2c1.rs".to_string(), CORPUS_LINES)],
        "the corpus entries must stay in b2c1.rs (the file `pin_heard::CORPUS_SOURCE` includes); if the file is split, \
         point CORPUS_SOURCE at every part and keep the 347 entries in their order"
    );
}

#[test]
fn the_listeners_struct_is_defined_once_and_in_the_file_admit_searches() {
    let mut found = Vec::new();
    for (path, text) in files_of("src") {
        if text.lines().any(|l| l.starts_with("pub struct HeardSpeech")) {
            found.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    assert_eq!(found, ["organic.rs"], "`admit` reads the struct out of organic.rs; move that test with the struct");
}

/// The tests in `h3_tests.rs` (every `#[test]` line); the file is plain text pulled into `speech::tests`.
const H3_TESTS: usize = 13;

#[test]
fn h3_tests_is_included_exactly_once_and_still_holds_its_tests() {
    let files = files_of("src");
    let mut includes = Vec::new();
    for (path, text) in &files {
        for l in text.lines() {
            let t = l.trim_start();
            if t.starts_with("include!(") && t.contains("h3_tests.rs") {
                includes.push(path.file_name().unwrap().to_string_lossy().into_owned());
            }
        }
    }
    assert_eq!(includes, ["mod.rs"], "h3_tests.rs must be included by exactly one file, speech/tests/mod.rs; a moved or split speech test module must keep the include (the path is relative to the including file)");
    let (_, h3) = files.iter().find(|(p, _)| p.ends_with("h3_tests.rs")).expect("h3_tests.rs exists");
    assert_eq!(h3.lines().filter(|l| l.trim_end() == "#[test]").count(), H3_TESTS);
}
