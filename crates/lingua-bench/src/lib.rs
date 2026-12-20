//! The corpus bench of `lingua` (packet W5): plain text reports of reading the baseline
//! corpus, composing the worked examples, and reading the composed text back.
//!
//! The bench is outside the game and outside the core crates: `lingua` reads no files, so
//! this crate reads them and passes the text on. Its reports are written to `golden/bench/`,
//! one line per item in a stable order, ending in a summary line, so that a change to the
//! language shows as a text difference.
//!
//! Only the public interface of `lingua` is used. `english::b2c1` (the development corpus)
//! is private, so the baseline is read from `languages/en/chat-english-baseline.tsv` directly.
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

/// The reports, by file name in `golden/bench/`.
pub const READ_CORPUS: &str = "read-corpus.txt";
pub const COMPOSE_EXAMPLES: &str = "compose-examples.txt";
pub const ROUND_TRIP: &str = "round-trip.txt";
pub const UNKNOWN_TOKENS: &str = "unknown-tokens.txt";
pub const LEXICON_FORMS: &str = "lexicon-forms.txt";

/// The targets of docs/lingua.md for word forms, in per mille: written forms at least 99.5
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
        write!(f, "golden/bench/{}:{}\n  old: {}\n  new: {}", self.file, self.line, self.old, self.new)
    }
}

/// One message of `languages/mcl-examples.txt`: a line of an E block, or a `say` of an answer block.
pub struct Example {
    /// `E01` for an example line, `A01.2` for the second `say` of answer A01.
    pub id: String,
    pub msg: Message,
    /// The English of the example, or `-` when the block gives none.
    pub english: String,
    pub composed: Result<String, Gap>,
}

/// Builds the reports from the language data under the repository `root` and the lexicon of `lingua`.
pub fn reports(root: &Path) -> io::Result<Vec<Report>> {
    let tsv = fs::read_to_string(root.join("languages/en/chat-english-baseline.tsv"))?;
    let examples_text = fs::read_to_string(root.join("languages/mcl-examples.txt"))?;
    let cx = LanguageContext::everything();
    let examples = examples(&examples_text)?;
    let composed = compose_lines(&examples);
    let round = round_trip_lines(&examples, &cx);
    let dev = dev_corpus(&fs::read_to_string(root.join(DEV_CORPUS))?)?;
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

/// The counts of unknown tokens over a corpus. A token is a run of letters, digits and apostrophes
/// (punctuation is not counted). It is unknown when the reader marks its span unknown or class-only.
/// Names are known: a capitalised word that does not start a sentence is a name of the world, as
/// `english::read` takes it (see [`is_name`]). Numbers are known to the reader. Neither is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownCount {
    /// Tokens of all lines.
    pub tokens: usize,
    /// Tokens the reader does not understand: the unknown spans and the class-only spans.
    pub unknown: usize,
    /// Of `unknown`, the tokens known only by their class (the general table, read as a guess).
    pub class_only: usize,
    /// Each unknown word once, most frequent first (ties alphabetical).
    pub words: Vec<UnknownWord>,
}

/// One unknown word: its count, how many of them are class-only, and the first line it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownWord {
    pub word: String,
    pub count: usize,
    pub class_only: usize,
    pub id: String,
    pub example: String,
}

impl UnknownCount {
    /// Unknown tokens per mille, rounded down: `unknown * 1000 / tokens`, 0 with no tokens.
    pub fn per_mille(&self) -> usize {
        per_mille(self.unknown, self.tokens)
    }
}

/// `part * 1000 / whole` in whole numbers, 0 when `whole` is 0.
pub fn per_mille(part: usize, whole: usize) -> usize {
    (part * 1000).checked_div(whole).unwrap_or(0)
}

/// Counts the unknown tokens of `lines` (id, text) as the reader analyses each line.
pub fn count_unknown(lines: &[(String, String)], cx: &LanguageContext) -> UnknownCount {
    let mut tokens = 0;
    let (mut unknown, mut class_only) = (0, 0);
    let mut by_word: BTreeMap<String, UnknownWord> = BTreeMap::new();
    for (id, text) in lines {
        let analysis = Engine.analyze(text, cx);
        for (s, e) in token_spans(text) {
            tokens += 1;
            let (is_unknown, is_class) = if is_name(text, s, e) {
                continue;
            } else if capital_word(text, s, e) {
                // Sentence-initial: the reader would take it as a name, so it is judged as lower case.
                seen(&Engine.analyze(&lower_at(text, s), cx), s, e)
            } else {
                seen(&analysis, s, e)
            };
            if !is_unknown && !is_class {
                continue;
            }
            unknown += 1;
            let word = text[s..e].to_lowercase();
            let entry = by_word.entry(word.clone()).or_insert_with(|| UnknownWord {
                word,
                count: 0,
                class_only: 0,
                id: id.clone(),
                example: text.clone(),
            });
            entry.count += 1;
            if is_class {
                entry.class_only += 1;
                class_only += 1;
            }
        }
    }
    let mut words: Vec<UnknownWord> = by_word.into_values().collect();
    words.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
    UnknownCount { tokens, unknown, class_only, words }
}

