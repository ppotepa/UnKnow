//! What a suite expects of each reply's kind and basis: the rows `scenario | turn | kind|basis | value` of the
//! `NAME.expect.txt` beside it. A value is one word or alternatives split by `|`, matched whole.

use super::judge::basis_of;
use super::play::{Kind, Played};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What {
    Kind,
    Basis,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub scenario: String,
    /// The n-th line the player said, from 1.
    pub turn: usize,
    pub what: What,
    pub any: Vec<String>,
}

/// The kind and basis rows of an expectations file; rows of other sorts are left to `scripts/check-owner.py`.
pub fn parse(text: &str) -> Result<Vec<Row>, String> {
    let mut rows = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(4, " | ").collect();
        let [scenario, turn, what, value] = parts[..] else { continue };
        let what = match what {
            "kind" => What::Kind,
            "basis" => What::Basis,
            _ => continue,
        };
        let turn = turn.parse().ok().filter(|t| *t > 0).ok_or_else(|| format!("line {}: the turn is a number from 1, not {turn:?}", n + 1))?;
        rows.push(Row { scenario: scenario.to_string(), turn, what, any: value.split('|').map(|v| v.trim().to_string()).collect() });
    }
    Ok(rows)
}

/// The number of checks made and one line for each that failed.
pub fn check(rows: &[Row], plays: &[Played]) -> (usize, Vec<String>) {
    let mut checks = 0;
    let mut failures = Vec::new();
    for row in rows {
        let turn = plays.iter().find(|p| p.scenario.name == row.scenario).and_then(|p| p.turns.iter().filter(|t| t.kind == Kind::Say).nth(row.turn - 1));
        let (name, got) = match row.what {
            What::Kind => ("kind", turn.and_then(|t| t.answers.first()).map(|a| a.kind.word())),
            What::Basis => ("basis", turn.and_then(basis_of)),
        };
        let got = got.unwrap_or("none");
        checks += 1;
        if !row.any.iter().any(|v| v == got) {
            let reply = turn.map_or_else(|| "(no such turn)".to_string(), |t| t.answers.iter().map(|a| a.text.as_str()).collect::<Vec<_>>().join(" "));
            failures.push(format!("expect {} turn {} {name} wanted {} got {got}: {reply}", row.scenario, row.turn, row.any.join("|")));
        }
    }
    (checks, failures)
}
