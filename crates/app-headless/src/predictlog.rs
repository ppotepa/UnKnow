//! `--predict-log PATH`: every resolved prediction of a headless run, written as text at the end
//! of each day, with a summary line per day. Read-only: nothing here changes the town or its
//! hash, and a run without minds writes an empty file.
//!
//! - `pred id=N who=pW kind=K p=P outcome=O at=S brier=B`
//! - `pred-day day=D n=N mean_brier=B resolved=R`
//!
//! `K` is `request_answered`, `sale_made` or `offer_taken`. `P` is the probability the resident
//! stated for success, `O` is `success`, `failure`, `censored` or `cancelled`, `S` the game
//! second it was settled. `B` is the Brier term `(p - label)^2`, scored before the update, or `-`
//! for a prediction that no one observed. `n` counts the scored ones, `resolved` all of them.
//! Numbers are decimals with six places, made from the fixed-point values without floats.

use std::fs::File;
use std::io::{self, BufWriter, Write};

use kernel::{Fx, PersonId};
use town::minds::{Resolution, Resolved};

/// The file being written, and for each resident the last resolution already written.
pub struct PredictLog {
    out: BufWriter<File>,
    marks: Vec<u64>,
}

/// A fixed-point value as a decimal with six places (rounded down; the value is not negative).
fn decimal(v: Fx) -> String {
    let n = i64::from(v.0.max(0)) * 1_000_000 / 65_536;
    format!("{}.{:06}", n / 1_000_000, n % 1_000_000)
}

fn outcome(r: Resolution) -> &'static str {
    match r {
        Resolution::ObservedSuccess => "success",
        Resolution::ObservedFailure => "failure",
        Resolution::Censored => "censored",
        Resolution::Cancelled => "cancelled",
    }
}

/// One resolution as a line.
pub fn line(r: &Resolved) -> String {
    let brier = r.brier.map_or_else(|| "-".to_string(), decimal);
    format!("pred id={} who=p{} kind={} p={} outcome={} at={} brier={brier}", r.id.0, r.who, r.kind.name(), decimal(r.p), outcome(r.resolution), r.at)
}

impl PredictLog {
    /// Creates the file; an existing file is refused.
    pub fn create(path: &str) -> io::Result<PredictLog> {
        Ok(PredictLog { out: BufWriter::new(File::create_new(path)?), marks: Vec::new() })
    }

    /// Writes what each resident resolved since the last call, oldest first, then the day's line.
    pub fn append(&mut self, town: &crate::Town, day: u32) -> io::Result<()> {
        let Some(minds) = town.life.minds() else { return Ok(()) };
        let people = town.sim.world().people.len();
        self.marks.resize(people, 0);
        let mut fresh: Vec<Resolved> = Vec::new();
        for (i, mark) in self.marks.iter_mut().enumerate() {
            let Some(p) = minds.predictor(PersonId(i as u32)) else { continue };
            let new: Vec<Resolved> = p.log().iter().filter(|r| r.seq > *mark).copied().collect();
            if let Some(first) = new.first().filter(|f| f.seq > *mark + 1) {
                writeln!(self.out, "pred-gap who=p{i} lost={}", first.seq - *mark - 1)?;
            }
            if let Some(last) = new.last() {
                *mark = last.seq;
            }
            fresh.extend(new);
        }
        fresh.sort_by_key(|r| (r.at, r.who, r.id.0));
        let (mut n, mut sum) = (0u64, 0i64);
        for r in &fresh {
            writeln!(self.out, "{}", line(r))?;
            if let Some(b) = r.brier {
                n += 1;
                sum += i64::from(b.0);
            }
        }
        let mean = if n == 0 { "-".to_string() } else { decimal(Fx((sum / n as i64) as i32)) };
        writeln!(self.out, "pred-day day={day} n={n} mean_brier={mean} resolved={}", fresh.len())
    }

    /// Flushes the file, reporting any write error.
    pub fn finish(mut self) -> io::Result<()> {
        self.out.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{minds_config, Journal, Town};

    fn flour(learn: &str, days: u32) -> Town {
        let cfg = minds_config(Some("net"), Some(learn)).unwrap();
        let mut t = Town::from_flour(town::fixtures::flour_with(false, 201, false), 201, Journal::off(), None, cfg, None, true);
        t.enable_organic_speech();
        t.run_days(days);
        t
    }

    fn weights(t: &Town) -> Vec<i32> {
        let m = t.life.minds().expect("minds");
        let mut w = Vec::new();
        for i in 0..t.sim.world().people.len() as u32 {
            if let Some(p) = m.predictor(PersonId(i)) {
                for h in town::minds::HeadName::ALL {
                    for f in 0..town::minds::HEAD_FEATURES {
                        w.push(p.weight(h, f).0);
                    }
                }
            }
        }
        w
    }

    #[test]
    fn learning_on_and_off_leave_different_head_weights_after_two_days() {
        let (on, off) = (flour("bandit", 2), flour("off", 2));
        assert!(weights(&off).iter().all(|&w| w == 0), "a frozen run learns nothing");
        assert!(weights(&on).iter().any(|&w| w != 0), "an adaptive run moved some head weight");
        assert_ne!(on.hash(), off.hash());
    }

    #[test]
    fn the_prediction_log_has_lines_and_changes_no_hash() {
        let plain = flour("bandit", 2);
        let dir = std::env::temp_dir().join(format!("predlog-{}", std::process::id()));
        let _ = std::fs::remove_file(&dir);
        let mut log = PredictLog::create(dir.to_str().unwrap()).unwrap();
        let t = flour("bandit", 2);
        log.append(&t, 2).unwrap();
        log.finish().unwrap();
        let text = std::fs::read_to_string(&dir).unwrap();
        let _ = std::fs::remove_file(&dir);
        assert_eq!(plain.hash(), t.hash(), "writing the log reads only");
        assert!(text.lines().any(|l| l.starts_with("pred id=") && l.contains(" brier=")), "a prediction line: {text}");
        assert!(text.lines().last().unwrap().starts_with("pred-day day=2 n="), "{text}");
    }

    /// The minute of the day of the first flour hand-over in the journal.
    fn first_flour_trade(will: &str) -> u32 {
        let cfg = minds_config(Some(will), None).unwrap();
        let mut t = Town::from_flour(town::fixtures::flour_with(false, 201, false), 201, Journal::on("fixture "), None, cfg, None, true);
        t.enable_organic_speech();
        t.run_days(1);
        let lines = t.journal.lines_from(0).to_vec();
        let l = lines.iter().find(|l| l.contains("TRADE") && l.contains("flour")).expect("a hand-over");
        let hm = l.split_whitespace().find(|w| w.len() == 5 && w.as_bytes()[2] == b':').expect("a time");
        hm[..2].parse::<u32>().unwrap() * 60 + hm[3..].parse::<u32>().unwrap()
    }

    #[test]
    fn the_net_hands_the_flour_over_within_ten_minutes_of_the_rules() {
        let (rules, net) = (first_flour_trade("rules"), first_flour_trade("net"));
        assert!(net >= rules && net - rules <= 10, "rules {rules}, net {net} (minutes of the day)");
    }

    #[test]
    fn a_decimal_is_made_without_floats() {
        assert_eq!(decimal(Fx::from_ratio(1, 4)), "0.250000");
        assert_eq!(decimal(Fx::ONE), "1.000000");
    }
}
