//! The automatic thread indicators of the dialogue lab. Each turn gets one cell per indicator:
//!
//! - a: a follow-up was resolved (the line needed the thread and the reader used it);
//! - b: the answer is not a repeat of the previous answer;
//! - c: what was told is held later (same talk, after a wait, next day);
//! - d: a refusal has a reason;
//! - e: the answer is on the topic of the question;
//! - f: the reader did not get an EMPTY context where a thread existed;
//! - g: the resident answered at all.
//!
//! A cracked cell names the layer that broke it: reader (the line was not read, or read without the
//! thread), context (the thread was not handed to the reader), composer (the words), decision (what
//! the resident chose to do), memory (what was kept).

use std::collections::BTreeSet;

use lingua::english::{Act, Wh};

use super::play::{Kind, Played, Turn};
use super::scenario::Tag;

pub const INDICATORS: [(char, &str); 7] = [
    ('a', "follow-up resolved"),
    ('b', "answer not a repeat"),
    ('c', "told is held later"),
    ('d', "refusal has a reason"),
    ('e', "answer on topic"),
    ('f', "context not empty with a thread"),
    ('g', "answered"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Reader,
    Context,
    Composer,
    Decision,
    Memory,
}

impl Layer {
    pub fn name(self) -> &'static str {
        match self {
            Layer::Reader => "reader",
            Layer::Context => "context",
            Layer::Composer => "composer",
            Layer::Decision => "decision",
            Layer::Memory => "memory",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cell {
    /// The indicator does not apply to this turn.
    Na,
    Ok,
    Crack(Layer, String),
}

impl Cell {
    pub fn is_crack(&self) -> bool {
        matches!(self, Cell::Crack(..))
    }
}

/// The basis of the reply to a turn, as its `source` stage says it (`basis=<name> by=<how>`): the check kind `basis <value>`
/// of the v4 suites compares this name (`formula`, `self`, `world`, `held`, `mem`, `canon`, `told`, `inferred`, `lie`).
/// `None` when no stage was kept, as when the reply was made outside the lab's pipeline.
pub fn basis_of(t: &Turn) -> Option<&str> {
    let (_, text) = t.stages.iter().find(|(name, _)| name == "source")?;
    text.strip_prefix("basis=")?.split_whitespace().next()
}

const PRONOUNS: [&str; 12] = ["it", "them", "they", "he", "she", "him", "her", "that", "those", "this", "one", "ones"];
const OPENERS: [&str; 10] = ["and", "but", "so", "why", "what about", "how about", "then", "also", "not", "or"];

fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect()
}

/// A line that leans on what came before it: author's tag, or a short line that opens with a joiner or holds a pronoun.
fn follow_up(t: &Turn) -> bool {
    if t.tag == Tag::Follow {
        return true;
    }
    let w = words(&t.line);
    let lower = t.line.to_lowercase();
    w.len() <= 5 && (OPENERS.iter().any(|o| lower.starts_with(o)) || w.iter().any(|x| PRONOUNS.contains(&x.as_str())) || w.first().is_some_and(|x| x == "the"))
}

/// "And you?" and its kin: the line turns the player's own earlier question to the resident.
fn reciprocal(line: &str) -> bool {
    matches!(words(line).join(" ").as_str(), "and you" | "what about you" | "how about you" | "and yourself")
}

/// An earlier line of the player asked the resident how they are ("How are you today?": read `AskWh(What) Be`).
fn asked_how_before(played: &Played, upto: usize) -> bool {
    played.turns[..upto].iter().any(|u| u.kind == Kind::Say && u.read.as_ref().is_some_and(|r| r.pred == "Be" && r.act == Act::AskWh(Wh::What)))
}

fn social(a: Act) -> bool {
    matches!(a, Act::Greet | Act::Farewell | Act::Thank | Act::Apologize | Act::Exclaim)
}

fn topics_before(played: &Played, upto: usize) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for t in played.turns[..upto].iter().rev().filter(|t| t.kind == Kind::Say).take(2) {
        if let Some(r) = &t.read {
            out.extend(r.topics.iter().cloned());
        }
        for a in &t.answers {
            out.extend(a.topics.iter().cloned());
        }
        if let Some(c) = &t.ctx {
            for m in &c.mentions {
                out.insert(m.split(['(', ' ']).next().unwrap_or("").to_string());
            }
        }
    }
    out
}

fn has_reason_words(text: &str) -> bool {
    let w = words(text);
    ["because", "since", "so", "too", "need", "until", "but", "if"].iter().any(|x| w.iter().any(|y| y == x))
}

/// The lab's night: game seconds `at` fall between 22:00 and 05:00 (the hours a resident sleeps; the schedule is per person, this is the lab's rule).
fn night(at: u64) -> bool {
    let h = (at % 86_400) / 3_600;
    h >= 22 || h < 5
}

/// Fills `cells` of every turn of a played scenario.
pub fn judge(p: &mut Played) {
    let snapshot = p.clone();
    let mut prev_answer: Option<(String, String, String)> = None;
    for i in 0..p.turns.len() {
        let t = &mut p.turns[i];
        t.cells = vec![Cell::Na; INDICATORS.len()];
        if t.kind != Kind::Say {
            continue;
        }
        let ctx_empty = t.ctx.as_ref().is_none_or(|c| c.empty());
        let first = t.answers.first().cloned();
        // g: answered at all.
        t.cells[6] = match &first {
            Some(_) => Cell::Ok,
            // A resident who is asleep (the schedule's night, 22 to 5 for the lab) does not answer a line said in the room.
            None if t.reach == "Ignored" && night(t.at) => Cell::Na,
            None => Cell::Crack(Layer::Decision, format!("NO REPLY ({}, waited {} s, reach {})", if t.timeout { "timeout" } else { "none planned" }, t.waited, t.reach)),
        };
        // f: an empty context where a thread existed.
        if t.thread_expected {
            t.cells[5] = if ctx_empty && t.ctx.is_some() {
                let why = if t.ctx.as_ref().is_some_and(|c| !c.conv) { "no conversation was found for the pair" } else { "the conversation held nothing" };
                Cell::Crack(Layer::Context, format!("reader got refs 0, last none, mentions 0: {why}"))
            } else if t.ctx.is_none() {
                Cell::Crack(Layer::Decision, format!("the line did not reach the reader (reach {})", t.reach))
            } else {
                Cell::Ok
            };
        }
        // a: follow-up resolved.
        if follow_up(t) && t.thread_expected {
            let before = topics_before(&snapshot, i);
            t.cells[0] = match (&t.read, &t.control) {
                (Some(r), c) => {
                    let turned = reciprocal(&t.line) && asked_how_before(&snapshot, i) && matches!(r.act, Act::AskWh(Wh::What)) && r.pred == "Be";
                    let used = turned
                        || (r.topics.iter().any(|x| before.contains(x)) && r.topics != c.as_ref().map(|c| c.topics.clone()).unwrap_or_default())
                        || (c.as_ref().is_some_and(|c| !c.some || !c.missing.is_empty()) && r.conf >= 50 && r.missing.is_empty());
                    let whole = r.conf >= 50 && r.missing.is_empty() && !r.ambiguous && r.unknown == 0;
                    if whole && used {
                        Cell::Ok
                    } else if ctx_empty {
                        Cell::Crack(Layer::Context, format!("read {:?} {} with an empty context", r.act, r.pred))
                    } else if !whole {
                        Cell::Crack(Layer::Reader, format!("with the thread the line is read {:?} {} conf {} missing {:?} unknown {} ambiguous {}", r.act, r.pred, r.conf, r.missing, r.unknown, r.ambiguous))
                    } else {
                        Cell::Crack(Layer::Reader, format!("the reading ({}) holds nothing of the previous talk ({:?})", r.pred, before))
                    }
                }
                (None, _) => Cell::Crack(Layer::Decision, "the line did not reach the reader".into()),
            };
        }
        if let Some(a) = &first {
            // b: a repeat of the previous answer.
            if let Some((ptext, pmcl, pline)) = &prev_answer {
                if ptext.trim().eq_ignore_ascii_case(a.text.trim()) {
                    let same_q = pline.trim().eq_ignore_ascii_case(t.line.trim());
                    let layer = if *pmcl == a.mcl { Layer::Decision } else { Layer::Composer };
                    t.cells[1] = Cell::Crack(layer, format!("says {:?} again{}", a.text, if same_q { " to the same question" } else { " to a different line" }));
                } else {
                    t.cells[1] = Cell::Ok;
                }
            }
            // d: a refusal has a reason.
            if a.act == Act::Refuse {
                t.cells[3] = if a.reason || has_reason_words(&a.text) {
                    Cell::Ok
                } else {
                    Cell::Crack(Layer::Decision, format!("refuses with no reason: {:?}", a.text))
                };
            }
            // e: on topic.
            if let Some(r) = &t.read {
                let mut want: BTreeSet<String> = r.topics.clone();
                if follow_up(t) && t.thread_expected {
                    want.extend(topics_before(&snapshot, i));
                }
                if r.kind == "none" && r.conf == 0 {
                    // Not read at all: an answer that says so ("Pardon?") is on topic as far as it can be.
                    t.cells[4] = if a.act == Act::Clarify || a.topics.iter().any(|x| want.contains(x)) || social(a.act) {
                        Cell::Ok
                    } else {
                        Cell::Crack(Layer::Reader, format!("the line was not read and the answer is about {:?}", a.topics))
                    };
                } else if matches!(r.act, Act::Assert | Act::Promise | Act::Offer | Act::Exclaim) && matches!(a.act, Act::Greet | Act::Thank | Act::Exclaim | Act::Accept | Act::Farewell) {
                    t.cells[4] = Cell::Ok;
                } else if social(r.act) && want.is_empty() {
                    t.cells[4] = if social(a.act) || matches!(a.act, Act::AskIf | Act::AskWh(_) | Act::Assert | Act::Clarify) && a.topics.is_empty() || a.act == Act::Accept {
                        Cell::Ok
                    } else {
                        Cell::Crack(Layer::Decision, format!("a social line ({:?}) answered with {:?} about {:?}", r.act, a.act, a.topics))
                    };
                } else if want.is_empty() {
                    // Nothing to compare with.
                } else if a.topics.iter().any(|x| want.contains(x)) {
                    t.cells[4] = Cell::Ok;
                } else if a.act == Act::Clarify && r.unknown > 0 && (a.text.starts_with("What is a ") || a.text.starts_with("What is an ") || a.text == "What do you mean?") {
                    // The resident does not know a word of the line and asks about it: the right repair, not a reader fault.
                    t.cells[4] = Cell::Ok;
                } else if a.act == Act::Clarify {
                    t.cells[4] = Cell::Crack(Layer::Reader, format!("asked to say it again ({:?}); the line was read as {:?} {}", a.text, r.act, r.pred));
                } else if a.topics.is_empty() && matches!(a.act, Act::Refuse | Act::Accept | Act::Assert) {
                    // A bare yes, no or short remark: no topic of its own to compare.
                } else {
                    let layer = if follow_up(t) && ctx_empty && t.thread_expected { Layer::Context } else { Layer::Decision };
                    t.cells[4] = Cell::Crack(layer, format!("asked about {want:?}, answered about {:?} ({:?})", a.topics, a.act));
                }
            }
            prev_answer = Some((a.text.clone(), a.mcl.clone(), t.line.clone()));
        }
    }
    // c: what was told is held later.
    let told: Vec<(usize, String)> = p.turns.iter().enumerate().filter(|(_, t)| t.kind == Kind::Say).flat_map(|(i, t)| t.facts_new.iter().map(move |f| (i, f.clone()))).collect();
    for i in 0..p.turns.len() {
        let t = &p.turns[i];
        if t.kind == Kind::Say && t.tag == Tag::Tell && t.facts_new.is_empty() {
            let reader_failed = t.read.as_ref().is_none_or(|r| r.conf < 50 || r.unknown > 0);
            let layer = if reader_failed { Layer::Reader } else { Layer::Memory };
            let why = format!("told, nothing entered ({}); read {}", t.kept, t.read.as_ref().map_or("-".to_string(), |r| format!("{:?} {} conf {}", r.act, r.pred, r.conf)));
            p.turns[i].cells[2] = Cell::Crack(layer, why);
        }
    }
    for (i, fact) in told {
        let mut verdict = Cell::Ok;
        let (mut waited, mut day_changed) = (false, false);
        let start = p.turns[i].at;
        for j in i + 1..p.turns.len() {
            let u = &p.turns[j];
            if u.kind == Kind::Wait {
                waited = true;
            }
            day_changed |= u.at / 86_400 != start / 86_400;
            if !u.facts_all.contains(&fact) {
                let when = if day_changed { "next day" } else if waited { "after a wait" } else { "in the same talk" };
                verdict = Cell::Crack(Layer::Memory, format!("{fact} told at turn {} is gone {when} (turn {})", p.turns[i].n, u.n));
                break;
            }
        }
        if !p.turns[i].cells[2].is_crack() {
            p.turns[i].cells[2] = verdict;
        }
    }
}

/// One cell of the table for a scenario: counts of cracks over its turns; "-" when none applied.
pub fn summary(p: &Played, ind: usize) -> String {
    let (mut ok, mut bad) = (0, 0);
    for t in &p.turns {
        match t.cells.get(ind) {
            Some(Cell::Ok) => ok += 1,
            Some(Cell::Crack(..)) => bad += 1,
            _ => {}
        }
    }
    match (ok, bad) {
        (0, 0) => "-".into(),
        (_, 0) => "ok".into(),
        (_, n) => format!("X{n}"),
    }
}
