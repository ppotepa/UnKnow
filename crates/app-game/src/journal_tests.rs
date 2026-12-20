//! The default names of the chronicle (U01): a name is reserved with `create_new`, so two runs that choose one name
//! each keep a whole file. Written by reading the source; not compiled or run.

use crate::journal::LogFile;

/// A folder of its own for one test, empty.
fn scratch(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("uk-journal-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn two_opens_of_one_default_name_give_two_whole_files() {
    let dir = scratch("two");
    let base = dir.join("logs").join("run_seed1.log").to_string_lossy().into_owned();
    let first = LogFile::create_unique(&base, None).unwrap();
    assert_eq!(first.path, base);
    std::fs::write(&first.path, "one\n").unwrap();
    let second = LogFile::create_unique(&base, None).unwrap();
    // the second did not truncate the first and has a name of its own
    assert_ne!(second.path, first.path);
    assert!(second.path.ends_with("run_seed1-2.log"), "{}", second.path);
    assert_eq!(std::fs::read_to_string(&first.path).unwrap(), "one\n");
    assert_eq!(std::fs::read_to_string(&second.path).unwrap(), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_taken_suffix_is_skipped() {
    let dir = scratch("taken");
    let base = dir.join("a.log").to_string_lossy().into_owned();
    for name in ["a.log", "a-2.log", "a-3.log"] {
        std::fs::write(dir.join(name), "kept").unwrap();
    }
    let file = LogFile::create_unique(&base, None).unwrap();
    assert!(file.path.ends_with("a-4.log"), "{}", file.path);
    for name in ["a.log", "a-2.log", "a-3.log"] {
        assert_eq!(std::fs::read_to_string(dir.join(name)).unwrap(), "kept");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_that_is_the_decision_file_is_skipped_for_every_candidate() {
    let dir = scratch("record");
    let base = dir.join("b.log").to_string_lossy().into_owned();
    // the decision file is the base: the log takes the next name and the decision file is not created or touched
    let file = LogFile::create_unique(&base, Some(&base)).unwrap();
    assert!(file.path.ends_with("b-2.log"), "{}", file.path);
    assert!(!dir.join("b.log").exists());
    // the second candidate is the decision file too: the third name is taken
    let taken = dir.join("b-2.log").to_string_lossy().into_owned();
    let second = LogFile::create_unique(&base, Some(&taken)).unwrap();
    assert!(second.path.ends_with("b.log"), "{}", second.path);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_path_that_cannot_be_written_is_an_error_and_leaves_no_file() {
    let dir = scratch("denied");
    let blocker = dir.join("blocker");
    std::fs::write(&blocker, "a file, not a folder").unwrap();
    let base = blocker.join("x.log").to_string_lossy().into_owned();
    assert!(LogFile::create_unique(&base, None).is_err());
    assert_eq!(std::fs::read_to_string(&blocker).unwrap(), "a file, not a folder");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn simultaneous_opens_each_get_a_file() {
    let dir = scratch("threads");
    let base = dir.join("c.log").to_string_lossy().into_owned();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let base = base.clone();
            std::thread::spawn(move || LogFile::create_unique(&base, None).map(|f| f.path))
        })
        .collect();
    let mut paths: Vec<String> = handles.into_iter().map(|h| h.join().unwrap().unwrap()).collect();
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), 8, "{paths:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_name_without_the_log_extension_gets_the_suffix_last() {
    let dir = scratch("plain");
    let base = dir.join("plain").to_string_lossy().into_owned();
    let first = LogFile::create_unique(&base, None).unwrap();
    let second = LogFile::create_unique(&base, None).unwrap();
    assert_eq!(first.path, base);
    assert!(second.path.ends_with("plain-2"), "{}", second.path);
    let _ = std::fs::remove_dir_all(&dir);
}
