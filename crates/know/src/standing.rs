//! Standing derived from directed trust. The owner of the relationships also
//! owns the cache, so every effective-edge change invalidates it immediately.
use std::borrow::Cow;
use world::Relation;
use crate::Minds;

pub(super) fn effective_trust(relation: Relation) -> i64 {
    let trust = i64::from(relation.trust);
    if relation.familiarity == 0 { 0 }
    else if trust < 0 { trust / 2 }
    else { trust }
}

impl Minds {
    /// Standing for `n` people in six exact integer rounds. The normal
    /// population borrows a lazily computed vector; a different population
    /// computes an owned result without changing the normal cache.
    pub fn standing_scores(&self, n: usize) -> Cow<'_, [u8]> {
        if n == self.beliefs.len() {
            Cow::Borrowed(self.standing.get_or_init(|| self.calculate_standing(n)).as_slice())
        } else {
            Cow::Owned(self.calculate_standing(n))
        }
    }

    fn calculate_standing(&self, n: usize) -> Vec<u8> {
        // BTreeMap yields (from, to) order, retaining the dense reference's
        // ascending sender order for every recipient. Absent edges are zero.
        let edges: Vec<_> = self.relations.iter().filter_map(|(&(from, to), &relation)| {
            if from.index() >= n || to.index() >= n { return None; }
            let trust = effective_trust(relation);
            (trust != 0).then_some((from.index(), to.index(), trust))
        }).collect();
        let mut standing = vec![100i64; n];
        let mut next = vec![0i64; n];
        for _ in 0..6 {
            next.fill(0);
            for &(from, to, trust) in &edges {
                next[to] += (10 + standing[from] * 9 / 10) * trust / 100;
            }
            for value in &mut next { *value = (*value).max(0); }
            let top = next.iter().copied().max().unwrap_or(0);
            if top == 0 { return vec![50; n]; }
            for (standing, &value) in standing.iter_mut().zip(&next) {
                *standing = value * 100 / top;
            }
        }
        standing.into_iter().map(|value| value as u8).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PersonId;

    fn p(id: u32) -> PersonId { PersonId(id) }

    #[test]
    fn normal_population_borrows_and_cache_does_not_change_hash() {
        let mut minds = Minds::new(4);
        minds.adjust(p(0), p(1), 10, 0, 60);
        let before = minds.hash();
        assert!(minds.standing.get().is_none());
        for _ in 0..100 {
            assert!(matches!(minds.standing_scores(4), Cow::Borrowed(_)));
            assert_eq!(minds.standing_scores(4).as_ref(), [0, 100, 0, 0]);
        }
        assert!(minds.standing.get().is_some());
        assert_eq!(minds.hash(), before);
        minds.adjust(p(0), p(1), 0, 8, 0);
        assert!(minds.standing.get().is_some(), "liking alone must not invalidate or recompute");
        minds.adjust(p(0), p(1), 50, 0, 0);
        assert!(minds.standing.get().is_some(), "nonzero familiarity changes leave effective trust unchanged");
    }

    #[test]
    fn enabling_disabling_and_changing_effective_trust_invalidates() {
        let mut minds = Minds::new(3);
        assert_eq!(minds.standing_scores(3).as_ref(), [50; 3]);
        minds.adjust(p(0), p(1), 0, 0, 80);
        assert!(minds.standing.get().is_some(), "unfamiliar trust contributes zero");
        minds.adjust(p(0), p(1), 1, 0, 0);
        assert!(minds.standing.get().is_none());
        assert_eq!(minds.standing_scores(3).as_ref(), [0, 100, 0]);
        minds.adjust(p(0), p(1), -1, 0, 0);
        assert!(minds.standing.get().is_none());
        assert_eq!(minds.standing_scores(3).as_ref(), [50; 3]);
        minds.adjust(p(0), p(1), 10, 0, -83);
        assert!(minds.standing.get().is_none());
        assert_eq!(minds.standing_scores(3).as_ref(), [50; 3]);
        minds.adjust(p(0), p(1), 0, 0, 1); // -3 -> -2: both halve to -1.
        assert!(minds.standing.get().is_some());
        minds.adjust(p(0), p(1), 0, 0, 1); // -2 -> -1: contribution becomes zero.
        assert!(minds.standing.get().is_none());
        minds.standing_scores(3);
        minds.adjust(p(0), p(1), 0, 0, 1); // -1 -> 0: both contribute zero.
        assert!(minds.standing.get().is_some());
    }

    #[test]
    fn population_mismatch_is_owned_and_does_not_populate_or_replace_cache() {
        let mut minds = Minds::new(3);
        minds.adjust(p(0), p(4), 20, 0, 90);
        assert!(matches!(minds.standing_scores(5), Cow::Owned(_)));
        assert_eq!(minds.standing_scores(5).as_ref(), [0, 0, 0, 0, 100]);
        assert!(minds.standing.get().is_none());
        assert_eq!(minds.standing_scores(3).as_ref(), [50; 3]);
        assert!(matches!(minds.standing_scores(0), Cow::Owned(_)));
        assert!(minds.standing_scores(0).is_empty());
        assert_eq!(minds.standing.get().unwrap(), &[50; 3]);
        let empty = Minds::new(0);
        assert!(matches!(empty.standing_scores(0), Cow::Borrowed(_)));
    }

    #[test]
    fn cloned_and_replaced_minds_have_independent_derived_state() {
        let mut original = Minds::new(3);
        original.adjust(p(0), p(1), 10, 0, 60);
        original.standing_scores(3);
        let mut copy = original.clone();
        assert!(copy.standing.get().is_some());
        copy.adjust(p(0), p(2), 10, 0, 80);
        assert!(copy.standing.get().is_none());
        assert!(original.standing.get().is_some());
        assert_eq!(copy.standing_scores(3).as_ref(), [0, 75, 100]);
        assert_eq!(original.standing_scores(3).as_ref(), [0, 100, 0]);
        let previous = std::mem::replace(&mut copy, Minds::new(3));
        assert_eq!(copy.standing_scores(3).as_ref(), [50; 3]);
        assert_eq!(previous.standing_scores(3).as_ref(), [0, 75, 100]);
        original.adjust(p(0), p(1), 0, 0, -60);
        assert!(original.standing.get().is_none());
        assert_eq!(previous.standing_scores(3).as_ref(), [0, 75, 100]);
    }

    #[test]
    fn reversed_edges_ties_signed_sums_and_ignored_ids_remain_exact() {
        let mut minds = Minds::new(4);
        minds.adjust(p(3), p(0), 10, 0, 40);
        minds.adjust(p(2), p(1), 10, 0, 40);
        assert_eq!(minds.standing_scores(4).as_ref(), [100, 100, 0, 0]);
        minds.adjust(p(0), p(2), 10, 0, -100);
        minds.adjust(p(1), p(2), 10, 0, 30);
        assert_eq!(minds.standing_scores(4).as_ref(), [100, 100, 0, 0]);
        // A far id well outside the population. `adjust` sizes its rows by the id, so
        // u32::MAX would allocate four billion rows (84 s); 2^20 proves the same filter.
        minds.adjust(p(1 << 20), p(2), 10, 0, 100);
        minds.adjust(p(0), p(99), 10, 0, 100);
        assert_eq!(minds.standing_scores(4).as_ref(), [100, 100, 0, 0]);
    }
}
