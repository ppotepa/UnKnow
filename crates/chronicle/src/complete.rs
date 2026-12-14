//! Incremental structural checks for a finished run.
//! In a contiguous sequence, every ID below the next expected ID is present.
//! This lets the reader check causal references without retaining events.

use crate::{Event, Fault, Kind};
use kernel::{EventId, GameTime};

/// Feed parsed events in file order. The caller reports unreadable lines
/// separately, since this checker neither reads files nor owns their text.
#[derive(Default)]
pub struct Complete {
    count: usize,
    last_line: usize,
    last_time: GameTime,
    runs: usize,
    ends: usize,
}

impl Complete {
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn push(&mut self, e: &Event, line: usize) -> Vec<Fault> {
        let mut faults = Vec::new();
        let mut fault = |message: &str| faults.push(Fault { line, message: message.to_owned() });
        if self.is_empty() && (e.kind != Kind::Run || e.id != EventId(0)) {
            fault("a complete run must start with RUN #0");
        }
        if self.ends > 0 {
            fault("END must be the last event");
        }
        if usize::try_from(e.id.0).ok() != Some(self.count) {
            fault("event IDs must be contiguous from zero");
        }
        if e.at < self.last_time {
            fault("event time goes backwards");
        }
        if !e.kind.may_be_root() && e.causes[0].is_none() {
            fault(&format!("{} #{} names no cause", e.kind.word(), e.id.0));
        }
        for cause in e.causes.iter().flatten() {
            if cause.0 >= e.id.0 {
                fault(&format!("cause #{} of #{} is not earlier", cause.0, e.id.0));
            }
        }
        self.count += 1;
        self.last_line = line;
        self.last_time = e.at;
        if e.kind == Kind::Run {
            self.runs += 1;
        }
        if e.kind == Kind::End {
            self.ends += 1;
            let fields = |prefix| e.text.split_whitespace().filter_map(move |s| s.strip_prefix(prefix));
            let mut counts = fields("events:");
            if counts.next().and_then(|s| s.parse::<usize>().ok()) != Some(self.count) || counts.next().is_some() {
                fault("END events count must match the complete log including END");
            }
            let mut hashes = fields("hash:");
            if !hashes.next().is_some_and(|s| s.len() == 16 && s.bytes().all(|b| b.is_ascii_hexdigit()))
                || hashes.next().is_some() {
                fault("END must contain one 16-digit hexadecimal hash");
            }
        }
        faults
    }

    pub fn finish(self) -> Vec<Fault> {
        let mut faults = Vec::new();
        if self.runs != 1 {
            faults.push(Fault { line: 1, message: "a complete run must contain exactly one RUN".into() });
        }
        if self.ends != 1 {
            faults.push(Fault { line: self.last_line.max(1), message: "a complete run must contain exactly one END".into() });
        }
        faults
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    fn errors(lines: &[&str]) -> Vec<Fault> {
        let mut check = Complete::default();
        let mut out = Vec::new();
        for (i, s) in lines.iter().enumerate() {
            out.extend(check.push(&parse(s).unwrap(), i + 1));
        }
        assert_eq!(check.len(), lines.len());
        out.extend(check.finish());
        out
    }

    #[test]
    fn only_a_contiguous_finished_causal_history_passes() {
        let start = "#0 d1 00:00 - RUN seed:1";
        let action = "#1 d1 00:00 - MOVE a b because:#0";
        let end = "#2 d1 00:00 - END hash:0000000000000001 events:3";
        assert!(errors(&[start, action, end]).is_empty());
        assert_eq!(errors(&[]).len(), 2);
        for bad in [
            "#1 d1 00:00 - MOVE a b",
            "#1 d1 00:00 - MOVE a b because:#1",
            "#1 d1 00:00 - MOVE a b because:#0,#2",
            "#3 d1 00:00 - MOVE a b because:#2",
            "#1 d0 23:59:59 - MOVE a b because:#0",
        ] {
            assert_eq!(errors(&[start, bad, end])[0].line, 2, "{bad}");
        }
        assert_eq!(errors(&[start, action, end, action])[0].line, 4);
    }
}
