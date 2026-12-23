//! `lingua-bench --speak-check [DIR]`: can a construction be said as well as read?
//!
//! For every construction with a recipe and examples, each example is read into its best message (the graph route of the
//! shadow tool) and the message is said from the rows of the grammar that say `direction both|output`, with the
//! construction's own row forced to say `direction both` (`constructions::spoken::say_forced`). The text is compared with
//! the example, ignoring case, final punctuation and spacing only. Nothing is stored to be replayed: the row is filled
//! from the roles of the message.
//!
//! Verdicts: `same`, `means` (other words that are read back as the same message), `other` (words that are not), `unfilled` (a row met the message but an item could not be
//! filled), `no-message` (the example is not read), `open` (the example points at something nobody has named, "How far is it?": there
//! is nothing to say in its place), `no-row` (no row met the message).

use super::shadow::graph_message;
use lingua::english::constructions::spoken::{grammar_sources, recipe_examples, say_forced, with_text, Spoke};
use lingua::english::constructions::{nobody, Who};
use lingua::english::LanguageContext;
use lingua::mcl::{Ent, Message, Node};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// The verdicts, in the order of the summary.
pub const VERDICTS: [&str; 7] = ["same", "means", "other", "unfilled", "no-message", "open", "no-row"];

/// The words that point at something said before.
const POINTING: [&str; 14] = ["he", "she", "it", "they", "him", "her", "them", "his", "their", "its", "this", "that", "there", "one"];

/// Whether the message leaves open what a word of its line points at.
fn is_open(example: &str, m: &Message) -> bool {
    m.nodes.contains(&Node::En(Ent::Unknown)) && normal(example).split(' ').any(|w| POINTING.contains(&w))
}

/// One example and what became of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verdict {
    pub construction: String,
    pub example: String,
    pub verdict: &'static str,
    pub said: String,
    pub why: String,
}

/// The text with case, commas, final punctuation, spacing and contractions ignored (`that's` is `that is`, `I'll` is `I will`).
pub fn normal(text: &str) -> String {
    let mut words: Vec<String> = Vec::new();
    for w in text.split_whitespace() {
        let w = w.to_lowercase().replace(',', "");
        let w = w.replace('\u{2019}', "'");
        match w.as_str() {
            "cannot" | "can't" => words.extend(["can".to_string(), "not".to_string()]),
            "won't" => words.extend(["will".to_string(), "not".to_string()]),
            _ => {
                if let Some(stem) = w.strip_suffix("n't") {
                    words.extend([stem.to_string(), "not".to_string()]);
                } else if let Some((stem, tail)) = w.split_once('\'') {
                    match tail.trim_end_matches(['.', '?', '!']) {
                        "ll" => words.extend([stem.to_string(), "will".to_string()]),
                        "d" => words.extend([stem.to_string(), "would".to_string()]),
                        "m" => words.extend([stem.to_string(), "am".to_string()]),
                        "re" => words.extend([stem.to_string(), "are".to_string()]),
                        "ve" => words.extend([stem.to_string(), "have".to_string()]),
                        "s" if matches!(stem, "that" | "it" | "there" | "what" | "who" | "where" | "he" | "she" | "here") => words.extend([stem.to_string(), "is".to_string()]),
                        _ => words.push(w),
                    }
                } else {
                    words.push(w);
                }
            }
        }
    }
    words.join(" ").trim_end_matches(['.', '?', '!', ' ']).to_string()
}

