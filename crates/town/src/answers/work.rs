//! Which work questions a person can answer about themselves or this place.
use super::{me::Me, own::Ask};
use lingua::concepts::Concept;
use lingua::asked::{Hours, Work};
use lingua::response::Response;
use world::Activity;

pub fn answer(a: &Ask, question: Work, site_id: Option<u32>) -> Option<Response> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    let work = world.places.get(person.work.index())?;
    let state = Me::of(a.me, a.asker, a.now, a.g)?;
    let matches_work = |site: Concept| match site {
        Concept::Forge => person.trade == "smith" && work.kind == world::PlaceKind::Workshop,
        Concept::Mill => false,
        Concept::Work => true,
        _ => crate::concepts::place_kinds_of_mcl(site.mcl()).contains(&work.kind),
    };
    Some(match question {
        // Living::harvest supplies grain from the work of farmers. This says
        // nothing about the success or size of the latest harvest.
        Work::Crop => Response::Crop { farmer: person.trade == "farmer" },
        Work::At(site) => Response::Workplace { site: work.name.clone(), matches: matches_work(site) },
        Work::Own(site) => Response::WorkHere { site: work.name.clone(), here: state.at_work,
            other: (site != Concept::Place && !matches_work(site)).then_some(site) },
        Work::Owner(site) => Response::UnknownOwner(site),
        Work::ManagerHere { .. } if state.at_work && person.trade == "keeper" =>
            Response::KeepShop(work.name.clone()),
        Work::Manager(site) if state.at_work && person.trade == "keeper" &&
            site_id.map_or_else(|| site != Concept::Place && matches_work(site), |id| id == work.id.0) =>
            Response::KeepShop(work.name.clone()),
        Work::Manager(_) | Work::ManagerHere { .. } | Work::Supervisor =>
            Response::UnknownManager { supervisor: matches!(question, Work::Supervisor) },
        Work::Others => {
            let Some(here) = a.g.stands.iter().find(|s| s.who == a.me).and_then(|s| s.place) else {
                return Some(Response::WhichPlace);
            };
            let minute = (a.now.hour() * 60 + a.now.minute()) as u16;
            let other = a.g.stands.iter()
                .filter(|s| s.who != a.me && s.who != a.asker && s.place == Some(here))
                .filter_map(|s| world.people.get(s.who.index()))
                .filter(|p| p.work == here && p.slot_at(minute).activity == Activity::Work)
                .filter(|p| a.g.soc.minds.relation(a.me, p.id).familiarity > 0)
                .min_by_key(|p| p.id);
            Response::OtherWorker(other.map(|p| p.name.clone()))
        }
        Work::Hours { place: Some(site), .. } if site_id.is_none() && (site == Concept::Place || !matches_work(site)) =>
            Response::UnknownHours(site),
        Work::Open(Some(site)) if !matches_work(site) || site_id.is_some_and(|id| id != work.id.0) =>
            Response::CannotOpen(site),
        Work::Open(_) if !state.at_work => Response::AwayFromWork,
        Work::Hours { .. } | Work::Open(_) => {
            let when = match question { Work::Hours { when, .. } => when, _ => Hours::Now };
            let site = question.site().unwrap_or(Concept::Place);
            let target = match site_id {
                None => work,
                Some(id) => {
                    let Some(place) = world.places.get(id as usize) else { return Some(Response::UnknownHours(site)) };
                    if site != Concept::Place && id != work.id.0 && !crate::concepts::place_kinds_of_mcl(site.mcl()).contains(&place.kind) {
                        return Some(Response::UnknownHours(site));
                    }
                    place
                }
            };
            let Some((opens, closes)) = crate::public_hours(world, a.g.soc, target.id) else {
                return Some(Response::UnknownHours(site));
            };
            let hour = a.now.hour() as u8;
            let part = |hour| super::when::part(kernel::GameTime(u64::from(hour) * kernel::GameTime::HOUR)).concept();
            let (open, daypart) = match when {
                Hours::Now => ((opens..closes).contains(&hour), None),
                Hours::Night => ((opens..closes).any(|h| part(h) == Concept::Night), Some(Concept::Night)),
                Hours::Opening => (true, Some(part(opens))),
            };
            Response::Schedule { site: target.name.clone(), id: target.id.0, opens, closes, when, daypart, open,
                request: matches!(question, Work::Open(_)) }
        }
    })
}
