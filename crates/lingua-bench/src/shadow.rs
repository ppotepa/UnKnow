//! `lingua-bench --shadow OUT_DIR [--switch NAME]...`: the old route and the newer routes side by side.
//!
//! The English engine has routes that the game leaves off. This tool reads every line of the corpora with every
//! switch off and again with one switch on (and with all on), and lists each line the two readings differ on.
//! Nothing is switched on for the game: a switch is set around one read and restored after it.
//!
//! The switches are all thread-local except the composer's, which `from-grammar` needs on to be heard at all and which is
//! global (a lock keeps two runs of this tool in one process apart; other code that reads the composer would still see
//! it while a run goes on). `native` (`graph::bind`) and `scope` (`turns::scope`) have no setter outside `lingua`, so they
//! are named here and not run.

use super::{dev_corpus, DEV_CORPUS, READ_AT};
use lingua::english::composition::set_graph_children;
use lingua::english::dialogue::set_message;
use lingua::english::port::English;
use lingua::english::read::set_graph_first;
use lingua::english::{composer_on, set_composer, set_from_grammar, Engine, LanguageContext, LanguageEngine};
use lingua::mcl::{Context, Manner, Message, Register};
use lingua::plan::{LanguagePort, Standing};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::sync::Mutex;

/// The route switches this tool knows by name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Native,
    GraphFirst,
    GraphChildren,
    Message,
    Scope,
    FromGrammar,
}

/// The names, in the order of the packet.
pub const NAMES: [&str; 6] = ["native", "graph-first", "graph-children", "message", "scope", "from-grammar"];

const ALL: [Switch; 6] = [Switch::Native, Switch::GraphFirst, Switch::GraphChildren, Switch::Message, Switch::Scope, Switch::FromGrammar];

impl Switch {
    pub fn name(self) -> &'static str {
        NAMES[ALL.iter().position(|s| *s == self).unwrap_or(0)]
    }

    pub fn parse(name: &str) -> Option<Switch> {
        NAMES.iter().position(|n| *n == name).map(|i| ALL[i])
    }

    /// Whether `lingua` gives a setter this crate can call.
    pub fn reachable(self) -> bool {
        !matches!(self, Switch::Native | Switch::Scope)
    }

    fn set(self, on: bool) {
        match self {
            Switch::GraphFirst => set_graph_first(on),
            Switch::GraphChildren => set_graph_children(on),
            Switch::Message => set_message(on),
            Switch::FromGrammar => set_from_grammar(on),
            Switch::Native | Switch::Scope => {}
        }
    }
}

/// A line to read and where it came from (`baseline:S001`, `dev:D001`, `mcl-examples:E01`, `examples:function/greeting`,
/// `dialogs:basic.txt`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub source: String,
    pub text: String,
}

/// One table row of one switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub source: String,
    pub line: String,
    pub verdict: &'static str,
    pub off: String,
    pub on: String,
}

/// The table of one switch (or `all`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub rows: Vec<Row>,
}

/// Every line of the corpora, once, in a stable order: the baseline, the development corpus, the worked examples of
/// `docs/mcl-examples.txt`, the example column of `languages/en/examples.tsv`, then the player lines of
/// `docs/dialogs/*.txt`. `root` is the repository root.
pub fn collect_lines(root: &Path) -> io::Result<Vec<Line>> {
    let mut all: Vec<Line> = Vec::new();
    let tsv = fs::read_to_string(root.join("docs/chat-english-baseline.tsv"))?;
    for (i, row) in tsv.lines().skip(1).enumerate() {
        all.push(Line { source: format!("baseline:S{:03}", i + 1), text: row.split('\t').nth(1).unwrap_or("").to_string() });
    }
    for (id, text) in dev_corpus(&fs::read_to_string(root.join(DEV_CORPUS))?)? {
        all.push(Line { source: format!("dev:{id}"), text });
    }
    for e in super::compose::examples(&fs::read_to_string(root.join("docs/mcl-examples.txt"))?)? {
        all.push(Line { source: format!("mcl-examples:{}", e.id), text: e.english });
    }
    let tsv = fs::read_to_string(root.join("languages/en/examples.tsv"))?;
    for row in tsv.lines().skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        if let (Some(id), Some(line)) = (f.get(1), f.get(3)) {
            all.push(Line { source: format!("examples:{id}"), text: (*line).to_string() });
        }
    }
    let mut files: Vec<_> = fs::read_dir(root.join("docs/dialogs"))?.filter_map(Result::ok).map(|e| e.path()).collect();
    files.sort();
    for path in files {
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(str::to_string) else { continue };
        if !name.ends_with(".txt") || name.ends_with(".expect.txt") {
            continue;
        }
        for row in fs::read_to_string(&path)?.lines() {
            // A player line is `say`, `tell`, `follow`, or a `t` / `f` line of an intent; a `{slot}` is a template.
            let text = ["say ", "tell ", "follow ", "t ", "f "].iter().find_map(|p| row.strip_prefix(p));
            if let Some(text) = text.map(str::trim).filter(|t| !t.is_empty() && !t.contains('{')) {
                all.push(Line { source: format!("dialogs:{name}"), text: text.to_string() });
            }
        }
    }
    let mut seen = BTreeSet::new();
    all.retain(|l| !l.text.is_empty() && l.text != "-" && seen.insert(l.text.clone()));
    Ok(all)
}

