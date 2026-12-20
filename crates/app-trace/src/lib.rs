//! The commands of `trace`, as functions from the text of a log to the text
//! of an answer, so that they can be tested without files.

use std::collections::BTreeSet;
use std::fmt::Write;

use chronicle::{parse, spell, Complete, Fault, Kind, Log};
use std::io::{self, BufRead};
use kernel::EventId;
mod semantic;
mod bowl;

/// What a bad command prints.
pub const USAGE: &str = "usage: trace <command> FILE [args]\n  check FILE        every line parses, causes point backward (exit 1 on a fault)\n  complete FILE     require a complete ordered run with a valid trailer\n  why FILE #N       the chain of causes of an event, as a tree\n  after FILE #N     everything that followed from an event, as a tree\n  who FILE NAME     every event whose text names the person\n  day FILE N        the events of one day, snapshot first\n  graph FILE [#N]   the graph (or the part around #N) in DOT\n";

/// The answer of a command and its exit code.
pub struct Output {
    pub text: String,
    pub code: u8,
}

fn ok(text: String) -> Result<Output, String> {
    Ok(Output { text, code: 0 })
}

/// Runs one command on the text of a log. `Err` means the command was bad.
pub fn run(command: &str, text: &str, args: &[String]) -> Result<Output, String> {
    if command == "complete" && args.is_empty() {
        return complete(io::Cursor::new(text)).map_err(|error| error.to_string());
    }
    let log = Log::read(text)?;
    let arg = args.first().map(String::as_str);
    match (command, arg) {
        ("check", None) => Ok(check(&log)),
        ("why", Some(n)) => ok(tree(&log, event_arg(&log, n)?, Way::Back)),
        ("after", Some(n)) => ok(tree(&log, event_arg(&log, n)?, Way::Forward)),
        ("who", Some(name)) => ok(who(&log, name)),
        ("day", Some(n)) => ok(day(&log, n.parse().map_err(|_| format!("not a day: {n}"))?)),
        ("graph", None) => ok(graph(&log, None)),
        ("graph", Some(n)) => ok(graph(&log, Some(event_arg(&log, n)?))),
        _ => Err(format!("bad command: {command}")),
    }
}

/// Reads `#N` or `N` and checks that the event exists.
fn event_arg(log: &Log, arg: &str) -> Result<EventId, String> {
    let n: u32 = arg.trim_start_matches('#').parse().map_err(|_| format!("not an event number: {arg}"))?;
    log.get(EventId(n)).map(|e| e.id).ok_or_else(|| format!("no event #{n} in the log"))
}

/// Lists every fault, one per line, and exits 1 when there is any.
fn check(log: &Log) -> Output {
    let faults = log.check();
    let mut text = String::new();
    for f in &faults {
        let _ = writeln!(text, "line {}: {}", f.line, f.message);
    }
    let _ = writeln!(text, "{} events, {} faults", log.events().len(), faults.len());
    Output { text, code: u8::from(!faults.is_empty()) }
}

const MAX_DIAGNOSTICS: usize = 256;
const MAX_LINE_BYTES: usize = 1024 * 1024;

#[derive(Default)]
struct Diagnostics {
    faults: Vec<Fault>,
    total: usize,
}

impl Diagnostics {
    fn push(&mut self, fault: Fault) {
        self.total += 1;
        if self.faults.len() < MAX_DIAGNOSTICS { self.faults.push(fault); }
    }

    fn extend(&mut self, faults: Vec<Fault>) {
        for fault in faults { self.push(fault); }
    }

    fn output(mut self, count: usize) -> Output {
        self.faults.sort_by_key(|f| f.line);
        let mut text = String::new();
        for fault in &self.faults { let _ = writeln!(text, "line {}: {}", fault.line, fault.message); }
        if self.total > self.faults.len() {
            let _ = writeln!(text, "{} additional faults omitted", self.total - self.faults.len());
        }
        let _ = writeln!(text, "{count} events, {} faults", self.total);
        Output { text, code: u8::from(self.total != 0) }
    }
}

