//! What a belief rested on, and what a correction takes down with it.

use super::*;

/// Why a plan or commitment that is not yet done was made.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Reasons {
    pub frames: Vec<Claim>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reconsider {
    Keep,
    /// Some reasons fell, this many remain and still carry the plan.
    KeepOther(usize),
    Drop,
}

/// What a corrected belief does to a plan not yet done. A reason falls when
/// the correction says it is not so (or says what it denied is so). Other,
/// independent reasons keep the plan. A deed already done is not a plan and
/// is never passed here: it is not erased.
pub fn reconsider(r: &Reasons, corrected: &Claim) -> Reconsider {
    let fallen = r.frames.iter().filter(|f| falls(f, corrected)).count();
    let left = r.frames.len() - fallen;
    if fallen == 0 {
        Reconsider::Keep
    } else if left == 0 {
        Reconsider::Drop
    } else {
        Reconsider::KeepOther(left)
    }
}

pub(super) fn falls(reason: &Claim, corrected: &Claim) -> bool {
    if crate::contradicts_claims(reason, corrected) {
        return true;
    }
    // A correction that denies the reason in other words: same verb, one
    // holds, the other denies, and one covers the other.
    reason.denied_in_other_words_by(corrected)
}
