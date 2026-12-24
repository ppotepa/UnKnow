//! The inventory of the examples: what the reader gives for every line of the constructions table, the intents
//! file, the memory battery and the grammar (test code only).
//!
//! `languages/en/examples.tsv` is one row per line, `source id level line state act mcl`: `state` is `read` (a
//! reading of confidence 50 or more, nothing unknown or unsupported), `weak` (a reading otherwise) or `none`;
//! `act` is the act of the best reading; `mcl` is the message of that reading as MCL. `UPDATE_GOLDEN=1` writes the file.

use super::classes::{classify, has, rows, Cls, Word};
use super::verdict::{flipped, question, Kind, Slot, Trouble};
use crate::english::speech::heard;
use crate::english::{Analysis, Engine, LanguageContext, LanguageEngine};

const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../languages/en/examples.tsv");
// The table the compiler writes from languages/en/catalogue/*.ron (OUT_DIR/en/lingua-constructions.tsv).
const TABLE: &str = include_str!(concat!(env!("OUT_DIR"), "/en/lingua-constructions.tsv"));
const BATTERY: &str = include_str!("../../../../../languages/en/battery.txt");
const GRAMMAR: &str = include_str!(concat!(env!("OUT_DIR"), "/en/grammar.txt"));

/// One line of the inventory, before the reader has read it.
struct Row {
    source: &'static str,
    id: String,
    level: String,
    line: String,
}

/// What the reader gives for one line.
struct Read {
    state: &'static str,
    act: String,
    mcl: String,
}

fn table_rows() -> Vec<Row> {
    TABLE
        .lines()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert!(f.len() >= 4, "lingua-constructions.tsv: a row has fewer than 4 columns: {l:?}");
            Row { source: "table", id: format!("{}/{}", f[1], f[2]), level: f[0].to_string(), line: f[3].to_string() }
        })
        .collect()
}

/// The `e:` lines of the intents file, each with the name of its `[intent NAME ...]` section.
fn intent_rows() -> Vec<Row> {
    let mut out = Vec::new();
    let mut name: Option<String> = None;
    for l in crate::english::intents::text().lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("[intent ") {
            name = rest.split_whitespace().next().map(|n| n.trim_end_matches(']').to_string());
        } else if t.starts_with('[') && t.ends_with(']') && !t.contains(' ') {
            // A section of another kind (casual, words, ...): its lines have no intent.
            name = None;
        } else if let Some(e) = t.strip_prefix("e:") {
            let id = name.clone().expect("an e: line of intents.txt is in an [intent] section");
            out.push(Row { source: "intents", id, level: "-".to_string(), line: e.trim().to_string() });
        }
    }
    out
}

fn battery_rows() -> Vec<Row> {
    BATTERY
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| Row { source: "battery", id: (i + 1).to_string(), level: "-".to_string(), line: l.trim().to_string() })
        .collect()
}

/// The `example` lines of the grammar, each with its construction. A construction made from a template has the
/// template's level unless it has its own.
fn grammar_rows() -> Vec<Row> {
    // (is a construction, name, template, own level, examples) of the block being read.
    type Block = (bool, String, Option<String>, Option<String>, Vec<String>);
    let mut templates: Vec<(String, Option<String>)> = Vec::new();
    let mut out: Vec<Row> = Vec::new();
    let mut open: Option<Block> = None;
    for raw in GRAMMAR.lines() {
        let t = raw.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if raw.starts_with(' ') || raw.starts_with('\t') {
            if let Some(b) = open.as_mut() {
                let mut words = t.split_whitespace();
                match words.next() {
                    Some("level") => b.3 = words.next().map(str::to_string),
                    Some("example") => b.4.push(t["example".len()..].trim().to_string()),
                    _ => {}
                }
            }
            continue;
        }
        if let Some(b) = open.take() {
            close(b, &mut templates, &mut out);
        }
        if let Some(rest) = t.strip_prefix("template ") {
            let name = rest.split('<').next().unwrap_or("").trim().to_string();
            open = Some((false, name, None, None, Vec::new()));
        } else if let Some(rest) = t.strip_prefix("construction ") {
            let (name, template) = match rest.split_once('=') {
                Some((n, tpl)) => (n.trim().to_string(), Some(tpl.trim().split('<').next().unwrap_or("").trim().to_string())),
                None => (rest.trim().to_string(), None),
            };
            open = Some((true, name, template, None, Vec::new()));
        }
    }
    if let Some(b) = open.take() {
        close(b, &mut templates, &mut out);
    }
    out
}

fn close(b: (bool, String, Option<String>, Option<String>, Vec<String>), templates: &mut Vec<(String, Option<String>)>, out: &mut Vec<Row>) {
    let (is_construction, name, template, level, examples) = b;
    if !is_construction {
        templates.push((name, level));
        return;
    }
    let inherited = template.and_then(|tpl| templates.iter().rev().find(|(n, _)| *n == tpl).and_then(|(_, l)| l.clone()));
    let level = level.or(inherited).unwrap_or_else(|| "-".to_string());
    for line in examples {
        out.push(Row { source: "grammar", id: name.clone(), level: level.clone(), line });
    }
}

