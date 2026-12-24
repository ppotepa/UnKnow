//! The work one resident backs, and what there is when none was told.
use super::*;

pub(super) fn sole_taken(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("requests"));
    let ask = answers::takeup::Ask { me, asker, now, reg: direct(reg), g, again: tr.again };
    let (said, deed) = answers::takeup::take(&ask, answers::takeup::sole_backed(me, g)?)?;
    Some((said, deed, 3 + slow))
}

pub(super) fn no_job_told(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("requests"));
    Some((work_step(me, asker, g, tr, reg)?, None, 3 + slow))
}