/// Validates a completed chronicle as it arrives, retaining only compact
/// incident/talk indexes. I/O and invalid UTF-8 return errors; malformed
/// records fail admission with physical line numbers. Diagnostics and line
/// buffering are bounded even for a large malformed input.
pub fn complete(mut reader: impl BufRead) -> io::Result<Output> {
    let mut structural = Complete::default();
    let mut semantic = semantic::Semantic::default();
    let mut diagnostics = Diagnostics::default();
    let mut bytes = Vec::new();
    let mut line = 0;
    loop {
        bytes.clear();
        let mut seen = false;
        let mut oversized = false;
        loop {
            let available = reader.fill_buf()?;
            if available.is_empty() { break; }
            seen = true;
            let end = available.iter().position(|&b| b == b'\n').map(|i| i + 1);
            let take = end.unwrap_or(available.len());
            let retain = take.min(MAX_LINE_BYTES.saturating_sub(bytes.len()));
            bytes.extend_from_slice(&available[..retain]);
            oversized |= retain != take;
            reader.consume(take);
            if end.is_some() { break; }
        }
        if !seen { break; }
        line += 1;
        if oversized {
            diagnostics.push(Fault { line, message: "line exceeds the 1 MiB validation limit".to_string() });
            continue;
        }
        let raw = std::str::from_utf8(&bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let raw = raw.strip_suffix('\n').unwrap_or(raw).trim_end_matches('\r');
        if raw.trim().is_empty() { continue; }
        if let Some(event) = parse(raw) {
            diagnostics.extend(structural.push(&event, line));
            diagnostics.extend(semantic.push(&event, line));
        } else {
            diagnostics.push(Fault { line, message: "the line does not parse".to_string() });
        }
    }
    let count = structural.len();
    diagnostics.extend(structural.finish());
    semantic.finish(&mut diagnostics);
    Ok(diagnostics.output(count))
}

#[derive(Clone, Copy)]
enum Way {
    Back,
    Forward,
}

fn neighbours(log: &Log, id: EventId, way: Way) -> Vec<EventId> {
    match way {
        Way::Back => log.causes_of(id),
        Way::Forward => log.effects_of(id).to_vec(),
    }
}

/// An indented tree from `start`, walking causes or effects. An event reached
/// a second time is named but not expanded again. The walk uses a stack, so a
/// chain of any length is safe.
fn tree(log: &Log, start: EventId, way: Way) -> String {
    let mut out = String::new();
    let mut seen = BTreeSet::new();
    let mut stack = vec![(start, 0usize)];
    while let Some((id, depth)) = stack.pop() {
        let Some(e) = log.get(id) else {
            let _ = writeln!(out, "{}#{} (missing)", indent(depth), id.0);
            continue;
        };
        let again = !seen.insert(id.0);
        let _ = writeln!(out, "{}{}{}", indent(depth), spell(e), if again { "  (shown above)" } else { "" });
        if !again {
            stack.extend(neighbours(log, id, way).into_iter().rev().map(|n| (n, depth + 1)));
        }
    }
    out
}

/// Two spaces per level, but never more than 40 levels, so a very long chain stays readable.
fn indent(depth: usize) -> String {
    "  ".repeat(depth.min(40))
}

/// Whether `name` stands in `text` as a whole word, ignoring case.
fn has_word(text: &str, name: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w.eq_ignore_ascii_case(name))
}

fn who(log: &Log, name: &str) -> String {
    let mut out = String::new();
    for e in log.events().iter().filter(|e| has_word(&e.text, name)) {
        let _ = writeln!(out, "{}", spell(e));
    }
    out
}

/// The snapshot lines of the day, then the other events of the day.
fn day(log: &Log, n: u64) -> String {
    let today: Vec<_> = log.events().iter().filter(|e| e.at.day() == n).collect();
    let mut out = String::new();
    for e in today.iter().filter(|e| e.kind == Kind::Snap) {
        let _ = writeln!(out, "{}", spell(e));
    }
    for e in today.iter().filter(|e| e.kind != Kind::Snap) {
        let _ = writeln!(out, "{}", spell(e));
    }
    out
}

/// Every event that leads to `id` or follows from it, with `id` itself.
fn around(log: &Log, id: EventId) -> BTreeSet<u32> {
    let mut all = BTreeSet::new();
    all.insert(id.0);
    for way in [Way::Back, Way::Forward] {
        // One visited set per direction: each node is expanded at most once, so a self-reference or a cycle ends.
        let mut seen = BTreeSet::new();
        seen.insert(id.0);
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            for next in neighbours(log, n, way) {
                if seen.insert(next.0) {
                    stack.push(next);
                }
            }
        }
        all.extend(seen);
    }
    all
}

