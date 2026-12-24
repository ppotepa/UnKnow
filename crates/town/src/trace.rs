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
    pub stages: Vec<(&'static str, String)>,
}

impl Trace {
    /// Writes down what a stage came to; past the limit nothing is kept.
    pub fn push(&mut self, stage: &'static str, text: String) {
        debug_assert!(STAGES.contains(&stage), "{stage} is no stage");
        if self.stages.len() < MAX {
            self.stages.push((stage, text));
        }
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
