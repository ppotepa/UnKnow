//! Pins what the reader makes of each line before the normaliser of `hear.rs` exists
//! (lingua.md 13.7, step 3S8p). Nothing here changes the game: it reads lines and writes a
//! table. The golden text (`golden/town-pin-heard.txt`) is what `reading_to_mcl` gives on
//! `main` when it was recorded; a step that moves it is wrong.
//!
//! Three sets of lines, each read by the tongue with `LanguageContext::everything()`
//! (the first reading, as `note_heard` takes it) and then turned by `reading_to_mcl`:
//! the 120 lines of `docs/chat-english-baseline.tsv` (the column headed `line`); the 347 lines of the
//! development corpus, which is private to `lingua` and so is read from its source text by
//! `include_str!`, as tokens, not as lines: every call `l("..", .. eight strings ..)` holds the line as its
//! fourth string, however the source is indented or wrapped; and the 40
//! `PROBE` sentences of told deeds (named people, past and relative days, reported speech,
//! stock, questions), which 3S8 must keep or refuse.
//!
//! Each row of the table is the reading (act, predicate, confidence, certainty, unknown
//! words, unsupported span, missing roles) and the message (act, certainty, source,
//! whether it validates, what was lost). Nothing reads the clock, a file (but the
//! compiled-in texts and the golden file) or the network; nothing is floating point.
use golden::check;
use lingua::bridge::Switches;
use lingua::speech_plan::{Analysis, LanguageContext, Reading, Utterance};

fn tongue() -> &'static dyn lingua::bridge::Tongue {
    crate::test_tongue::tongue()
}

fn reading_to_mcl(r: &lingua::speech_plan::Reading) -> (lingua::mcl::Message, lingua::speech_plan::Lost) {
    tongue().heard(r)
}

fn frame_only(on: bool) {
    tongue().apply(&Switches { frame_only: Some(on), ..Default::default() });
}

/// The forty sentences of told deeds that 3S8 must keep or refuse, in five groups.
const PROBE: [&str; 40] = [
    // named people, past tense
    "Bran stole the bread yesterday.",
    "Ilse took the key to the mill last night.",
    "Mara broke the window this morning.",
    "Tomas sold the cart to Orla on Monday.",
    "Bran hid the coins under the bench.",
    "Ilse helped the baker with the oven two days ago.",
    "Orla found the purse in the square.",
    "Tomas went to the forge yesterday.",
    "Mara paid the miller for the flour today.",
    "Bran spoke to the guard at noon.",
    // relative days and times
    "Bran stole the bread today.",
    "Bran stole the bread the day before yesterday.",
    "Ilse was at the well this morning.",
    "Tomas will sell the cart tomorrow.",
    "The bread was stolen last night.",
    "Orla left the market early yesterday.",
    "Mara came back on Tuesday.",
    "I took the loaf this morning.",
    // reported speech
    "Ilse said Bran took the loaf.",
    "Tomas told me that Orla sold the cart yesterday.",
    "The baker said the oven is broken.",
    "Mara says Bran stole the bread.",
    "Ilse said that she saw Bran at the well.",
    "Orla told Tomas the mill is closed.",
    "Bran said he had not been at the inn.",
    "Tomas heard that Mara broke the window.",
    // stock
    "Bran has three loaves.",
    "The bread costs four coins.",
    "Ilse has two sacks of flour.",
    "I have five coins.",
    "The cart costs twelve coins.",
    "Orla has no bread today.",
    // questions
    "Did Bran steal the bread yesterday?",
    "Did Ilse take the key?",
    "Who stole the bread?",
    "Where did Tomas go yesterday?",
    "Did Mara break the window?",
    "Has Orla sold the cart?",
    "Is Bran at the well?",
    "When did Bran steal the bread?",
];

/// The development corpus as the source of `english/b2c1.rs` holds it: one `l(...)` line
/// per entry, its eight strings (set, function, construction, text, act, pred, meaning,
/// reply) in order.
const CORPUS_SOURCE: &str = include_str!("../../lingua/src/english/b2c1.rs");

/// A token of Rust source: enough to find a call and its string arguments, whatever the layout.
#[derive(Debug, PartialEq)]
enum Tok {
    Ident(String),
    Str(String),
    Punct(char),
}

