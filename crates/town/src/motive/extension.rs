//! The narrow contract of a generated motive rule (C-RULE v2, A43).
//!
//! A rule is a function of a read-only view (`RuleView`) that may only add candidates through an `Emitter`.
//! It cannot reach `&mut Life` or `&mut Ctx`, it cannot clear, reorder or edit what the eight built-in
//! sources emitted (`earlier` is a shared copy of it), and it cannot skip `append`: the only way to add a
//! candidate is `Emitter::emit`, which gives the id (its place in the list). The built-in `SOURCES` keep
//! their mutating signature; only generated rules use this one.
//!
//! The index of the generated rules (`rules/index.rs`, written by `scripts/rules.py sync`) holds
//! `RULES: [Rule; N]`, `MODULE_IDS` and `CONTRACT`, which must equal `RULE_CONTRACT`.

use kernel::PersonId;
use sim::Sim;

use super::append;
use crate::handle::Stand;
use crate::motive::Candidate;
use crate::Life;

/// The version of this contract; `scripts/rules.py` writes the same number into the index as `CONTRACT`.
pub(crate) const RULE_CONTRACT: u32 = 2;

/// What a rule may read, and nothing it may change.
pub(crate) struct RuleView<'a> {
    pub who: PersonId,
    pub me: &'a Stand,
    /// Who stands within hearing, nearest first.
    pub near: &'a [(i32, PersonId)],
    pub working: bool,
    pub variants: bool,
    /// What the eight built-in sources emitted, in order (a copy: not what other rules add).
    pub earlier: &'a [Candidate],
    pub life: &'a Life,
    pub sim: &'a Sim,
}

/// The only way for a rule to add a candidate. The list is private to this module.
pub(crate) struct Emitter<'a> {
    out: &'a mut Vec<Candidate>,
}

impl Emitter<'_> {
    /// Adds a candidate at the end of the list and gives it its id, which is its position; returns that id.
    pub(crate) fn emit(&mut self, c: Candidate) -> u16 {
        append(self.out, c);
        (self.out.len() - 1) as u16
    }
}

/// A generated rule's source: reads the view, emits through the emitter.
pub(crate) type RuleSource = fn(&RuleView<'_>, &mut Emitter<'_>);

/// One generated rule.
pub(crate) struct Rule {
    pub id: &'static str,
    pub enabled: bool,
    pub source: RuleSource,
}

/// Runs the enabled rules in the order of the list; each sees the same view and appends to `out`.
pub(crate) fn run_rules(rules: &[Rule], view: &RuleView<'_>, out: &mut Vec<Candidate>) {
    for rule in rules.iter().filter(|r| r.enabled) {
        (rule.source)(view, &mut Emitter { out: &mut *out });
    }
}