fn inventory() -> Vec<Row> {
    let mut all = table_rows();
    all.extend(intent_rows());
    all.extend(battery_rows());
    all.extend(grammar_rows());
    all
}

/// The reader's reading of every row of the inventory, in order.
fn read_all(all: &[Row]) -> Vec<Read> {
    let cx = LanguageContext::everything();
    // The inventory records the readers as they are without the chart reader, which is measured against it.
    crate::english::graph::set_enabled(false);
    let reads = all.iter()
        .map(|r| {
            let a: Analysis = Engine.analyze(&r.line, &cx);
            read_of(&a)
        })
        .collect();
    crate::english::graph::set_enabled(true);
    reads
}

fn read_of(a: &Analysis) -> Read {
    match a.readings.first() {
        None => Read { state: "none", act: String::new(), mcl: String::new() },
        Some(r) => {
            let state = if r.confidence >= 50 && a.unknown.is_empty() && a.unsupported.is_none() { "read" } else { "weak" };
            Read { state, act: format!("{:?}", r.utt.act), mcl: heard(r).0.spell() }
        }
    }
}

/// A cell of the tab-separated file: no tab or line break inside.
fn cell(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

fn tsv(all: &[Row], reads: &[Read]) -> String {
    let mut out = String::from("source\tid\tlevel\tline\tstate\tact\tmcl\n");
    for (r, x) in all.iter().zip(reads) {
        out += &format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\n", r.source, cell(&r.id), cell(&r.level), cell(&r.line), x.state, x.act, cell(&x.mcl));
    }
    out
}

#[test]
fn the_inventory_is_what_the_reader_gives() {
    let all = inventory();
    let text = tsv(&all, &read_all(&all));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::write(EXAMPLES, &text).expect("write languages/en/examples.tsv");
        return;
    }
    let file = std::fs::read_to_string(EXAMPLES).expect("languages/en/examples.tsv (UPDATE_GOLDEN=1 writes it)");
    let file = file.replace("\r\n", "\n");
    if file != text {
        let n = file.lines().zip(text.lines()).position(|(a, b)| a != b).unwrap_or(file.lines().count().min(text.lines().count()));
        panic!("examples.tsv differs from the reader at line {}: file {:?}, reader {:?}", n + 1, file.lines().nth(n), text.lines().nth(n));
    }
}

#[test]
fn the_inventory_counts_are_printed() {
    let all = inventory();
    let reads = read_all(&all);
    assert!(all.len() > 350, "the inventory has {} rows", all.len());
    for source in ["table", "intents", "battery", "grammar"] {
        let (mut read, mut weak, mut none) = (0, 0, 0);
        for (_, x) in all.iter().zip(&reads).filter(|(r, _)| r.source == source) {
            match x.state {
                "read" => read += 1,
                "weak" => weak += 1,
                _ => none += 1,
            }
        }
        println!("{source}: read {read}, weak {weak}, none {none}");
    }
}

#[test]
fn every_class_of_the_table_is_declared_in_the_grammar() {
    let line = |key: &str| {
        GRAMMAR
            .lines()
            .find(|l| l.split_whitespace().next() == Some(key))
            .unwrap_or_else(|| panic!("grammar.txt has no {key} line"))
    };
    let classes: Vec<&str> = line("classes").split_whitespace().skip(1).collect();
    let features: Vec<&str> = line("features").split_whitespace().skip(1).collect();
    for r in rows() {
        if r.class == "VOBJ" {
            continue;
        }
        assert!(classes.contains(&r.class), "class {} of {} is not a class of grammar.txt", r.class, r.word);
        // The roles of a question word (place, time, theme, ...) are read by the verdict, not by the chart:
        // they are not bits of the grammar's features.
        if r.class == "WH" {
            continue;
        }
        for f in &r.feats {
            assert!(features.contains(f), "feature {f} of {} is not a feature of grammar.txt", r.word);
        }
    }
}

/// The class of a word by its name.
fn cls_of<'a>(w: &'a Word, class: &str) -> Option<&'a Cls> {
    w.cls.iter().find(|c| c.class == class)
}

