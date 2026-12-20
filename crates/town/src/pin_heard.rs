//! Pins what the reader makes of each line before the normaliser of `hear.rs` exists
//! (docs/lingua.md, step 3S8p). Nothing here changes the game: it reads lines and writes a
//! table. The golden text (`golden/town-pin-heard.txt`) is what `reading_to_mcl` gives on
//! `main` when it was recorded; a step that moves it is wrong.
//!
//! Three sets of lines, each read by `english::Engine` with `LanguageContext::everything()`
//! (the first reading, as `note_heard` takes it) and then turned by `reading_to_mcl`:
//! the 120 lines of `languages/en/chat-english-baseline.tsv`; the 344 lines of the development
//! corpus, which is private to `lingua` and so is read from its source text by
//! `include_str!` (each `l(...)` line holds the line as its fourth string); and the 40
//! `PROBE` sentences of told deeds (named people, past and relative days, reported speech,
//! stock, questions), which 3S8 must keep or refuse.
//!
//! Each row of the table is the reading (act, predicate, confidence, certainty, unknown
//! words, unsupported span, missing roles) and the message (act, certainty, source,
//! whether it validates, what was lost). Nothing reads the clock, a file (but the
//! compiled-in texts and the golden file) or the network; nothing is floating point.
use golden::check;
use lingua::english::speech::heard as reading_to_mcl;
use lingua::english::{Engine, LanguageContext, LanguageEngine};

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

/// The strings of a source line, unescaped for `\\` and `\"` only.
fn strings(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (c, cur.as_mut()) {
            ('"', None) => cur = Some(String::new()),
            ('"', Some(_)) => out.push(cur.take().unwrap_or_default()),
            ('\\', Some(s)) => match chars.next() {
                Some(e) => s.push(e),
                None => s.push('\\'),
            },
            (c, Some(s)) => s.push(c),
            (_, None) => {}
        }
    }
    out
}

/// The corpus lines, in the order of the source, with the text of each.
fn corpus_lines() -> Vec<String> {
    let lines: Vec<String> = CORPUS_SOURCE
        .lines()
        .filter(|l| l.starts_with("    l(\""))
        .map(|l| {
            let s = strings(l);
            assert_eq!(s.len(), 8, "an entry of the corpus has eight strings: {l}");
            s[3].clone()
        })
        .collect();
    assert_eq!(lines.len(), 347, "the development corpus has 347 lines");
    lines
}

/// The 120 lines of the baseline table (column 2 of each row after the header).
fn baseline_lines() -> Vec<String> {
    let lines: Vec<String> = include_str!("../../../languages/en/chat-english-baseline.tsv")
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split('\t').nth(1).unwrap_or("").to_string())
        .collect();
    assert_eq!(lines.len(), 120, "the baseline has 120 lines");
    lines
}

/// One row of the table: the reading of the line, and the message `reading_to_mcl` makes of it.
fn row(text: &str) -> String {
    let analysis = Engine.analyze(text, &LanguageContext::everything());
    let Some(r) = analysis.readings.first() else {
        return format!("{text:?} -> no reading");
    };
    let pred = r.utt.content.as_ref().map_or("-".to_string(), |c| format!("{:?}", c.pred));
    let missing: Vec<String> = analysis.missing.iter().map(|m| format!("{m:?}")).collect();
    let (msg, lost) = reading_to_mcl(r);
    format!(
        "{text:?} -> read {:?} {pred} confidence {} certainty {:?} unknown {} unsupported {} missing [{}] | message {:?} certainty {:?} source {:?} nodes {} valid {} lost [{}]",
        r.utt.act,
        r.confidence,
        r.certainty,
        analysis.unknown.len(),
        analysis.unsupported.is_some(),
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

/// The probe sentences are each run through the reader, and the count of those plainly read
/// (a first reading at 50 or more with no unknown word) is what 3S8 starts from. On `main`
/// it is 11 of 40: the rest have no reading (a verb or a name the lexicon lacks, such as
/// "stole") or a reading with an unknown word. The floor is below that count, so a change
/// of the reader that loses ground fails here; the table itself is pinned by the next test.
#[test]
fn the_probe_sentences_read() {
    let mut plain = 0;
    for text in PROBE {
        let analysis = Engine.analyze(text, &LanguageContext::everything());
        if analysis.readings.first().is_some_and(|r| r.confidence >= 50) && analysis.unknown.is_empty() {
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
    lingua::english::speech::set_frame_only(true);
    let now = table();
    lingua::english::speech::set_frame_only(false);
    let default_now = table();
    // what the composer says of the older reading's message, for each differing line (UKNOWN_SAIDBACK=1)
    if std::env::var_os("UKNOWN_SAIDBACK").is_some() {
        let groups: [Vec<String>; 3] = [baseline_lines(), corpus_lines(), PROBE.iter().map(|s| s.to_string()).collect()];
        for text in groups.iter().flatten() {
            let a = Engine.analyze(text, &LanguageContext::everything());
            if let Some(r) = a.readings.first() {
                eprintln!("SAID {text:?} => {:?}", lingua::english::speech::said_back(&reading_to_mcl(r).0));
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
        let a = Engine.analyze(l, &LanguageContext::everything());
        let Some(r) = a.readings.first() else {
            eprintln!("PF {l:?}: no reading");
            continue;
        };
        let old = reading_to_mcl(r);
        lingua::english::speech::set_frame_only(true);
        let (m, lost) = reading_to_mcl(r);
        lingua::english::speech::set_frame_only(false);
        eprintln!("PF {l:?}\n   old   {} lost {:?}\n   frame {} lost {:?}", old.0.spell().replace('\n', " "), old.1 .0, m.spell().replace('\n', " "), lost.0);
    }
}
