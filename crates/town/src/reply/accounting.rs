//! What became of every sentence asked and every part said (docs/lingua.md 22.16, card B05C).
//!
//! A line of several questions is answered sentence by sentence, and the parts of the answers are trimmed to the most
//! the realizer words (`PLAN_CAP`). This file keeps the account of that, as typed values and never as words:
//!
//! - `PartId` names a part by the sentence it answers and its place there; it stays with the part through the join of the
//!   sentences (`join_sentence_answers_of`), the prepending of earlier answers (`Turn::prepend_answers`) and delivery.
//! - `Disposition` says what a plan is to its question: answered, unknown, refused, or a request to clarify.
//! - `Coverage` keeps what was left out and why, so that a part left out for room is a record and never a silent loss; at
//!   most one sentence is named as the pending question to continue under (`Turn::pending`).
//! - `trim_all` decides which optional parts stay: the required parts (the main answer and the stock) always do; of the
//!   rest a greeting goes first, then plain detail; a part that carries a doubt or a report ("I think", "Tom told me") goes
//!   last, so that the uncertainty of an answer is not cut away while a certain part of it stays.
//! - `arrival` reads what was worded back by those ids: which parts arrived whole, which short and which not at all, and
//!   the one sentence the talk goes on under when a required part did not arrive whole (`Arrival::pending`).
//! - `breach` is the check over one part against what the resident holds: a statement with no ground, a doubt dropped, and
//!   a report said as the resident's own sight.

use std::cmp::Reverse;

use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Certainty;
use lingua::say::Arg;
use lingua::speech_plan::SpeechPlan;
use world::Evidence;

use super::{ReplyPart, Role, Turn};

/// A part of a reply, by the sentence it answers (counted from 0 in the line heard) and its place among the parts of that
/// sentence's answer. Unique within a turn; it is not a hash and is in no hash.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub struct PartId {
    pub sentence: u8,
    pub index: u8,
}

impl PartId {
    pub(crate) fn of(sentence: u8, index: usize) -> PartId {
        PartId { sentence, index: u8::try_from(index).unwrap_or(u8::MAX) }
    }
}

/// What a plan is to the question it answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disposition {
    /// It says what was asked.
    Answered,
    /// It says that the answer is not known: "I don't know." or "I can't say.".
    Unknown,
    /// It declines.
    Refused,
    /// It asks for the question again or more clearly.
    NeedsClarification,
}

impl Disposition {
    /// Read from the typed plan: the act, the certainty and the clause, never from words. "I can't say." is the bare
    /// refusal of `answers::families::cannot_say`: an assertion that the speaker cannot say, which tells nothing held.
    pub fn of_plan(plan: &SpeechPlan) -> Disposition {
        let cannot_say = plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Say && c.neg && c.agent == Arg::Speaker);
        match plan.utt.act {
            Act::Refuse => Disposition::Refused,
            Act::Clarify => Disposition::NeedsClarification,
            _ if plan.certainty == Certainty::DontKnow || (plan.utt.act == Act::Assert && cannot_say) => Disposition::Unknown,
            _ => Disposition::Answered,
        }
    }
}

/// Why a sentence or a part is not in the turn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Omitted {
    /// There was no room: more sentences than `PARTS`, or an optional part over `PLAN_CAP`.
    OverBudget,
    /// The sentence would have done a second deed in one turn, and a turn does one.
    SecondDeed,
    /// Nothing was decided to say to it.
    NoAnswer,
    /// Its answer was said by another sentence's, or was a plain acknowledgement or a request to say it again beside an answer.
    Redundant,
    /// Its words were not read; the sentences that were read are answered and this one is let go.
    Unread,
}

/// What became of one sentence of the line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Settled {
    Said(Disposition),
    Left(Omitted),
}

/// What was left out of a turn: whole sentences, and optional parts of the answers kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Sentences with no answer in the turn, with the reason, in the order of the line.
    pub unanswered: Vec<(u8, Omitted)>,
    /// Optional parts cut for room, with the reason.
    pub dropped: Vec<(PartId, Omitted)>,
}

impl Coverage {
    fn append(&mut self, other: &mut Coverage) {
        self.unanswered.append(&mut other.unanswered);
        self.dropped.append(&mut other.dropped);
    }

    fn shift(&mut self, by: u8) {
        for (sentence, _) in &mut self.unanswered {
            *sentence = sentence.saturating_add(by);
        }
        for (id, _) in &mut self.dropped {
            id.sentence = id.sentence.saturating_add(by);
        }
    }
}

