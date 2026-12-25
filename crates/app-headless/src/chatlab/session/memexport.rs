//! The folder of `/memdir`, kept as the current picture of the session.
//!
//! After every applied line the folder holds a file per person with records and `rows.tsv`. A rebuild (`/undo`,
//! `/reset`, a new seed or cast) can leave fewer people with records, or other people, than the export before.
//! So each export also writes `memdir.index`, the names it wrote. The next export removes the `.mem` files that
//! the previous index named and the new export does not: files this lab made itself, and only those.
//!
//! Own files are the ones a complete index names, and the ones `memdir.pending` names: files an export created
//! and then failed to finish, or failed to remove. A name that exists and is in neither list is foreign: it is
//! never replaced (the export stops before writing anything and says so) and never removed. An index that
//! cannot be read stops the export too, because without it nothing can be told apart; a missing index is just
//! a first export. When an export fails half-way, the note says how far it got, nothing is removed, the index
//! stays that of the last complete export, and the files it created are kept in `memdir.pending` so that a
//! later export removes or reuses them. No folder scan ever decides what to delete.

use std::collections::BTreeSet;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

/// The names of the files of the last complete export, one per line.
pub(super) const INDEX: &str = "memdir.index";
/// Own files an export created or could not remove, to be reused or removed by the next export.
pub(super) const PENDING: &str = "memdir.pending";

/// A name the lab may remove: a plain `.mem` file name of the folder, nothing that climbs out of it.
fn ours(name: &str) -> bool {
    name.ends_with(".mem") && !name.is_empty() && !name.contains(['/', '\\', ':']) && name != ".mem"
}

/// A name the lab may write: one plain file name of the folder.
fn plain(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':']) && name != "." && name != ".."
}