/// Whether the token at `s..e` is a name of the world: a capitalised word that does not start a
/// sentence. The reader marks such a word a name, but a construction's reading can still give it as
/// unknown ("My name is Anna").
pub fn is_name(text: &str, s: usize, e: usize) -> bool {
    capital_word(text, s, e) && !starts_sentence(text, s)
}

/// Whether the token at `s..e` is capitalised, and is not the pronoun "I".
fn capital_word(text: &str, s: usize, e: usize) -> bool {
    let word = &text[s..e];
    let capital = word.chars().next().is_some_and(char::is_uppercase);
    let pronoun = word == "I" || word.starts_with("I'") || word.starts_with("I\u{2019}");
    capital && !pronoun
}

/// Whether a token at `s` starts a sentence: nothing, or `.`, `!` or `?`, comes before it.
fn starts_sentence(text: &str, s: usize) -> bool {
    text[..s].trim_end().chars().last().is_none_or(|c| matches!(c, '.' | '!' | '?'))
}

/// The line with the first letter of the token at `s` in lower case.
fn lower_at(text: &str, s: usize) -> String {
    let first = text[s..].chars().next().unwrap_or(' ');
    let mut out = String::with_capacity(text.len());
    out.push_str(&text[..s]);
    out.extend(first.to_lowercase());
    out.push_str(&text[s + first.len_utf8()..]);
    out
}

/// Whether the token at `s..e` is unknown, and whether it is class-only, by the reader's spans.
fn seen(analysis: &Analysis, s: usize, e: usize) -> (bool, bool) {
    let hit = |spans: &[(usize, usize)]| spans.iter().any(|&(a, b)| a < e && s < b);
    let unknown = hit(&analysis.unknown);
    (unknown, !unknown && hit(&analysis.class_only))
}

/// The byte spans of the tokens of a text: runs of letters, digits and apostrophes, with the
/// apostrophes at their ends set aside.
fn token_spans(text: &str) -> Vec<(usize, usize)> {
    let is_apos = |c: char| c == '\'' || c == '\u{2019}';
    let mut runs = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        match (c.is_alphanumeric() || is_apos(c), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                runs.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        runs.push((s, text.len()));
    }
    runs.into_iter()
        .filter_map(|(s, e)| {
            let run = &text[s..e];
            let lead = run.len() - run.trim_start_matches(is_apos).len();
            let core = run.trim_matches(is_apos);
            (!core.is_empty()).then_some((s + lead, s + lead + core.len()))
        })
        .collect()
}

/// The report of the unknown tokens: a header, one line per unknown word (count, word, the first
/// line it is in), and a summary whose per mille figure is the counts' own.
pub fn unknown_report(count: &UnknownCount, lines: usize) -> String {
    let mut out = vec![
        format!("# unknown tokens of the development corpus ({DEV_CORPUS}, {lines} lines, D001 to D{lines:03})"),
        "# a token is unknown when the reader marks it unknown or class-only; a capitalised word inside a sentence is a name (known); one that starts a sentence is judged in lower case; numbers and punctuation are not counted".to_string(),
        "# count | word | first line it is unknown in".to_string(),
    ];
    for w in &count.words {
        let tag = match (w.class_only, w.count - w.class_only) {
            (0, _) => "",
            (_, 0) => " [class-only]",
            _ => " [partly class-only]",
        };
        out.push(format!("{:>4} | {}{tag} | {} \"{}\"", w.count, w.word, w.id, w.example));
    }
    let pm = count.per_mille();
    let verdict = if pm < UNKNOWN_LIMIT_PER_MILLE { "yes" } else { "no" };
    out.push(format!(
        "tokens {} | unknown {} (class-only {}) | {} per mille ({}.{} percent) | under 2 percent: {verdict}",
        count.tokens,
        count.unknown,
        count.class_only,
        pm,
        pm / 10,
        pm % 10
    ));
    join(&out)
}

/// The counts of the lexicon's word forms, and one line for each form that fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormCount {
    /// Lemma and category pairs of the lexicon.
    pub pairs: usize,
    /// Irregular forms listed in `irregular.rs`, and how many the writer writes as listed.
    pub listed: usize,
    pub listed_ok: usize,
    /// Forms the writer makes for each pair, and how many the reader gives back as the same lemma,
    /// category and features.
    pub forms: usize,
    pub read_ok: usize,
    /// One line per failure, listed ones first, then the forms read back.
    pub failures: Vec<String>,
}