/// What one reading of a line gave.
struct Read {
    read: bool,
    text: String,
    /// The first message of the reading, for the speaking comparison.
    message: Option<Message>,
}

fn one_line(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

/// Reads a line through the analysis (the call the bench's reports use) and through the port's turn reading.
fn read_line(line: &str, cx: &LanguageContext) -> Read {
    let analysis = Engine.analyze(line, cx);
    let (mut read, mut message) = (false, None);
    let mut text = match analysis.readings.first() {
        None => "analyze: - (no reading)".to_string(),
        Some(r) => {
            let (m, lost) = lingua::english::speech::heard(r);
            read = r.confidence >= READ_AT;
            let lost_text = if lost.0.is_empty() { String::new() } else { format!(" lost: {}", lost.0.join(", ")) };
            if read && lost.0.is_empty() && m.validate().is_ok() {
                message = Some(m.clone());
            }
            format!("analyze: {:?} {}{lost_text}", r.utt.act, m.spell())
        }
    };
    let turns = English::new(cx).read_turn(line, &Context::default());
    let standing = turns.standing();
    text.push_str(&format!(" || turns: {standing:?}"));
    for turn in &turns.turns {
        let moves: Vec<String> = turn.moves.iter().map(|m| format!("{:?} {}", m.scope, m.meaning.spell())).collect();
        text.push_str(&format!(" [{}: {}]", turn.confidence, moves.join(" ; ")));
    }
    if standing == Standing::Read {
        read = true;
        message = turns.turns.iter().flat_map(|t| &t.moves).map(|m| m.meaning.clone()).find(|m| m.validate().is_ok()).or(message);
    }
    Read { read, text: one_line(&text), message }
}

/// Reads with the given switches on, restoring them after, whatever the engine does.
fn read_with(on: &[Switch], line: &str, cx: &LanguageContext) -> Read {
    for s in on {
        s.set(true);
    }
    let got = catch_unwind(AssertUnwindSafe(|| read_line(line, cx)));
    for s in on {
        s.set(false);
    }
    got.unwrap_or(Read { read: false, text: "panic".to_string(), message: None })
}

/// The wording of a message through the port, with the switches given on.
fn word_with(on: &[Switch], message: &Message, cx: &LanguageContext) -> Option<String> {
    let manner = Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: false };
    for s in on {
        s.set(true);
    }
    let got = catch_unwind(AssertUnwindSafe(|| English::new(cx).word(message, &Context::default(), manner)));
    for s in on {
        s.set(false);
    }
    got.ok().flatten().map(|w| one_line(&format!("{}{}", w.text, if w.lost.is_empty() { String::new() } else { format!(" lost: {:?}", w.lost) })))
}

fn verdict(off: Option<&Read>, on: Option<&Read>, off_text: &str, on_text: &str) -> &'static str {
    match (off.is_some_and(|r| r.read), on.is_some_and(|r| r.read)) {
        (true, true) => if off_text == on_text { "same" } else { "differs" },
        (true, false) => "only-off",
        (false, true) => "only-on",
        (false, false) => "neither",
    }
}

/// Serialises the composer, which is global, between runs in one process.
static COMPOSER_LOCK: Mutex<()> = Mutex::new(());

/// The tables, one for each of the `switches` alone and (when more than one is given) one for all of them together.
/// A switch with no setter out of `lingua` gives no table.
pub fn tables(lines: &[Line], switches: &[Switch]) -> Vec<Table> {
    let cx = LanguageContext::everything();
    let reach: Vec<Switch> = switches.iter().copied().filter(|s| s.reachable()).collect();
    let off: Vec<Read> = lines.iter().map(|l| read_with(&[], &l.text, &cx)).collect();
    let mut sets: Vec<(String, Vec<Switch>)> = reach.iter().map(|s| (s.name().to_string(), vec![*s])).collect();
    if reach.len() > 1 {
        sets.push(("all".to_string(), reach.clone()));
    }
    let mut out = Vec::new();
    for (name, set) in sets {
        let reads: Vec<Switch> = set.iter().copied().filter(|s| *s != Switch::FromGrammar).collect();
        let speaks = set.contains(&Switch::FromGrammar);
        let mut rows = Vec::new();
        for (line, before) in lines.iter().zip(&off) {
            let (verdict_, a, b) = if set == [Switch::FromGrammar] {
                // Only the wording differs: word what was read, with the switch off and on.
                let (a, b) = speech(before, &cx);
                let v = verdict_of_words(&a, &b);
                (v, a.unwrap_or_else(|| "-".to_string()), b.unwrap_or_else(|| "-".to_string()))
            } else {
                let after = read_with(&reads, &line.text, &cx);
                let mut v = verdict(Some(before), Some(&after), &before.text, &after.text);
                let (mut a, mut b) = (before.text.clone(), after.text.clone());
                if speaks && v == "same" {
                    // The reads agree; the speaking of what was read may still differ.
                    let (wa, wb) = speech(before, &cx);
                    if wa != wb {
                        v = "differs";
                        a = format!("{a} => said: {}", wa.unwrap_or_else(|| "-".to_string()));
                        b = format!("{b} => said: {}", wb.unwrap_or_else(|| "-".to_string()));
                    }
                }
                (v, a, b)
            };
            rows.push(Row { source: line.source.clone(), line: one_line(&line.text), verdict: verdict_, off: a, on: b });
        }
        out.push(Table { name, rows });
    }
    out
}

