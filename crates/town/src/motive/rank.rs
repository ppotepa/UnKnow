//! The candidate and its rule score: what a resident could say or do now, and how the rules rank it.
//!
//! Types and scoring only (S08): no source of candidates and no draw. The sources are in
//! `candidates.rs` and `murmur.rs`; the turn that ranks and picks is in `motive.rs`.

use super::*;

/// What a candidate does (contract section 6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CandKind {
    Answer,
    AskMissing,
    Volunteer,
    ExpressNeed,
    Suggest,
    Negotiate,
    Withhold,
    Greet,
    Wait,
    KeepWorking,
    Leave,
    Help,
    Decline,
    /// A need voiced to the air, to nobody in particular (packet M4).
    Mutter,
    /// News told to a person, or something heard passed on (packet M4).
    Tell,
    /// A remark on the day, the work, or how a request ended (packet M4).
    Remark,
    /// Thanks after a sale (packet M4).
    Thank,
    /// "Are you looking for me?": a person in a group takes a greeting said to the air as maybe
    /// theirs (packet U10). Said through the pending reply of the chat, never chosen by the scheduler.
    LookingForMe,
}

impl CandKind {
    /// True for the kinds that end a turn in silence.
    pub fn silent(self) -> bool {
        matches!(self, CandKind::Wait | CandKind::KeepWorking | CandKind::Withhold)
    }
}

/// One legal thing a resident could say or do now.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Candidate {
    pub id: u16,
    pub kind: CandKind,
    pub target: SpeechTarget,
    pub motive: Motive,
    /// The belief the candidate rests on, if any.
    pub evidence: Option<StateKey>,
    /// What it costs the speaker to say, 0 to 100.
    pub expected_cost: u8,
    /// How much it presses, 0 to 100.
    pub urgency: u8,
    /// How well it fits the people and the moment, 0 to 100.
    pub relevance: u8,
    /// What would be said; none for silence.
    pub plan: Option<SpeechPlan>,
    /// The state the line asserts, as an MCL message (`know::state::to_message`); none for a line
    /// that asserts no state. Admission reads the claim from it ([`Candidate::claim`]).
    pub intent: Intent,
    /// For a variant of another candidate that differs only in its listener: that candidate's id.
    pub alt_of: Option<u16>,
}

impl Candidate {
    /// The state the line asserts, read from the plan's own message (3S5): `evidence` names the state
    /// spoken of, the words its value.
    pub fn claim(&self) -> Option<Claim> {
        let claim = admit::claim_of_plan(self.plan.as_ref(), self.evidence);
        #[cfg(test)]
        MADE.with(|m| m.borrow_mut().push((claim, self.plan.as_ref().and_then(|p| p.utt.content.as_ref()?.frame.as_ref()?.message.as_deref().cloned()))));
        claim
    }
}

/// What the score reads besides the candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ScoreState {
    /// Seconds since the resident last spoke.
    pub silent_for: u64,
    /// Seconds since the resident last spoke from this candidate's motive.
    pub since_motive: Option<u64>,
    /// The resident is at its work: idle chatter loses to it.
    pub working: bool,
    /// How many times the resident has already said this content lately (packet M5).
    pub repeats: u8,
    /// Saying it again would only repeat it: the same fact to the same listener today, or the same
    /// remark twice in a day.
    pub blocked: bool,
}

/// The parts of a rule score, kept so that a decision can say why it came out as it did.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Terms {
    /// Urgency times relevance over a hundred, less the cost.
    pub base: i32,
    /// The bounded credit for a long silence (zero while cooling).
    pub age: i32,
    /// The motive is cooling down, or saying it again would only repeat it: the score loses a hundred.
    pub cooling: bool,
    /// The whole: what `score` gives.
    pub total: Fx,
}

/// The terms of the rule score of a candidate. Silence scores zero, and keeping at work a little above it.
pub fn terms(c: &Candidate, s: &ScoreState) -> Terms {
    match c.kind {
        CandKind::Wait => return Terms::default(),
        CandKind::KeepWorking => return Terms { total: Fx::from_int(if s.working { 8 } else { 0 }), ..Terms::default() },
        _ => {}
    }
    let base = i32::from(c.urgency) * i32::from(c.relevance) / 100 - i32::from(c.expected_cost);
    let cooling = s.blocked || s.since_motive.is_some_and(|since| since < cooldown_of(c));
    let age = ((s.silent_for / AGE_STEP) as i32).min(AGE_MAX);
    Terms { base, age: if cooling { 0 } else { age }, cooling, total: Fx::from_int(if cooling { base - 100 } else { base + age }) }
}

/// The rule score of a candidate: urgency times relevance, less the cost, less a block while its
/// motive is cooling down, plus a bounded credit for a long silence. Silence scores zero, and
/// keeping at work a little above it. M2 replaces this one function.
pub fn score(c: &Candidate, s: &ScoreState) -> Fx {
    terms(c, s).total
}

/// What a candidate is, for the cooldown between two lines of the same sort: the motive's slot for
/// the kinds of M1, and a slot of its own for each sort that M4 added (a mutter has one per need).
pub(crate) fn tag(c: &Candidate) -> u8 {
    let said = |concept: Concept| c.plan.as_ref().is_some_and(|p| crate::line::thing_is(p, concept));
    match c.kind {
        CandKind::Mutter => match c.motive {
            Motive::Shortage(k) => 0x40 | (k as u8 & 0x3F),
            _ if said(Concept::Sleep) => 0x21,
            _ => 0x20,
        },
        CandKind::Tell if c.plan.as_ref().is_some_and(|p| p.certainty == Certainty::Heard) => 0x31,
        CandKind::Tell => 0x30,
        CandKind::Remark if c.plan.as_ref().is_some_and(|p| p.utt.act == Act::Exclaim) => 0x33,
        CandKind::Remark => 0x32,
        CandKind::Thank => 0x34,
        CandKind::AskMissing => 0x35,
        CandKind::LookingForMe => 0x36,
        _ => c.motive.slot(),
    }
}

/// Game seconds before the same resident may speak a line of the same `tag` again.
pub(crate) fn cooldown_of(c: &Candidate) -> u64 {
    match tag(c) {
        0x20 => 3 * GameTime::HOUR,
        0x21 => 4 * GameTime::HOUR,
        0x30 | 0x31 if matches!(c.intent, Intent::Held(_)) => GameTime::HOUR,
        0x30 | 0x31 => 2 * GameTime::HOUR,
        0x32 => 6 * GameTime::HOUR,
        0x33 | 0x34 => 0,
        0x35 => 2 * GameTime::HOUR,
        t if t >= 0x40 => 3 * GameTime::HOUR,
        _ => c.motive.cooldown(),
    }
}

/// The indices of the candidates, best first: by score, then by tie draw, then by id.
pub(super) fn scores_order(cands: &[Candidate], scores: &[Fx], ties: &[u64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..cands.len()).collect();
    order.sort_by(|&a, &b| scores[b].cmp(&scores[a]).then(ties[a].cmp(&ties[b])).then(cands[a].id.cmp(&cands[b].id)));
    order
}

/// The candidate that is taken from this order: the first that is silence, or that scores above
/// zero. Silence is always there, so there is always one.
pub(super) fn chosen(cands: &[Candidate], order: &[usize], scores: &[Fx]) -> usize {
    order.iter().copied().find(|&i| cands[i].kind.silent() || scores[i] > Fx::ZERO).unwrap_or(0)
}