fn label(e: &chronicle::Event) -> String {
    let mut text = format!("#{} {}", e.id.0, e.kind.word());
    if !e.text.is_empty() {
        text.push(' ');
        text.extend(e.text.chars().take(60));
    }
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

fn graph(log: &Log, around_id: Option<EventId>) -> String {
    let keep = around_id.map(|id| around(log, id));
    let wanted = |id: u32| keep.as_ref().is_none_or(|k| k.contains(&id));
    let mut out = String::from("digraph chronicle {\n");
    for e in log.events().iter().filter(|e| wanted(e.id.0)) {
        let _ = writeln!(out, "  n{} [label=\"{}\"];", e.id.0, label(e));
    }
    for e in log.events().iter().filter(|e| wanted(e.id.0)) {
        for c in log.causes_of(e.id).into_iter().filter(|c| wanted(c.0)) {
            let _ = writeln!(out, "  n{} -> n{};", c.0, e.id.0);
        }
    }
    out.push_str("}\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The packet's example: a lie told, overheard, passed on, refuted, trust falling.
    const LIE: &str = "\
#0 d60 12:00 - RUN seed:1 size:44
#1 d60 12:00 - SNAP mood:26/31/22 stores:140
#2 d60 12:01 - SNAP person vad p0 tension:16
#3 d60 12:02 p0 KEY Z
#4 d60 12:03 p0 MOVE you vad tell plain did(you hunt boar p4 d60) because:#3
#5 d60 12:03 p0 HEARD bedre because:#4
#6 d60 12:03 p0 OP BELIEVE vad did(you hunt boar p4 d60) +20 because:#4
#7 d60 15:40 p7 MOVE bedre edda tell plain did(you hunt boar p4 d60) because:#5
#8 d60 15:41 p7 WORLD the boar is seen near the stalls
#9 d60 15:42 p7 REFUTED edda did(you hunt boar p4 d60) liar:you because:#7,#8
#10 d60 15:42 p7 OP REL edda you trust -12 [0>-12] because:#9
#11 d61 07:00 - SNAP mood:20/31/22 stores:136
";

    fn go(cmd: &str, args: &[&str]) -> Output {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        run(cmd, LIE, &args).unwrap()
    }

    #[test]
    fn why_from_the_last_trust_loss_reaches_the_lie() {
        let out = go("why", &["#10"]).text;
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[0].starts_with("#10 "));
        assert!(lines[1].starts_with("  #9 "));
        assert!(out.contains("      #4 d60 12:03 p0 MOVE you vad tell"), "{out}");
        assert!(out.contains("#3 d60 12:02 p0 KEY Z"), "{out}");
        assert!(out.contains("#8 d60 15:41"), "the second cause too: {out}");
        let first_root = lines.iter().position(|l| l.trim_start().starts_with("#3 ")).unwrap();
        assert!(first_root > 1);
    }

    #[test]
    fn why_marks_an_event_shown_twice() {
        let text = "#0 d1 00:00 - RUN\n#1 d1 00:00 - WORLD a because:#0\n#2 d1 00:00 - WORLD b because:#1,#0\n";
        let out = run("why", text, &["#2".to_string()]).unwrap().text;
        assert_eq!(out.matches("(shown above)").count(), 1, "{out}");
    }

    #[test]
    fn after_follows_the_effects() {
        let out = go("after", &["3"]).text;
        assert!(out.contains("#10 "));
        assert!(!out.contains("#8 "));
        assert!(out.lines().next().unwrap().starts_with("#3 "));
    }

    #[test]
    fn who_matches_whole_words_ignoring_case() {
        let out = go("who", &["EDDA"]).text;
        assert_eq!(out.lines().count(), 3);
        assert_eq!(go("who", &["ed"]).text, "");
        assert_eq!(go("who", &["boar"]).text.lines().count(), 5);
    }

    #[test]
    fn day_puts_the_snapshots_first() {
        let out = go("day", &["60"]).text;
        let kinds: Vec<&str> = out.lines().map(|l| l.split(' ').nth(4).unwrap()).collect();
        assert_eq!(&kinds[..2], ["SNAP", "SNAP"]);
        assert_eq!(kinds.len(), 11);
        assert_eq!(go("day", &["61"]).text.lines().count(), 1);
    }

    #[test]
    fn graph_whole_and_around() {
        let all = go("graph", &[]).text;
        assert!(all.starts_with("digraph chronicle {") && all.contains("n7 -> n9;"));
        let part = go("graph", &["#5"]).text;
        assert!(part.contains("n3 -> n4;") && part.contains("n9 -> n10;"));
        assert!(!part.contains("n8 [") || part.contains("n8 -> n9"), "{part}");
        assert!(!part.contains("n1 ["));
    }

    /// `around` of the root of an inconsistent log must end: the old version expanded the root again at every visit.
    #[test]
    fn graph_around_ends_on_a_self_reference_and_on_a_cycle() {
        let selfref = "#0 d1 00:00 - RUN\n#1 d1 00:00 - WORLD a because:#0,#1\n#2 d1 00:00 - WORLD b because:#1\n";
        let part = run("graph", selfref, &["1".to_string()]).unwrap().text;
        assert!(part.contains("n0 [") && part.contains("n1 [") && part.contains("n2 ["), "{part}");
        assert!(part.contains("n1 -> n1;") && part.contains("n0 -> n1;") && part.contains("n1 -> n2;"), "{part}");
        let cycle = "#0 d1 00:00 - RUN\n#1 d1 00:00 - WORLD a because:#2\n#2 d1 00:00 - WORLD b because:#1\n#3 d1 00:00 - WORLD c because:#0\n";
        let part = run("graph", cycle, &["#1".to_string()]).unwrap().text;
        assert!(part.contains("n1 [") && part.contains("n2 [") && !part.contains("n3 ["), "{part}");
        assert!(part.contains("n1 -> n2;") && part.contains("n2 -> n1;"), "{part}");
    }

    #[test]
    fn graph_around_visits_converging_paths_once_and_keeps_ancestors_and_descendants_only() {
        // 0 -> 1 -> 3, 0 -> 2 -> 3 (a diamond), 3 -> 4; 5 is a sibling branch of 4 and not around 1.
        let text = "#0 d1 00:00 - RUN\n#1 d1 00:00 - WORLD a because:#0\n#2 d1 00:00 - WORLD b because:#0\n\
                    #3 d1 00:00 - WORLD c because:#1,#2\n#4 d1 00:00 - WORLD d because:#3\n#5 d1 00:00 - WORLD e because:#2\n";
        let part = run("graph", text, &["#3".to_string()]).unwrap().text;
        for kept in ["n0 [", "n1 [", "n2 [", "n3 [", "n4 ["] {
            assert_eq!(part.matches(kept).count(), 1, "{kept}: {part}");
        }
        assert!(!part.contains("n5 ["), "a sibling is neither a cause nor an effect: {part}");
        assert_eq!(part.matches("n0 -> n1;").count(), 1);
        assert_eq!(part.matches("n2 -> n3;").count(), 1);
    }

    #[test]
    fn check_reports_faults_and_exit_code() {
        assert_eq!(go("check", &[]).code, 0);
        let bad = "#0 d1 00:00 - RUN\n#1 d1 00:00 p1 MOVE a\ngarbage\n#2 d1 00:00 - WORLD x because:#2\n";
        let out = run("check", bad, &[]).unwrap();
        assert_eq!(out.code, 1);
        assert!(out.text.contains("line 2:") && out.text.contains("line 3:") && out.text.contains("line 4:"), "{}", out.text);
    }

    #[test]
    fn bad_commands_are_refused() {
        let a = |s: &str| vec![s.to_string()];
        assert!(run("why", LIE, &[]).is_err());
        assert!(run("why", LIE, &a("#99")).is_err());
        assert!(run("why", LIE, &a("x")).is_err());
        assert!(run("day", LIE, &a("x")).is_err());
        assert!(run("dance", LIE, &[]).is_err());
        assert!(run("check", "", &[]).is_err());
    }

    #[test]
    fn a_long_chain_does_not_overflow() {
        let mut text = String::from("#0 d1 00:00 - RUN\n");
        for i in 1..50_000 {
            text.push_str(&format!("#{i} d1 00:00 - WORLD x because:#{}\n", i - 1));
        }
        let out = run("why", &text, &["#49999".to_string()]).unwrap().text;
        assert_eq!(out.lines().count(), 50_000);
    }

    const COMPLETE: &str = "#0 d1 00:00 - RUN seed:1\n#1 d1 00:00 - WORLD shock fright incident:7\n#2 d1 00:00 - WORLD news a b incident:7 because:#1\n#3 d1 00:00:01 - WORLD talk a b\n#4 d1 00:00:01 - MOVE b a tell plain attack() because:#3,#2\n#5 d1 00:01 - END hash:0123456789abcdef events:6\n";

    fn streamed(text: &str) -> Output {
        // Tiny buffers force CRLF, multibyte and record boundaries to cross
        // separate fill_buf calls, as they do with a file or pipe.
        complete(io::BufReader::with_capacity(3, io::Cursor::new(text))).unwrap()
    }

    #[test]
    fn complete_reader_and_in_memory_command_have_identical_results() {
        assert_eq!(streamed(COMPLETE).text, "6 events, 0 faults\n");
        let prefix = COMPLETE.lines().take(5).collect::<Vec<_>>().join("\n");
        let cases = [
            COMPLETE.to_string(), COMPLETE.replace('\n', "\r\n"), COMPLETE.trim_end().to_string(),
            String::new(), "\n  \r\n".to_string(), prefix,
            COMPLETE.replace("#2", "#1"), COMPLETE.replace("#2", "#9"),
            COMPLETE.replace("events:6", "events:5"), COMPLETE.replace("#0 d1 00:00 - RUN", "#0 d1 00:00 - KEY"),
            COMPLETE.replace("WORLD talk a b", "WORLD talk a c"),
            COMPLETE.replace("00:00:01 - MOVE", "00:00:02 - MOVE"),
            COMPLETE.replace("news a b incident:7", "news a b incident:8"),
            COMPLETE.replace(" incident:7", ""),
            COMPLETE.replace("WORLD news a b incident:7 because:#1", "WORLD shock fright incident:7"),
            format!("{COMPLETE}nonsense\n"),
            format!("{COMPLETE}#6 d1 00:01 - END hash:0123456789abcdef events:7\n"),
        ];
        for (i, text) in cases.iter().enumerate() {
            let stream = streamed(text);
            let memory = run("complete", text, &[]).unwrap();
            assert_eq!(stream.code, memory.code, "case {i}");
            assert_eq!(stream.text, memory.text, "case {i}");
            assert_eq!(stream.code, u8::from(i > 2), "case {i}: {}", stream.text);
        }
    }

    #[test]
    fn complete_reports_physical_lines_and_accepts_unicode_record_text() {
        let text = COMPLETE.replace("seed:1", "seed:1 annotation:café").replace("\n#3", "\n\r\n#3");
        assert_eq!(streamed(&text).code, 0);
        let bad = text.replace("#3 d1", "nonsense\r\n#3 d1");
        let out = streamed(&bad);
        assert_eq!(out.code, 1);
        assert!(out.text.contains("line 5: the line does not parse"), "{}", out.text);
        assert_eq!(streamed(&COMPLETE.replace("#1 d1", " #1 d1")).code, 1, "leading spaces keep their previous parse behavior");
    }

    #[test]
    fn complete_propagates_io_and_invalid_utf8_failures() {
        struct Broken { initial: io::Cursor<Vec<u8>> }
        impl io::Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> { unreachable!() }
        }
        impl BufRead for Broken {
            fn fill_buf(&mut self) -> io::Result<&[u8]> {
                if self.initial.position() as usize == self.initial.get_ref().len() {
                    Err(io::Error::other("injected read failure"))
                } else { self.initial.fill_buf() }
            }
            fn consume(&mut self, amount: usize) { self.initial.consume(amount); }
        }
        let error = complete(Broken { initial: io::Cursor::new(COMPLETE.as_bytes().to_vec()) }).err().unwrap();
        assert!(error.to_string().contains("injected read failure"));
        let error = complete(io::Cursor::new(b"#0 d1 00:00 - RUN \xff\n")).err().unwrap();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn complete_bounds_diagnostics_and_oversized_line_storage() {
        let bad = "broken\n".repeat(10_000);
        let out = streamed(&bad);
        assert_eq!(out.code, 1);
        assert!(out.text.lines().count() <= MAX_DIAGNOSTICS + 2);
        assert!(out.text.contains("additional faults omitted"));
        assert!(out.text.ends_with("0 events, 10002 faults\n"), "{}", out.text);
        let large = format!("{}\n{COMPLETE}", "x".repeat(MAX_LINE_BYTES + 100));
        let out = complete(io::Cursor::new(large)).unwrap();
        assert_eq!(out.code, 1);
        assert!(out.text.contains("line 1: line exceeds the 1 MiB validation limit"));
        assert!(out.text.contains("6 events,"), "parsing continues after oversized lines");
    }
}

pub mod speech;

/// Writes the portion following `text=` in a speech record.
pub fn speech_payload(text: &str, motive: Option<&str>) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out.push('"');
    if let Some(motive) = motive {
        out.push_str(" motive=");
        out.push_str(motive);
    }
    out
}
