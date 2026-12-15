//! Pins the lines of three real runs of the town (packet 3S3q, design of 13.3): `Town::new`
//! with the chronicle on, six days, seeds 1 to 3, the options as `--log` passes them. A test
//! only: the recorded text is `golden/chronicle-pin-lines.txt`. The first day is kept whole;
//! every later day is a hash of its whole text, so any change to a line still fails.

use crate::journal::Journal;
use crate::Town;
use chronicle::{parse, spell, Event, Kind, Log};
use kernel::Hash64;
use std::collections::BTreeMap;
use std::fmt::Write;
use world::Params;

const DAYS: u32 = 6;
const SEEDS: [u64; 3] = [1, 2, 3];

/// The lines of one run, in order, and the hash of the state after it.
fn run(seed: u64) -> (Vec<String>, u64) {
    let journal = Journal::on(&format!("days:{DAYS} headless "));
    let mut town = Town::new(&Params { seed, ..Params::default() }, journal, None);
    town.run_days(DAYS);
    (town.journal.lines_from(0).to_vec(), town.hash())
}

/// A hash of lines, each followed by a line break, so that no two texts of lines share it by a shift.
fn digest<'a>(lines: impl Iterator<Item = &'a str>) -> u64 {
    let mut h = Hash64::new();
    for line in lines {
        h.bytes(line.as_bytes()).u8(b'\n');
    }
    h.finish()
}

/// The recorded text of one run: counts per kind, a digest of all lines, the first line of each
/// kind, the first day whole and a hash of every later day.
fn pinned(seed: u64) -> String {
    let (lines, state) = run(seed);
    let events: Vec<Event> = lines
        .iter()
        .map(|line| {
            let e = parse(line).unwrap_or_else(|| panic!("a line does not parse: {line}"));
            assert_eq!(spell(&e), *line, "the line spells back as it was read");
            e
        })
        .collect();
    let log = Log::read(&lines.join("\n")).expect("the chronicle reads back");
    assert!(log.check().is_empty(), "the chronicle checks: {:?}", log.check().len());

    let mut out = String::new();
    writeln!(out, "seed {seed}: {} lines, state hash {state:016x}", lines.len()).unwrap();
    writeln!(out, "digest of all lines {:016x}", digest(lines.iter().map(String::as_str))).unwrap();
    writeln!(out, "kinds, in Kind::ALL order:").unwrap();
    for kind in Kind::ALL {
        writeln!(out, "  {} {}", kind.word(), events.iter().filter(|e| e.kind == kind).count()).unwrap();
    }
    writeln!(out, "the first line of each kind:").unwrap();
    for kind in Kind::ALL {
        match lines.iter().zip(&events).find(|(_, e)| e.kind == kind) {
            Some((line, _)) => writeln!(out, "  {line}").unwrap(),
            None => writeln!(out, "  {} none", kind.word()).unwrap(),
        }
    }
    let mut by_day: BTreeMap<u64, Vec<&str>> = BTreeMap::new();
    for (line, e) in lines.iter().zip(&events) {
        by_day.entry(e.at.day()).or_default().push(line.as_str());
    }
    for (i, (day, day_lines)) in by_day.iter().enumerate() {
        if i == 0 {
            writeln!(out, "day {day}, {} lines, whole:", day_lines.len()).unwrap();
            for line in day_lines {
                writeln!(out, "  {line}").unwrap();
            }
        } else {
            writeln!(out, "day {day}, {} lines, hash {:016x}", day_lines.len(), digest(day_lines.iter().copied())).unwrap();
        }
    }
    out
}

#[test]
fn the_lines_of_three_runs_are_pinned() {
    let mut text = String::new();
    for seed in SEEDS {
        text.push_str(&pinned(seed));
    }
    golden::check("chronicle-pin-lines", &text);
}
