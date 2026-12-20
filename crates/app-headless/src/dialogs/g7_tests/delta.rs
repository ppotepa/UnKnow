//! What one listener's memory gained, revised and lost between two moments, matched by claim and not by position.
//!
//! The first G7 oracle compared `held.iter().skip(held_before)`: it read a position as a change, and so missed a claim that
//! was revised in place or taken back, and counted a claim that sorted into the middle as old. Here the two lists are
//! matched on the claim itself (`Claim` equality is that of its canonical message), and what is left over on either side
//! is an addition or a removal. Pure; the town is not touched.

use know::Held;

/// What changed between two lists of the same holder: matched by `same`, the others added or removed.
#[derive(Clone, Debug)]
pub(super) struct Delta<T> {
    pub added: Vec<T>,
    pub removed: Vec<T>,
    /// The same thing in both lists, changed: before and after.
    pub revised: Vec<(T, T)>,
}

impl<T> Default for Delta<T> {
    fn default() -> Self {
        Delta { added: Vec::new(), removed: Vec::new(), revised: Vec::new() }
    }
}

impl<T> Delta<T> {
    pub(super) fn is_empty(&self) -> bool {
        self.added.is_empty() && self.removed.is_empty() && self.revised.is_empty()
    }

    /// The things as they stand after the change: those added and those revised.
    pub(super) fn arrived(&self) -> impl Iterator<Item = &T> {
        self.added.iter().chain(self.revised.iter().map(|(_, after)| after))
    }
}

/// Matches `after` against `before` one to one (the first unmatched `before` that is `same` as the item), so a duplicate on
/// one side is a duplicate on the other or an addition.
pub(super) fn diff_by<T: Clone + PartialEq>(before: &[T], after: &[T], same: impl Fn(&T, &T) -> bool) -> Delta<T> {
    let mut unmatched: Vec<Option<&T>> = before.iter().map(Some).collect();
    let mut delta = Delta::default();
    for item in after {
        match unmatched.iter().position(|slot| slot.is_some_and(|old| same(old, item))) {
            Some(at) => {
                let old = unmatched[at].take().expect("the slot was matched");
                if old != item {
                    delta.revised.push((old.clone(), item.clone()));
                }
            }
            None => delta.added.push(item.clone()),
        }
    }
    delta.removed = unmatched.into_iter().flatten().cloned().collect();
    delta
}

/// What a listener's held claims gained, revised and lost: the same claim is the same claim, whoever told it.
pub(super) fn diff(before: &[Held], after: &[Held]) -> Delta<Held> {
    diff_by(before, after, |old, new| old.claim == new.claim)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_key(a: &(u8, u8), b: &(u8, u8)) -> bool {
        a.0 == b.0
    }

    #[test]
    fn a_claim_that_sorts_into_the_middle_is_an_addition_not_old() {
        // The old oracle skipped the first `before.len()` entries of `after`: here the new one is in the middle.
        let d = diff_by(&[(1, 0), (3, 0)], &[(1, 0), (2, 0), (3, 0)], by_key);
        assert_eq!(d.added, vec![(2, 0)]);
        assert!(d.removed.is_empty() && d.revised.is_empty());
    }

    #[test]
    fn a_revision_in_place_is_a_revision_and_a_withdrawal_is_a_removal() {
        let d = diff_by(&[(1, 5), (2, 5)], &[(1, 9)], by_key);
        assert_eq!(d.revised, vec![((1, 5), (1, 9))]);
        assert_eq!(d.removed, vec![(2, 5)]);
        assert!(d.added.is_empty());
        // A position-based count says nothing happened to a list that lost one and gained one.
        let swapped = diff_by(&[(1, 0)], &[(2, 0)], by_key);
        assert_eq!((swapped.added.len(), swapped.removed.len()), (1, 1));
    }

    #[test]
    fn a_replaced_key_is_one_removal_and_one_addition_whatever_the_lengths_say() {
        // Same length before and after: a length test says "nothing changed"; by key a claim went and another came.
        let d = diff_by(&[(1, 0), (2, 0)], &[(1, 0), (3, 0)], by_key);
        assert_eq!((d.added.clone(), d.removed.clone()), (vec![(3, 0)], vec![(2, 0)]));
        assert!(d.revised.is_empty() && !d.is_empty());
        // Unchanged known claims are not arrivals, a longer list holds only the one new claim, and a shorter one only a removal.
        let longer = diff_by(&[(1, 0), (2, 0)], &[(1, 0), (2, 0), (3, 0)], by_key);
        assert_eq!((longer.added.clone(), longer.removed.len(), longer.revised.len()), (vec![(3, 0)], 0, 0));
        let shorter = diff_by(&[(1, 0), (2, 0)], &[(1, 0)], by_key);
        assert_eq!((shorter.removed.clone(), shorter.added.len(), shorter.arrived().count()), (vec![(2, 0)], 0, 0));
    }

    #[test]
    fn nothing_changed_is_empty_and_an_unchanged_duplicate_is_not_an_addition() {
        assert!(diff_by(&[(1, 0), (1, 0)], &[(1, 0), (1, 0)], by_key).is_empty());
        let d = diff_by(&[(1, 0)], &[(1, 0), (1, 0)], by_key);
        assert_eq!(d.added, vec![(1, 0)]);
        assert_eq!(d.arrived().count(), 1);
    }
}
