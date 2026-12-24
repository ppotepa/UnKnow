//! What the one who answers likes: the liked things of its bio (`world::Bio::likes`).
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::say::{Np, Say};

use super::{keep, Cx};

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let Some(bio) = cx.g.sim.world().bio(cx.me) else { return };
    for liking in bio.likes.iter().flatten() {
        keep(out, Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(crate::answers::own::liking_concept(*liking))), cx.me, cx.asker);
    }
}
