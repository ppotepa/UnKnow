//! `talk-report <log>`: the typed talk of a run's journal, each line with its replies, and the totals by kind.

use chronicle::{Event, Kind, Log};
use town::trace::ReplyKind;

/// The fields of one journal line of typed talk.
struct Talk<'a> {
    words: Vec<&'a str>,
    said: &'a str,
}

impl<'a> Talk<'a> {
    /// The line as typed talk whose third word is `what`: "say" for a sent line, "reply" for an answer.
    fn of(e: &'a Event, what: &str) -> Option<Talk<'a>> {
        if e.kind != Kind::Move {
            return None;
        }
        let (head, said) = e.text.split_once(" said:\"")?;
        let words: Vec<&str> = head.split_whitespace().collect();
        (words.get(2) == Some(&what)).then(|| Talk { words, said: said.strip_suffix('"').unwrap_or(said) })
    }

    /// The value of a `key:value` word, or "-".
    fn field(&self, key: &str) -> &str {
        self.words.iter().find_map(|w| w.strip_prefix(key).and_then(|v| v.strip_prefix(':'))).unwrap_or("-")
    }
}

/// Whether an act, as the journal spells it, asks something of the listener (the acts of `town::trace::asks`).
fn demands(act: &str) -> bool {
    act.starts_with("AskWh") || matches!(act, "AskIf" | "Request" | "Offer" | "Promise" | "Propose" | "Warn")
}

/// The number, day and time of an event, as the log spells them.
fn stamp(e: &Event) -> String {
    chronicle::spell(e).split_whitespace().take(3).collect::<Vec<_>>().join(" ")
}

/// The report of a journal.
pub fn report(log: &Log) -> String {
    let mut out = String::new();
    let (mut lines, mut replies, mut unanswered, mut acknowledged) = (0usize, 0usize, 0usize, 0usize);
    let mut kinds = [0usize; ReplyKind::ALL.len()];
    for e in log.events() {
        let Some(line) = Talk::of(e, "say") else { continue };
        lines += 1;
        out.push_str(&format!(
            "{} you>{} \"{}\" | read={} graph={} act={} root={} unknown={}\n",
            stamp(e), line.words[1], line.said, line.field("read"), line.field("graph"), line.field("act"), line.field("root"), line.field("unknown"),
        ));
        let mut answered = false;
        for reply in log.effects_of(e.id).iter().filter_map(|&id| log.get(id)) {
            let Some(talk) = Talk::of(reply, "reply") else { continue };
            answered = true;
            replies += 1;
            let kind = talk.field("kind");
            if let Some(k) = ReplyKind::ALL.iter().position(|k| k.word() == kind) {
                kinds[k] += 1;
            }
            if kind == ReplyKind::Acknowledgement.word() && demands(line.field("act")) {
                acknowledged += 1;
            }
            out.push_str(&format!(
                "  #{} {} {kind} basis={} attention={} \"{}\"\n",
                reply.id.0, talk.words[0], talk.field("basis"), talk.field("attention"), talk.said,
            ));
        }
        if !answered {
            unanswered += 1;
            out.push_str("  (no reply)\n");
        }
    }
    out.push_str(&format!("totals: lines {lines}, replies {replies}, no-reply {unanswered}\n"));
    for (kind, count) in ReplyKind::ALL.iter().zip(kinds) {
        out.push_str(&format!("kind {} {count}\n", kind.word()));
    }
    out.push_str(&format!("acknowledged-a-demand {acknowledged}\n"));
    out
}

/// Reads the log at the one path given and prints its report.
pub fn main(args: Vec<String>) -> std::io::Result<()> {
    let [path] = args.as_slice() else { return Err(std::io::Error::other("expected one log path")) };
    let log = Log::read(&std::fs::read_to_string(path)?).map_err(std::io::Error::other)?;
    print!("{}", report(&log));
    Ok(())
}
