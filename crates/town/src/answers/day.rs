//! A short account of destinations the resident remembers reaching.

use std::collections::BTreeSet;

use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::SpeechPlan;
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
    // "What happened yesterday?": what the one asked did that day is what it knows of it
    if message.act == mcl::Act::AskWh && legend::name_of(*concept) == "Happen" && !attrs.negative && matches!(attrs.tense, Some((Tense::Past, _)))
        // of nobody and no place in particular
        && roles.iter().all(|(role, id)| *role == Role::Time || matches!(role, Role::Theme | Role::Topic) && matches!(message.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Asked))))
        && roles.iter().any(|(role, id)| *role == Role::Time && matches!(message.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Yesterday"))
    {
        return Some(Day::Yesterday);
    }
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
            // the morning and the evening asked in the past are parts of today
            "Morning" | "Evening" => Some(Day::Today),
            "Yesterday" => Some(Day::Yesterday),
            _ => None,
        },
        _ => None,
    }
}

/// One thing told of a day, and the memory it rests on, so that a later "Why?" or "Who was it?" can find it.
#[derive(Clone, Debug)]
pub(crate) struct Told {
    pub plan: SpeechPlan,
    /// The fingerprint of the `Mem` this rests on (`Mem::fp`), in the memory of the one asked.
    pub source: u64,
}

/// The most things an account tells.
const MAX_ACCOUNT: usize = 5;

/// The events of the verbs an account may tell, from what the resident itself did or had done to it
/// (`Ev::Did`, `Ev::Got`): arrivals (`Memory::note_arrival`), sales and loans (`memory::trade`, `memory::loan`),
/// talks (`memory::talk`), a quarrel done to it (`Memory::note_deed`), and what it made or cut (`Memory::note_work`;
/// its meals are kept too, and told only when asked for). Giving is recorded by no function of the memory yet, so it
/// cannot be told; nothing is filled in from the routine.
pub(super) const SAYABLE: [&str; 7] = ["Sell", "Lend", "Give", "Talk", "Quarrel", "Make", "Cut"];

/// What the resident remembers doing or having done to it on `day`: at most five things in the order of time, the
/// places it reached (at most three), then the other events it can say with a name it knows. Two of one kind side by
/// side (the same verb of the same people and places) are said once.
///
/// What it may not do: it adds no cause (a cause stays only when the record holds one), no witness, and no event of
/// another (`Saw`, `Heard` and `Told` are never read; the resident must be the agent of what it did and not the agent
/// of what it got). Rules of `answers/*` followed: own blows, deaths, quarrels and insults are not told by the doer
/// (`answers/news.rs`, "the listener does not tell one of their own doing"), so `Quarrel` is told only when done to
/// the resident and never when it involves the asker; debts, lies and broken promises have no verb in `SAYABLE`.
pub(crate) fn account_with_sources(a: &Ask<'_>, memory: &Memory, day: u64) -> Vec<Told> {
    let Some(time) = day_label(day, a.now) else { return Vec::new() };
    let world = a.g.sim.world();
    // (minute, source, key for "side by side", the plan)
    let mut rows: Vec<(u16, u64, (String, Vec<u32>), SpeechPlan)> = Vec::new();
    for (minute, place, fp) in arrival_records(world, memory, a.me, a.now, day) {
        rows.push((minute, fp, ("Arrive".to_string(), vec![place.id.0]), arrived(place, a.reg, time.clone())));
    }
    let latest = (a.now.second_of_day() / 60) as u16;
    for m in memory.of(a.me) {
        if u64::from(m.day) != day || (day >= a.now.day() && m.first > latest) {
            continue;
        }
        if let Some((key, plan)) = event_row(a, m, &time) {
            rows.push((m.first, m.fp, key, plan));
        }
    }
    // Equal minutes carry no order; the fingerprint only fixes the presentation.
    rows.sort_by(|x, y| (x.0, x.1).cmp(&(y.0, y.1)));
    let mut out: Vec<Told> = Vec::new();
    let mut last_key: Option<(String, Vec<u32>)> = None;
    for (_, source, key, plan) in rows {
        if last_key.as_ref() == Some(&key) {
            continue;
        }
        last_key = Some(key);
        out.push(Told { plan, source });
        if out.len() == MAX_ACCOUNT {
            break;
        }
    }
    out
}

