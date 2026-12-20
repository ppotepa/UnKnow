//! The data id of the world tables in a save: written, checked on resume, and optional in older saves.

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::Session;

fn sample() -> Save {
    let o = opts("rules", "off", false, true);
    let mut s = Session::new(&params(1, Scenario::Town), &o, false).unwrap();
    s.input(say(at(0, 7, 30, 0), None, "Good day."));
    s.advance_to(at(0, 8, 0, 0));
    s.save()
}

/// Rewrites the file's text as a save with its checksum made again.
fn reseal(lines: Vec<String>) -> String {
    let mut body = lines.join("\n");
    body.push('\n');
    let sum = crate::save::codec::checksum(&body);
    format!("{body}end {sum:016x}\n")
}

#[test]
fn a_new_save_records_the_data_id_once_and_round_trips() {
    let save = sample();
    let id = save.data.expect("a new save carries the data id");
    let text = save.encode();
    let key = format!("data={id:016x}");
    assert_eq!(text.lines().filter(|l| l.starts_with("data=")).count(), 1);
    assert!(text.lines().any(|l| l == key));
    assert_eq!(Save::decode(&text).unwrap(), save);
    assert!(resume(&save, false).is_ok());
}

#[test]
fn a_save_of_other_data_is_refused_naming_both_ids() {
    let mut save = sample();
    let ours = save.data.unwrap();
    let other = ours ^ 0x10;
    save.data = Some(other);
    let err = match resume(&save, false) {
        Err(e) => e,
        Ok(_) => panic!("a save of other data was accepted"),
    };
    assert!(err.contains(&format!("{other:016x}")) && err.contains(&format!("{ours:016x}")), "{err}");
    assert!(err.contains("world data"), "{err}");
    // The same through the text of the file.
    let text = save.encode();
    let decoded = Save::decode(&text).unwrap();
    assert_eq!(decoded.data, Some(other));
    assert!(resume(&decoded, false).is_err());
}

#[test]
fn a_save_without_the_key_is_still_read_and_resumes() {
    let save = sample();
    let lines: Vec<String> = save.encode().lines().filter(|l| !l.starts_with("data=") && !l.starts_with("end ")).map(str::to_string).collect();
    let old = Save::decode(&reseal(lines)).unwrap();
    assert_eq!(old.data, None);
    assert!(!old.encode().contains("data="), "an old save keeps its bytes when written again");
    let resumed = resume(&old, false).unwrap();
    assert_eq!(resumed.save().state, save.state);
}

#[test]
fn a_repeated_or_bad_data_key_is_rejected() {
    let save = sample();
    let lines: Vec<String> = save.encode().lines().filter(|l| !l.starts_with("end ")).map(str::to_string).collect();
    let at_world = lines.iter().position(|l| l.starts_with("data=")).unwrap();
    let mut twice = lines.clone();
    twice.insert(at_world, "data=0000000000000001".to_string());
    assert!(Save::decode(&reseal(twice)).unwrap_err().contains("duplicate key"));
    let mut bad = lines;
    bad[at_world] = "data=xyz".to_string();
    assert_eq!(Save::decode(&reseal(bad)).unwrap_err(), "bad data");
}
