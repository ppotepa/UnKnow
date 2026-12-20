//! The corpus bench of `lingua` (packet W5): plain text reports of reading the baseline
//! corpus, composing the worked examples, and reading the composed text back.
//!
//! The bench is outside the game and outside the core crates: `lingua` reads no files, so
//! this crate reads them and passes the text on. Its reports are written to `docs/bench/`,
//! one line per item in a stable order, ending in a summary line, so that a change to the
//! language shows as a text difference.
//!
//! Only the public interface of `lingua` is used. `english::b2c1` (the development corpus)
//! is private, so the baseline is read from `docs/chat-english-baseline.tsv` directly.
//!
//! In the round trip, `content-same` can include pairs with a not-understood part: lingua's mcl
//! compare (`crates/lingua/src/mcl/compare.rs`, lines 162 to 164) lets an unknown entity and an
//! `Nx` node (a span not understood) cover any node on the other side.

use lingua::english::speech::heard as reading_to_mcl;
use lingua::english::compose::Style;
use lingua::english::constructions::{say, Gap, Who};
use lingua::english::entry::ENTRIES;
use lingua::english::irregular::{IRREGULAR_ADJS, IRREGULAR_NOUNS, IRREGULAR_VERBS};
use lingua::english::morph::{adj_form, analyse, noun_form, verb_form, AForm, Cat, Features, NForm, VForm};
use lingua::english::{Analysis, Engine, LanguageContext, LanguageEngine};
use lingua::mcl::{Certainty, Ent, Message, Source};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

/// A reading counts as read at this confidence (0 to 100).
pub const READ_AT: u8 = 50;

/// The reports, by file name in `docs/bench/`.
pub const READ_CORPUS: &str = "read-corpus.txt";
pub const COMPOSE_EXAMPLES: &str = "compose-examples.txt";
pub const ROUND_TRIP: &str = "round-trip.txt";
pub const UNKNOWN_TOKENS: &str = "unknown-tokens.txt";
pub const LEXICON_FORMS: &str = "lexicon-forms.txt";

/// The targets of lingua.md section 11 for word forms, in per mille: written forms at least 99.5
/// percent, known forms read at least 99 percent.
pub const WRITTEN_TARGET: usize = 995;
pub const READ_TARGET: usize = 990;

/// The development corpus is `english::b2c1::DEV`, private to `lingua`; its source file is read.
pub const DEV_CORPUS: &str = "crates/lingua/src/english/b2c1.rs";

/// The unknown tokens of the development corpus are under this many per mille (2 percent).
pub const UNKNOWN_LIMIT_PER_MILLE: usize = 20;

/// One report: a file name and its full text (lines end in a newline).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    pub file: &'static str,
    pub text: String,
}

/// A line of a committed report that differs from the one the bench writes now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    pub file: &'static str,
    /// One-based.
    pub line: usize,
    pub old: String,
    pub new: String,
}

impl fmt::Display for Diff {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "docs/bench/{}:{}\n  old: {}\n  new: {}", self.file, self.line, self.old, self.new)
    }
}

/// One message of `docs/mcl-examples.txt`: a line of an E block, or a `say` of an answer block.
pub struct Example {
    /// `E01` for an example line, `A01.2` for the second `say` of answer A01.
    pub id: String,
    pub msg: Message,
    /// The English of the example, or `-` when the block gives none.
    pub english: String,
    pub composed: Result<String, Gap>,
}

/// Builds the reports from the documents in `docs` and the lexicon of `lingua`.
pub fn reports(docs: &Path) -> io::Result<Vec<Report>> {
    let tsv = fs::read_to_string(docs.join("chat-english-baseline.tsv"))?;
    let examples_text = fs::read_to_string(docs.join("mcl-examples.txt"))?;
    let cx = LanguageContext::everything();
    let examples = examples(&examples_text)?;
    let composed = compose_lines(&examples);
    let round = round_trip_lines(&examples, &cx);
    let dev = dev_corpus(&fs::read_to_string(docs.join("..").join(DEV_CORPUS))?)?;
    let unknown = count_unknown(&dev, &cx);
    Ok(vec![
        Report { file: READ_CORPUS, text: join(&read_corpus(&tsv, &cx)) },
        Report { file: COMPOSE_EXAMPLES, text: join(&composed) },
        Report { file: ROUND_TRIP, text: join(&round) },
        Report { file: UNKNOWN_TOKENS, text: unknown_report(&unknown, dev.len()) },
        Report { file: LEXICON_FORMS, text: lexicon_forms_report(&lexicon_forms()) },
    ])
}

