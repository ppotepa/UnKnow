//! The folder of `/memdir`, kept as the current picture of the session.
//!
//! After every applied line the folder holds a file per person with records and `rows.tsv`. A rebuild (`/undo`,
//! `/reset`, a new seed or cast) can leave fewer people with records, or other people, than the export before.
//! So each export also writes `memdir.index`, the names it wrote. The next export removes the `.mem` files that
//! the previous index named and the new export does not: files this lab made itself, and only those. A file that
//! no index names (a user's, or one from a lab that wrote no index) is never touched. When an export fails
//! half-way, the note says how far it got and nothing is removed, and the index is left as it was.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// The names of the files of the last complete export, one per line.
pub(super) const INDEX: &str = "memdir.index";

/// A name the lab may remove: a plain `.mem` file name of the folder, nothing that climbs out of it.
fn ours(name: &str) -> bool {
    name.ends_with(".mem") && !name.is_empty() && !name.contains(['/', '\\', ':']) && name != ".mem"
}

/// The `.mem` names the previous complete export wrote.
fn previous(dir: &Path) -> Vec<String> {
    let text = fs::read_to_string(dir.join(INDEX)).unwrap_or_default();
    text.lines().filter(|n| ours(n)).map(str::to_string).collect()
}

/// Writes `files` (name, text) into `dir`. A note when that fails, saying what was and was not done.
pub(super) fn write(dir: &Path, files: &[(String, String)]) -> Option<String> {
    if let Err(e) = fs::create_dir_all(dir) {
        return Some(format!("memdir {}: {e}", dir.display()));
    }
    let old = previous(dir);
    for (done, (name, text)) in files.iter().enumerate() {
        let path = dir.join(name);
        if let Err(e) = fs::write(&path, text) {
            return Some(format!("memdir {}: {e}; export incomplete: {done} of {} files written, none removed, index kept", path.display(), files.len()));
        }
    }
    let index: String = files.iter().map(|(name, _)| format!("{name}\n")).collect();
    if let Err(e) = fs::write(dir.join(INDEX), index) {
        return Some(format!("memdir {}: {e}; the files were written but the index was not, none removed", dir.join(INDEX).display()));
    }
    for name in old.iter().filter(|n| !files.iter().any(|(f, _)| f == *n)) {
        if let Err(e) = fs::remove_file(dir.join(name)) {
            if e.kind() != ErrorKind::NotFound {
                return Some(format!("memdir {}: stale file not removed: {e}", dir.join(name).display()));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chatlab::session::{Event, Scene, Session};

    fn folder(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("uknown-export-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn mem_files(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).filter(|n| n.ends_with(".mem")).collect();
        v.sort();
        v
    }

    #[test]
    fn only_plain_mem_names_may_be_removed() {
        assert!(ours("3-Alta.mem"));
        for bad in ["", ".mem", "rows.tsv", "../x.mem", "a/b.mem", "a\\b.mem", "C:x.mem", "notes.txt"] {
            assert!(!ours(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_new_export_removes_what_the_last_one_named_and_keeps_what_it_did_not() {
        let dir = folder("pure");
        let a = |n: &str| (n.to_string(), format!("text of {n}"));
        assert!(write(&dir, &[a("1-A.mem"), a("2-B.mem"), a("rows.tsv")]).is_none());
        fs::write(dir.join("9-User.mem"), "mine").unwrap();
        fs::write(dir.join("control.txt"), "mine too").unwrap();
        assert!(write(&dir, &[a("2-B.mem"), a("3-C.mem"), a("rows.tsv")]).is_none());
        assert_eq!(mem_files(&dir), ["2-B.mem", "3-C.mem", "9-User.mem"]);
        assert_eq!(fs::read_to_string(dir.join("control.txt")).unwrap(), "mine too");
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "2-B.mem\n3-C.mem\nrows.tsv\n");
        // An index that names something outside the folder removes nothing there.
        fs::write(dir.join(INDEX), "../9-User.mem\n9-User.mem\n").unwrap();
        assert!(write(&dir, &[a("rows.tsv")]).is_none());
        assert!(!dir.join("9-User.mem").exists(), "a plain .mem name the index claims is ours to remove");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_export_says_how_far_it_got_and_removes_nothing() {
        let dir = folder("fail");
        let a = |n: &str| (n.to_string(), format!("text of {n}"));
        assert!(write(&dir, &[a("1-A.mem"), a("rows.tsv")]).is_none());
        // A directory where a file should go makes the second write fail.
        fs::create_dir_all(dir.join("2-B.mem")).unwrap();
        let note = write(&dir, &[a("3-C.mem"), a("2-B.mem"), a("rows.tsv")]).expect("the export fails");
        assert!(note.contains("1 of 3 files written") && note.contains("none removed"), "{note}");
        assert!(dir.join("1-A.mem").exists(), "nothing was removed");
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "1-A.mem\nrows.tsv\n", "the index is that of the last complete export");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The `.mem` files of the folder, apart from the one a user put there, and the ones the index names.
    fn picture(dir: &Path) -> (std::collections::BTreeSet<String>, std::collections::BTreeSet<String>) {
        let named = fs::read_to_string(dir.join(INDEX)).unwrap().lines().filter(|n| n.ends_with(".mem")).map(str::to_string).collect();
        let on_disk = mem_files(dir).into_iter().filter(|n| n != "foreign.mem").collect();
        (on_disk, named)
    }

    #[test]
    fn a_rebuilt_scene_leaves_no_file_of_a_person_who_is_gone_and_keeps_a_foreign_file() {
        let dir = folder("session");
        let mut s = Session::new(Scene::default()).unwrap();
        let note = |events: Vec<Event>| events.into_iter().any(|e| matches!(e, Event::Info(t) if t.starts_with("memdir ")));
        assert!(!note(s.apply(&format!("/memdir {}", dir.display()))));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("foreign.mem"), "a user's file").unwrap();
        assert!(!note(s.apply("Hello.")));
        let (on_disk, named) = picture(&dir);
        assert!(!named.is_empty() && on_disk == named, "{on_disk:?} {named:?}");
        for step in ["/undo", "Hello.", "/reset", "Hello.", "/seed 2", "Hello.", "/undo", "/seed 1"] {
            assert!(!note(s.apply(step)), "{step}");
            let (on_disk, named) = picture(&dir);
            assert_eq!(on_disk, named, "after {step}: the folder is the picture of the current session");
            assert_eq!(fs::read_to_string(dir.join("foreign.mem")).unwrap(), "a user's file", "after {step}");
        }
        assert!(fs::read_to_string(dir.join("rows.tsv")).unwrap().lines().count() >= 1);
        let _ = fs::remove_dir_all(&dir);
    }
}
