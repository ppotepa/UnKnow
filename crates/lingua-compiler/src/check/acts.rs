//! The checks of the table of the acts: every act has one row, the acts, kinds and modals are known ones, and every set
//! wording has a name of its own and is not empty.

use super::{at_least_one, diag, text_of};
use crate::diag::Cursor;
use crate::{Diag, Package};
use std::collections::BTreeSet;

/// The acts of a message, in the order of `lingua::mcl::Act::ALL`.
const ACTS: [&str; 37] = [
    "Greet", "Farewell", "Thank", "Apologise", "Introduce", "Praise", "Comfort", "Tease", "Insult", "Exclaim", "Assert",
    "Report", "Confirm", "Deny", "Correct", "Warn", "Announce", "Doubt", "AskWh", "AskIf", "Clarify", "Request", "Order",
    "Permit", "Forbid", "Advise", "Invite", "Dismiss", "Threaten", "Insist", "Offer", "Promise", "Propose", "Accept",
    "Refuse", "Cancel", "NotUnderstood",
];

const KINDS: [&str; 5] = ["Statement", "YesNo", "Wh", "Command", "Formula"];

const MODALS: [&str; 7] = ["Can", "Could", "May", "Might", "Must", "Should", "Would"];

/// Whether a name is one of a Rust constant: capitals, digits and `_`, starting with a capital.
fn constant(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_uppercase()) && name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
}

pub(super) fn check(p: &Package, out: &mut Vec<Diag>) {
    let Some((rel, acts)) = &p.acts else { return };
    let mut cursor = Cursor::new(text_of(p, rel));
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    for row in &acts.shapes {
        let at = at_least_one(cursor.next(Some("act"), &row.act));
        let act = row.act.as_str();
        if !ACTS.contains(&act) {
            out.push(diag(p, rel, at, format!("unknown act {act}")));
        }
        if !seen.insert(act) {
            out.push(diag(p, rel, at, format!("act {act} has more than one row")));
        }
        if !KINDS.contains(&row.kind.as_str()) {
            out.push(diag(p, rel, at, format!("unknown kind {} of the act {act}", row.kind)));
        }
        if let Some(modal) = row.modal.as_deref().filter(|m| !MODALS.contains(m)) {
            out.push(diag(p, rel, at, format!("unknown modal {modal} of the act {act}")));
        }
        if !ids.insert(row.id.as_str()) {
            out.push(diag(p, rel, at, format!("construction {} is named twice", row.id)));
        }
    }
    for act in ACTS.iter().filter(|a| !seen.contains(**a)) {
        out.push(diag(p, rel, 1, format!("the act {act} has no row")));
    }
    // The engine splits its table after one row for each act, so the rows stand in the order of the acts.
    if out.is_empty() && acts.shapes.iter().map(|r| r.act.as_str()).ne(ACTS.iter().copied()) {
        out.push(diag(p, rel, 1, "the rows of the acts are not in the order of the acts".to_string()));
    }
    for row in &acts.joined {
        let at = at_least_one(cursor.next(Some("id"), &row.id));
        if !ACTS.contains(&row.act.as_str()) {
            out.push(diag(p, rel, at, format!("unknown act {}", row.act)));
        }
        if !ids.insert(row.id.as_str()) {
            out.push(diag(p, rel, at, format!("construction {} is named twice", row.id)));
        }
    }

    let mut names: BTreeSet<&str> = BTreeSet::new();
    let words = acts.words.iter().map(|w| (w.name.as_str(), vec![w.text.as_str()]));
    let registers = acts.registers.iter().map(|r| (r.name.as_str(), vec![r.plain.as_str(), r.warm.as_str(), r.polite.as_str(), r.curt.as_str()]));
    let lists = acts.lists.iter().map(|l| (l.name.as_str(), l.words.iter().map(String::as_str).collect::<Vec<&str>>()));
    let pairs = acts.pairs.iter().map(|l| (l.name.as_str(), l.rows.iter().flat_map(|(a, b)| [a.as_str(), b.as_str()]).collect::<Vec<&str>>()));
    for (name, texts) in words.chain(registers).chain(lists).chain(pairs) {
        let at = at_least_one(cursor.next(Some("name"), name));
        if !constant(name) {
            out.push(diag(p, rel, at, format!("{name:?} is not a name of capitals, digits and '_'")));
        }
        if !names.insert(name) {
            out.push(diag(p, rel, at, format!("{name} is named twice")));
        }
        if texts.is_empty() || texts.iter().any(|t: &&str| t.trim().is_empty()) {
            out.push(diag(p, rel, at, format!("{name} has an empty wording")));
        }
    }
}

#[cfg(test)]
#[path = "acts_tests.rs"]
mod tests;
