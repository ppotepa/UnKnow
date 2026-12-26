//! What the pipeline did with one line, stage by stage, for the lab (docs/lingua.md section 22.16). It is in no hash
//! and decides nothing.

use crate::basis::Basis;
use crate::speech::ReadTrace;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::say::Arg;
use lingua::speech_plan::SpeechPlan;

/// The stages, in the order a line passes them.
pub const STAGES: [&str; 8] = ["read", "construction", "message", "intention", "dialogue", "source", "plan", "text"];

/// The most entries one line keeps.
const MAX: usize = 16;

/// The stages of the last line, each with what it came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    /// Laboratory evidence selected for this input. Absent for unobserved answer branches.
    pub answers: Option<Box<AnswerTrace>>,
    pub stages: Vec<(&'static str, String)>,
    /// The arm of the answer now being decided, not yet joined to the reply.
    pending: String,
    /// The arms of the sentences kept, of a line answered by parts.
    arms: Vec<String>,
    /// What stopped the line or a source of answers, each once, in the order met.
    gates: Vec<&'static str>,
}

impl Trace {
    /// Writes down what a stage came to; past the limit nothing is kept.
    pub fn push(&mut self, stage: &'static str, text: String) {
        debug_assert!(STAGES.contains(&stage), "{stage} is no stage");
        if self.stages.len() < MAX {
            self.stages.push((stage, text));
        }
    }

    /// The arm or source that answered: those of the sentences of a line joined by "+"; empty when none was named.
    pub fn arm(&self) -> String {
        if self.arms.is_empty() { self.pending.clone() } else { self.arms.join("+") }
    }

    /// The gates the line met, joined by commas; "none" when it met none.
    pub fn gate(&self) -> String {
        if self.gates.is_empty() { "none".to_string() } else { self.gates.join(",") }
    }
}

/// Where the stages go: a cell the lab hands in. Nothing is kept or worded when it is `None`.
pub(crate) type Cell<'a> = Option<&'a std::cell::RefCell<Trace>>;

/// Names the arm that answers; the last name given for a sentence stands.
pub(crate) fn arm(cell: Cell, name: impl std::fmt::Display) {
    if let Some(cell) = cell {
        cell.borrow_mut().pending = name.to_string();
    }
}

/// Names the arm only when none below named a finer one.
pub(crate) fn arm_or(cell: Cell, name: impl std::fmt::Display) {
    if let Some(cell) = cell {
        let mut t = cell.borrow_mut();
        if t.pending.is_empty() && t.arms.is_empty() {
            t.pending = name.to_string();
        }
    }
}

/// Adds an arm beside those of the sentences: how the line was taken.
pub(crate) fn note(cell: Cell, name: impl std::fmt::Display) {
    if let Some(cell) = cell {
        cell.borrow_mut().arms.push(name.to_string());
    }
}

/// The sentence is answered: its arm joins the reply's.
pub(crate) fn seal(cell: Cell) {
    if let Some(cell) = cell {
        let mut t = cell.borrow_mut();
        let name = std::mem::take(&mut t.pending);
        if !name.is_empty() {
            t.arms.push(name);
        }
    }
}

/// Writes down a gate that held, once.
pub(crate) fn gate(cell: Cell, name: &'static str) {
    if let Some(cell) = cell {
        let mut t = cell.borrow_mut();
        if !t.gates.contains(&name) {
            t.gates.push(name);
        }
    }
}