/// Why a record is kept back from an account (the rules of `account_with_sources`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Withheld {
    /// Not an act of the resident's own telling: another's (`Saw`, `Heard`, `Told`), a verb the account does not say,
    /// or a quarrel it did itself or has with the asker.
    Rule,
    /// It happened in a home or on a farm.
    Private,
    /// A person in it is not one the resident can name.
    Unnamed,
}

/// Whether the account would keep this record back, and why. The same rules `account_with_sources` applies.
pub(crate) fn withheld(a: &Ask<'_>, m: &Mem) -> Option<Withheld> {
    if !matches!(m.ev, Ev::Did | Ev::Got) || !matches!(m.kind, Kind::Trade | Kind::Talk | Kind::Deed) {
        return Some(Withheld::Rule);
    }
    let Some(Node::Ev { concept, roles, .. }) = m.msg.nodes.first() else { return Some(Withheld::Rule) };
    let verb = legend::name_of(*concept);
    let arrival = lingua::mcl::legend::concept("Arrive") == Some(*concept);
    if !arrival && !SAYABLE.contains(&verb) {
        return Some(Withheld::Rule);
    }
    let agent = roles.iter().find(|(role, _)| *role == Role::Agent).and_then(|(_, id)| m.msg.nodes.get(usize::from(id.0)));
    let me_agent = agent == Some(&Node::En(Ent::Person(a.me.0)));
    let mine = m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == a.me.0));
    if !mine || (m.ev == Ev::Did) != me_agent {
        return Some(Withheld::Rule);
    }
    let with_asker = m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == a.asker.0));
    if verb == "Quarrel" && (m.ev == Ev::Did || with_asker) {
        return Some(Withheld::Rule);
    }
    let world = a.g.sim.world();
    for node in &m.msg.nodes {
        match node {
            Node::En(Ent::Place(l)) => match world.places.get(*l as usize) {
                Some(p) if p.id.0 == *l && !matches!(p.kind, PlaceKind::Home | PlaceKind::Farm) => {}
                _ => return Some(Withheld::Private),
            },
            Node::En(Ent::Person(p)) if *p != a.me.0 && *p != a.asker.0 && nameable(a, *p).is_none() => return Some(Withheld::Unnamed),
            _ => {}
        }
    }
    None
}

/// One record said again whole, the way the account says it at the hour of the answer: an arrival or an event of the
/// allowed verbs; none when the account would not say it.
pub(crate) fn restate(a: &Ask<'_>, m: &Mem, time: &Time) -> Option<SpeechPlan> {
    if withheld(a, m).is_some() {
        return None;
    }
    if let Some(arrive) = legend::concept("Arrive") {
        if let Some(id) = recorded_goal(m, a.me, arrive) {
            return arrived(a.g.sim.world().places.get(id as usize)?, a.reg, time.clone()).into();
        }
    }
    event_row(a, m, time).map(|(_, plan)| plan)
}

/// The name of a person the resident can say: one it has met (some familiarity), in the world.
pub(super) fn nameable(a: &Ask<'_>, person: u32) -> Option<String> {
    let known = a.g.soc.minds.relation(a.me, PersonId(person)).familiarity > 0;
    known.then(|| a.g.sim.world().people.get(person as usize).map(|p| p.name.clone())).flatten()
}