/// What a part says about how sure it is or whose word it is: a doubt, a "heard", or a thing the asker told.
fn qualifies(part: &ReplyPart) -> bool {
    matches!(part.said.plan.certainty, Certainty::Think | Certainty::Guess | Certainty::Heard) || part.basis.is_report()
}

impl ReplyPart {
    /// How much an optional part is worth keeping: 0 a greeting, 1 plain detail, 2 a part that carries a doubt or a report.
    fn weight(&self) -> u8 {
        if self.said.plan.utt.act == Act::Greet {
            0
        } else if qualifies(self) {
            2
        } else {
            1
        }
    }
}

impl Turn {
    /// How many sentences' ordinals the turn spans: the one past the greatest it names, at least one.
    pub(crate) fn width(&self) -> u8 {
        let parts = self.parts.iter().map(|part| part.id.sentence);
        let left = self.coverage.unanswered.iter().map(|(sentence, _)| *sentence).chain(self.coverage.dropped.iter().map(|(id, _)| id.sentence));
        parts.chain(left).max().map_or(1, |last| last.saturating_add(1))
    }

    /// The turn as part of a longer one: its sentences are numbered `by` further on.
    pub(crate) fn shift_sentences(&mut self, by: u8) {
        for part in &mut self.parts {
            part.id.sentence = part.id.sentence.saturating_add(by);
        }
        self.coverage.shift(by);
    }

    /// Keeps the required parts and the optional parts `keep` says, in order; the main part stays the main one (or the
    /// stock, when the price after it was cut). Every part cut is written to the coverage.
    fn keep_only(&mut self, keep: impl Fn(usize) -> bool) {
        let old = std::mem::take(&mut self.parts);
        let old_main = self.main;
        let (mut main, mut kept) = (0, Vec::with_capacity(old.len()));
        for (original, part) in old.into_iter().enumerate() {
            if part.required() || keep(original) {
                let fallback = part.role == Role::Stock && original + 1 == old_main;
                if original == old_main || fallback {
                    main = kept.len();
                }
                kept.push(part);
            } else {
                self.coverage.dropped.push((part.id, Omitted::OverBudget));
            }
        }
        self.parts = kept;
        self.main = main;
    }

    /// Of the optional parts of all `turns`, keeps `spare` of them: the heavier first (`ReplyPart::weight`), and of equal
    /// weight the earlier turn and the earlier part. The rest are cut and recorded.
    pub(crate) fn trim_all(turns: &mut [&mut Turn], spare: usize) {
        let mut optional: Vec<(Reverse<u8>, usize, usize)> = Vec::new();
        for (t, turn) in turns.iter().enumerate() {
            for (p, part) in turn.parts.iter().enumerate().filter(|(_, part)| !part.required()) {
                optional.push((Reverse(part.weight()), t, p));
            }
        }
        optional.sort();
        let kept: Vec<(usize, usize)> = optional.into_iter().take(spare).map(|(_, t, p)| (t, p)).collect();
        for (t, turn) in turns.iter_mut().enumerate() {
            turn.keep_only(|p| kept.contains(&(t, p)));
        }
    }

    /// What became of each sentence of the line, in order: the disposition of the first required part that answers it, or
    /// why it has none here.
    pub fn accounts(&self) -> Vec<(u8, Settled)> {
        let mut out: Vec<(u8, Settled)> = Vec::new();
        for part in self.parts.iter().filter(|part| part.required()) {
            if !out.iter().any(|(sentence, _)| *sentence == part.id.sentence) {
                out.push((part.id.sentence, Settled::Said(Disposition::of_plan(&part.said.plan))));
            }
        }
        for &(sentence, why) in &self.coverage.unanswered {
            if !out.iter().any(|(s, _)| *s == sentence) {
                out.push((sentence, Settled::Left(why)));
            }
        }
        out.sort_by_key(|(sentence, _)| *sentence);
        out
    }

    /// The one sentence the talk goes on under, as a bounded pending question: the first left for room or for the one-deed
    /// rule. A sentence nothing was decided to say to is not pending.
    pub fn pending(&self) -> Option<u8> {
        self.coverage.unanswered.iter().find(|(_, why)| matches!(why, Omitted::OverBudget | Omitted::SecondDeed)).map(|(sentence, _)| *sentence)
    }

    /// Whether every sentence of the line has an answer in the turn.
    pub fn complete(&self) -> bool {
        self.coverage.unanswered.is_empty()
    }

    /// Takes the coverage of the answers `earlier` ahead of this turn's own, as `prepend_answers` takes their parts.
    pub(super) fn take_coverage_of(&mut self, earlier: &mut [Turn]) {
        let mut all = Coverage::default();
        for answer in earlier.iter_mut() {
            all.append(&mut answer.coverage);
        }
        all.append(&mut self.coverage);
        self.coverage = all;
    }

