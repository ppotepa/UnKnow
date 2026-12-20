//! Recorded values as text files, for tests only (a dev-dependency, never in a library's code).
//!
//! `golden::check("name", &text)` compares `text` with `golden/name.txt` at the workspace root.
//! `UPDATE_GOLDEN=1 cargo test` writes the files from what the tests give, instead of comparing.
//! A difference panics with the lines that differ and the hint to re-record.

use std::path::{Path, PathBuf};

/// Compares `actual` (lines of text) with the file `golden/<name>.txt` at the workspace root.
/// With the environment variable UPDATE_GOLDEN=1 it writes the file instead and passes.
/// On a difference it panics with the lines that differ (expected and actual, with line numbers)
/// and the hint "run with UPDATE_GOLDEN=1 to re-record".
pub fn check(name: &str, actual: &str) {
    check_at(&format!("golden/{name}.txt"), actual);
}

/// The same for a file at any path under the workspace root, such as `docs/ui-baseline/x.csv`.
pub fn check_at(relative: &str, actual: &str) {
    check_in(&workspace_root(), relative, actual, updating());
}

/// True when UPDATE_GOLDEN=1: recorded files are rewritten, not compared.
pub fn updating() -> bool {
    std::env::var("UPDATE_GOLDEN").is_ok_and(|v| v == "1")
}

/// The workspace root: the nearest directory above `CARGO_MANIFEST_DIR` whose Cargo.toml
/// holds a `[workspace]` table.
pub fn workspace_root() -> PathBuf {
    let start = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by cargo"));
    let mut dir: &Path = &start;
    loop {
        if std::fs::read_to_string(dir.join("Cargo.toml")).is_ok_and(|t| t.lines().any(|l| l.trim() == "[workspace]")) {
            return dir.to_path_buf();
        }
        dir = dir.parent().expect("no workspace Cargo.toml above CARGO_MANIFEST_DIR");
    }
}

/// Runs `f` on every item, each on a thread of its own, and returns the results in the order of the items.
/// For tests that run several independent seeds or runs: the long tail of a test binary is the one test that
/// does them one after another, while the other test threads stand idle. The results do not depend on the
/// scheduling; a panic in `f` is passed on with its own message. Test code only: the simulation runs no threads.
pub fn par<T: Send, R: Send>(items: Vec<T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| {
        let handles: Vec<_> = items.into_iter().map(|item| s.spawn(move || f(item))).collect();
        handles.into_iter().map(|h| h.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    })
}

fn lines_of(text: &str) -> Vec<&str> {
    let mut v: Vec<&str> = text.split('\n').map(|l| l.trim_end_matches('\r')).collect();
    while v.last().is_some_and(|l| l.is_empty()) {
        v.pop();
    }
    v
}

fn check_in(root: &Path, relative: &str, actual: &str, update: bool) {
    let path = root.join(relative);
    if update {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).expect("create the golden folder");
        }
        let mut text = lines_of(actual).join("\n");
        text.push('\n');
        std::fs::write(&path, text).expect("write the golden file");
        return;
    }
    let recorded = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("golden file {} cannot be read ({e}); run with UPDATE_GOLDEN=1 to re-record", path.display()));
    let (want, got) = (lines_of(&recorded), lines_of(actual));
    if want == got {
        return;
    }
    let mut report = String::new();
    for i in 0..want.len().max(got.len()) {
        let (w, g) = (want.get(i), got.get(i));
        if w != g {
            report.push_str(&format!("line {}:\n  expected: {}\n  actual:   {}\n", i + 1, w.unwrap_or(&"<missing>"), g.unwrap_or(&"<missing>")));
        }
    }
    panic!("{relative} differs:\n{report}run with UPDATE_GOLDEN=1 to re-record");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch folder under the system temp folder; each test deletes or replaces it.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("golden-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    #[should_panic(expected = "line 2")]
    fn a_difference_names_the_line() {
        let dir = scratch("diff");
        std::fs::write(dir.join("x.txt"), "a\nb\nc\n").unwrap();
        check_in(&dir, "x.txt", "a\nB\nc\n", false);
    }

    #[test]
    fn update_writes_the_file() {
        // The file goes into a folder under the system temp folder, which the test deletes.
        let dir = scratch("update");
        check_in(&dir, "golden/t.txt", "one\r\ntwo", true);
        assert_eq!(std::fs::read_to_string(dir.join("golden/t.txt")).unwrap(), "one\ntwo\n");
        check_in(&dir, "golden/t.txt", "one\ntwo\n\n", false);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn par_returns_the_results_in_the_order_of_the_items() {
        let squares = par((0u64..20).collect(), |n| {
            // The first items take the longest, so a result order that followed the finishing order would show.
            std::thread::sleep(std::time::Duration::from_millis(20 - n));
            n * n
        });
        assert_eq!(squares, (0u64..20).map(|n| n * n).collect::<Vec<_>>());
        assert!(par(Vec::<u8>::new(), |n| n).is_empty());
    }

    #[test]
    #[should_panic(expected = "seed 3 failed")]
    fn par_passes_a_panic_on_with_its_message() {
        par(vec![1, 2, 3, 4], |n| assert!(n != 3, "seed {n} failed"));
    }
}