fn verdict_of_words(a: &Option<String>, b: &Option<String>) -> &'static str {
    match (a, b) {
        (Some(x), Some(y)) => if x == y { "same" } else { "differs" },
        (Some(_), None) => "only-off",
        (None, Some(_)) => "only-on",
        (None, None) => "neither",
    }
}

/// The wording of what was read, with `from-grammar` off and on, under the composer the town uses.
fn speech(read: &Read, cx: &LanguageContext) -> (Option<String>, Option<String>) {
    let Some(m) = read.message.as_ref().filter(|_| read.read) else { return (None, None) };
    let _lock = COMPOSER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let was = composer_on();
    set_composer(true);
    let a = word_with(&[], m, cx);
    let b = word_with(&[Switch::FromGrammar], m, cx);
    set_composer(was);
    (a, b)
}

const SHOWN: usize = 20;

impl Table {
    pub fn tsv(&self) -> String {
        let mut s = String::from("source\tline\tverdict\toff\ton\n");
        for r in &self.rows {
            s.push_str(&row_text(r));
            s.push('\n');
        }
        s
    }

    fn count(&self, v: &str) -> usize {
        self.rows.iter().filter(|r| r.verdict == v).count()
    }
}

fn row_text(r: &Row) -> String {
    format!("{}\t{}\t{}\t{}\t{}", r.source, r.line, r.verdict, r.off, r.on)
}

const VERDICTS: [&str; 5] = ["same", "differs", "only-off", "only-on", "neither"];

/// `shadow-summary.txt`: per table the five counts and the first twenty of each kind of difference, then the counts by source.
pub fn summary(tables: &[Table], lines: usize, skipped: &[Switch]) -> String {
    let mut s = format!("shadow: {lines} lines, each read with every switch off and with the switch on\n");
    for k in skipped {
        s.push_str(&format!("not run: {} (no setter reachable from outside lingua)\n", k.name()));
    }
    s.push_str("from-grammar compares the wording of what is read (switches off), through the port, under the composer\n");
    for t in tables {
        s.push_str(&format!("\n== {}\n", t.name));
        let counts: Vec<String> = VERDICTS.iter().map(|v| format!("{v} {}", t.count(v))).collect();
        s.push_str(&format!("{}\n", counts.join(", ")));
        for v in ["differs", "only-off", "only-on"] {
            let shown: Vec<&Row> = t.rows.iter().filter(|r| r.verdict == v).take(SHOWN).collect();
            if shown.is_empty() {
                continue;
            }
            s.push_str(&format!("-- first {} of {v}\n", shown.len()));
            for r in shown {
                s.push_str(&row_text(r));
                s.push('\n');
            }
        }
    }
    s.push_str("\n== by source\n");
    for t in tables {
        let mut by: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
        for r in &t.rows {
            let kind = r.source.split(':').next().unwrap_or("");
            let i = VERDICTS.iter().position(|v| *v == r.verdict).unwrap_or(0);
            by.entry(kind).or_default()[i] += 1;
        }
        for (kind, n) in by {
            let counts: Vec<String> = VERDICTS.iter().zip(n).map(|(v, n)| format!("{v} {n}")).collect();
            s.push_str(&format!("{}\t{kind}\t{}\n", t.name, counts.join(", ")));
        }
    }
    s
}

/// Runs the tool: reads the corpora under `root`, writes `shadow-<switch>.tsv` and `shadow-summary.txt` into `out`,
/// and gives the summary text. No `names` means every switch.
pub fn run(root: &Path, out: &Path, names: &[String]) -> Result<String, String> {
    let mut switches = Vec::new();
    for n in names {
        switches.push(Switch::parse(n).ok_or_else(|| format!("unknown switch \"{n}\": use {}", NAMES.join(", ")))?);
    }
    if switches.is_empty() {
        switches.extend(ALL);
    }
    let lines = collect_lines(root).map_err(|e| format!("cannot read the corpus: {e}"))?;
    let tables = tables(&lines, &switches);
    let skipped: Vec<Switch> = switches.iter().copied().filter(|s| !s.reachable()).collect();
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    for t in &tables {
        fs::write(out.join(format!("shadow-{}.tsv", t.name)), t.tsv()).map_err(|e| format!("cannot write: {e}"))?;
    }
    let text = summary(&tables, lines.len(), &skipped);
    fs::write(out.join("shadow-summary.txt"), &text).map_err(|e| format!("cannot write: {e}"))?;
    Ok(text)
}
