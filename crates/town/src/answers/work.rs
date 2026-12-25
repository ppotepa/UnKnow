//! Which work questions a person can answer about themselves or this place.
use super::{me::Me, own::Ask};
use lingua::concepts::Concept;
use lingua::asked::{Hours, Work};
use lingua::response::Response;
use lingua::acts::Act;
use lingua::marks::{Certainty, Det};
use lingua::say::{Arg, Np, Say};
use lingua::speech_plan::SpeechPlan;
use super::Said;
use world::Activity;

/// The place a question of work or hours means: the one bound when the line was heard, else the nearest one the resident
/// knows of the kind asked (`place::meant`, the resolver every question about a place shares).
fn resolve(a: &Ask, question: Work, id: Option<u32>) -> Option<u32> {
    id.or_else(|| {
        let kind = question.site().filter(|k| !matches!(k, Concept::Place | Concept::Work | Concept::Home))?;
        let at = super::place::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
        super::place::meant(&at, &Arg::Thing { concept: kind, det: Det::The, referent: None }).map(|p| p.0)
    })
}

/// Who runs a place: the people the resident knows who work there in the trade the pack puts first at such a place (the host
/// at the inn, the keeper at the store; the cook and the clerk only work there). One plan for each; none when it knows none.
pub fn owners(a: &Ask, question: Work, site_id: Option<u32>) -> Option<Vec<SpeechPlan>> {
    // "Who runs this inn?" asks for the same people; a keeper at work says so in their own words (`answer`).
    let (Work::Owner(_) | Work::Manager(_)) = question else { return None };
    if matches!(question, Work::Manager(_)) && a.g.sim.world().people.get(a.me.index()).is_some_and(|p| p.trade == "keeper") {
        return None;
    }
    let world = a.g.sim.world();
    let place = world.places.get(resolve(a, question, site_id)? as usize)?;
    let nth = world.places.iter().filter(|p| p.kind == place.kind).position(|p| p.id == place.id)?;
    let (head, _) = world::roster::workplace(place.kind, nth)?;
    let plans: Vec<SpeechPlan> = world.people.iter()
        .filter(|p| p.work == place.id && p.trade == head && (p.id == a.me || a.g.soc.minds.relation(a.me, p.id).familiarity > 0))
        .map(|p| {
            let who = if p.id == a.me { Np::Speaker } else { Np::Name(p.name.clone()) };
            Say::new(Act::Assert, Concept::Own).agent(who).thing(Np::Name(place.name.clone())).certainty(Certainty::Sure).register(a.reg).said()
        })
        .collect();
    (!plans.is_empty()).then_some(plans)
}

/// "When do you close?": the hour is asked, of the one spoken to, with no thing named that is closed.
pub(crate) fn asks_closing(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Ent, Modality, Node, Role, Tense};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let at = |role: Role| roles.iter().find(|(x, _)| *x == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    m.act == lingua::mcl::Act::AskWh && legend::name_of(*concept) == "Close" && !attrs.negative && attrs.modality == Modality::None
        && attrs.tense.is_none_or(|(tense, _)| tense == Tense::Now) && crate::answers::extra::core(m, roles) == 2
        && at(Role::Agent) == Some(&Node::En(Ent::Addressee)) && at(Role::Time) == Some(&Node::En(Ent::Asked))
}

pub fn answer(a: &Ask, question: Work, site_id: Option<u32>) -> Option<Response> {
    let world = a.g.sim.world();
    let person = world.people.get(a.me.index())?;
    let work = world.places.get(person.work.index())?;
    let state = Me::of(a.me, a.asker, a.now, a.g)?;
    let site_id = if matches!(question, Work::Hours { .. }) { resolve(a, question, site_id) } else { site_id };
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
                Hours::Closing => (true, Some(part(closes))),
            };
            Response::Schedule { site: target.name.clone(), id: target.id.0, opens, closes, when, daypart, open,
                request: matches!(question, Work::Open(_)) }
        }
    })
}