/// The tokens of a Rust source text: comments dropped, strings unescaped for `\\` and `\"` only, char literals and
/// lifetime marks skipped.
fn tokens(src: &str) -> Vec<Tok> {
    let c: Vec<char> = src.chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < c.len() {
        match c[i] {
            ch if ch.is_whitespace() => i += 1,
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                let mut depth = 0;
                while i < c.len() {
                    if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                        depth += 1;
                        i += 2;
                    } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                        depth -= 1;
                        i += 2;
                        if depth == 0 {
                            break;
                        }
                    } else {
                        i += 1;
                    }
                }
            }
            '"' => {
                let mut s = String::new();
                i += 1;
                while i < c.len() && c[i] != '"' {
                    if c[i] == '\\' {
                        i += 1;
                    }
                    if let Some(&e) = c.get(i) {
                        s.push(e);
                    }
                    i += 1;
                }
                i += 1;
                out.push(Tok::Str(s));
            }
            '\'' => {
                // `'x'` and `'\n'` are char literals; `'a` is a lifetime, whose name is read as an identifier.
                if c.get(i + 1) == Some(&'\\') {
                    i += 3;
                    while i < c.len() && c[i] != '\'' {
                        i += 1;
                    }
                    i += 1;
                } else if c.get(i + 2) == Some(&'\'') {
                    i += 3;
                } else {
                    i += 1;
                }
            }
            ch if ch.is_alphanumeric() || ch == '_' => {
                let start = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') {
                    i += 1;
                }
                out.push(Tok::Ident(c[start..i].iter().collect()));
            }
            ch => {
                out.push(Tok::Punct(ch));
                i += 1;
            }
        }
    }
    out
}

/// The eight strings of every call `l(s, s, s, s, s, s, s, s)` of a source text, in source order. The definition
/// `fn l(set: ..)` and a call with any other number of strings are not entries.
fn corpus_entries(src: &str) -> Vec<Vec<String>> {
    let t = tokens(src);
    let mut out = Vec::new();
    for (i, tok) in t.iter().enumerate() {
        let after_fn_or_dot = i > 0 && (t[i - 1] == Tok::Ident("fn".into()) || t[i - 1] == Tok::Punct('.'));
        if *tok != Tok::Ident("l".into()) || t.get(i + 1) != Some(&Tok::Punct('(')) || after_fn_or_dot {
            continue;
        }
        let (mut j, mut strs) = (i + 2, Vec::new());
        while let Some(Tok::Str(s)) = t.get(j) {
            strs.push(s.clone());
            j += 1;
            if t.get(j) == Some(&Tok::Punct(',')) {
                j += 1;
            }
        }
        if strs.len() == 8 && t.get(j) == Some(&Tok::Punct(')')) {
            out.push(strs);
        }
    }
    out
}

/// The corpus lines, in the order of the source, with the text of each (the fourth string of an entry).
fn corpus_lines() -> Vec<String> {
    let lines: Vec<String> = corpus_entries(CORPUS_SOURCE).into_iter().map(|s| s[3].clone()).collect();
    assert_eq!(lines.len(), 347, "the development corpus has 347 lines");
    lines
}

/// The lines of the baseline table: the column headed `line` of each row after the header.
fn baseline_lines() -> Vec<String> {
    let lines = baseline_from(include_str!("../../../docs/chat-english-baseline.tsv"));
    assert_eq!(lines.len(), 120, "the baseline has 120 lines");
    lines
}

fn baseline_from(table: &str) -> Vec<String> {
    let mut rows = table.lines().map(|l| l.trim_end_matches('\r'));
    let column = rows.next().and_then(|h| h.split('\t').position(|name| name == "line")).expect("the baseline header has a `line` column");
    rows.filter(|l| !l.trim().is_empty()).map(|l| l.split('\t').nth(column).unwrap_or("").to_string()).collect()
}

