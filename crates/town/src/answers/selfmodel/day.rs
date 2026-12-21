//! What the routine had the one who answers do on an earlier day: where it worked, ate and slept, told as a habit is known
//! and not as an event remembered. An event of the memory of that day, when the query finds one, comes first
//! (`query::ask` orders the sources).
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Time;
use lingua::mcl::{Modality, Tense};
use lingua::say::{Np, Say};
use world::Activity;

use super::{keep, Cx};

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let world = cx.g.sim.world();
    let Some(person) = world.people.get(cx.me.index()) else { return };
    // There was a yesterday in the town's record, and the one who answers lived here through it (a bio holds whole years
    // since arrival, at least one).
    if cx.now.day() < 1 || world.bio(cx.me).is_some_and(|bio| bio.years_here < 1) {
        return;
    }
    let mut told: Vec<(Concept, kernel::PlaceId)> = Vec::new();
    for slot in &person.routine {
        let pred = match slot.activity {
            Activity::Work => Concept::WorkV,
            Activity::Meal => Concept::Eat,
            Activity::Sleep => Concept::Sleep,
            _ => continue,
        };
        if !told.contains(&(pred, slot.place)) {
            told.push((pred, slot.place));
        }
    }
    for (pred, place) in told {
        let place = world.place(place);
        let say = Say::new(Act::Assert, pred)
            .agent(Np::Speaker)
            .place(Np::site(place.name.clone(), place.id.0))
            .time(Time::Yesterday)
            .verb_group(Some(Tense::Past), None, Modality::None);
        keep(out, say, cx.me, cx.asker);
    }
}