/// The `.mem` names a list file holds. A missing file is an empty list; any other failure is an error.
fn listed(dir: &Path, file: &str) -> io::Result<Vec<String>> {
    match fs::read_to_string(dir.join(file)) {
        Ok(text) => Ok(text.lines().filter(|n| ours(n)).map(str::to_string).collect()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// Replaces a list file whole: written beside it first, then renamed over it.
fn replace_list(dir: &Path, file: &str, names: &[String]) -> io::Result<()> {
    let text: String = names.iter().map(|n| format!("{n}\n")).collect();
    let tmp = dir.join(format!("{file}.tmp"));
    fs::write(&tmp, text)?;
    fs::rename(&tmp, dir.join(file)).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Removes the pending list, or rewrites it with what is left. A note when that fails.
fn settle_pending(dir: &Path, left: &[String]) -> Option<String> {
    let result = if left.is_empty() {
        match fs::remove_file(dir.join(PENDING)) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        replace_list(dir, PENDING, left)
    };
    result.err().map(|e| format!("; the retry list {} could not be updated: {e}", dir.join(PENDING).display()))
}

/// Writes `files` (name, text) into `dir`. A note when that fails, saying what was and was not done.
pub(super) fn write(dir: &Path, files: &[(String, String)]) -> Option<String> {
    if let Err(e) = fs::create_dir_all(dir) {
        return Some(format!("memdir {}: {e}", dir.display()));
    }
    if let Some((name, _)) = files.iter().find(|(n, _)| !plain(n)) {
        return Some(format!("memdir {name:?}: not a plain file name, nothing written, none removed"));
    }
    let (old, pending) = match (listed(dir, INDEX), listed(dir, PENDING)) {
        (Ok(old), Ok(pending)) => (old, pending),
        (Err(e), _) => return Some(format!("memdir {}: the index cannot be read: {e}; nothing written, none removed", dir.join(INDEX).display())),
        (_, Err(e)) => return Some(format!("memdir {}: the retry list cannot be read: {e}; nothing written, none removed", dir.join(PENDING).display())),
    };
    let own: BTreeSet<&String> = old.iter().chain(pending.iter()).collect();
    // A `.mem` name that exists and that no list names belongs to someone else: stop before touching anything.
    for (name, _) in files.iter().filter(|(n, _)| ours(n)) {
        if !own.contains(name) && fs::symlink_metadata(dir.join(name)).is_ok() {
            return Some(format!("memdir {}: a file this lab did not write is there; export not done, nothing written, none removed", dir.join(name).display()));
        }
    }
    let mut created: Vec<String> = Vec::new();
    for (done, (name, text)) in files.iter().enumerate() {
        let path = dir.join(name);
        let reserve = ours(name) && !own.contains(name);
        let result = if reserve {
            // Reserved, never replaced: it fails when someone made the name since the check above.
            OpenOptions::new().write(true).create_new(true).open(&path).and_then(|mut f| {
                created.push(name.clone());
                f.write_all(text.as_bytes())
            })
        } else {
            fs::write(&path, text)
        };
        if let Err(e) = result {
            let mut keep: Vec<String> = pending.clone();
            keep.extend(created.iter().cloned());
            keep.sort();
            keep.dedup();
            let extra = if keep.is_empty() { None } else { settle_pending(dir, &keep) };
            return Some(format!(
                "memdir {}: {e}; export incomplete: {done} of {} files written, none removed, index kept{}",
                path.display(),
                files.len(),
                extra.unwrap_or_default()
            ));
        }
    }
    let names: Vec<String> = files.iter().map(|(name, _)| name.clone()).collect();
    if let Err(e) = replace_list(dir, INDEX, &names) {
        let mut keep: Vec<String> = pending.clone();
        keep.extend(created.iter().cloned());
        keep.sort();
        keep.dedup();
        let extra = settle_pending(dir, &keep);
        return Some(format!("memdir {}: {e}; the files were written but the index was not, none removed{}", dir.join(INDEX).display(), extra.unwrap_or_default()));
    }
    // The new index is complete. What it does not name, and was ours, goes; what cannot go is kept for the next export.
    let mut left: Vec<String> = Vec::new();
    let mut first_error: Option<String> = None;
    for name in old.iter().chain(pending.iter()).collect::<BTreeSet<_>>().into_iter().filter(|n| !names.contains(n)) {
        if let Err(e) = fs::remove_file(dir.join(name)) {
            if e.kind() != ErrorKind::NotFound {
                first_error.get_or_insert_with(|| format!("memdir {}: stale file not removed: {e}", dir.join(name).display()));
                left.push(name.clone());
            }
        }
    }
    let extra = settle_pending(dir, &left);
    match (first_error, extra) {
        (None, None) => None,
        (Some(note), extra) => Some(format!("{note}; {} left for the next export{}", left.len(), extra.unwrap_or_default())),
        (None, Some(extra)) => Some(format!("memdir {}{extra}", dir.display())),
    }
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
        crate::kept_tests::on_kept(|| {
        assert!(ours("3-Alta.mem"));
        for bad in ["", ".mem", "rows.tsv", "../x.mem", "a/b.mem", "a\\b.mem", "C:x.mem", "notes.txt"] {
            assert!(!ours(bad), "{bad:?}");
        }
        })
    }

    #[test]
    fn a_new_export_removes_what_the_last_one_named_and_keeps_what_it_did_not() {
        crate::kept_tests::on_kept(|| {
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
        })
    }

    #[test]
    fn a_failed_export_says_how_far_it_got_and_removes_nothing() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("fail");
        let a = |n: &str| (n.to_string(), format!("text of {n}"));
        assert!(write(&dir, &[a("1-A.mem"), a("rows.tsv")]).is_none());
        // A directory where the table should go makes the second write fail. (A `.mem` directory would be a
        // foreign name and stop the export before any write.)
        fs::remove_file(dir.join("rows.tsv")).unwrap();
        fs::create_dir_all(dir.join("rows.tsv")).unwrap();
        let note = write(&dir, &[a("3-C.mem"), a("rows.tsv"), a("2-B.mem")]).expect("the export fails");
        assert!(note.contains("1 of 3 files written") && note.contains("none removed"), "{note}");
        assert!(dir.join("1-A.mem").exists(), "nothing was removed");
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "1-A.mem\nrows.tsv\n", "the index is that of the last complete export");
        let _ = fs::remove_dir_all(&dir);
        })
    }

    fn a(n: &str) -> (String, String) {
        (n.to_string(), format!("text of {n}"))
    }

    #[test]
    fn the_failed_export_can_be_resumed_after_its_cause_is_removed() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("resume");
        assert!(write(&dir, &[a("1-A.mem"), a("rows.tsv")]).is_none());
        fs::remove_file(dir.join("rows.tsv")).unwrap();
        fs::create_dir_all(dir.join("rows.tsv")).unwrap();
        assert!(write(&dir, &[a("3-C.mem"), a("rows.tsv"), a("2-B.mem")]).is_some());
        assert!(dir.join("3-C.mem").exists());
        assert_eq!(fs::read_to_string(dir.join(PENDING)).unwrap(), "3-C.mem\n", "the created file is on the retry list");
        fs::remove_dir_all(dir.join("rows.tsv")).unwrap();
        // The retry no longer wants 3-C.mem: it was ours, so it goes, and the retry list is empty again.
        assert!(write(&dir, &[a("2-B.mem"), a("rows.tsv")]).is_none());
        assert_eq!(mem_files(&dir), ["2-B.mem"]);
        assert!(!dir.join(PENDING).exists());
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "2-B.mem\nrows.tsv\n");
        let _ = fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn a_pending_file_that_the_retry_wants_is_reused() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("reuse");
        fs::create_dir_all(dir.join("rows.tsv")).unwrap();
        assert!(write(&dir, &[a("3-C.mem"), a("rows.tsv")]).is_some());
        assert!(dir.join("3-C.mem").exists(), "the first file was created before the failure");
        fs::remove_dir_all(dir.join("rows.tsv")).unwrap();
        assert!(write(&dir, &[a("3-C.mem"), a("2-B.mem"), a("rows.tsv")]).is_none());
        assert_eq!(mem_files(&dir), ["2-B.mem", "3-C.mem"]);
        assert!(!dir.join(PENDING).exists());
        let _ = fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn a_taken_name_with_foreign_content_is_never_replaced() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("foreign");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("2-B.mem"), "a user's notes").unwrap();
        let note = write(&dir, &[a("1-A.mem"), a("2-B.mem"), a("rows.tsv")]).expect("the export stops");
        assert!(note.contains("2-B.mem") && note.contains("nothing written"), "{note}");
        assert_eq!(fs::read_to_string(dir.join("2-B.mem")).unwrap(), "a user's notes");
        assert!(!dir.join("1-A.mem").exists() && !dir.join(INDEX).exists() && !dir.join("rows.tsv").exists(), "nothing else was written");
        // A foreign file in the index's company stays foreign when the index does not name it.
        fs::remove_file(dir.join("2-B.mem")).unwrap();
        assert!(write(&dir, &[a("1-A.mem")]).is_none());
        fs::write(dir.join("2-B.mem"), "a user's notes").unwrap();
        assert!(write(&dir, &[a("1-A.mem"), a("2-B.mem")]).is_some());
        assert_eq!(fs::read_to_string(dir.join("2-B.mem")).unwrap(), "a user's notes");
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "1-A.mem\n", "the index is that of the last complete export");
        let _ = fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn an_unreadable_index_stops_the_export_and_a_missing_one_does_not() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("index");
        fs::create_dir_all(dir.join(INDEX)).unwrap(); // a folder where the index should be: unreadable
        fs::write(dir.join("9-Old.mem"), "left from before").unwrap();
        let note = write(&dir, &[a("1-A.mem"), a("rows.tsv")]).expect("the export stops");
        assert!(note.contains("index cannot be read") && note.contains("none removed"), "{note}");
        assert!(!dir.join("1-A.mem").exists() && !dir.join("rows.tsv").exists());
        assert_eq!(fs::read_to_string(dir.join("9-Old.mem")).unwrap(), "left from before");
        fs::remove_dir_all(dir.join(INDEX)).unwrap();
        assert!(write(&dir, &[a("1-A.mem"), a("rows.tsv")]).is_none(), "no index is a first export");
        assert!(dir.join("9-Old.mem").exists(), "no index names it, so it is not ours");
        let _ = fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn a_delete_error_keeps_the_new_index_and_the_list_of_what_is_left() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("delete");
        assert!(write(&dir, &[a("1-A.mem"), a("4-D.mem"), a("rows.tsv")]).is_none());
        // A folder with something in it where a file was: it cannot be removed as a file.
        fs::remove_file(dir.join("4-D.mem")).unwrap();
        fs::create_dir_all(dir.join("4-D.mem")).unwrap();
        fs::write(dir.join("4-D.mem").join("inside"), "x").unwrap();
        let note = write(&dir, &[a("1-A.mem"), a("rows.tsv")]).expect("the stale file is not removed");
        assert!(note.contains("stale file not removed") && note.contains("1 left"), "{note}");
        assert_eq!(fs::read_to_string(dir.join(INDEX)).unwrap(), "1-A.mem\nrows.tsv\n", "the new index is complete");
        assert_eq!(fs::read_to_string(dir.join(PENDING)).unwrap(), "4-D.mem\n");
        // The cause goes; the next export finishes the cleanup although it changes nothing else.
        fs::remove_dir_all(dir.join("4-D.mem")).unwrap();
        fs::write(dir.join("4-D.mem"), "stale").unwrap();
        assert!(write(&dir, &[a("1-A.mem"), a("rows.tsv")]).is_none());
        assert_eq!(mem_files(&dir), ["1-A.mem"]);
        assert!(!dir.join(PENDING).exists());
        let _ = fs::remove_dir_all(&dir);
        })
    }

    #[test]
    fn a_name_that_climbs_out_of_the_folder_is_refused_before_any_write() {
        crate::kept_tests::on_kept(|| {
        let dir = folder("climb");
        let note = write(&dir, &[a("1-A.mem"), a("../x.mem")]).expect("refused");
        assert!(note.contains("not a plain file name"), "{note}");
        assert!(!dir.join("1-A.mem").exists());
        let _ = fs::remove_dir_all(&dir);
        })
    }

    /// The `.mem` files of the folder, apart from the one a user put there, and the ones the index names.
    fn picture(dir: &Path) -> (std::collections::BTreeSet<String>, std::collections::BTreeSet<String>) {
        let named = fs::read_to_string(dir.join(INDEX)).unwrap().lines().filter(|n| n.ends_with(".mem")).map(str::to_string).collect();
        let on_disk = mem_files(dir).into_iter().filter(|n| n != "foreign.mem").collect();
        (on_disk, named)
    }

    /// The folder after every step that rebuilds the town of `scene`; `label` names the folder.
    fn a_rebuild_keeps_the_folder_true(scene: Scene, label: &str) {
        let dir = folder(label);
        let mut s = Session::new(scene).unwrap();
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

    /// Leaves out the town of the game's full size: `slow::` runs it.
    #[test]
    fn a_rebuilt_small_scene_leaves_no_file_of_a_person_who_is_gone_and_keeps_a_foreign_file() {
        crate::kept_tests::on_kept(|| a_rebuild_keeps_the_folder_true(Scene { small: true, ..Scene::default() }, "session-small"));
    }

    mod slow {
        use super::*;

        #[test]
        fn a_rebuilt_scene_leaves_no_file_of_a_person_who_is_gone_and_keeps_a_foreign_file() {
            crate::kept_tests::on_kept(|| a_rebuild_keeps_the_folder_true(Scene::default(), "session"));
        }
    }
}
