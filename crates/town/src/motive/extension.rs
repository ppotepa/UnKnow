//! The narrow contract of a generated motive rule (C-RULE v3, A43, B02F).
//!
//! A rule is a function of one immutable projection of what the resident may know (`RuleView`) that may only
//! add candidates through an `Emitter`. The view holds no `Life`, no `Sim`, no `Ctx` and no `&mut` of any
//! kind, so a rule cannot reach a fact the resident has not observed, cannot change the world and cannot clear,
//! reorder or edit what the eight built-in sources emitted (`prefix` is a summary of it, with no wording and
//! no intent). The only way to add a candidate is `Emitter::emit`, which gives the id (its place in the list)
//! or refuses at the cap of the list; the id is never wrapped. The built-in `SOURCES` keep their mutating
//! signature; only generated rules use this one.
//!
//! The projection is a plain value (`Snapshot`), built once per turn by `Life::candidates_with` and shared by
//! every enabled rule, so the rules cannot see each other's work and the order of the rules changes only the
//! order of the ids they add. It is built from plain data (`Snapshot::new`), so a rule can be tested with no
//! town at all.
//!
//! The index of the generated rules (`rules/index.rs`, written by `scripts/rules.py register`) holds
//! `RULES: [Rule; N]`, `MODULE_IDS` and `CONTRACT`, which must equal `RULE_CONTRACT`.

use kernel::{GameTime, PersonId, PlaceId};
use know::state::StateKey;

use super::{try_append, CANDIDATE_CAP};
use crate::motive::{CandKind, Candidate, Motive};
use crate::organic::SpeechTarget;

/// The version of this contract; `scripts/rules.py` writes the same number into the index as `CONTRACT`.
/// Version 2 gave a rule `&Life` and `&Sim`; version 3 gives it only the projection below.
#[allow(dead_code)] // checked by scripts/rules.py
pub(crate) const RULE_CONTRACT: u32 = 3;

/// Someone within hearing of the resident, awake: who, and how many tiles away.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Neighbour {
    pub who: PersonId,
    pub gap: i32,
}

/// What the resident itself holds true of one state: the key, the value if it has one, and when it held.
/// Nothing of the other accounts of the state, of who told it, or of what the world really holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Belief {
    pub key: StateKey,
    pub value: Option<i32>,
    pub held_at: GameTime,
}

/// A safe summary of one candidate a built-in source emitted: what it is and how hard it presses, with no
/// wording, no plan and no intent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Prior {
    pub id: u16,
    pub kind: CandKind,
    pub target: SpeechTarget,
    pub motive: Motive,
    pub evidence: Option<StateKey>,
    pub expected_cost: u8,
    pub urgency: u8,
    pub relevance: u8,
    pub alt_of: Option<u16>,
}

impl Prior {
    pub(crate) fn of(c: &Candidate) -> Prior {
        Prior {
            id: c.id,
            kind: c.kind,
            target: c.target,
            motive: c.motive,
            evidence: c.evidence,
            expected_cost: c.expected_cost,
            urgency: c.urgency,
            relevance: c.relevance,
            alt_of: c.alt_of,
        }
    }
}

/// The owned projection of one resident's turn: built once, then only read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Snapshot {
    who: PersonId,
    place: Option<PlaceId>,
    near: Vec<Neighbour>,
    working: bool,
    variants: bool,
    prefix: Vec<Prior>,
    observations: Vec<Belief>,
    evidence: Vec<Belief>,
}

impl Snapshot {
    /// `near` is nearest first as the sources saw it; `prefix` is what the eight built-in sources emitted;
    /// `observations` are the resident's beliefs about what lies at its own workplace; `evidence` are its
    /// beliefs about the states the prefix cites.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        who: PersonId,
        place: Option<PlaceId>,
        near: &[(i32, PersonId)],
        working: bool,
        variants: bool,
        prefix: &[Candidate],
        observations: Vec<Belief>,
        evidence: Vec<Belief>,
    ) -> Snapshot {
        Snapshot {
            who,
            place,
            near: near.iter().map(|&(gap, who)| Neighbour { who, gap }).collect(),
            working,
            variants,
            prefix: prefix.iter().map(Prior::of).collect(),
            observations,
            evidence,
        }
    }

    /// The read-only view every rule of the turn gets.
    pub(crate) fn view(&self) -> RuleView<'_> {
        RuleView {
            who: self.who,
            place: self.place,
            near: &self.near,
            working: self.working,
            variants: self.variants,
            prefix: &self.prefix,
            observations: &self.observations,
            evidence: &self.evidence,
        }
    }
}

/// What a rule may read, and nothing it may change: shared references and plain copies only.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // the generated rules read these; none is written yet
pub(crate) struct RuleView<'a> {
    pub who: PersonId,
    /// Where the resident stands (`None` outdoors).
    pub place: Option<PlaceId>,
    /// Who stands within hearing, nearest first.
    pub near: &'a [Neighbour],
    pub working: bool,
    pub variants: bool,
    /// Summaries of what the eight built-in sources emitted, in order (not what other rules add).
    pub prefix: &'a [Prior],
    /// What the resident believes lies at its own workplace.
    pub observations: &'a [Belief],
    /// What the resident believes of the states the prefix cites, in the order the prefix first cites them.
    pub evidence: &'a [Belief],
}

/// The only way for a rule to add a candidate. The list is private to this module.
#[allow(dead_code)] // used by the generated rules; none is written yet
pub(crate) struct Emitter<'a> {
    out: &'a mut Vec<Candidate>,
    cap: usize,
    refused: u32,
}

#[allow(dead_code)]
impl Emitter<'_> {
    /// Adds a candidate at the end of the list and gives it its id, which is its position. `None` when the
    /// list is full: nothing is added and no id wraps.
    pub(crate) fn emit(&mut self, c: Candidate) -> Option<u16> {
        let id = try_append(self.out, c, self.cap);
        if id.is_none() {
            self.refused = self.refused.saturating_add(1);
        }
        id
    }
}

/// A generated rule's source: reads the view, emits through the emitter.
pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);

/// One generated rule.
#[allow(dead_code)] // the generated rules fill it; none is written yet
pub(crate) struct Rule {
    pub id: &'static str,
    pub enabled: bool,
    pub source: RuleSource,
}

/// Runs the enabled rules in the order of the list; each sees the same view and appends to `out`. Gives the
/// number of candidates refused at the cap of the list.
pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>) -> u32 {
    run_rules_capped(rules, view, out, CANDIDATE_CAP)
}

/// [`run_rules`] with the cap of the list given (the tests inject a small one).
pub(crate) fn run_rules_capped(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>, cap: usize) -> u32 {
    let mut refused = 0;
    for rule in rules.iter().filter(|r| r.enabled) {
        let mut emitter = Emitter { out: &mut *out, cap, refused: 0 };
        (rule.source)(view, &mut emitter);
        refused = u32::saturating_add(refused, emitter.refused);
    }
    refused
}