/// The lines of the development corpus in file order, as `(D001, text)`. Each line is a `l(` call
/// with eight string literals: set, function, construction, text, act, predicate, meaning, reply.
/// No literal holds an escaped quote, so a plain scan of the quotes reads them; a line that does
/// not hold exactly eight is an error, not skipped.
pub fn dev_corpus(source: &str) -> io::Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for line in source.lines().filter(|l| l.starts_with("    l(")) {
        let mut strings: Vec<String> = Vec::new();
        let mut cur = String::new();
        let mut inside = false;
        for c in line.chars() {
            match (c, inside) {
                ('"', true) => {
                    strings.push(std::mem::take(&mut cur));
                    inside = false;
                }
                ('"', false) => inside = true,
                (c, true) => cur.push(c),
                _ => {}
            }
        }
        if strings.len() != 8 || inside {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("not a corpus line: {line}")));
        }
        let text = strings.swap_remove(3);
        out.push((format!("D{:03}", out.len() + 1), text));
    }
    Ok(out)
}

mod forms;
mod unknown;

pub use forms::*;
pub use unknown::*;

fn join(lines: &[String]) -> String {
    let mut s = String::new();
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}

/// Each sentence of the baseline: id, the sentence, read or unread, its act, and the MCL of its
/// best reading (`lost:` after it when the conversion lost something, or alone when there is no reading).
fn read_corpus(tsv: &str, cx: &LanguageContext) -> Vec<String> {
    let mut out = Vec::new();
    let (mut read, mut total) = (0, 0);
    for (i, row) in tsv.lines().skip(1).enumerate() {
        let sentence = row.split('\t').nth(1).unwrap_or("");
        total += 1;
        let analysis = Engine.analyze(sentence, cx);
        let (is_read, act, mcl) = match analysis.readings.first() {
            None => (false, "-".to_string(), "lost: no reading".to_string()),
            Some(r) => {
                let (m, lost) = reading_to_mcl(r);
                let mut text = m.spell();
                if !lost.0.is_empty() {
                    text = format!("{text} lost: {}", lost.0.join(", "));
                }
                (r.confidence >= READ_AT, format!("{:?}", r.utt.act), text)
            }
        };
        read += usize::from(is_read);
        let state = if is_read { "read" } else { "unread" };
        out.push(format!("S{:03} | {sentence} | {state} | {act} | {mcl}", i + 1));
    }
    out.push(format!("read {read} of {total}"));
    out
}

/// Sex for pronouns: odd person ids are men, even ids women (as the constructions' own tests).
/// The world's names: the speaker of the worked answers is Tomas (A08).
fn name(e: &Ent) -> Option<String> {
    (*e == Ent::Speaker).then(|| "Tomas".to_string())
}

fn sex(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

const STYLE: Style = Style { contract: true };

/// The messages of `docs/mcl-examples.txt` in file order: each `mcl:` line of an E block and
/// each `say` of an answer block, with the English of its block.
fn examples(text: &str) -> io::Result<Vec<Example>> {
    let mut out = Vec::new();
    let (mut block, mut english, mut k) = (String::new(), String::from("-"), 0);
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("# ") {
            block = rest.split_whitespace().next().unwrap_or("").to_string();
            english = String::from("-");
            k = 0;
            continue;
        }
        if let Some(en) = line.strip_prefix("en: ") {
            english = en.to_string();
            continue;
        }
        let (id, body) = if let Some(t) = line.strip_prefix("mcl: ") {
            (block.clone(), t)
        } else if line.trim_start().starts_with("say to:") {
            let Some((_, t)) = line.split_once("msg: ") else { continue };
            k += 1;
            (format!("{block}.{k}"), t)
        } else {
            continue;
        };
        let msg = Message::parse(body).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("{id}: {e:?}")))?;
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &name };
        let composed = say(&msg, &who, STYLE);
        out.push(Example { id, msg, english: english.clone(), composed });
    }
    Ok(out)
}

fn compose_lines(examples: &[Example]) -> Vec<String> {
    let mut out = Vec::new();
    let (mut composed, mut total) = (0, 0);
    for ex in examples {
        total += 1;
        let said = match &ex.composed {
            Ok(text) => {
                composed += 1;
                text.clone()
            }
            Err(gap) => format!("gap: {gap:?}"),
        };
        out.push(format!("{} | {} | {said} | en: {}", ex.id, ex.msg.spell(), ex.english));
    }
    out.push(format!("composed {composed} of {total} messages"));
    out
}

