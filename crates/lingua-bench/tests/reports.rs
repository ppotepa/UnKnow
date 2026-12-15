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
    assert_eq!(first.len(), 3);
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