/// The forms a lemma of a category has, as the writer makes them, with the features the reader
/// must give back for each. An adjective has no comparative where "more" and "most" are used.
fn forms_of(lemma: &str, cat: Cat) -> Vec<(String, Features)> {
    match cat {
        Cat::Verb => [VForm::Base, VForm::Third, VForm::Past, VForm::Participle, VForm::Ing]
            .into_iter()
            .map(|f| (verb_form(lemma, f), Features::Verb(f)))
            .collect(),
        Cat::Noun => [NForm::Singular, NForm::Plural].into_iter().map(|f| (noun_form(lemma, f), Features::Noun(f))).collect(),
        Cat::Adj => [AForm::Plain, AForm::Comparative, AForm::Superlative]
            .into_iter()
            .filter_map(|f| adj_form(lemma, f).map(|s| (s, Features::Adj(f))))
            .collect(),
        Cat::Adv => vec![(lemma.to_string(), Features::Other)],
    }
}

/// Counts the lexicon's word forms. Two checks, both over `lingua`'s public lexicon:
/// the irregular forms of `irregular.rs` must be written as listed; and every form the writer
/// makes for each lemma and category must be read back as that lemma, category and features.
pub fn lexicon_forms() -> FormCount {
    let mut failures = Vec::new();

    // (what, written, listed)
    let mut table: Vec<(String, String, &str)> = Vec::new();
    for (base, past, part) in IRREGULAR_VERBS {
        table.push((format!("verb {base} past"), verb_form(base, VForm::Past), past));
        table.push((format!("verb {base} participle"), verb_form(base, VForm::Participle), part));
    }
    for (sing, plural) in IRREGULAR_NOUNS {
        table.push((format!("noun {sing} plural"), noun_form(sing, NForm::Plural), plural));
    }
    for (base, comp, sup) in IRREGULAR_ADJS {
        table.push((format!("adjective {base} comparative"), adj_form(base, AForm::Comparative).unwrap_or_default(), comp));
        table.push((format!("adjective {base} superlative"), adj_form(base, AForm::Superlative).unwrap_or_default(), sup));
    }
    let listed = table.len();
    let mut listed_ok = 0;
    for (what, written, want) in &table {
        if written == want {
            listed_ok += 1;
        } else {
            failures.push(format!("not as listed | {what} | written \"{written}\" | listed \"{want}\""));
        }
    }

    let mut seen: BTreeSet<(&str, u8)> = BTreeSet::new();
    let (mut pairs, mut forms, mut read_ok) = (0, 0, 0);
    for e in ENTRIES.iter() {
        if !seen.insert((e.lemma, e.cat as u8)) {
            continue;
        }
        pairs += 1;
        for (form, features) in forms_of(e.lemma, e.cat) {
            forms += 1;
            let readings = analyse(&form);
            if readings.iter().any(|a| a.lemma == e.lemma && a.cat == e.cat && a.features == features) {
                read_ok += 1;
            } else {
                let got: Vec<String> = readings.iter().map(|a| format!("{} {:?} {:?}", a.lemma, a.cat, a.features)).collect();
                let got = if got.is_empty() { "none".to_string() } else { got.join("; ") };
                failures.push(format!("read back | {} {:?} {:?} written \"{form}\" | read as {got}", e.lemma, e.cat, features));
            }
        }
    }
    FormCount { pairs, listed, listed_ok, forms, read_ok, failures }
}

/// The report of the word forms: a header with what each count means, one line per failure, and
/// a summary with the per mille of each count and whether it meets its target (last line).
pub fn lexicon_forms_report(c: &FormCount) -> String {
    let mut out = vec![
        format!(
            "# word forms of the lexicon (crates/lingua/src/english/entry.rs: {} entries, {} lemma and category pairs; irregular.rs)",
            ENTRIES.len(),
            c.pairs
        ),
        "# written as listed: each irregular verb form (past, participle), noun plural and adjective form of irregular.rs, written by verb_form, noun_form or adj_form; the writer reads those tables, so this checks the lookup only".to_string(),
        "# read back: each form the writer makes for a lemma and category (verb: base, third, past, participle, -ing; noun: singular, plural; adjective: plain, comparative, superlative; adverb: itself) is read by analyse as that lemma, category and features; the reader and the writer share the forms, so this measures that the reader finds each lexicon form, not what it finds in a text".to_string(),
        "# targets of lingua.md section 11: written forms at least 99.5 percent, known forms read at least 99 percent".to_string(),
    ];
    out.extend(c.failures.iter().cloned());
    let share = |part: usize, whole: usize| {
        let pm = per_mille(part, whole);
        format!("{} of {} ({}.{} percent)", part, whole, pm / 10, pm % 10)
    };
    let verdict = |part: usize, whole: usize, target: usize| if part * 1000 >= whole * target { "yes" } else { "no" };
    out.push(format!(
        "written as listed {} | at least 99.5 percent: {} | read back {} | at least 99 percent: {}",
        share(c.listed_ok, c.listed),
        verdict(c.listed_ok, c.listed, WRITTEN_TARGET),
        share(c.read_ok, c.forms),
        verdict(c.read_ok, c.forms, READ_TARGET),
    ));
    join(&out)
}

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

/// The messages of `languages/mcl-examples.txt` in file order: each `mcl:` line of an E block and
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