/// One row of the table: the reading of the line, and the message `reading_to_mcl` makes of it.
fn row(text: &str) -> String {
    // Exhaustive patterns, no `..`: a field added to the reader's types stops this from compiling, so the owner decides
    // whether the table shows it (and re-records the golden) or leaves it out on purpose, as the `: _` ones are today.
    let Analysis { readings, unknown, class_only: _, missing, unsupported, ambiguous_ref: _, sentences: _, alternatives: _, seq: _, marks: _ } =
        tongue().analyze(text, &LanguageContext::everything());
    let Some(r) = readings.first() else {
        return format!("{text:?} -> no reading");
    };
    let Reading { utt, confidence, certainty } = r;
    let Utterance { act, content, cue: _ } = utt;
    let pred = content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred));
    let missing: Vec<String> = missing.iter().map(|m| format!("{m:?}")).collect();
    let (msg, lost) = reading_to_mcl(r);
    format!(
        "{text:?} -> read {act:?} {pred} confidence {confidence} certainty {certainty:?} unknown {} unsupported {} missing [{}] | message {:?} certainty {:?} source {:?} nodes {} valid {} lost [{}]",
        unknown.len(),
        unsupported.is_some(),
        missing.join(" "),
        msg.act,
        msg.certainty,
        msg.source,
        msg.nodes.len(),
        msg.validate().is_ok(),
        lost.0.join(", "),
    )
}

/// The whole table: one line per line read, grouped and counted.
fn table() -> String {
    let mut out = String::new();
    let groups: [(&str, Vec<String>); 3] = [("baseline", baseline_lines()), ("corpus", corpus_lines()), ("probe", PROBE.iter().map(|s| s.to_string()).collect())];
    for (name, lines) in &groups {
        out.push_str(&format!("{name} lines {}\n", lines.len()));
        for (i, text) in lines.iter().enumerate() {
            out.push_str(&format!("{name} {i:03} {}\n", row(text)));
        }
    }
    out
}

fn entry(text: &str) -> String {
    format!("l(\"s\", \"f\", \"c\", {text:?}, \"Greet\", \"-\", \"m\", \"r\")")
}

fn texts(src: &str) -> Vec<String> {
    corpus_entries(src).into_iter().map(|e| e[3].clone()).collect()
}

/// A moved or re-indented entry is the same entry: layout, comments and wrapping do not matter, order does.
#[test]
fn the_corpus_reader_does_not_depend_on_layout() {
    let compact = format!("const DEV: &[Line] = &[\n    {},\n    {},\n];", entry("One."), entry("Two."));
    let spread = "const DEV: &[Line] = &[\n\t// l(\"not\", an, entry)\n  l(\n \"s\",\"f\",\n\"c\", \"One.\", /* inline */ \"Greet\",\n \"-\",\"m\",\"r\",\n),\n        l(\"s\", \"f\", \"c\", \"Two.\", \"Greet\", \"-\", \"m\", \"r\"),\n];";
    assert_eq!(texts(&compact), ["One.", "Two."]);
    assert_eq!(texts(spread), ["One.", "Two."]);
    let swapped = format!("[{}, {}]", entry("Two."), entry("One."));
    assert_eq!(texts(&swapped), ["Two.", "One."], "the order of the source is the order read");
}

/// A changed entry changes what is read, and an entry with an extra (or a missing) string is not read at all, so the
/// count of 347 fails and the owner looks at it. The definition and a method call named `l` are not entries.
#[test]
fn the_corpus_reader_sees_a_changed_entry_and_refuses_an_extra_field() {
    assert_ne!(texts(&entry("One.")), texts(&entry("One!")));
    let nine = "l(\"s\", \"f\", \"c\", \"One.\", \"Greet\", \"-\", \"m\", \"r\", \"extra\")";
    let seven = "l(\"s\", \"f\", \"c\", \"One.\", \"Greet\", \"-\", \"m\")";
    assert!(texts(nine).is_empty() && texts(seven).is_empty());
    let other = format!("const fn l(set: &'static str, function: &'static str) -> Line {{ x }}\nlet y = x.{};", entry("Hidden."));
    assert!(texts(&other).is_empty());
    assert_eq!(texts("let c = '\"'; let d = '\\n'; fn f<'a>(x: &'a str) {}\nl(\"s\", \"f\", \"c\", \"A \\\"quoted\\\" line\", \"Greet\", \"-\", \"m\", \"r\")"), ["A \"quoted\" line"]);
}

#[test]
fn the_baseline_reader_finds_its_column_by_name() {
    assert_eq!(baseline_from("set\tline\tnote\nsmalltalk\tHello.\tx\n\nsmalltalk\tHi.\ty\r\n"), ["Hello.", "Hi."]);
    assert_eq!(baseline_from("line\tset\nHello.\tsmalltalk\n"), ["Hello."], "a reordered table reads the same lines");
}