    /// The parts that state something and name no ground (`Basis::Unset`): a proposition with no evidence behind it. Only
    /// meaningful when the switch `basis` is on, since only then is every part given its ground.
    pub fn ungrounded(&self) -> Vec<PartId> {
        self.parts.iter().filter(|part| breach(part, None) == Some(Breach::NoEvidence)).map(|part| part.id).collect()
    }
}

/// How a part fails the account of what the resident holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breach {
    /// A statement that rests on nothing.
    NoEvidence,
    /// A doubt held (an opinion, a guess) is said as sure.
    DroppedHedge,
    /// What was only told (hearsay, a report) is said as the resident's own sight.
    ReportAsDirect,
}

/// Whether a plan speaks as a report: it says that someone told or said it, or names who said it.
fn reports(plan: &SpeechPlan) -> bool {
    plan.utt.content.as_ref().is_some_and(|c| {
        c.source != Arg::None || (matches!(c.pred, Concept::Tell | Concept::Say) && !matches!(c.agent, Arg::Speaker | Arg::None))
    })
}

/// The breach of one part, against the evidence the resident holds for what it says (`None`: not known here). A part that
/// says "I don't know.", refuses or asks says nothing held, so it breaches nothing.
pub fn breach(part: &ReplyPart, held: Option<Evidence>) -> Option<Breach> {
    let plan = &part.said.plan;
    if Disposition::of_plan(plan) != Disposition::Answered || plan.utt.act != Act::Assert || plan.utt.content.is_none() {
        return None;
    }
    if !part.basis.grounds_a_statement() && held.is_none() {
        return Some(Breach::NoEvidence);
    }
    match held? {
        Evidence::Hearsay | Evidence::Told if !reports(plan) => Some(Breach::ReportAsDirect),
        Evidence::Opinion if plan.certainty == Certainty::Sure => Some(Breach::DroppedHedge),
        _ => None,
    }
}

/// What reached the listener of a turn, read back by the ids of the parts. The realizer words the parts of a turn by their
/// place in it (`speech::wording::WordedPart::id`, an index into `Turn::parts`); this names each by the sentence it answers
/// and its place there (`PartId`), so a part left unsaid or said short is a record of its sentence and never a silent loss.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arrival {
    /// Parts worded whole, in the order of the turn.
    pub whole: Vec<PartId>,
    /// Parts worded but not whole (cut off, or a price not stated in full).
    pub partial: Vec<PartId>,
    /// Parts not worded at all.
    pub unsaid: Vec<PartId>,
    /// The lowest sentence with a required part that did not arrive whole: the one the talk goes on under, as a bounded
    /// pending question. `None` when every required part arrived whole.
    pub pending: Option<u8>,
}

impl Arrival {
    /// Whether the part arrived whole.
    pub fn arrived(&self, id: PartId) -> bool {
        self.whole.contains(&id)
    }

    /// What a talk that resumes still owes of `parts` (the parts this arrival was read from): the required parts that did
    /// not arrive whole, in the order of the turn. A part that arrived whole is never owed again, whatever was cut after it,
    /// and an optional part left unsaid is not owed at all.
    ///
    /// Status: not yet called by production code. The resume path (`speech::turn_talk`) works on the plans the floor kept
    /// (`take_rest`), which carry no `PartId`, so wiring this there needs the floor to keep the ids; only the tests use it.
    pub fn outstanding(&self, parts: &[ReplyPart]) -> Vec<PartId> {
        parts.iter().filter(|part| part.required() && !self.arrived(part.id)).map(|part| part.id).collect()
    }
}

/// The delivery of `parts`, given what was worded: the index of each part in `parts` and whether it was worded whole. An index
/// out of range names no part and is ignored; a part named twice counts once, as its first.
pub fn arrival(parts: &[ReplyPart], worded: impl IntoIterator<Item = (usize, bool)>) -> Arrival {
    let worded: Vec<(usize, bool)> = worded.into_iter().collect();
    let mut out = Arrival::default();
    for (at, part) in parts.iter().enumerate() {
        match worded.iter().find(|(index, _)| *index == at) {
            Some((_, true)) => out.whole.push(part.id),
            Some((_, false)) => out.partial.push(part.id),
            None => out.unsaid.push(part.id),
        }
    }
    out.pending = parts.iter().filter(|part| part.required() && !out.arrived(part.id)).map(|part| part.id.sentence).min();
    out
}
