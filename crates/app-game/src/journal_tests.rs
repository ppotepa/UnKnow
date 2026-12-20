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

// ---- U43: every output of the run against the others, before the first is opened ----

use crate::journal::separate_all;
use crate::session::check_outputs;

fn text(dir: &std::path::Path, name: &str) -> String {
    dir.join(name).to_string_lossy().into_owned()
}

#[test]
fn each_pair_of_the_three_outputs_is_refused_and_nothing_is_touched() {
    let dir = scratch("pairs");
    let (log, rec, probe) = (text(&dir, "a.log"), text(&dir, "a.rec"), text(&dir, "a.probe"));
    std::fs::write(&log, "chronicle").unwrap();
    std::fs::write(&rec, "decisions").unwrap();
    std::fs::write(&probe, "probe").unwrap();
    let named = |p: &str| Some((p.to_string(), false));
    // distinct outputs are fine
    check_outputs(named(&log).as_ref(), Some(&rec), Some(&probe)).unwrap();
    for (l, r, p, pair) in [(&log, &log, &probe, "chronicle and the decision file"), (&log, &rec, &log, "chronicle and the probe"), (&log, &rec, &rec, "decision file and the probe")] {
        let e = check_outputs(named(l).as_ref(), Some(r), Some(p)).unwrap_err().to_string();
        assert!(e.contains(pair), "{pair}: {e}");
        assert!(e.contains("one file"), "{e}");
    }
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "chronicle");
    assert_eq!(std::fs::read_to_string(&rec).unwrap(), "decisions");
    assert_eq!(std::fs::read_to_string(&probe).unwrap(), "probe");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_same_file_named_another_way_is_still_the_same_file_even_when_it_does_not_exist() {
    // Relative paths, spelled three ways, none of them created.
    let base = format!("uk-rel-{}-x.log", std::process::id());
    for other in [format!("./{base}"), format!("sub/../{base}"), format!("./sub/./../{base}")] {
        let e = separate_all(&[("chronicle", &base), ("probe log", &other)]).unwrap_err().to_string();
        assert!(e.contains("one file"), "{other}: {e}");
    }
    assert!(separate_all(&[("chronicle", &base), ("probe log", &format!("sub/{base}"))]).is_ok());
    assert!(!std::path::Path::new(&base).exists(), "checking creates nothing");
    if cfg!(windows) {
        assert!(separate_all(&[("a", &base), ("b", &base.to_uppercase())]).is_err(), "case does not tell files apart on Windows");
    }
}

#[test]
fn a_path_that_cannot_be_told_is_its_own_error_and_not_a_collision() {
    let e = separate_all(&[("chronicle", ""), ("probe log", "x.log")]).unwrap_err().to_string();
    assert!(e.contains("cannot tell where"), "{e}");
    assert!(!e.contains("one file"), "{e}");
}

#[test]
fn explicit_names_in_conflict_leave_the_earlier_content_alone() {
    let dir = scratch("explicit");
    let shared = text(&dir, "shared.log");
    std::fs::write(&shared, "earlier content").unwrap();
    let log = Some((shared.clone(), false));
    assert!(check_outputs(log.as_ref(), Some(&shared), None).is_err());
    assert!(crate::session::open_log(log.as_ref(), &[shared.as_str()]).is_err());
    assert_eq!(std::fs::read_to_string(&shared).unwrap(), "earlier content", "never truncated");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_taken_base_and_a_suffix_reserved_by_another_stream_give_the_third_name() {
    let dir = scratch("third");
    let base = text(&dir, "b.log");
    std::fs::write(&base, "taken").unwrap();
    // b.log exists, b-2.log is the other stream's (a decision file and a probe log both asked for it, once each)
    let second = text(&dir, "b-2.log");
    let file = LogFile::create_unique_among(&base, &[second.as_str()]).unwrap();
    assert!(file.path.ends_with("b-3.log"), "{}", file.path);
    assert!(!dir.join("b-2.log").exists(), "the other stream's name is not created by this one");
    assert_eq!(std::fs::read_to_string(&base).unwrap(), "taken");
    // both other streams hold names of the sequence at once
    let third = text(&dir, "b-3.log");
    let file = LogFile::create_unique_among(&base, &[second.as_str(), third.as_str()]).unwrap();
    assert!(file.path.ends_with("b-4.log"), "{}", file.path);
    // the base itself free but reserved by one stream
    let dir2 = scratch("third-free");
    let free = text(&dir2, "c.log");
    let file = LogFile::create_unique_among(&free, &[free.as_str()]).unwrap();
    assert!(file.path.ends_with("c-2.log"), "{}", file.path);
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&dir2);
}

#[test]
fn a_path_that_cannot_be_told_stops_the_reservation_instead_of_being_skipped() {
    let dir = scratch("untold");
    let base = text(&dir, "d.log");
    assert!(LogFile::create_unique_among(&base, &[""]).is_err());
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "nothing was created");
    let _ = std::fs::remove_dir_all(&dir);
}
