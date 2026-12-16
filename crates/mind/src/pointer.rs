//! A head as a pointer over a list (packet 5S3).
//!
//! A pointer head scores every item of a list by the head's own function of the item's features
//! and gives back the place of the best. It has no output per place and no memory of the order:
//! the best is the largest score, and a tie goes to the item whose canonical key is the least, so
//! the same items in another order give the same item. The place returned is only a pointer into
//! the list the caller gave; the caller turns it into the record's id.

use crate::heads::{self, Feats, Head};
use crate::mask::Mask;
use crate::state::MindState;
use crate::topo::Topology;
use kernel::Fx;

/// One thing a head may point at: its features, and its canonical key (any bytes that tell it
/// from every other item and do not depend on the list's order).
#[derive(Clone, Copy, Debug)]
pub struct Item<'a> {
    pub feats: Feats,
    pub key: &'a [u8],
}

/// The scores of the head over the items, in the order given.
pub fn scores(t: &Topology, st: &MindState, mask: &Mask, head: Head, items: &[Item]) -> Vec<Fx> {
    items.iter().map(|i| heads::score(t, st, mask, head, &i.feats)).collect()
}

/// The place of the best item for `head`: the largest score, ties to the least key. None for an
/// empty list.
pub fn point(t: &Topology, st: &MindState, mask: &Mask, head: Head, items: &[Item]) -> Option<usize> {
    let s = scores(t, st, mask, head, items);
    (0..items.len()).max_by(|&a, &b| s[a].cmp(&s[b]).then_with(|| items[b].key.cmp(items[a].key)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heads::at;
    use crate::state::MindId;
    use crate::topo::Profile;

    #[test]
    fn the_pointer_is_the_same_in_any_order_and_breaks_ties_by_key() {
        let t = Topology::build(Profile::P64, 3);
        let mut st = MindState::new(&t, 3, MindId(1));
        st.step(&t, &[Fx::ONE; heads::N], &Mask::none());
        let f = |u: i32| Feats::new().set(at::KIND_NEED, Fx::ONE).set(at::URGENCY, Fx::from_ratio(u, 10)).set(at::RELEVANCE, Fx::from_ratio(u, 10));
        let keys: Vec<Vec<u8>> = (0..6u8).map(|k| vec![k]).collect();
        // Items 4 and 5 tie exactly (same features); the least key wins the tie.
        let feats = [f(2), f(5), f(3), f(1), f(8), f(8)];
        let items: Vec<Item> = feats.iter().zip(&keys).map(|(&feats, key)| Item { feats, key }).collect();
        let best = point(&t, &st, &Mask::none(), Head::Topic, &items).unwrap();
        assert_eq!(items[best].key, &[4]);
        let mut order: Vec<usize> = (0..6).collect();
        for turn in 0..12 {
            order.rotate_left(1 + turn % 5);
            order.swap(0, 5 - turn % 3);
            let shuffled: Vec<Item> = order.iter().map(|&i| items[i]).collect();
            let at = point(&t, &st, &Mask::none(), Head::Topic, &shuffled).unwrap();
            assert_eq!(shuffled[at].key, &[4], "order {order:?}");
        }
        assert_eq!(point(&t, &st, &Mask::none(), Head::Topic, &[]), None);
    }
}