/// Writes down every gate of `held` whose condition holds.
pub(crate) fn gates(cell: Cell, held: &[(bool, &'static str)]) {
    for &(_, name) in held.iter().filter(|(on, _)| *on) {
        gate(cell, name);
    }
}

/// What a reply does, as the journal of typed talk and its report count it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReplyKind {
    Answer,
    NotKnown,
    Refusal,
    WordNotUnderstood,
    NotFollowed,
    Acknowledgement,
    Courtesy,
    Question,
}

impl ReplyKind {
    /// Every kind, in the order a report lists them.
    pub const ALL: [ReplyKind; 8] = [
        ReplyKind::Answer, ReplyKind::NotKnown, ReplyKind::Refusal, ReplyKind::WordNotUnderstood,
        ReplyKind::NotFollowed, ReplyKind::Acknowledgement, ReplyKind::Courtesy, ReplyKind::Question,
    ];

    /// The word the journal and the report use for it.
    pub fn word(self) -> &'static str {
        match self {
            ReplyKind::Answer => "answer",
            ReplyKind::NotKnown => "not-known",
            ReplyKind::Refusal => "refusal",
            ReplyKind::WordNotUnderstood => "word-not-understood",
            ReplyKind::NotFollowed => "not-followed",
            ReplyKind::Acknowledgement => "acknowledgement",
            ReplyKind::Courtesy => "courtesy",
            ReplyKind::Question => "question",
        }
    }
}

/// The kind of a reply, from its plan and its ground; the first rule that fits decides.
pub fn reply_kind(plan: &SpeechPlan, basis: Basis) -> ReplyKind {
    let act = plan.utt.act;
    let content = plan.utt.content.as_ref();
    // A refusal that names what its speaker will not do ("I won't say.", "I won't give anything.") keeps it back; a bare "No." answers.
    let declines = act == Act::Refuse && content.is_some_and(|c| c.agent == Arg::Speaker);
    if matches!(basis, Basis::Inferred("telling" | "grudge")) || declines {
        return ReplyKind::Refusal;
    }
    // the ladder of misses (`speech/planning.rs`) says it did not follow and goes on to what it can tell
    if basis == Basis::Inferred("missed") {
        return ReplyKind::NotFollowed;
    }
    let asks_word = act == Act::Clarify && content.is_some_and(|c| c.pred == Concept::Be && c.thing == Arg::Asked);
    if basis == Basis::Inferred("word") || asks_word {
        return ReplyKind::WordNotUnderstood;
    }
    if basis == Basis::Inferred("nothing-held") {
        return ReplyKind::NotKnown;
    }
    if act == Act::Clarify {
        return if content.is_none() { ReplyKind::NotFollowed } else { ReplyKind::Question };
    }
    if plan.certainty == Certainty::DontKnow {
        return ReplyKind::NotKnown;
    }
    match act {
        Act::Refuse => ReplyKind::Answer,
        Act::Exclaim if content.is_none_or(|c| c.pred == Concept::See) => ReplyKind::Acknowledgement,
        Act::Greet | Act::Farewell | Act::Thank | Act::Apologize => ReplyKind::Courtesy,
        Act::AskIf | Act::AskWh(_) => ReplyKind::Question,
        _ => ReplyKind::Answer,
    }
}

/// Whether a line with this act asks something of its listener.
pub fn asks(act: Act) -> bool {
    matches!(act, Act::AskWh(_) | Act::AskIf | Act::Request | Act::Offer | Act::Promise | Act::Propose | Act::Warn)
}

/// What the listener made of a typed line, in words a journal line can carry.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reading {
    pub reader: String,
    pub construction: String,
    pub act: String,
    pub root: String,
    /// The words not understood, joined by commas.
    pub unknown: String,
    pub asks: bool,
}

/// The reading of one read line; a part with nothing to say is "-".
pub fn reading_of(read: &ReadTrace) -> Reading {
    let none = || "-".to_string();
    let first = read.analysis.readings.first();
    let unknown: Vec<&str> = read.analysis.unknown.iter().filter_map(|&(a, b)| read.text.get(a..b)).collect();
    let unknown = unknown.join(",").replace('"', "'").split_whitespace().collect::<Vec<_>>().join("-");
    Reading {
        reader: read.reader.to_string(),
        construction: read.graph.clone().unwrap_or_else(none),
        act: first.map_or_else(none, |r| format!("{:?}", r.utt.act)),
        root: first.and_then(|r| r.utt.content.as_ref()).map_or_else(none, |c| format!("{:?}", c.pred)),
        unknown: if unknown.is_empty() { none() } else { unknown },
        asks: first.is_some_and(|r| asks(r.utt.act)),
    }
}