/// Each composed example read back, with one label: `same` (both ways `covers`, the mcl compare);
/// `content-same` (the same once the head's `c:` and `s:` are set aside: the act, the nodes and the
/// attributes agree); or `differs:` with the first word where the two parts, measured with `c:` and
/// `s:` set aside, so that the line names the real loss. The content count includes the same lines.
fn round_trip_lines(examples: &[Example], cx: &LanguageContext) -> Vec<String> {
    let mut out = Vec::new();
    let (mut same, mut content, mut total) = (0, 0, 0);
    for ex in examples {
        let Ok(text) = &ex.composed else { continue };
        total += 1;
        let original = ex.msg.canonical();
        let analysis = Engine.analyze(text, cx);
        let back = analysis.readings.first().map(|r| reading_to_mcl(r).0);
        let back_text = back.as_ref().map_or_else(|| "none".to_string(), Message::spell);
        let exact = back.as_ref().is_some_and(|b| original.covers(b) && b.covers(&original));
        let label = if exact {
            same += 1;
            content += 1;
            "same".to_string()
        } else {
            match &back {
                None => "differs: no reading of the text".to_string(),
                Some(b) => {
                    let (x, y) = (content_only(&original), content_only(b));
                    if x.covers(&y) && y.covers(&x) {
                        content += 1;
                        "content-same".to_string()
                    } else {
                        format!("differs: {}", first_difference(&x.spell(), &y.spell()))
                    }
                }
            }
        };
        out.push(format!("{} | {text} | {label} | back: {back_text}", ex.id));
    }
    out.push(format!("same {same} of {total} composed; same in content (same included) {content} of {total}"));
    out
}

/// The message with the head's `c:` and `s:` made the same on both sides, so that what remains
/// is its act, its nodes and their attributes.
fn content_only(m: &Message) -> Message {
    Message { certainty: Certainty::Sure, source: Source::None, ..m.clone() }
}

/// The first word where two spelled messages part, as `word N: wanted "X", read back "Y"`.
fn first_difference(wanted: &str, got: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (wanted.split_whitespace().collect(), got.split_whitespace().collect());
    for i in 0..a.len().max(b.len()) {
        if a.get(i) != b.get(i) {
            let x = a.get(i).map_or("(end)".to_string(), |w| format!("\"{w}\""));
            let y = b.get(i).map_or("(end)".to_string(), |w| format!("\"{w}\""));
            return format!("word {}: wanted {x}, read back {y}", i + 1);
        }
    }
    "the same words, but not the same meaning".to_string()
}

/// Writes the reports into `dir` (created if missing), replacing the files of the same names.
pub fn write_reports(dir: &Path, reports: &[Report]) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    for r in reports {
        fs::write(dir.join(r.file), &r.text)?;
    }
    Ok(())
}

/// Compares the reports with the files in `dir`, line by line and then the whole text (its final
/// newline included). A missing file counts as empty.
pub fn check(dir: &Path, reports: &[Report]) -> io::Result<Vec<Diff>> {
    let mut diffs = Vec::new();
    for r in reports {
        let old = match fs::read_to_string(dir.join(r.file)) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e),
        };
        let (a, b): (Vec<&str>, Vec<&str>) = (old.lines().collect(), r.text.lines().collect());
        let before = diffs.len();
        for i in 0..a.len().max(b.len()) {
            let (x, y) = (a.get(i), b.get(i));
            if x != y {
                diffs.push(Diff {
                    file: r.file,
                    line: i + 1,
                    old: x.copied().unwrap_or("(no line)").to_string(),
                    new: y.copied().unwrap_or("(no line)").to_string(),
                });
            }
        }
        // The whole text counts, final newline included: a file that differs only there is a difference.
        if diffs.len() == before && old != r.text {
            diffs.push(Diff {
                file: r.file,
                line: b.len() + 1,
                old: format!("(whole file: {})", ending(&old)),
                new: format!("(whole file: {})", ending(&r.text)),
            });
        }
    }
    Ok(diffs)
}

/// How a text ends, for the report of a difference that lies past its last line.
fn ending(text: &str) -> &'static str {
    if text.ends_with('\n') {
        "ends with a newline"
    } else {
        "no final newline"
    }
}