fn one_line(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

/// The verdicts of every example of every construction that has a recipe, in the order of the grammar texts: the chart, the
/// family questions, the dialogue grammar. The examples are read with the grammar of the engine; each text is loaded
/// only to say them.
pub fn check() -> Vec<Verdict> {
    let cx = LanguageContext::everything();
    let sex = |_: &Ent| None;
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &sex, name: &nobody };
    let mut out = Vec::new();
    for (file, text) in grammar_sources() {
        let Ok(found) = with_text(&text, recipe_examples) else {
            out.push(Verdict { construction: file.to_string(), example: String::new(), verdict: "no-row", said: String::new(), why: "the grammar text does not load".to_string() });
            continue;
        };
        let read: Vec<Vec<Option<Message>>> = found.iter().map(|(_, ex)| ex.iter().map(|e| graph_message(e, &cx)).collect()).collect();
        let from = out.len();
        let _ = with_text(&text, || {
            for ((name, examples), messages) in found.iter().zip(&read) {
                for (example, message) in examples.iter().zip(messages) {
                    let v = |verdict, said: &str, why: &str| Verdict {
                        construction: name.clone(),
                        example: example.clone(),
                        verdict,
                        said: one_line(said),
                        why: one_line(why),
                    };
                    let Some(message) = message else {
                        out.push(v("no-message", "", "the example is not read"));
                        continue;
                    };
                    out.push(match say_forced(message, &who, name) {
                        Spoke::Text(text, row) if normal(&text) == normal(example) => v("same", &text, if row == *name { "" } else { &row }),
                        Spoke::Text(text, row) => v("other", &text, &format!("said by {row}")),
                        Spoke::Unfilled(row, why) => v("unfilled", "", &format!("{row}: {why}")),
                        Spoke::NoRow(_) if is_open(example, message) => v("open", "", "what the line points at is not named"),
                        Spoke::NoRow(why) => v("no-row", "", &format!("{why}: {}", message.spell())),
                    });
                }
            }
        });
        // other words are right when they are read back as the message they were said from
        let meant = found.iter().zip(&read).flat_map(|(_, messages)| messages);
        for (v, message) in out[from..].iter_mut().zip(meant) {
            if v.verdict != "other" {
                continue;
            }
            match graph_message(&v.said, &cx) {
                Some(back) if message.as_ref().is_some_and(|m| m.canonical() == back.canonical()) => v.verdict = "means",
                back => v.why = one_line(&format!("{}: {} >> {}", v.why, message.as_ref().map(Message::spell).unwrap_or_default(), back.map_or("not read".to_string(), |m| m.spell()))),
            }
        }
    }
    out
}

/// The tab-separated report: construction, example, verdict, said, why.
pub fn tsv(rows: &[Verdict]) -> String {
    let mut s = String::from("construction\texample\tverdict\tsaid\twhy\n");
    for r in rows {
        s.push_str(&format!("{}\t{}\t{}\t{}\t{}\n", r.construction, one_line(&r.example), r.verdict, r.said, r.why));
    }
    s
}

/// The constructions whose examples are all `same` or `means`, in the order of the report.
pub fn all_same(rows: &[Verdict]) -> Vec<String> {
    let mut seen: BTreeMap<&str, bool> = BTreeMap::new();
    let mut order: Vec<&str> = Vec::new();
    for r in rows {
        if !seen.contains_key(r.construction.as_str()) {
            order.push(&r.construction);
        }
        let all = seen.entry(&r.construction).or_insert(true);
        *all &= matches!(r.verdict, "same" | "means" | "open");
    }
    order.into_iter().filter(|c| seen[c]).map(str::to_string).collect()
}

/// The counts of the verdicts and the constructions that are all `same`.
pub fn summary(rows: &[Verdict]) -> String {
    let mut s = format!("speak-check: {} examples\n", rows.len());
    for name in VERDICTS {
        s.push_str(&format!("{name}\t{}\n", rows.iter().filter(|r| r.verdict == name).count()));
    }
    let same = all_same(rows);
    s.push_str(&format!("constructions that say what their examples mean: {}\n", same.len()));
    for c in same {
        s.push_str(&format!("  {c}\n"));
    }
    s
}

/// Runs the check and writes `speak-check.tsv` and `speak-check-summary.txt` into `out`; gives the summary.
pub fn run(out: &Path) -> Result<String, String> {
    let rows = check();
    fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    fs::write(out.join("speak-check.tsv"), tsv(&rows)).map_err(|e| format!("cannot write: {e}"))?;
    let text = summary(&rows);
    fs::write(out.join("speak-check-summary.txt"), &text).map_err(|e| format!("cannot write: {e}"))?;
    Ok(text)
}

#[cfg(test)]
#[path = "speak_tests.rs"]
mod tests;