/// A laboratory projection of admissible answer evidence. No claim, message or name is retained.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnswerTrace {
    /// Lab-only projection. Never appended to the game's source, text or journal.
    pub recall: Option<Box<RecallTrace>>,
    pub choices: Vec<AnswerChoice>,
    pub parts: Vec<AnswerPart>,
    pub omitted: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerChoice {
    pub branch: &'static str,
    pub matched: &'static str,
    pub time_unchecked: bool,
    pub asked: Option<lingua::mcl::Role>,
    pub supplied: bool,
    pub evidence: Option<EvidenceRef>,
    pub outcome: &'static str,
    pub(crate) plan_key: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvidenceRef {
    pub id: u64,
    pub day: Option<u32>,
    pub learned: u64,
    pub age_days: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnswerPart {
    pub sentence: u8,
    pub index: u8,
    pub position: usize,
    pub primary: bool,
    pub basis: &'static str,
    pub evidence: Option<u64>,
    pub wording: &'static str,
    pub delivered: bool,
}

impl AnswerTrace {
    /// Discard excess diagnostics, never actual answers. Keep room for late winners.
    pub(crate) fn observe(&mut self, choice: AnswerChoice) {
        if self.choices.len() >= 64 && choice.outcome != "selected" {
            self.omitted = self.omitted.saturating_add(1);
        } else {
            self.choices.push(choice);
        }
    }

    /// Reconcile with the final part after composition. Never guess on ambiguous keys.
    fn source(&self, held: Option<u64>, plan_key: Option<u64>) -> Option<u64> {
        let mut ids = self.choices.iter().filter(|c| c.outcome == "selected").filter_map(|c| {
            let id = c.evidence?.id;
            if held.is_some() { (held == Some(id)).then_some(id) }
            else { (plan_key.is_some() && c.plan_key == plan_key).then_some(id) }
        });
        let id = ids.next()?;
        ids.all(|other| other == id).then_some(id)
    }

    /// An explicit allowlist for the private /why adapter. Never include a raw plan or a claim.
    pub fn lab_text(&self) -> String {
        let number = |x: Option<u64>| x.map_or_else(|| "-".to_string(), |v| v.to_string());
        let mut out = vec![format!("v1 omitted={}", self.omitted)];
        for c in &self.choices {
            let e = c.evidence;
            let asked = c.asked.map_or_else(|| "-".to_string(), |role| format!("{role:?}"));
            out.push(format!("{} matched={} asked={asked} supplied={} time={} {} id={} day={} learned={} age_days={}",
                c.branch, c.matched, c.supplied, if c.time_unchecked { "unchecked" } else { "absent" }, c.outcome,
                number(e.map(|x| x.id)), number(e.and_then(|x| x.day).map(u64::from)),
                number(e.map(|x| x.learned)), number(e.and_then(|x| x.age_days))));
        }
        if let Some(recall) = self.recall.as_deref() { recall.extend_lab(&mut out); }
        for p in &self.parts {
            out.push(format!("part={}.{} position={} primary={} basis={} id={} wording={} delivered={}",
                p.sentence, p.index, p.position, p.primary, p.basis, number(p.evidence), p.wording, p.delivered));
        }
        out.join(" | ")
    }

    pub(crate) fn delivered(
        &mut self, parts: &[crate::reply::ReplyPart], main: usize, arrival: &crate::reply::Arrival,
        delivered: &[(usize, lingua::mcl::Message)],
    ) {
        for (position, p) in parts.iter().enumerate() {
            let evidence = match p.basis {
                Basis::Held(id) => self.source(Some(id), None),
                Basis::Mem(id) if self.recall.as_deref().is_some_and(|r| r.chosen(id)) => Some(id),
                Basis::Told(_) => self.source(None, crate::answers::telling::key_of(&p.said.plan)),
                _ => None,
            };
            let wording = if arrival.whole.contains(&p.id) { "whole" }
                else if arrival.partial.contains(&p.id) { "partial" }
                else if arrival.unsaid.contains(&p.id) { "unsaid" }
                else { "unobserved" };
            self.parts.push(AnswerPart {
                sentence: p.id.sentence, index: p.id.index, position, primary: position == main,
                basis: p.basis.name(), evidence, wording, delivered: delivered.iter().any(|(i, _)| *i == position),
            });
        }
    }
}

pub(crate) fn observe_answer(cell: Cell<'_>, f: impl FnOnce(&mut AnswerTrace)) {
    if let Some(cell) = cell {
        let mut trace = cell.borrow_mut();
        f(trace.answers.get_or_insert_with(Default::default));
    }
}

/// Rejected or withheld records supply a counter only. Never copy a message into this channel.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecallTrace {
    pub events: Vec<RecallEvent>,
    pub reasons: std::collections::BTreeMap<&'static str, u32>,
    pub omitted: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecallEvent {
    Cue { route: &'static str, verb: Option<&'static str>, source: Option<crate::memory::Ev>,
        other: Option<u32>, preferred: bool, days: Option<(u32, u32)>, minutes: Option<(u16, u16)>, mentions: usize, places: usize },
    Candidate { fp: u64, day: u32, first: u16, last: u16, source: crate::memory::Ev,
        speaker: u32, learned: Option<(u32, u16)>, score: Option<crate::memory::RecallScore> },
    Ranked { fp: u64, confidence: u8, found: u16, miss: u8 },
    Selected { route: &'static str, fp: u64 },
    Reason(&'static str),
}

pub(crate) fn observe_recall(cell: Cell<'_>, make: impl FnOnce() -> RecallEvent) {
    observe_answer(cell, |answers| {
        let report = answers.recall.get_or_insert_with(Default::default);
        let event = make();
        if let RecallEvent::Reason(reason) = event {
            let count = report.reasons.entry(reason).or_default();
            *count = count.saturating_add(1);
        } else if report.events.len() < 64 || !matches!(event, RecallEvent::Candidate { .. }) {
            report.events.push(event);
        } else {
            report.omitted = report.omitted.saturating_add(1);
        }
    });
}

impl RecallTrace {
    fn chosen(&self, id: u64) -> bool {
        self.events.iter().any(|e| matches!(e, RecallEvent::Selected { fp, .. } if *fp == id))
    }

    fn extend_lab(&self, out: &mut Vec<String>) {
        use RecallEvent::*;
        out.push(format!("recall omitted={}", self.omitted));
        for (why, count) in &self.reasons {
            out.push(format!("rejected={why} visits={count}"));
        }
        for event in &self.events {
            out.push(match event {
                Cue { route, verb, source, other, preferred, days, minutes, mentions, places } => format!(
                    "cue={route} verb={verb:?} source={source:?} other={other:?} preferred={preferred} days={days:?} minutes={minutes:?} mentions={mentions} places={places}"),
                Candidate { fp, day, first, last, source, speaker, learned, score } => {
                    let mut line = format!("candidate={fp} day={day} first={first} last={last} source={source:?} speaker={speaker} learned={learned:?}");
                    if let Some(s) = score {
                        line.push_str(&format!(" age={} decay_q8={} strength_after_decay={} misses={} relevance_q8={} weight={}",
                            s.age, s.decay_q8, s.eff, s.miss, s.weight_q8, s.w));
                    }
                    line
                }
                Ranked { fp, confidence, found, miss } => format!("ranked={fp} confidence={confidence} found={found} misses={miss}"),
                Selected { route, fp } => format!("selected={fp} route={route}"),
                Reason(_) => continue,
            });
        }
    }
}

#[cfg(test)]
#[test]
fn recall_trace_reasons_keeps_late_winner() {
    use RecallEvent::*;
    let cell = std::cell::RefCell::new(Trace::default());
    for fp in 1..=80 {
        observe_recall(Some(&cell), || Candidate { fp, day: 1, first: 5, last: 5,
            source: crate::memory::Ev::Heard, speaker: 7, learned: None, score: None });
    }
    observe_recall(Some(&cell), || Selected { route: "lines-back", fp: 80 });
    let answers = cell.into_inner().answers.unwrap();
    let recall = answers.recall.as_deref().unwrap();
    assert_eq!((recall.events.len(), recall.omitted), (65, 16));
    assert!(recall.chosen(80));
    assert!(answers.lab_text().contains("selected=80 route=lines-back"));
}
