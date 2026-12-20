//! The marks of the reports of a town (card A03): `Life` hands each report the next mark, and counts how many of them
//! are decisions, so that a remembered story does not reroll unrelated work decisions. One owner for both counters;
//! `Life` keeps no other copy. Both are in the digest, in the order they always were.

use kernel::Hash64;

use crate::report::{Act, What};

/// The mark of the next report, and how many reports so far were decisions.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Marks {
    next: u32,
    decisions: u32,
}

impl Marks {
    /// Gives the mark of a report of `what` and counts it; a tale, a group and a review are not decisions.
    pub(crate) fn take(&mut self, what: &What) -> u32 {
        let mark = self.next;
        self.next += 1;
        if !matches!(what, What::Tale { .. } | What::Group(_) | What::GroupTold { .. } | What::Act(Act::Review { .. })) {
            self.decisions += 1;
        }
        mark
    }

    /// How many reports so far were decisions (a draw of weighing is dated by it).
    pub(crate) fn decisions(&self) -> u32 {
        self.decisions
    }

    /// The marks into the digest: the next mark, then the decisions.
    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.next).u32(self.decisions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PersonId;

    #[test]
    fn marks_count_from_zero_and_a_tale_is_not_a_decision() {
        let mut m = Marks::default();
        let tale = What::Tale { from: PersonId(0), to: PersonId(1), origin: PersonId(0), words: String::new() };
        let down = What::Down { id: 3, why: "old" };
        assert_eq!((m.take(&tale), m.take(&down), m.take(&down)), (0, 1, 2));
        assert_eq!(m.decisions(), 2);
    }

    #[test]
    fn the_digest_takes_the_next_mark_then_the_decisions() {
        let mut m = Marks::default();
        m.take(&What::Down { id: 0, why: "old" });
        let (mut a, mut b) = (Hash64::new(), Hash64::new());
        m.hash_into(&mut a);
        b.u32(1).u32(1);
        assert_eq!(a.finish(), b.finish());
    }
}
