//! Writes the transcript of a suite (everything), its dialogue view (just the talk) and the indicator table.

use std::fmt::Write;

use super::judge::{summary, Cell, INDICATORS};
use super::play::{Kind, Played};
use super::scenario::Tag;

fn q(s: &str) -> String {
    format!("{s:?}")
}

fn cell_text(c: &Cell) -> String {
    match c {
        Cell::Na => "-".into(),
        Cell::Ok => "ok".into(),
        Cell::Crack(l, _) => format!("CRACK({})", l.name()),
    }
}

pub fn transcript(suite: &str, profile: &str, plays: &[Played]) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "dialogs transcript");
    let _ = writeln!(o, "suite: {suite}");
    let _ = writeln!(o, "profile: {profile}");
    let _ = writeln!(o, "scenarios: {}", plays.len());
    let _ = writeln!(o, "indicators: {}", INDICATORS.iter().map(|(c, n)| format!("{c}={n}")).collect::<Vec<_>>().join("; "));
    for p in plays {
        let s = &p.scenario;
        let _ = writeln!(o, "\n== scenario {} ({}) seed {} profile {}", s.name, s.category, s.seed, p.profile);
        let _ = writeln!(o, "resident: {} id {}", p.resident, p.resident_id);
        for d in &p.describe {
            let _ = writeln!(o, "  {d}");
        }
        for (k, (name, id, at, desc)) in p.bystanders.iter().enumerate() {
            let _ = writeln!(o, "bystander {}: {name} id {id}, {at} tiles from the resident", k + 1);
            for d in desc {
                let _ = writeln!(o, "  {d}");
            }
        }
        for n in &p.notes {
            let _ = writeln!(o, "note: {n}");
        }
        for t in &p.turns {
            match t.kind {
                Kind::Wait => {
                    let _ = writeln!(o, "-- turn {} [{}] {} at {}", t.n, t.clock, t.line, t.place);
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "   unprompted: {who}: {}", q(text));
                    }
                }
                Kind::Aside => {
                    let _ = writeln!(o, "-- turn {} [{}] at {}", t.n, t.clock, t.place);
                    let _ = writeln!(o, "   {}: {}", t.voice, q(&t.line));
                    let _ = writeln!(o, "   reach (the player): {}", t.reach);
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "   other: {who}: {}", q(text));
                    }
                    for b in &t.bystander {
                        let _ = writeln!(o, "   bystander: {b}");
                    }
                }
                Kind::Say => {
                    let tag = match t.tag {
                        Tag::Plain => "",
                        Tag::Follow => " (follow-up)",
                        Tag::Tell => " (tells)",
                    };
                    let _ = writeln!(o, "-- turn {} [{}] at {}", t.n, t.clock, t.place);
                    let _ = writeln!(o, "   {}{tag}: {}", t.voice, q(&t.line));
                    let _ = writeln!(o, "   reach: {}; reply took {} s", t.reach, t.waited);
                    if t.answers.is_empty() {
                        let _ = writeln!(o, "   answer: NO REPLY ({}, waited {} s)", if t.timeout { "timeout" } else { "none was planned" }, t.waited);
                    }
                    for a in &t.answers {
                        let _ = writeln!(o, "   answer: {} ({:?}, after {} s): {} kind={}", a.speaker, a.act, a.after, q(&a.text), a.kind.word());
                        let _ = writeln!(o, "   answer-mcl: {}", a.mcl);
                    }
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "   other: {who}: {}", q(text));
                    }
                    if let Some(r) = &t.read {
                        let _ = writeln!(o, "   reader: {} act={:?} pred={} conf={} unknown={}{} class_only={} missing={:?} ambiguous={} unsupported={} sentences={}", r.kind, r.act, r.pred, r.conf, r.unknown, if r.unknown_words.is_empty() { String::new() } else { format!(" {:?}", r.unknown_words) }, r.class_only, r.missing, r.ambiguous, r.unsupported, r.sentences);
                        let _ = writeln!(o, "   read-mcl: {}", r.mcl);
                        if let Some(choice) = &r.choice {
                            let _ = writeln!(o, "   interpretation: {choice}");
                        }
                    } else {
                        let _ = writeln!(o, "   reader: (the line did not reach the resident's reader)");
                    }
                    if let Some(c) = &t.ctx {
                        let _ = writeln!(o, "   context: conv={} refs={} last={} mentions=[{}] knows={} says={}", c.conv, c.refs, c.last, c.mentions.join(", "), c.knows, c.says);
                    }
                    if let Some(c) = &t.control {
                        let _ = writeln!(o, "   control (no thread): {} act={:?} conf={} missing={:?} topics={:?}", if c.some { "read" } else { "none" }, c.act, c.conf, c.missing, c.topics);
                    }
                    let _ = writeln!(o, "   memory: kept={}; new facts {:?}; facts held {}", t.kept, t.facts_new, t.facts_all.len());
                    for b in &t.bystander {
                        let _ = writeln!(o, "   bystander: {b}");
                    }
                    let _ = writeln!(o, "   thread-after: {}{}", t.thread_after, if t.thread_expected { "" } else { "  (no thread was open before this line)" });
                    let _ = writeln!(o, "   flags: {}", INDICATORS.iter().zip(&t.cells).map(|((c, _), cell)| format!("{c}={}", cell_text(cell))).collect::<Vec<_>>().join(" "));
                    for ((c, _), cell) in INDICATORS.iter().zip(&t.cells) {
                        if let Cell::Crack(l, why) = cell {
                            let _ = writeln!(o, "   crack {c} [{}]: {why}", l.name());
                        }
                    }
                }
            }
        }
    }
    o.push_str(&tables(plays));
    o
}

