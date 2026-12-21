//! The tables of the shadow tool and the two summaries written from them.

use super::kind::{Kind, Sub};
use std::collections::BTreeMap;

/// One table row of one switch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub source: String,
    pub line: String,
    pub verdict: &'static str,
    pub off: String,
    pub on: String,
    /// The kind of a `differs` row (`weight`, `order`, `message/<sub>`, `analysis`); none for the other verdicts.
    pub kind: Option<Kind>,
    /// The reader of the best message with the switch off and on (`-` when the engine cannot say).
    pub reader_off: String,
    pub reader_on: String,
}

/// The table of one switch (or `all`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub rows: Vec<Row>,
}

pub const VERDICTS: [&str; 5] = ["same", "differs", "only-off", "only-on", "neither"];
const SHOWN: usize = 3;
const TOP: usize = 10;

fn row_text(r: &Row) -> String {
    let kind = r.kind.map(Kind::label).unwrap_or_else(|| "-".to_string());
    format!("{}\t{}\t{}\t{}\t{}\t{kind}\t{}\t{}", r.source, r.line, r.verdict, r.off, r.on, r.reader_off, r.reader_on)
}

/// The counts of a set of rows: the verdicts, then the kinds of the differences.
#[derive(Default, Clone, Debug)]
struct Counts {
    verdicts: [usize; 5],
    weight: usize,
    order: usize,
    analysis: usize,
    message: usize,
    subs: [usize; 8],
}

impl Counts {
    fn add(&mut self, r: &Row) {
        self.verdicts[VERDICTS.iter().position(|v| *v == r.verdict).unwrap_or(0)] += 1;
        match r.kind {
            Some(Kind::Weight) => self.weight += 1,
            Some(Kind::Order) => self.order += 1,
            Some(Kind::Analysis) => self.analysis += 1,
            Some(Kind::Message(s)) => {
                self.message += 1;
                self.subs[Sub::ALL.iter().position(|x| *x == s).unwrap_or(0)] += 1;
            }
            None => {}
        }
    }

    fn of(rows: &[Row]) -> Counts {
        let mut c = Counts::default();
        rows.iter().for_each(|r| c.add(r));
        c
    }

    fn verdict_text(&self) -> String {
        VERDICTS.iter().zip(self.verdicts).map(|(v, n)| format!("{v} {n}")).collect::<Vec<_>>().join(", ")
    }

    fn kind_text(&self) -> String {
        let subs: Vec<String> = Sub::ALL.iter().zip(self.subs).filter(|(_, n)| *n > 0).map(|(s, n)| format!("{} {n}", s.name())).collect();
        format!("weight {}, order {}, message {} ({}), analysis {}", self.weight, self.order, self.message, subs.join(", "), self.analysis)
    }
}

impl Table {
    pub fn tsv(&self) -> String {
        let mut s = String::from("source\tline\tverdict\toff\ton\tkind\treader-off\treader-on\n");
        for r in &self.rows {
            s.push_str(&row_text(r));
            s.push('\n');
        }
        s
    }
}

fn corpus(r: &Row) -> &str {
    r.source.split(':').next().unwrap_or("")
}

/// The ten readers with the most `message` differences, by `pick` (the off or the on side).
fn top(rows: &[Row], pick: fn(&Row) -> &str) -> Vec<(String, usize)> {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows.iter().filter(|r| matches!(r.kind, Some(Kind::Message(_)))) {
        *by.entry(pick(r)).or_default() += 1;
    }
    let mut v: Vec<(String, usize)> = by.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.truncate(TOP);
    v
}

/// `shadow-summary.txt`: per switch the counts and the kinds of the differences, by corpus, the ten readers with the most
/// `message` differences, and the first few lines of each kind of stand-alone difference.
pub fn summary(tables: &[Table], lines: usize) -> String {
    let mut s = format!("shadow: {lines} lines, each read with every switch off and with the switch on\n");
    s.push_str("from-grammar compares the wording of what is read (switches off), through the port, under the composer; its differences are message/said\n");
    s.push_str("kinds are decided on typed messages and weights: weight, order, message/<act|event|shape|marks|roles|absent|list|said>, analysis\n");
    s.push_str("reader is route/construction: route turns (the port's turn reading) or analyze, construction from the chart reader (graph:) or the construction reader (kind:); - when the engine cannot say\n");
    for t in tables {
        s.push_str(&format!("\n== {}\n{}\n{}\n", t.name, Counts::of(&t.rows).verdict_text(), Counts::of(&t.rows).kind_text()));
        let mut by: BTreeMap<&str, Vec<Row>> = BTreeMap::new();
        for r in &t.rows {
            by.entry(corpus(r)).or_default().push(r.clone());
        }
        for (name, rows) in by {
            let c = Counts::of(&rows);
            s.push_str(&format!("{}\t{name}\t{}\t{}\n", t.name, c.verdict_text(), c.kind_text()));
        }
        for (label, pick) in [("on", (|r: &Row| r.reader_on.as_str()) as fn(&Row) -> &str), ("off", |r: &Row| r.reader_off.as_str())] {
            let list = top(&t.rows, pick);
            if list.is_empty() {
                continue;
            }
            s.push_str(&format!("-- top readers of message differences, {label} side\n"));
            for (name, n) in list {
                s.push_str(&format!("{n}\t{name}\n"));
            }
        }
        for v in ["only-off", "only-on"] {
            let shown: Vec<&Row> = t.rows.iter().filter(|r| r.verdict == v).take(SHOWN).collect();
            if !shown.is_empty() {
                s.push_str(&format!("-- first {} of {v}\n", shown.len()));
                shown.iter().for_each(|r| s.push_str(&format!("{}\n", row_text(r))));
            }
        }
    }
    s
}

/// `shadow-decide.txt`: for each switch one line of tab-separated counts, for the coordinator to read first.
pub fn decide(tables: &[Table]) -> String {
    let mut s = String::from("# SWITCH\tlines\tsame\tweight\torder\tmessage\tanalysis\tonly-off\tonly-on\tneither\n");
    for t in tables {
        let c = Counts::of(&t.rows);
        let v = c.verdicts;
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            t.name,
            t.rows.len(),
            v[0],
            c.weight,
            c.order,
            c.message,
            c.analysis,
            v[2],
            v[3],
            v[4]
        ));
    }
    s
}