#[test]
fn classify_gives_each_word_its_classes() {
    let w = classify("Where did you see the baker?");
    assert!(has(&w[0], "WH"));
    assert!(cls_of(&w[1], "DO").is_some_and(|c| c.feats.contains(&"past")));
    assert!(cls_of(&w[2], "PRON").is_some_and(|c| c.feats.contains(&"2s")));
    let see = cls_of(&w[3], "V").expect("see is a V");
    assert_eq!(see.lemma, Some("see"));
    assert!(see.feats.contains(&"base") && see.feats.contains(&"obj"));
    assert!(has(&w[4], "DET"));
    assert!(cls_of(&w[5], "N").is_some_and(|c| c.feats.contains(&"3s")));
    assert!(cls_of(&w[6], "END").is_some_and(|c| c.feats.contains(&"q")));

    // "can" is a modal and no noun of the lexicon; "well" is an adverb row and a noun of the lexicon, so its noun
    // is a guess (penalty 2).
    let can = classify("can");
    assert_eq!(cls_of(&can[0], "MOD").map(|c| c.penalty), Some(0));
    assert!(cls_of(&can[0], "N").is_none());
    let well = classify("well");
    assert_eq!(cls_of(&well[0], "ADV").map(|c| c.penalty), Some(0));
    assert_eq!(cls_of(&well[0], "N").map(|c| c.penalty), Some(2));

    let goed = classify("goed");
    let v = cls_of(&goed[0], "V").expect("goed is a V");
    assert_eq!((v.lemma, v.penalty), (Some("go"), 3));
    assert!(v.feats.contains(&"past"));

    assert!(classify("zorb")[0].cls.is_empty());
    assert!(has(&classify("Alta")[0], "NAME"));
    assert!(classify("I don't know").iter().any(|w| has(w, "NOT")));

    let bread = classify("Bread");
    let end = bread.last().expect("a line has a last word");
    assert!(has(end, "END"));
    assert!(text_is_empty_at(end, (5, 5)));
    let feats = cls_of(end, "END").map(|c| c.feats.clone()).unwrap_or_default();
    assert_eq!(feats, vec!["q", "stop", "bang"]);
}

fn text_is_empty_at(w: &Word, span: (usize, usize)) -> bool {
    w.text.is_empty() && w.span == span
}

fn open(slot: Slot, said: &[&str], verb: Option<&str>, need: Option<&str>) -> Trouble {
    Trouble {
        kind: Kind::Open {
            slot,
            said: said.iter().map(|s| s.to_string()).collect(),
            verb: verb.map(str::to_string),
            need: need.map(str::to_string),
        },
        certain: true,
    }
}

#[test]
fn the_question_names_the_open_slot() {
    let cases: Vec<(Trouble, &str)> = vec![
        (open(Slot::Subject, &["Where", "is"], None, None), "Where is what?"),
        (open(Slot::Verb, &["Did", "you"], None, None), "Did I what?"),
        (open(Slot::Verb, &["I", "am"], None, None), "You are what?"),
        (open(Slot::Predicate, &["The", "bread", "is"], None, None), "The bread is what?"),
        (open(Slot::Noun, &["Where", "is", "the"], None, None), "The what?"),
        (open(Slot::Noun, &["I", "have", "my"], None, None), "Your what?"),
        (open(Slot::AfterPrep, &["I", "want", "to"], None, None), "To do what?"),
        (open(Slot::AfterPrep, &["I", "went", "to"], None, None), "To where?"),
        (open(Slot::AfterPrep, &["I", "talk", "about"], None, None), "About what?"),
        (open(Slot::Complement, &["I", "want"], Some("want"), Some("theme")), "Want what?"),
        (open(Slot::Complement, &["I", "go"], Some("go"), Some("goal")), "Go where?"),
        (open(Slot::Complement, &["Give", "me"], Some("give"), Some("recipient theme")), "Give what?"),
        (open(Slot::Complement, &["Give", "me"], Some("give"), Some("recipient")), "Give who?"),
        (open(Slot::Other, &["I"], None, None), ""),
    ];
    for (t, want) in &cases {
        let got = question(t, "");
        if want.is_empty() {
            assert_eq!(got, None, "{:?}", t.kind);
        } else {
            assert_eq!(got.as_deref(), Some(*want), "{:?}", t.kind);
        }
    }

    // A word the grammar cannot place is asked about by the class of its slot.
    let zorb = |class: &str, span: (usize, usize)| Trouble { kind: Kind::Unknown { span, class: class.to_string() }, certain: false };
    assert_eq!(question(&zorb("N", (13, 17)), "Where is the zorb?").as_deref(), Some("What is a zorb?"));
    assert_eq!(question(&zorb("N", (13, 18)), "Where is the zorbs?").as_deref(), Some("What are zorbs?"));
    assert_eq!(question(&zorb("N", (13, 16)), "Where is the owl?").as_deref(), Some("What is an owl?"));
    assert_eq!(question(&zorb("V", (2, 8)), "I zorbed the bread.").as_deref(), Some("What do you mean, zorbed?"));
    assert_eq!(question(&zorb("N", (3, 11)), "Is business good?").as_deref(), Some("What do you mean, business?"));

    assert_eq!(flipped(&words(&["Did", "you"])), words(&["Did", "I"]));
    assert_eq!(flipped(&words(&["Can", "I"])), words(&["Can", "you"]));
    assert_eq!(flipped(&words(&["I", "am"])), words(&["you", "are"]));
    assert_eq!(flipped(&words(&["Are", "you"])), words(&["am", "I"]));
    assert_eq!(flipped(&words(&["Where", "did", "you"])), words(&["Where", "did", "I"]));
    assert_eq!(flipped(&words(&["I", "was"])), words(&["you", "were"]));
    assert_eq!(flipped(&words(&["You", "were"])), words(&["I", "was"]));
}

fn words(ws: &[&str]) -> Vec<String> {
    ws.iter().map(|w| w.to_string()).collect()
}

#[test]
fn zz_dump_tmp() {
    let all = inventory();
    std::fs::write(std::env::var("ZZ_DUMP").unwrap(), tsv(&all, &read_all(&all))).unwrap();
}
