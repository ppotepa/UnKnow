//! `--train-log PATH` (packet 7S4): the real decision vector of each weighing, with the reward the
//! chronicle gives for the day it was made in, written as text for `mind-train extract-log`.
//!
//! Needs `--will net` or `--will compare`; it makes the nets read the whole 138-long vector
//! (`Minds::read_vector`) and taps each weighing's input (`Minds::tap_vectors`). `--will compare`
//! leaves the rules' choices standing, so the town is the rules' town. Read-only otherwise, and
//! off by default: a run without the option is what it was.
//!
//! One line a weighing: `T p<person> d<day> k<kind> r<reward> <place>:<raw>...`
//! - `kind` is the net output of the first option taken (0 tell .. 7 nothing);
//! - `reward` is, in thousandths, the person's total (7S2) for the day those weighings were made
//!   in, written the morning after, blended 2 to 1 with the town's total (7S3, times ten) when
//!   `--state` is on;
//! - `place:raw` are the non-zero inputs, `raw` the fixed-point value (65536 is one).

use std::fs::File;
use std::io::{self, BufWriter, Write};

use town::minds::Tapped;

use crate::Town;

pub struct Log {
    out: BufWriter<File>,
    pending: Vec<Tapped>,
    pub lines: u64,
}

/// One weighing as a line.
pub fn line(t: &Tapped, reward: i32) -> String {
    let mut s = format!("T p{} d{} k{} r{reward}", t.who.0, t.day, t.kind);
    for (i, v) in t.x.iter().enumerate().filter(|(_, v)| v.0 != 0) {
        s.push_str(&format!(" {i}:{}", v.0));
    }
    s
}

impl Town {
    /// Turns the training log on; call it right after `start`, before any decision.
    pub fn enable_train_log(&mut self, path: &str, seed: u64) -> io::Result<()> {
        let folk = self.sim.world().people.len();
        let Some(m) = self.life.minds_mut() else {
            return Err(io::Error::other("--train-log needs --will net or --will compare"));
        };
        m.read_vector(seed, folk);
        m.tap_vectors(true);
        if self.person.is_none() {
            self.enable_person_reward();
        }
        self.train = Some(Log { out: BufWriter::new(File::create_new(path)?), pending: Vec::new(), lines: 0 });
        Ok(())
    }

    /// At the start of a morning: take the vectors of the day just ended.
    pub(crate) fn train_collect(&mut self) {
        let Some(log) = self.train.as_mut() else { return };
        if let Some(m) = self.life.minds_mut() {
            log.pending.extend(m.take_tapped());
        }
    }

    /// After the morning's rewards are made: write the day's weighings with their reward.
    pub(crate) fn train_write(&mut self) {
        let (Some(log), Some(person)) = (self.train.as_mut(), self.person.as_ref()) else { return };
        let town = self.state.as_ref().and_then(|s| s.total);
        for t in log.pending.drain(..) {
            let Some(r) = person.rewards.get(t.who.index()) else { continue };
            let p = i32::from(r.total);
            let reward = town.map_or(p, |t| (2 * p + i32::from(t) * 10) / 3);
            if writeln!(log.out, "{}", line(&t, reward)).is_ok() {
                log.lines += 1;
            }
        }
    }

    /// Flushes the log at the end of the run; the count of weighings written.
    pub fn finish_train_log(&mut self) -> io::Result<Option<u64>> {
        let Some(mut log) = self.train.take() else { return Ok(None) };
        log.out.flush()?;
        Ok(Some(log.lines))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal::Journal;

    fn run(seed: u64, tag: &str, on: bool) -> (Option<String>, u64) {
        let params = world::Params { seed, size: 44, people: 16, ..world::Params::default() };
        let mut town = Town::new(&params, Journal::on("test "), None);
        town.life.set_minds(town::minds::Minds::new(town::minds::Config::with(town::minds::Mode::Compare, false), seed, 16));
        town.enable_living();
        town.enable_state();
        let path = std::env::temp_dir().join(format!("trainlog-{tag}-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&path);
        if on {
            town.enable_train_log(path.to_str().unwrap(), seed).unwrap();
        }
        town.run_days(6);
        let n = town.finish_train_log().unwrap();
        let text = std::fs::read_to_string(&path).ok();
        let _ = std::fs::remove_file(&path);
        assert_eq!(n.is_some(), on);
        (text, town.hash())
    }

    #[test]
    fn the_log_holds_the_real_vector_and_the_same_run_writes_the_same_bytes() {
        let (a, _) = run(2, "a", true);
        let (b, _) = run(2, "b", true);
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_eq!(a, b, "the same input gives the same log");
        assert!(a.lines().count() > 20, "{}", a.lines().count());
        let l = a.lines().next().unwrap();
        assert!(l.starts_with("T p") && l.contains(" r"), "{l}");
        // The line reaches past the old 69 places into the summary of the context (places 69 to 137).
        assert!(a.lines().any(|l| l.split(' ').skip(5).any(|t| t.split(':').next().and_then(|i| i.parse::<usize>().ok()).is_some_and(|i| (69..138).contains(&i)))));
        assert!(run(2, "c", false).0.is_none(), "no option, no file");
    }
}
