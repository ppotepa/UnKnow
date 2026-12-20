//! A save that was edited, cut short or forged is rejected with a reason; the time word.

use super::*;
use crate::save::codec::Save;
use crate::save::replay::resume;
use crate::save::{parse_at, Session, START};

/// A save with three inputs at distinct times, to tamper with.
fn sample() -> (Save, String) {
    let o = opts("rules", "off", false, true);
    let mut s = Session::new(&params(1, Scenario::Town), &o, false).unwrap();
    for c in [say(at(0, 7, 30, 0), None, "Good day. Any news?"), say(at(0, 7, 40, 0), None, "Who sells bread\there?"), say(at(0, 8, 0, 0), None, "Thank you.")] {
        s.input(c);
    }
    s.advance_to(at(0, 9, 0, 0));
    let save = s.save();
    let text = save.encode();
    (save, text)
}

fn rejected(text: &str) -> String {
    match Save::decode(text) {
        Err(e) => e,
        Ok(save) => match resume(&save, false) {
            Err(e) => e,
            Ok(_) => panic!("a tampered save was accepted"),
        },
    }
}

#[test]
fn a_save_round_trips_and_resumes() {
    let (save, text) = sample();
    assert_eq!(Save::decode(&text).unwrap(), save);
    assert!(resume(&save, false).is_ok());
    assert!(text.starts_with("UKNOWN-SAVE-1\n") && text.lines().last().unwrap().starts_with("end "));
    assert_eq!(save.inputs.len(), 3);
    // A tab and a newline inside a line survive the file.
    let mut odd = save.clone();
    odd.inputs[0] = say(odd.inputs[0].due(), Some("Vana"), "a\tb\nc\\d");
    assert_eq!(Save::decode(&odd.encode()).unwrap(), odd);
}

#[test]
fn a_tampered_save_is_rejected_with_a_reason() {
    let (_, text) = sample();
    let lines: Vec<&str> = text.lines().collect();
    let first_in = lines.iter().position(|l| l.starts_with("in\t")).unwrap();
    let join = |v: &[&str]| format!("{}\n", v.join("\n"));

    // One input changed, the checksum left alone.
    let mut v = lines.clone();
    let edited = v[first_in + 1].replace("bread", "beer");
    v[first_in + 1] = &edited;
    assert!(rejected(&join(&v)).contains("checksum mismatch"));
    // One input removed.
    let mut v = lines.clone();
    v.remove(first_in + 1);
    assert!(rejected(&join(&v)).contains("it says 3 inputs and holds 2"));
    // Two swapped.
    let mut v = lines.clone();
    v.swap(first_in, first_in + 2);
    assert!(rejected(&join(&v)).contains("checksum mismatch"));
    // The hash line changed.
    let mut v = lines.clone();
    let last = v.len() - 1;
    let mut bad = v[last].to_string();
    bad.pop();
    bad.push(if v[last].ends_with('0') { '1' } else { '0' });
    v[last] = &bad;
    assert!(rejected(&join(&v)).contains("checksum mismatch"));
    // An unknown version.
    let mut v = lines.clone();
    v[0] = "UKNOWN-SAVE-2";
    assert!(rejected(&join(&v)).contains("unsupported save version"));
    assert!(rejected("hello\n").contains("not a save file"));
    // Cut short: the end line is missing.
    assert!(rejected(&join(&lines[..lines.len() - 1])).contains("no end line") || rejected(&join(&lines[..lines.len() - 1])).contains("truncated"));
    assert!(rejected(&join(&lines[..first_in + 1])).contains("truncated"));
}

#[test]
fn a_forged_checksum_does_not_hide_a_changed_history() {
    let (save, _) = sample();
    // One input changed, the checksum made again: the replay reaches another world.
    let mut a = save.clone();
    a.inputs[1] = say(a.inputs[1].due(), None, "Who sells wine here?");
    let e = rejected(&a.encode());
    assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
    // One removed.
    let mut b = save.clone();
    b.inputs.remove(1);
    let e = rejected(&b.encode());
    assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
    // Two swapped: the times are out of order.
    let mut c = save.clone();
    c.inputs.swap(0, 2);
    assert!(rejected(&c.encode()).contains("inputs out of order"));
    // Two swapped with their times kept in place: the lines differ.
    let mut d = save.clone();
    let (t0, t1) = (d.inputs[0].due(), d.inputs[1].due());
    let (x, y) = (d.inputs[1].clone(), d.inputs[0].clone());
    d.inputs[0] = shifted(x, t0);
    d.inputs[1] = shifted(y, t1);
    let e = rejected(&d.encode());
    assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
    // Truncated at the end: the later inputs are gone and so is their effect.
    let mut f = save.clone();
    f.inputs.truncate(1);
    let e = rejected(&f.encode());
    assert!(e.contains("printed events differ") || e.contains("state hash mismatch"), "{e}");
    // A different engine, minds configuration or world.
    let mut g = save.clone();
    g.engine = "headless-0".into();
    assert!(rejected(&g.encode()).contains("incompatible engine version"));
    // A save of before 4L1a (its digests were taken over the frame's bytes) is refused too.
    g.engine = "headless-1".into();
    assert!(rejected(&g.encode()).contains("incompatible engine version"));
    let mut h = save.clone();
    h.minds = "town-net-1/P64/bandit/max20/hash00000000".into();
    assert!(rejected(&h.encode()).contains("incompatible minds configuration"));
    let mut i = save.clone();
    i.world ^= 1;
    assert!(rejected(&i.encode()).contains("world mismatch"));
    let mut j = save.clone();
    j.state ^= 1;
    assert!(rejected(&j.encode()).contains("state hash mismatch"));
}

fn shifted(c: Cmd, at: u64) -> Cmd {
    match c {
        Cmd::Speak { volume, to, text, .. } => Cmd::Speak { at, volume, to, text },
        Cmd::Goto { place, .. } => Cmd::Goto { at, place },
    }
}

#[test]
fn the_time_option_reads_a_day_and_a_clock() {
    assert_eq!(parse_at("2:06:00").unwrap(), at(2, 6, 0, 0));
    assert_eq!(parse_at("0:07:30:15").unwrap(), at(0, 7, 30, 15));
    assert!(parse_at("2:25:00").is_err() && parse_at("soon").is_err() && parse_at("2:06").is_err());
    assert_eq!(START, at(0, 6, 0, 0));
}
