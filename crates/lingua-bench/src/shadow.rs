//! `lingua-bench --shadow OUT_DIR [--switch NAME]...`: the old route and the newer routes side by side.
//!
//! The English engine has routes that the game leaves off. This tool reads every line of the corpora with every
//! switch off and again with one switch on (and with all on), and lists each line the two readings differ on.
//! Nothing is switched on for the game: a switch is set around one read and restored after it.
//!
//! The switches are all thread-local except the composer's, which `from-grammar` needs on to be heard at all and which is
//! global (a lock keeps two runs of this tool in one process apart; other code that reads the composer would still see
//! it while a run goes on).
//!
//! A difference is named by its kind (`kind.rs`), decided on the typed messages and weights, and by the reader that gave
//! the best message on each side (`reader.rs`). `report.rs` holds the tables and the two summaries.

mod kind;
mod reader;
mod report;

pub use kind::{Kind, Sub};
pub use report::{decide, summary, Row, Table};

use super::{dev_corpus, DEV_CORPUS, READ_AT};
pub use kind::Keyed;
use kind::classify;
use reader::Route;
use lingua::english::composition::{graph_children, set_graph_children};
use lingua::english::dialogue::{message_on, set_message};
use lingua::english::graph::{native, set_native};
use lingua::english::port::English;
use lingua::english::read::{graph_first, set_graph_first};
use lingua::english::{composer_on, from_grammar, scope_pass, set_composer, set_from_grammar, set_scope_pass, Analysis, Engine, LanguageContext, LanguageEngine};
use lingua::mcl::{Context, Manner, Message, Register};
use lingua::plan::{LanguagePort, Standing};
use std::collections::BTreeSet;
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

    /// Where the switch stands now on this thread: a switch that is on by default reads on here.
    fn get(self) -> bool {
        match self {
            Switch::GraphFirst => graph_first(),
            Switch::GraphChildren => graph_children(),
            Switch::Message => message_on(),
            Switch::FromGrammar => from_grammar(),
            Switch::Native => native(),
            Switch::Scope => scope_pass(),
        }
    }

    fn set(self, on: bool) {
        match self {
            Switch::GraphFirst => set_graph_first(on),
            Switch::GraphChildren => set_graph_children(on),
            Switch::Message => set_message(on),
            Switch::FromGrammar => set_from_grammar(on),
            Switch::Native => set_native(on),
            Switch::Scope => set_scope_pass(on),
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


/// What one reading of a line gave, as typed values and as text.
struct Read {
    read: bool,
    text: String,
    /// The best message: the first of the turn reading when it stands, else the first of the analysis.
    message: Option<Message>,
    route: Route,
    analysis: Analysis,
    /// The weight and the moves of each read turn, best first.
    turns: Vec<Keyed>,
}

impl Read {
    fn failed() -> Read {
        Read { read: false, text: "panic".to_string(), message: None, route: Route::None, analysis: Analysis::default(), turns: Vec::new() }
    }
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
    let mut route = if message.is_some() { Route::Analyze } else { Route::None };
    let turns = English::new(cx).read_turn(line, &Context::default());
    let standing = turns.standing();
    text.push_str(&format!(" || turns: {standing:?}"));
    let mut keyed: Vec<Keyed> = Vec::new();
    for turn in &turns.turns {
        let moves: Vec<String> = turn.moves.iter().map(|m| format!("{:?} {}", m.scope, m.meaning.spell())).collect();
        text.push_str(&format!(" [{}: {}]", turn.confidence, moves.join(" ; ")));
        keyed.push((turn.confidence, turn.moves.iter().map(|m| (m.scope, m.meaning.clone())).collect()));
    }
    if standing == Standing::Read {
        read = true;
        let first = turns.turns.iter().flat_map(|t| &t.moves).map(|m| m.meaning.clone()).find(|m| m.validate().is_ok());
        if first.is_some() {
            route = Route::Turns;
        }
        message = first.or(message);
    }
    Read { read, text: one_line(&text), message, route, analysis, turns: keyed }
}

/// Runs `f` with the switches of `on` on and those of `off` off, and puts every one of them back where it stood after,
/// whatever the engine does. A switch that is on by default is therefore really off on the off side.
fn with_set<R>(on: &[Switch], off: &[Switch], f: impl FnOnce() -> R) -> Option<R> {
    let was: Vec<(Switch, bool)> = off.iter().chain(on).map(|s| (*s, s.get())).collect();
    for s in off {
        s.set(false);
    }
    for s in on {
        s.set(true);
    }
    let got = catch_unwind(AssertUnwindSafe(f));
    for (s, value) in was.into_iter().rev() {
        s.set(value);
    }
    got.ok()
}

fn read_with(on: &[Switch], off: &[Switch], line: &str, cx: &LanguageContext) -> Read {
    with_set(on, off, || read_line(line, cx)).unwrap_or_else(Read::failed)
}

/// The wording of a message through the port, with the switches given on.
fn word_with(on: &[Switch], off: &[Switch], message: &Message, cx: &LanguageContext) -> Option<String> {
    let manner = Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: false };
    let got = with_set(on, off, || English::new(cx).word(message, &Context::default(), manner));
    got.flatten().map(|w| one_line(&format!("{}{}", w.text, if w.lost.is_empty() { String::new() } else { format!(" lost: {:?}", w.lost) })))
}

/// The kind of a difference between two reads that both stand, from the best message of each side, the read turns (weight and
/// moves) and whether the older analyses are equal; none when nothing differs.
pub fn kind_of(a: &Option<Message>, b: &Option<Message>, turns_a: &[Keyed], turns_b: &[Keyed], same_analysis: bool) -> Option<Kind> {
    classify((a, b), (turns_a, turns_b), same_analysis)
}

/// The verdict of two reads of one line, and the kind of the difference.
fn compare(off: &Read, on: &Read) -> (&'static str, Option<Kind>) {
    match (off.read, on.read) {
        (true, true) => {
            let turns = (off.turns.as_slice(), on.turns.as_slice());
            match classify((&off.message, &on.message), turns, off.analysis == on.analysis) {
                None => ("same", None),
                Some(k) => ("differs", Some(k)),
            }
        }
        (true, false) => ("only-off", None),
        (false, true) => ("only-on", None),
        (false, false) => ("neither", None),
    }
}

/// Serialises the composer, which is global, between runs in one process.
static COMPOSER_LOCK: Mutex<()> = Mutex::new(());

/// The tables, one for each of the `switches` alone and (when more than one is given) one for all of them together.
pub fn tables(lines: &[Line], switches: &[Switch]) -> Vec<Table> {
    let cx = LanguageContext::everything();
    // the off side has every switch under test really off, whatever its default
    let off: Vec<Read> = lines.iter().map(|l| read_with(&[], &switches, &l.text, &cx)).collect();
    let mut off_reader: Vec<Option<String>> = vec![None; lines.len()];
    let mut sets: Vec<(String, Vec<Switch>)> = switches.iter().map(|s| (s.name().to_string(), vec![*s])).collect();
    if switches.len() > 1 {
        sets.push(("all".to_string(), switches.to_vec()));
    }
    let mut out = Vec::new();
    for (name, set) in sets {
        let reads: Vec<Switch> = set.iter().copied().filter(|s| *s != Switch::FromGrammar).collect();
        let speaks = set.contains(&Switch::FromGrammar);
        let mut rows = Vec::new();
        for (i, (line, before)) in lines.iter().zip(&off).enumerate() {
            let (mut verdict, mut kind, mut a, mut b);
            let mut route_on = before.route;
            if set == [Switch::FromGrammar] {
                // Only the wording differs: word what was read, with the switch off and on.
                let (wa, wb) = speech(before, &cx);
                (verdict, kind) = words_verdict(&wa, &wb);
                (a, b) = (wa.unwrap_or_else(|| "-".to_string()), wb.unwrap_or_else(|| "-".to_string()));
            } else {
                let after = read_with(&reads, &switches, &line.text, &cx);
                (verdict, kind) = compare(before, &after);
                (a, b) = (before.text.clone(), after.text.clone());
                route_on = after.route;
                if speaks && verdict == "same" {
                    // The reads agree; the speaking of what was read may still differ.
                    let (wa, wb) = speech(before, &cx);
                    if wa != wb {
                        (verdict, kind) = ("differs", Some(Kind::Message(Sub::Said)));
                        a = format!("{a} => said: {}", wa.unwrap_or_else(|| "-".to_string()));
                        b = format!("{b} => said: {}", wb.unwrap_or_else(|| "-".to_string()));
                    }
                }
            }
            let (mut reader_off, mut reader_on) = ("-".to_string(), "-".to_string());
            if verdict == "differs" {
                let cached = off_reader[i].get_or_insert_with(|| with_set(&[], &switches, || reader::name(before.route, &line.text, &cx)).unwrap_or_else(|| "-".to_string()));
                reader_off = cached.clone();
                reader_on = with_set(&reads, &switches, || reader::name(route_on, &line.text, &cx)).unwrap_or_else(|| "-".to_string());
            }
            rows.push(Row { source: line.source.clone(), line: one_line(&line.text), verdict, off: a, on: b, kind, reader_off, reader_on });
        }
        out.push(Table { name, rows });
    }
    out
}

fn words_verdict(a: &Option<String>, b: &Option<String>) -> (&'static str, Option<Kind>) {
    match (a, b) {
        (Some(x), Some(y)) if x == y => ("same", None),
        (Some(_), Some(_)) => ("differs", Some(Kind::Message(Sub::Said))),
        (Some(_), None) => ("only-off", None),
        (None, Some(_)) => ("only-on", None),
        (None, None) => ("neither", None),
    }
}

/// The wording of what was read, with `from-grammar` off and on, under the composer the town uses.
fn speech(read: &Read, cx: &LanguageContext) -> (Option<String>, Option<String>) {
    let Some(m) = read.message.as_ref().filter(|_| read.read) else { return (None, None) };
    let _lock = COMPOSER_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let was = composer_on();
    set_composer(true);
    let a = word_with(&[], &[Switch::FromGrammar], m, cx);
    let b = word_with(&[Switch::FromGrammar], &[], m, cx);
    set_composer(was);
    (a, b)
}

/// The best message of a line read with the route switches of the shadow tool on (every one but `from-grammar`), when
/// the line is read and nothing of it is lost.
pub(crate) fn graph_message(line: &str, cx: &LanguageContext) -> Option<Message> {
    let reads: Vec<Switch> = ALL.iter().copied().filter(|s| *s != Switch::FromGrammar).collect();
    let got = read_with(&reads, &[], line, cx);
    got.message.filter(|_| got.read)
}

/// Runs the tool: reads the corpora under `root`, writes `shadow-<switch>.tsv`, `shadow-summary.txt` and
/// `shadow-decide.txt` into `out`, and gives the summary text. No `names` means every switch.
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
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    for t in &tables {
        fs::write(out.join(format!("shadow-{}.tsv", t.name)), t.tsv()).map_err(|e| format!("cannot write: {e}"))?;
    }
    let text = summary(&tables, lines.len());
    fs::write(out.join("shadow-summary.txt"), &text).map_err(|e| format!("cannot write: {e}"))?;
    fs::write(out.join("shadow-decide.txt"), decide(&tables)).map_err(|e| format!("cannot write: {e}"))?;
    Ok(text)
}