/// The table scenario x indicator, the cracks by layer, and the totals.
pub fn tables(plays: &[Played]) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "\n== table scenario x indicator (ok = all applicable turns fine, X<n> = n cracked turns, - = did not apply)");
    let _ = writeln!(o, "table\tscenario\t{}", INDICATORS.iter().map(|(c, _)| c.to_string()).collect::<Vec<_>>().join("\t"));
    for p in plays {
        let _ = writeln!(o, "table\t{}\t{}", p.scenario.name, (0..INDICATORS.len()).map(|i| summary(p, i)).collect::<Vec<_>>().join("\t"));
    }
    let _ = writeln!(o, "\n== cracks (scenario, turn, indicator, layer: detail)");
    let mut by_layer: std::collections::BTreeMap<&str, usize> = Default::default();
    let mut by_ind = [0usize; 7];
    let mut applied = [0usize; 7];
    for p in plays {
        for t in &p.turns {
            for (i, c) in t.cells.iter().enumerate() {
                match c {
                    Cell::Na => {}
                    Cell::Ok => applied[i] += 1,
                    Cell::Crack(l, why) => {
                        applied[i] += 1;
                        by_ind[i] += 1;
                        *by_layer.entry(l.name()).or_default() += 1;
                        let _ = writeln!(o, "crack\t{}\t{}\t{}\t{}\t{}", p.scenario.name, t.n, INDICATORS[i].0, l.name(), why);
                    }
                }
            }
        }
    }
    let _ = writeln!(o, "\n== totals");
    // Every stated part has a basis (docs/lingua.md section 22.16): the answered turns, and those whose source stage names one.
    let answered: Vec<&super::play::Turn> = plays.iter().flat_map(|p| p.turns.iter()).filter(|t| t.kind == Kind::Say && !t.answers.is_empty()).collect();
    let based = answered.iter().filter(|t| super::judge::basis_of(t).is_some_and(|b| b != "unset")).count();
    let _ = writeln!(o, "basis\tanswered {}\twith a basis {based}", answered.len());
    for (i, (c, name)) in INDICATORS.iter().enumerate() {
        let _ = writeln!(o, "total\t{c}\t{name}\tapplied {}\tcracked {}", applied[i], by_ind[i]);
    }
    for (l, n) in &by_layer {
        let _ = writeln!(o, "layer\t{l}\t{n}");
    }
    o
}