/// The probe sentences are each run through the reader, and the count of those plainly read
/// (a first reading at 50 or more with no unknown word) is what 3S8 starts from. On `main`
/// it is 11 of 40: the rest have no reading (a verb or a name the lexicon lacks, such as
/// "stole") or a reading with an unknown word. The floor is below that count, so a change
/// of the reader that loses ground fails here; the table itself is pinned by the next test.
#[test]
fn the_probe_sentences_read() {
    let mut plain = 0;
    for text in PROBE {
        let analysis = tongue().analyze(text, &LanguageContext::everything());
        if analysis.readings.first().is_some_and(|r| r.confidence >= 50) && !crate::reply::left_unread(&analysis) {
            plain += 1;
        }
    }
    assert!(plain >= 10, "only {plain} of the {} probe sentences are plainly read", PROBE.len());
}

#[test]
fn reading_table_is_pinned() {
    check("town-pin-heard", &table());
}

/// Packet 6L7's measure (run it with `--ignored --nocapture`): the table again with what was heard taken from the frame
/// reader's message only, and how many rows differ from the pinned table (the done-when wants under 5 percent).
#[test]
#[ignore]
fn frame_only_difference() {
    frame_only(true);
    let now = table();
    frame_only(false);
    let default_now = table();
    // what the composer says of the older reading's message, for each differing line (UKNOWN_SAIDBACK=1)
    if std::env::var_os("UKNOWN_SAIDBACK").is_some() {
        let groups: [Vec<String>; 3] = [baseline_lines(), corpus_lines(), PROBE.iter().map(|s| s.to_string()).collect()];
        for text in groups.iter().flatten() {
            let a = tongue().analyze(text, &LanguageContext::everything());
            if let Some(r) = a.readings.first() {
                eprintln!("SAID {text:?} => {:?}", tongue().said_back(&reading_to_mcl(r).0));
            }
        }
    }
    let pinned = std::fs::read_to_string(golden::workspace_root().join("golden/town-pin-heard.txt")).unwrap_or_default();
    let message = |l: &str| l.split(" | message ").nth(1).unwrap_or("").to_string();
    let (mut rows, mut differ) = (0, 0);
    for (a, b) in now.lines().zip(pinned.lines()).filter(|(a, _)| a.contains(" -> ")) {
        rows += 1;
        if message(a) != message(b) {
            differ += 1;
            eprintln!("DIFF {}\n   pinned {}\n   frame  {}", a.split(" -> ").next().unwrap_or(""), message(b), message(a));
        }
    }
    eprintln!("FRAME-ONLY: {differ} of {rows} rows differ");
    // the same table with frame-only off, in this run: what the frame reader changes against the older reading now
    let (mut rows2, mut differ2) = (0, 0);
    for (a, b) in now.lines().zip(default_now.lines()).filter(|(a, _)| a.contains(" -> ")) {
        rows2 += 1;
        if message(a) != message(b) {
            differ2 += 1;
            eprintln!("DIFF2 {}\n   old    {}\n   frame  {}", a.split(" -> ").next().unwrap_or(""), message(b), message(a));
        }
    }
    eprintln!("FRAME-ONLY vs now: {differ2} of {rows2} rows differ");
}

/// Prints, for each line of the environment variable `PROBE` (split by `|`), the message of the older reading and
/// the message `heard` gives when only the frame reader's message is used (packet 6L9's probe).
#[test]
#[ignore]
fn probe_frame_only() {
    for l in std::env::var("PROBE").unwrap_or_default().split('|') {
        let a = tongue().analyze(l, &LanguageContext::everything());
        let Some(r) = a.readings.first() else {
            eprintln!("PF {l:?}: no reading");
            continue;
        };
        let old = reading_to_mcl(r);
        frame_only(true);
        let (m, lost) = reading_to_mcl(r);
        frame_only(false);
        eprintln!("PF {l:?}\n   old   {} lost {:?}\n   frame {} lost {:?}", old.0.spell().replace('\n', " "), old.1 .0, m.spell().replace('\n', " "), lost.0);
    }
}