/// One event of the memory, said in the first person at the hour of the answer, or none when it cannot be said whole:
/// the verb is not one of `SAYABLE`, it is another's, a person in it cannot be named, a place in it is a home or a
/// farm, or the message does not survive the plan (no part of it is lost).
fn event_row(a: &Ask<'_>, m: &Mem, time: &Time) -> Option<((String, Vec<u32>), SpeechPlan)> {
    if !matches!(m.ev, Ev::Did | Ev::Got) || !matches!(m.kind, Kind::Trade | Kind::Talk | Kind::Deed) {
        return None;
    }
    let Node::Ev { concept, roles, .. } = m.msg.nodes.first()? else { return None };
    let verb = legend::name_of(*concept);
    if !SAYABLE.contains(&verb) {
        return None;
    }
    let agent = roles.iter().find(|(role, _)| *role == Role::Agent).and_then(|(_, id)| m.msg.nodes.get(usize::from(id.0)));
    let me_agent = agent == Some(&Node::En(Ent::Person(a.me.0)));
    let mine = m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == a.me.0));
    if !mine || (m.ev == Ev::Did) != me_agent {
        return None;
    }
    let with_asker = m.msg.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(p)) if *p == a.asker.0));
    if verb == "Quarrel" && (m.ev == Ev::Did || with_asker) {
        return None;
    }
    let world = a.g.sim.world();
    let mut msg = m.msg.clone();
    let mut ids: Vec<u32> = Vec::new();
    let mut what = verb.to_string();
    // Work is told by the thing made, without the count: bread and flour made the same day are two things told.
    if matches!(verb, "Make" | "Cut") {
        for node in &mut msg.nodes {
            if let Node::En(Ent::Desc { concept, count, .. }) = node {
                what = format!("{verb} {}", legend::name_of(*concept));
                *count = None;
            }
        }
    }
    for node in &mut msg.nodes {
        let Node::En(ent) = node else { continue };
        let named = match *ent {
            Ent::Person(p) if p == a.me.0 => {
                *ent = Ent::Speaker;
                continue;
            }
            Ent::Person(p) if p == a.asker.0 => {
                ids.push(p);
                *ent = Ent::Addressee;
                continue;
            }
            Ent::Person(p) => {
                ids.push(p);
                nameable(a, p)?
            }
            Ent::Place(l) => {
                let place = world.places.get(l as usize)?;
                if place.id.0 != l || matches!(place.kind, PlaceKind::Home | PlaceKind::Farm) {
                    return None;
                }
                ids.push(l | 0x8000_0000);
                place.name.clone()
            }
            _ => continue,
        };
        let at = msg.names.iter().position(|n| *n == named).unwrap_or_else(|| {
            msg.names.push(named);
            msg.names.len() - 1
        });
        if msg.names.len() > mcl::MAX_NAMES {
            return None;
        }
        *ent = Ent::Name(u8::try_from(at).ok()?);
    }
    msg.act = mcl::Act::Assert;
    msg.certainty = mcl::Certainty::Sure;
    msg.speaker = Ent::Speaker;
    msg.addressee = Ent::Addressee;
    msg.source = if m.ev == Ev::Did { Source::Did } else { Source::None };
    set_time(&mut msg, time)?;
    let msg = msg.canonical();
    msg.validate().ok()?;
    let plan = crate::speech::default_tongue().plan_of(&msg, a.reg)?;
    if !crate::speech::default_tongue().said(&plan).1.0.is_empty() {
        return None;
    }
    ids.sort_unstable();
    Some(((what, ids), plan))
}

