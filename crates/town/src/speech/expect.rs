//! What a resident waits to hear while the talk turns aside (packet P17, docs/lingua.md section 22).
//!
//! The anchor of a talk says what the last reply left to point back at, and the next reply replaces it. A
//! resident that asked "What are you offering?" and was then asked the way to the inn still waits for the
//! goods. One such question is kept beside the anchor. It is a hint for reading a short answer: it holds no
//! price, renews no offer and lets nobody act.

use kernel::GameTime;

use super::interpret::Anchor;

/// Replies on something else after which the resident no longer waits.
const ASIDES: u8 = 2;
/// How long it waits (seconds), also when nobody spoke in between.
const WAITS: u64 = 5 * GameTime::MINUTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Suspended {
    pub anchor: Anchor,
    /// When the talk turned aside.
    pub at: GameTime,
    pub asides: u8,
}

/// Anchors that leave the resident waiting for the visitor's goods, their number or their price.
fn waits(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { interested: true, .. })
}

/// Anchors of the same business: what they say about goods stands in place of what was asked before.
fn trades(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { .. } | Anchor::Price { .. } | Anchor::NoStock { .. } | Anchor::NoWares | Anchor::Loan { .. })
}

impl Suspended {
    /// What is waited for once a reply was delivered and the anchor of the talk went from `before` to `after`.
    /// `settled`: the visitor turned the goods down or took its leave.
    pub(super) fn after(last: Option<Self>, before: Anchor, after: Anchor, settled: bool, now: GameTime) -> Option<Self> {
        if settled || trades(after) {
            return None;
        }
        let row = if waits(before) { Some(Self { anchor: before, at: now, asides: 0 }) } else { last };
        row.map(|s| Self { asides: s.asides + 1, ..s }).filter(|s| s.asides <= ASIDES)
    }

    /// The question a short answer about goods goes back to, when nothing nearer is about goods.
    pub(super) fn resumes(last: Option<Self>, nearest: Anchor, now: GameTime) -> Option<Anchor> {
        last.filter(|s| !trades(nearest) && now.since(s.at) <= WAITS).map(|s| s.anchor)
    }
}
