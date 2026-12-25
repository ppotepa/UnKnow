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

/// Builds the corpus reports from the documents in `docs` and the lexicon of `lingua`. The report of the
/// reader's gate (`GATE_REPORT`) is slow and built apart by [`gate_report`].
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

mod cases;
mod compare;
mod compose;
mod corpus;
pub mod dump;
mod forms;
mod gate;
mod par;
mod readlines;
mod roundtrip;
pub mod shadow;
pub mod speak;
mod slowest;
mod unknown;

pub use cases::{cases_report, failing_cases, CASES_REPORT};
pub use compare::{check, write_reports, Diff};
pub use compose::Example;
pub use corpus::dev_corpus;
pub use forms::*;
pub use readlines::read_lines;
pub use slowest::{slowest, DEFAULT_SLOWEST};
pub use gate::{gate_full, gate_report, gate_strict, probe, Tally, GATE_READS_BACK_AT_LEAST, GATE_REPORT};
pub use unknown::*;

use compose::{compose_lines, examples};
use corpus::read_corpus;
use roundtrip::round_trip_lines;

fn join(lines: &[String]) -> String {
    let mut s = String::new();
    for l in lines {
        s.push_str(l);
        s.push('\n');
    }
    s
}
