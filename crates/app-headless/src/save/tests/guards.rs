//! Tests of the guards of the save format: the time word, the sizes, repeated keys and publishing a save.

use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use std::{fs, io};

use kernel::GameTime;
use town::speech::Volume;
use world::{Params, Scenario};

use crate::chat_script::Cmd;
use crate::save::codec::{checksum, Save};
use crate::save::replay::resume;
use crate::save::{cli_save, parse_at, publish, Options, Session, START};

/// Past the start of the run, where inputs and a save are safe.
const T: u64 = START + 5400;

fn options() -> Options {
    Options { will: "rules".into(), learn: "off".into(), affect: false, living: false, group: false, culture: false, visitor: true, speech: false, features: Default::default() }
}

fn params() -> Params {
    Params { seed: 1, scenario: Scenario::Town, ..Params::default() }
}

fn saved_text(inputs: usize) -> String {
    let mut s = Session::new(&params(), &options(), false).unwrap();
    for _ in 0..inputs {
        s.input(Cmd::Speak { at: T, volume: Volume::Say, to: None, text: "Hello.".into() });
    }
    s.advance_to(T + 60);
    s.save().encode()
}

/// The text with the line starting `key=` replaced (or `extra` added after the header), and the closing checksum made again.
fn resealed(text: &str, key: &str, line: Option<&str>, extra: Option<&str>) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    lines.pop();
    if let Some(line) = line {
        let at = lines.iter().position(|l| l.starts_with(&format!("{key}="))).unwrap();
        lines[at] = line.to_string();
    }
    if let Some(extra) = extra {
        lines.insert(1, extra.to_string());
    }
    let body: String = lines.iter().map(|l| format!("{l}\n")).collect();
    format!("{body}end {:016x}\n", checksum(&body))
}

#[test]
fn the_time_word_takes_seconds_up_to_59_and_refuses_overflow() {
    assert_eq!(parse_at("0:06:00:59").unwrap(), START + 59);
    assert_eq!(parse_at("2:06:00").unwrap(), parse_at("2:06:00:00").unwrap());
    for bad in ["0:06:00:60", "0:06:60", "0:24:00", "1:2", "1:2:3:4:5", "x:06:00"] {
        assert!(parse_at(bad).is_err(), "{bad}");
    }
    // The day times a day of seconds must not wrap, and the sum must not either.
    for day in [u64::MAX, u64::MAX / GameTime::DAY, u64::MAX / GameTime::DAY - sim::START_DAY + 1] {
        let word = format!("{day}:00:00");
        assert!(parse_at(&word).is_err(), "{word}");
    }
    let last = u64::MAX / GameTime::DAY - sim::START_DAY;
    assert!(parse_at(&format!("{last}:00:00")).is_ok());
}

#[test]
fn a_long_jump_runs_in_pieces_that_add_up_and_a_short_one_in_one() {
    use crate::save::parts::time_chunks;
    assert_eq!(time_chunks(0).count(), 0);
    assert_eq!(time_chunks(1).collect::<Vec<_>>(), [1]);
    assert_eq!(time_chunks(600).collect::<Vec<_>>(), [600]);
    assert_eq!(time_chunks(u64::from(u32::MAX)).collect::<Vec<_>>(), [u32::MAX]);
    // Exactly 2^32 seconds used to wrap to zero.
    assert_eq!(time_chunks(1 << 32).collect::<Vec<_>>(), [u32::MAX, 1]);
    let left = 3 * (1u64 << 32) + 7;
    let pieces: Vec<u32> = time_chunks(left).collect();
    assert_eq!(pieces.iter().map(|&p| u64::from(p)).sum::<u64>(), left);
    assert!(pieces.iter().all(|&p| p > 0));
    assert_eq!(pieces.len(), 4);
}

#[test]
fn a_size_or_people_of_65536_is_refused_naming_the_field_and_65535_is_read() {
    let text = saved_text(0);
    for (key, line) in [("size", "size=65536"), ("people", "people=65536")] {
        let e = Save::decode(&resealed(&text, key, Some(line), None)).unwrap_err();
        assert!(e.contains(key) && e.contains("65536"), "{e}");
    }
    let wide = resealed(&resealed(&text, "size", Some("size=65535"), None), "people", Some("people=65535"), None);
    let read = Save::decode(&wide).unwrap();
    assert_eq!((read.params.size, read.params.people), (65535, 65535));
    // The untouched save still reads back to itself.
    assert_eq!(Save::decode(&text).unwrap().encode(), text);
}

#[test]
fn a_repeated_key_is_refused_but_repeated_inputs_are_kept() {
    let text = saved_text(2);
    let e = Save::decode(&resealed(&text, "", None, Some("seed=2"))).unwrap_err();
    assert!(e.contains("duplicate key") && e.contains("seed"), "{e}");
    let decoded = Save::decode(&text).unwrap();
    assert_eq!(decoded.inputs.len(), 2, "two identical input records are both kept");
    assert_eq!(decoded.inputs[0], decoded.inputs[1]);
}

/// A private folder for one test.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("uk-save-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn publishing_never_replaces_an_existing_file_and_leaves_no_scratch_file() {
    let dir = folder("keeps");
    let target = dir.join("a.save");
    publish::publish_new(&target, b"first").unwrap();
    let e = publish::publish_new(&target, b"second").unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&target).unwrap(), b"first", "the existing file is byte for byte as it was");
    let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 1, "{names:?}");
    // A name nobody holds works, and one inside a folder that is not there fails without making anything.
    assert!(publish::publish_new(&dir.join("b.save"), b"x").is_ok());
    assert!(publish::publish_new(&dir.join("missing").join("c.save"), b"x").is_err());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn two_concurrent_saves_under_one_new_name_give_exactly_one_success() {
    let dir = folder("race");
    let target = dir.join("race.save");
    let gate = Arc::new(Barrier::new(2));
    let handles: Vec<_> = [T, T + 60]
        .into_iter()
        .map(|at| {
            let (gate, target) = (gate.clone(), target.clone());
            std::thread::spawn(move || {
                // The check of `cli_save` runs first in both; the race is at the publication.
                gate.wait();
                cli_save(&params(), &options(), &[], None, None, at, target.to_str().unwrap()).map_err(|e| e.kind())
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    let wins = results.iter().filter(|r| r.is_ok()).count();
    assert_eq!(wins, 1, "{results:?}");
    assert!(results.iter().filter_map(|r| r.as_ref().err()).all(|k| *k == io::ErrorKind::AlreadyExists), "{results:?}");
    // The winner's file is whole: it decodes and resumes.
    let text = fs::read_to_string(&target).unwrap();
    let save = Save::decode(&text).unwrap();
    assert!(save.at == T || save.at == T + 60);
    assert!(resume(&save, false).is_ok());
    let names: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names.len(), 1, "no scratch file is left: {names:?}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_save_to_a_name_that_appeared_meanwhile_is_refused_and_untouched() {
    let dir = folder("late");
    let target = dir.join("late.save");
    fs::write(&target, "someone else's").unwrap();
    let e = cli_save(&params(), &options(), &[], None, None, T, target.to_str().unwrap()).unwrap_err();
    assert_eq!(e.kind(), io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read_to_string(&target).unwrap(), "someone else's");
    let _ = fs::remove_dir_all(&dir);
}