/// Just the dialogue, for reading.
pub fn dialogue(suite: &str, profile: &str, plays: &[Played]) -> String {
    let mut o = format!("dialogue view of {suite} on {profile}\n");
    for p in plays {
        let first = p.resident.split(' ').next().unwrap_or("Resident");
        let _ = writeln!(o, "\n== {} ({}) with {}", p.scenario.name, p.scenario.category, p.resident);
        for t in &p.turns {
            match t.kind {
                Kind::Wait => {
                    let _ = writeln!(o, "   [{}]", t.line);
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "{who}: {text}");
                    }
                }
                Kind::Aside => {
                    let _ = writeln!(o, "{}: {}", t.voice, t.line);
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "{who}: {text}");
                    }
                }
                Kind::Say => {
                    let who = if t.voice == "you" { "You".to_string() } else { t.voice.clone() };
                    let first = t.answers.first().and_then(|a| a.speaker.split(' ').next()).unwrap_or(first);
                    let _ = writeln!(o, "{who}: {}", t.line);
                    if t.answers.is_empty() {
                        let _ = writeln!(o, "{first}: (says nothing)");
                    }
                    for a in &t.answers {
                        let _ = writeln!(o, "{first}: {}", a.text);
                    }
                    // What the reply rests on, for `scripts/check-owner.py` (a line that is not a reply).
                    if let Some(basis) = super::judge::basis_of(t) {
                        let _ = writeln!(o, "   [basis {basis}]");
                    }
                    let _ = writeln!(o, "   [kind {}]", t.answers.first().map_or("none", |a| a.kind.word()));
                    for (who, text) in &t.others {
                        let _ = writeln!(o, "{who}: {text}");
                    }
                }
            }
        }
    }
    o
}

fn agree_row(o: &mut String, name: &str, pairs: &[bool]) {
    let k = pairs.iter().filter(|x| **x).count();
    // A group no line of the sample fits has no share: it is not counted as 0%.
    let share = if pairs.is_empty() { "-".to_string() } else { format!("{:.0}%", 100.0 * k as f64 / pairs.len() as f64) };
    let _ = writeln!(o, "| {name} | {k} | {} | {share} |", pairs.len());
}

/// The invariance table: one line for all the pairs, then one per group of wraps; each says how many agree of all.
pub fn invariance(rows: &[(&str, bool)]) -> String {
    let mut o = String::from("| group | agreeing | all | share |\n|---|---|---|---|\n");
    let all: Vec<bool> = rows.iter().map(|r| r.1).collect();
    agree_row(&mut o, "whole", &all);
    for g in super::gen::GROUPS {
        let xs: Vec<bool> = rows.iter().filter(|r| r.0 == g).map(|r| r.1).collect();
        agree_row(&mut o, g, &xs);
    }
    o
}

/// One exchange of a transcript, as `--compare` and `--sample` read it back.
#[derive(Clone, Debug, Default)]
pub struct Exchange {
    pub scenario: String,
    pub turn: usize,
    pub line: String,
    pub answer: String,
    pub flags: String,
}

#[derive(Clone, Debug, Default)]
pub struct Parsed {
    pub suite: String,
    pub profile: String,
    pub exchanges: Vec<Exchange>,
    pub table: Vec<(String, Vec<String>)>,
    pub cracks: Vec<String>,
}

/// Reads a transcript back (the lines this module writes).
pub fn parse(text: &str) -> Parsed {
    let mut p = Parsed::default();
    let mut scenario = String::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("suite: ") {
            p.suite = v.to_string();
        } else if let Some(v) = line.strip_prefix("profile: ") {
            p.profile = v.to_string();
        } else if let Some(v) = line.strip_prefix("== scenario ") {
            scenario = v.split(' ').next().unwrap_or("").to_string();
        } else if let Some(v) = line.strip_prefix("-- turn ") {
            let n = v.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
            p.exchanges.push(Exchange { scenario: scenario.clone(), turn: n, ..Default::default() });
        } else if let Some(v) = line.strip_prefix("   you") {
            if let (Some(e), Some(i)) = (p.exchanges.last_mut(), v.find(": ")) {
                e.line = v[i + 2..].to_string();
            }
        } else if let Some(v) = line.strip_prefix("   answer: ") {
            if let Some(e) = p.exchanges.last_mut() {
                if !e.answer.is_empty() {
                    e.answer.push_str(" / ");
                }
                let said = v.split_once("): ").map_or(v, |x| x.1);
                e.answer.push_str(said.rsplit_once(" kind=").map_or(said, |x| x.0));
            }
        } else if let Some(v) = line.strip_prefix("   flags: ") {
            if let Some(e) = p.exchanges.last_mut() {
                e.flags = v.to_string();
            }
        } else if let Some(v) = line.strip_prefix("table\t") {
            let mut c = v.split('\t');
            let name = c.next().unwrap_or("").to_string();
            if name != "scenario" {
                p.table.push((name, c.map(str::to_string).collect()));
            }
        } else if let Some(v) = line.strip_prefix("crack\t") {
            p.cracks.push(v.to_string());
        }
    }
    p
}
