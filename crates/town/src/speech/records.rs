//! Counters, greetings waiting for a return, and the traces kept for reading.
//! Split out of `speech.rs` (card A11); the code is unchanged.

use super::*;

/// What the chat has counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counters {
    pub lines: u32,
    pub replies: u32,
    pub cancelled: u32,
    pub sales: u32,
    pub loans: u32,
    pub loans_returned: u32,
    pub loans_overdue: u32,
    pub promises: u32,
    pub promises_kept: u32,
    pub promises_broken: u32,
    pub supports: u32,
    pub learnt: u32,
    /// Replies that refused (any reason). In no hash: a measure, not state (2S3).
    pub refusals: u32,
    /// Replies worded in the curt register (any reason). In no hash.
    pub curt: u32,
    /// Replies that cut in on a long line before it was done (2S2). In no hash.
    pub cut_in: u32,
    /// Lines per speech act, indexed by the position of the act in `lingua::english::Act::ALL`
    /// (packet 7S6: how many of the 23 act slots the run uses). In no hash.
    pub acts: [u32; 24],
}

/// How the plans of the replies were worded: through the adapter, passed as the decision made them,
/// or as a text made without a plan. In no hash; read by tests only.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ViaCounts {
    pub adapter: u32,
    pub passed: u32,
    pub text: u32,
}

impl ViaCounts {
    pub(super) fn note(&mut self, v: answer::Via) {
        match v {
            answer::Via::Adapter => self.adapter += 1,
            answer::Via::Passed => self.passed += 1,
            answer::Via::Text => self.text += 1,
        }
    }
}

// Only a selected sale can reach this point. The ledger remains authoritative for ownership.
pub(super) fn sale_contract(stock: bool, funds: Option<bool>, accepted: bool) -> bool {
    use worldgraph::source::{Condition, Outcome};
    let Some(frame) = worldgraph::graph().frame("trade") else { return false };
    let role = |i: usize| frame.roles[i].name.as_str();
    let Ok(effects) = frame.contract.evaluate(|premise| match *premise {
        Condition::Owns { actor, object } => match (role(actor), role(object)) {
            ("buyer", "price") => funds,
            ("seller", "theme") => Some(stock),
            _ => None,
        },
        Condition::Consents { actor } => match role(actor) {
            "buyer" => Some(accepted),
            "seller" => Some(true), // the resident selected this sale
            _ => None,
        },
        _ => None,
    }) else { return false };
    let moves = |object, from, to| effects.iter().any(|e| matches!(e, Outcome::Transfer(t)
        if (role(t.object), role(t.from), role(t.to)) == (object, from, to)));
    accepted && stock && funds == Some(true) && effects.len() == 2
        && moves("theme", "seller", "buyer") && moves("price", "buyer", "seller")
}

/// The answer that replaces a reply when its deed fails: an apology, said to whom the reply was.
pub(super) fn apology(plan: &SpeechPlan, was: Option<&answer::Said>) -> answer::Said {
    let to = was.and_then(|s| match &s.op {
        lingua::mcl::Operation::Say { to, .. } => *to,
        _ => None,
    });
    answer::Said::of(plan.clone(), to)
}

/// The cultural variants one line carries: found when it is realized, read when it is heard.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub(crate) struct LineVar {
    pub(super) greeting: Option<Variant>,
    pub(super) item: Option<Variant>,
}

/// A greeting said and not yet returned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct OpenGreet {
    pub(super) from: PersonId,
    pub(super) to: Option<PersonId>,
    pub(super) at: GameTime,
    pub(super) v: Variant,
}

/// How long a greeting waits for its return before it counts as unanswered (seconds).
pub(super) const GREET_WAIT: u64 = 120;

/// Most who answer one greeting said to the air.
pub(super) const GREET_ANSWERS: usize = 2;

/// Seconds between those who answer one greeting.
pub(super) const GREET_TURN: u64 = 4;

/// The chance, out of a hundred, that a person in a group asks "Are you looking for me?".
pub(super) const LOOKING_PER_CENT: u32 = 60;

pub(super) const LOOKING_SALT: u64 = 0x4C4F_4F4B;

/// "Are you looking for me?": what a person in a group says to a greeting that may not be theirs.
pub(super) fn looking_plan() -> SpeechPlan {
    Say::new(Act::Clarify, Concept::Look).agent(Np::Addressee).patient(Np::Speaker).ongoing().plan()
}

/// What the reader made of a line of the player for one listener (lingua.md 13.7, step 3S8c):
/// the claim kept, or the reason it was refused (one of `hear::REASONS`). In no hash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kept {
    Stored(Box<crate::hear::Heard>),
    /// Not kept, and why, as a type (`hear::Why`); `Kept::reason` gives its code.
    Refused(crate::hear::Why),
}

impl Kept {
    /// A refusal known only by its code from `hear::REASONS` (what `overhear::keep` still returns). A code the table
    /// does not list is a shape the town cannot hold, as `hear` itself reads it.
    pub(super) fn refused_by(code: &str) -> Kept {
        use crate::hear::Why;
        Kept::Refused(Why::ALL.into_iter().find(|why| why.code() == code).unwrap_or(Why::Shape))
    }

    /// The code of the reason when the line was refused (one of `hear::REASONS`), none when it was kept.
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Kept::Stored(_) => None,
            Kept::Refused(why) => Some(why.code()),
        }
    }

    /// The reason as a type when the line was refused.
    pub fn why(&self) -> Option<crate::hear::Why> {
        match self {
            Kept::Stored(_) => None,
            Kept::Refused(why) => Some(*why),
        }
    }
}

/// A reason prints as its code, as `Kept::Refused` did when it carried the code itself.
impl std::fmt::Display for crate::hear::Why {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

/// What the reader was given for one line one listener took up (the dialogue lab, `Chat::set_lab`): the
/// words, the context the thread gave, whether a conversation with the speaker existed, the analysis.
#[derive(Clone, Debug)]
pub struct ReadTrace {
    pub reader: &'static str,
    pub choice: Option<String>,
    pub composition: Option<String>,
    pub graph: Option<String>,
    pub earlier: Option<lingua::mcl::Message>,
    pub child_spans: Vec<(usize, usize)>,
    /// What the reader of turns made of the same words (the visitor's lines only).
    pub observed: Option<observe::Observed>,
    pub rejections: Option<lingua::diagnostics::Rejections>,
    pub alternatives: Vec<String>,
    pub line: u64,
    pub listener: PersonId,
    pub text: String,
    pub conv: bool,
    pub cx: LanguageContext,
    pub analysis: Analysis,
}

#[derive(Default)]
#[derive(Clone)]
pub(super) struct Lab {
    pub(super) reads: Vec<ReadTrace>,
    pub(super) deeds: Vec<DeedTrace>,
    pub(super) families: Vec<FamilyTrace>,
    pub(super) trace_families: bool,
    /// Whether the stages of each reply are kept (`trace.rs`): on in every lab.
    pub(super) trace_stages: bool,
    /// The stages of recent replies (`trace.rs`); kept while `trace_stages` is on.
    pub(super) traces: std::collections::VecDeque<(u64, PersonId, PersonId, crate::trace::Trace)>,
    /// What `bind_fragment` decided for each line (`repair::BindTrace`), in the order the replies were made.
    pub(super) binds: Vec<repair::BindTrace>,
}

/// Answer families reached by the decision made when the resident was due to speak.
#[derive(Clone)]
pub struct FamilyTrace {
    pub trigger: u64,
    pub listener: PersonId,
    pub outcomes: Vec<FamilyOutcome>,
}
