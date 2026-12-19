//! A short account of destinations the resident remembers reaching.

use std::collections::BTreeSet;

use kernel::{GameTime, PersonId};
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Concept, Register, SpeechPlan, Time};
use lingua::mcl::{self, Ent, Modality, Node, Role, Source, Tense, legend};
use world::{Place, PlaceKind, World};

use super::{Said, own::Ask};
use crate::memory::{Ev, Kind, Mem, Memory};

const MAX_DESTINATIONS: usize = 3;

/// Date named by a standalone question about the respondent's past actions.
pub(crate) enum Day {
    Today,
    Yesterday,
}

impl Day {
    /// The day named, at the hour the question was heard (`when::day_of`), never at the hour of the answer.
    /// "Yesterday" heard on day 0 names none: there was no day before, and the honest answer is "no".
    pub(crate) fn resolve(self, heard: GameTime) -> Option<u64> {
        super::when::day_of(&match self { Self::Today => Time::Today, Self::Yesterday => Time::Yesterday }, heard)
    }
}

pub(crate) fn request(message: &mcl::Message) -> Option<Day> {
    let Node::Ev { concept, roles, attrs } = message.nodes.first()? else { return None };
    if message.act != mcl::Act::AskWh || legend::name_of(*concept) != "Do" || attrs.negative
        || attrs.modality != Modality::None || !matches!(attrs.tense, Some((Tense::Past, _)))
    {
        return None;
    }
    let argument = |want| message.nodes.get(usize::from(roles.iter().find(|(role, _)| *role == want)?.1.0));
    if argument(Role::Agent) != Some(&Node::En(Ent::Addressee)) || argument(Role::Theme) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    match argument(Role::Time)? {
        Node::En(Ent::Desc { concept, .. }) => match legend::name_of(*concept) {
            "Today" => Some(Day::Today),
            "Yesterday" => Some(Day::Yesterday),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn account(a: &Ask<'_>, memory: &Memory, day: u64) -> Vec<SpeechPlan> {
    let Some(time) = day_label(day, a.now) else { return Vec::new() };
    destinations(a.g.sim.world(), memory, a.me, a.now, day)
        .into_iter()
        .map(|place| arrived(place, a.reg, time.clone()))
        .collect()
}

/// The word for `day` at the hour of the answer (`when::day_word`): a day named before midnight is "yesterday" after
/// it. A day still to come is no account.
fn day_label(day: u64, now: GameTime) -> Option<Time> {
    if day > now.day() {
        return None;
    }
    super::when::day_word(day, now)
}

fn destinations<'a>(
    world: &'a World,
    memory: &Memory,
    who: PersonId,
    now: GameTime,
    day: u64,
) -> Vec<&'a Place> {
    if day > now.day() { return Vec::new() }
    let latest = (now.second_of_day() / 60) as u16;
    let Some(arrive) = lingua::mcl::legend::concept("Arrive") else { return Vec::new() };
    let mut places: Vec<_> = memory.of(who).into_iter()
        .filter(|m| u64::from(m.day) == day && (day < now.day() || m.first <= latest))
        .filter_map(|m| {
            let id = recorded_goal(m, who, arrive)?;
            let place = world.places.get(id as usize)?;
            if place.id.0 != id || matches!(place.kind, PlaceKind::Home | PlaceKind::Farm) {
                return None;
            }
            Some((m.first, place))
        })
        .collect();
    // Equal minutes carry no relative order. The place ID fixes presentation only.
    places.sort_unstable_by_key(|(minute, place)| (*minute, place.id.0));
    let mut seen = BTreeSet::new();
    places.into_iter().map(|(_, place)| place)
        .filter(|place| seen.insert(place.id.0))
        .take(MAX_DESTINATIONS)
        .collect()
}

fn recorded_goal(m: &Mem, who: PersonId, arrive: lingua::mcl::Concept) -> Option<u32> {
    if m.kind != Kind::Deed || m.ev != Ev::Did || m.msg.source != Source::Did || m.msg.speaker != Ent::Person(who.0) {
        return None;
    }
    let Node::Ev { concept, roles, .. } = m.msg.nodes.first()? else { return None };
    if *concept != arrive {
        return None;
    }
    let entity = |role| {
        let (_, id) = roles.iter().find(|(candidate, _)| *candidate == role)?;
        match m.msg.nodes.get(id.0 as usize)? {
            Node::En(ent) => Some(ent),
            _ => None,
        }
    };
    if entity(Role::Agent) != Some(&Ent::Person(who.0)) {
        return None;
    }
    match entity(Role::Goal)? {
        Ent::Place(id) => Some(*id),
        _ => None,
    }
}

fn arrived(place: &Place, register: Register, time: Time) -> SpeechPlan {
    let mut plan = Say::new(Act::Assert, Concept::Go)
        .agent(Np::Speaker)
        .patient(Np::site(place.name.clone(), place.id.0))
        .time(time)
        .verb_group(Some(Tense::Past), None, Modality::None)
        .register(register)
        .said();
    if let Some(content) = plan.utt.content.as_mut() {
        // Say maps the legacy patient slot to Go's required Goal. The English
        // plan separately holds the place label for a world-bound destination.
        content.place = std::mem::replace(&mut content.patient, Arg::None);
        if let Some(Node::Ev { attrs, .. }) = content.frame.as_mut()
            .and_then(|frame| frame.message.as_mut())
            .and_then(|message| message.nodes.first_mut())
        {
            // Today locates a completed action within the current day.
            attrs.tense = Some((Tense::Past, None));
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::Profile;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};

    const ME: PersonId = PersonId(1);
    const OTHER: PersonId = PersonId(2);

    fn world() -> World {
        genesis::generate(&world::Params { seed: 1, ..world::Params::default() })
    }

    fn at(day: u64, minute: u64) -> GameTime {
        GameTime(day * GameTime::DAY + minute * 60)
    }

    fn public(world: &World) -> Vec<&Place> {
        world.places.iter().filter(|place| !matches!(place.kind, PlaceKind::Home | PlaceKind::Farm)).collect()
    }

    #[test]
    fn only_own_public_arrivals_on_the_requested_day() {
        let world = world();
        let places = public(&world);
        let mut memory = Memory::new();
        let profile = Profile::plain();
        memory.note_arrival(OTHER, places[0].id, at(1, 120), &profile);
        memory.note_arrival(ME, places[1].id, at(1, 140), &profile);
        memory.note_arrival(ME, places[2].id, at(0, 130), &profile);
        memory.note_arrival(ME, places[3].id, at(1, 180), &profile);
        for kind in [PlaceKind::Home, PlaceKind::Farm] {
            let private = world.places.iter().find(|p| p.kind == kind).unwrap();
            memory.note_arrival(ME, private.id, at(1, 110), &profile);
        }
        let mut reported = memory.of(OTHER)[0].clone();
        reported.ev = Ev::Told;
        memory.note(ME, reported);
        assert_eq!(destinations(&world, &memory, ME, at(1, 160), 1), [places[1]]);
        assert_eq!(destinations(&world, &memory, ME, at(1, 160), 0), [places[2]]);
        assert!(destinations(&world, &memory, ME, at(0, 160), 1).is_empty());
        assert!(destinations(&world, &Memory::new(), ME, at(1, 160), 1).is_empty());
    }

    #[test]
    fn takes_three_distinct_destinations_in_recorded_order() {
        let world = world();
        let mut places = public(&world);
        places.sort_unstable_by_key(|p| p.id.0);
        let mut memory = Memory::new();
        let profile = Profile::plain();
        for (index, minute) in [(0, 80), (1, 80), (0, 70), (2, 60), (3, 80), (0, 60)] {
            memory.note_arrival(ME, places[index].id, at(1, minute), &profile);
        }
        assert_eq!(destinations(&world, &memory, ME, at(1, 100), 1), [places[0], places[2], places[1]]);
    }

    #[test]
    fn daily_account_wording_is_past_for_both_dates() {
        let world = world();
        let place = public(&world)[0];
        for (time, spellings) in [
            (Time::Yesterday, &["yesterday"][..]),
            (Time::Today, &["today"][..]),
            (Time::Day(1), &["day 1", "day one"][..]),
        ] {
            let expected_time = time.clone();
            let plan = arrived(place, Register::Plain, time);
            let message = lingua::english::speech::said(&plan).0;
            let context = LanguageContext::everything();
            let from_plan = Engine.realize(&plan, &context);
            let from_graph = lingua::english::speech::realize_message(
                &message, Register::Plain, &context, lingua::english::Variation::default(), 0,
            ).expect("the composer can word an account from its graph");
            for text in [from_plan.text, from_graph.text] {
                assert!(text.starts_with("I went "), "{text}");
                assert!(text.contains(&place.name), "{text}");
                assert!(spellings.iter().any(|spelling| text.contains(spelling)), "{text}");
            }
            let Node::Ev { attrs, roles, .. } = &message.nodes[0] else { panic!("{}", message.spell()) };
            assert_eq!(attrs.tense, Some((Tense::Past, None)));
            assert!(roles.iter().any(|(role, _)| *role == Role::Goal));
            let time_id = roles.iter().find(|(role, _)| *role == Role::Time).unwrap().1;
            let time = &message.nodes[usize::from(time_id.0)];
            match expected_time {
                Time::Yesterday => assert!(matches!(time, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Yesterday")),
                Time::Today => assert!(matches!(time, Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Today")),
                Time::Day(n) => assert!(matches!(time, Node::Nu { n: day, coins: false } if *day == n)),
                _ => unreachable!(),
            }
        }
    }

    #[test]
    fn the_day_stays_fixed_if_the_answer_crosses_midnight() {
        assert_eq!(day_label(4, at(4, 1439)), Some(Time::Today));
        assert_eq!(day_label(4, at(5, 0)), Some(Time::Yesterday));
        assert_eq!(day_label(3, at(5, 0)), Some(Time::Day(3)));
        assert_eq!(day_label(6, at(5, 0)), None);
    }

    #[test]
    fn a_daily_request_reads_the_past_action_graph() {
        let analysis = lingua::english::moves::day_account(true);
        let (mut message, _) = lingua::english::speech::heard(&analysis.readings[0]);
        assert_eq!(request(&message).and_then(|day| day.resolve(at(2, 0))), Some(1));
        assert!(request(&message).and_then(|day| day.resolve(at(0, 0))).is_none());
        let Node::Ev { attrs, .. } = &mut message.nodes[0] else { panic!("expected an action") };
        attrs.tense = Some((Tense::Now, None));
        assert!(request(&message).is_none());
    }
}
