//! Whom the one who answers calls a friend, trusts or does not like: read from `Minds::relation` for each person it knows
//! well, told only as `people::tells` lets it tell the asker, at most the three strongest of each in a total order.
use world::Relation;

use super::{keep, Cx};
use crate::answers::people::{tells, Tells, LIKED_AT, OPEN_AT, WELL_AT};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::say::{Np, Say};

/// The most of each kind of tie told.
const MOST: usize = 3;

/// The ids ranked by `key` (the greater first), ties by the id, at most `MOST`.
fn strongest(known: &[(kernel::PersonId, Relation)], holds: impl Fn(&Relation) -> bool, key: impl Fn(&Relation) -> i16) -> Vec<kernel::PersonId> {
    let mut ranked: Vec<(i16, kernel::PersonId)> = known.iter().filter(|(_, r)| holds(r)).map(|(p, r)| (-key(r), *p)).collect();
    ranked.sort_unstable();
    ranked.into_iter().take(MOST).map(|(_, p)| p).collect()
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let world = cx.g.sim.world();
    let minds = &cx.g.soc.minds;
    // The trust the resident has in the asker decides whether anything is told of a person (`people::tells`).
    if cx.private || tells(minds.relation(cx.me, cx.asker).trust) != Tells::Openly {
        return;
    }
    let known: Vec<(kernel::PersonId, Relation)> = world
        .people
        .iter()
        .filter(|p| p.id != cx.me && p.id != cx.asker)
        .map(|p| (p.id, minds.relation(cx.me, p.id)))
        .filter(|(_, r)| r.familiarity >= WELL_AT)
        .collect();
    let name = |p: kernel::PersonId| Np::Name(world.people[p.index()].name.clone());
    // The opinion of anyone known well, as `people::opinion` holds it: good over the bar, not good under its negative; nothing between.
    for (p, r) in &known {
        if r.liking >= LIKED_AT || r.liking <= -LIKED_AT {
            keep(out, Say::new(Act::Assert, Concept::Be).agent(name(*p)).quality(Quality::Good).negated(r.liking < 0), cx.me, cx.asker);
        }
    }
    for p in strongest(&known, |r| r.liking >= LIKED_AT, |r| i16::from(r.liking)) {
        keep(out, Say::new(Act::Assert, Concept::Be).agent(name(p)).thing(Np::A(Concept::Friend)).owner(Np::Speaker), cx.me, cx.asker);
        keep(out, Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(name(p)), cx.me, cx.asker);
    }
    for p in strongest(&known, |r| r.trust >= OPEN_AT, |r| i16::from(r.trust)) {
        keep(out, Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Trust)).owner(name(p)), cx.me, cx.asker);
    }
    for p in strongest(&known, |r| r.liking <= -LIKED_AT, |r| -i16::from(r.liking)) {
        keep(out, Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(name(p)).negated(true), cx.me, cx.asker);
    }
}