/// The day of the account in the message, as the words of the answer name it, and the past tense.
pub(crate) fn set_time(msg: &mut mcl::Message, time: &Time) -> Option<()> {
    let day = |name: &str| {
        let concept = legend::concept(name)?;
        Some(Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false }))
    };
    let node = match time {
        Time::Today => day("Today")?,
        Time::Yesterday => day("Yesterday")?,
        // "three days ago" as the language's adapter builds it
        Time::Ago(n) => Node::En(Ent::Desc { concept: legend::concept("Earlier")?, count: Some(u16::from(*n)), qualities: Vec::new(), of: None, given: true }),
        Time::Earlier => day("Earlier")?,
        Time::Day(n) => Node::Nu { n: *n, coins: false },
        _ => return None,
    };
    let existing = match msg.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(role, _)| *role == Role::Time).map(|(_, id)| usize::from(id.0)),
        _ => return None,
    };
    match existing {
        Some(at) => *msg.nodes.get_mut(at)? = node,
        None => {
            let id = mcl::NodeId(u8::try_from(msg.nodes.len()).ok()?);
            msg.nodes.push(node);
            if let Some(Node::Ev { roles, .. }) = msg.nodes.first_mut() {
                roles.push((Role::Time, id));
            }
        }
    }
    if let Some(Node::Ev { attrs, .. }) = msg.nodes.first_mut() {
        attrs.tense = Some((Tense::Past, None));
    }
    Some(())
}

/// The word for `day` at the hour of the answer (`when::day_word`): a day named before midnight is "yesterday" after
/// it. A day still to come is no account.
fn day_label(day: u64, now: GameTime) -> Option<Time> {
    if day > now.day() {
        return None;
    }
    super::when::day_word(day, now)
}

#[cfg(test)]
fn destinations<'a>(
    world: &'a World,
    memory: &Memory,
    who: PersonId,
    now: GameTime,
    day: u64,
) -> Vec<&'a Place> {
    arrival_records(world, memory, who, now, day).into_iter().map(|(_, place, _)| place).collect()
}

/// The places reached on `day`, each with its first minute and the fingerprint of the record it rests on.
fn arrival_records<'a>(
    world: &'a World,
    memory: &Memory,
    who: PersonId,
    now: GameTime,
    day: u64,
) -> Vec<(u16, &'a Place, u64)> {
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
            Some((m.first, place, m.fp))
        })
        .collect();
    // Equal minutes carry no relative order. The place ID fixes presentation only.
    places.sort_unstable_by_key(|(minute, place, _)| (*minute, place.id.0));
    let mut seen = BTreeSet::new();
    places.into_iter()
        .filter(|(_, place, _)| seen.insert(place.id.0))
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
    use lingua::mcl::Message;
    use super::*;
    use crate::memory::Profile;
    use lingua::speech_plan::LanguageContext;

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
            (Time::Day(1), &["day 2", "day two"][..]),
        ] {
            let expected_time = time.clone();
            let plan = arrived(place, Register::Plain, time);
            let message = crate::test_tongue::tongue().said(&plan).0;
            let context = LanguageContext::everything();
            let from_plan = crate::test_tongue::tongue().realize(&plan, &context);
            let from_graph = crate::test_tongue::tongue().realize_message(
                &message, Register::Plain, &context, lingua::voice::Variation::default(), 0,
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
        assert_eq!(day_label(3, at(5, 0)), Some(Time::Ago(2)));
        assert_eq!(day_label(6, at(5, 0)), None);
    }

    #[test]
    fn a_daily_request_reads_the_past_action_graph() {
        let analysis = crate::test_tongue::tongue().day_account(true);
        let (mut message, _) = crate::test_tongue::tongue().heard(&analysis.readings[0]);
        assert_eq!(request(&message).and_then(|day| day.resolve(at(2, 0))), Some(1));
        assert!(request(&message).and_then(|day| day.resolve(at(0, 0))).is_none());
        let Node::Ev { attrs, .. } = &mut message.nodes[0] else { panic!("expected an action") };
        attrs.tense = Some((Tense::Now, None));
        assert!(request(&message).is_none());
    }

    #[test]
    fn what_happened_at_a_place_is_not_the_day_of_the_one_asked() {
        let line = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen theme:n1 time:n2 place:n3 t:past | n1 En asked | n2 En D Yesterday | n3 En D Mill given";
        assert!(request(&Message::parse(line).expect("a message")).is_none());
    }
}
