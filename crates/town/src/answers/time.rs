//! Questions about the time, the day and the season, answered from what the world models
//! (docs/lingua.md 13.6 for the answer). The world models the hour (`GameTime`), the day (named
//! by its place in the week and the season) and the four seasons of 28 days.
//! The weather is the day's (`sim::weather`, a function of the seed, the day and the season), said
//! with the qualities the language has: fine (warm in summer, cold in winter) for a clear day, cloudy, rainy,
//! snowy and foggy.
//!
//! The time of day is told as people tell it (`the_part`): noon at 12, morning from 5, afternoon to 17,
//! evening to 21, night otherwise. "Late" is the evening or night of the town's own parts (`when::part`).
//!
//! The language gives a reading of each of these lines (the reader of `lingua/.../read.rs`, or the
//! older parser for "Is it late?"), so each is answered: "What time is it?", "What
//! day is it?", "What season is it?", "Is it winter?", "Is it summer?" and "Is it late?". "Will it rain?"
//! and "How is the weather?" are read too (the reader's rain and weather), and answered with the
//! day's weather ("It is wet."). No time line is unread. The realizer has no season or weather word as a predicate:
//! a season is named as a name ("It is summer.").
//! The answer to a yes-or-no question is the fact stated ("It is late.", "It isn't late."), since no
//! plan says "Yes, it is evening.": "Yes" comes with no clause, and a bare part of the day plural.
use kernel::{GameTime, Season};
use sim::weather::{weather_of, Weather};
use super::Said;
use super::when::Part;
use lingua::say::{Np, Say};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality, Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::{Content, SpeechPlan};

/// What the one asked is, and the moment.
pub struct Ask {
    pub now: GameTime,
    pub reg: Register,
    /// Whether the calendar is told (the player's line is read with the intention of it): the day
    /// with its weekday and season, and the weekday and the year as questions of their own.
    pub calendar: bool,
}

/// What a question or a statement is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    /// "Is it cold?", "It is cold today.": a quality of the weather of a day (the day's table, `day_qualities`).
    Sky(Quality),
    /// "When is it?", "Is it evening?": the part of the day now.
    Part,
    /// "Is it late?"
    Late,
    /// "What is the day?": the day as the status line counts it.
    Day,
    /// "Is it winter?": the season now.
    Season,
    /// "Will it rain?", "How is the weather?": the weather of the day.
    Weather,
    /// "What day of the week is it?": the weekday now (calendar only).
    Weekday,
    /// "What year is it?": the year now (calendar only).
    Year,
}

/// The part of the day an hour falls in (as `motive.rs` and `speech.rs` have it).
pub(super) fn part(now: GameTime) -> Concept {
    super::when::part(now).concept()
}

/// The word of a season. The realizer has no season as a predicate ("It is." comes out for the
/// concept), so the season is named as a name, as a day is: "It is summer."
fn season_word(s: Season) -> &'static str {
    match s {
        Season::Spring => "spring",
        Season::Summer => "summer",
        Season::Autumn => "autumn",
        Season::Winter => "winter",
    }
}

/// A number of a day with its ending: "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st".
fn ordinal(n: u32) -> String {
    let end = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

fn is_part(c: Concept) -> bool {
    matches!(c, Concept::Morning | Concept::Noon | Concept::Afternoon | Concept::Day | Concept::Evening | Concept::Night)
}

fn is_season(c: Concept) -> bool {
    matches!(c, Concept::Spring | Concept::Summer | Concept::Autumn | Concept::Winter)
}

/// What the question wants, when it is one of this file's.
fn target(act: Act, c: &Content, calendar: bool) -> Option<Target> {
    if c.pred != Concept::Be {
        return None;
    }
    // The empty "it" of "What time is it?" and "Is it late?": left open, or "it" as the reader of older lines gives it.
    let it = matches!(c.agent, Arg::Third(2) | Arg::Unknown);
    match act {
        Act::AskWh(Wh::When) if it && c.thing == Arg::None && c.quality.is_none() => Some(Target::Part),
        // "How is the weather?"
        Act::AskWh(Wh::What) if c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Weather, .. }) => Some(Target::Weather),
        Act::AskWh(Wh::What) if c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Day, .. }) => Some(Target::Day),
        // 5L3b: "What season is it?"
        Act::AskWh(Wh::What) if c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Season, .. }) => Some(Target::Season),
        // The calendar: "What day of the week is it?", "What year is it?" (only with the calendar told).
        Act::AskWh(Wh::What) if calendar && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Week, .. }) => Some(Target::Weekday),
        Act::AskWh(Wh::What) if calendar && c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Year, .. }) => Some(Target::Year),
        // "Is it cold?", "It is cold today.": a quality of the day, said of the weather.
        Act::AskIf | Act::Assert if is_weather(&c.agent)
            || matches!(c.agent, Arg::Thing { concept: Concept::Day, .. }) && c.thing == Arg::None && c.quality.is_some_and(is_sky) =>
            c.quality.filter(|q| is_sky(*q)).map(Target::Sky),
        // "Is it morning?" with the day as what it is
        Act::AskIf if it || matches!((&c.agent, &c.thing), (Arg::Thing { concept: Concept::Day, .. }, Arg::Thing { concept, .. }) if is_part(*concept)) => {
            if c.quality == Some(Quality::Late) {
                return Some(Target::Late);
            }
            match &c.thing {
                Arg::Thing { concept, .. } if c.quality.is_none() && is_part(*concept) => Some(Target::Part),
                Arg::Thing { concept, .. } if c.quality.is_none() && is_season(*concept) => Some(Target::Season),
                Arg::Thing { concept: Concept::Rain | Concept::Weather, .. } if c.quality.is_none() => Some(Target::Weather),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the line is a question of this file's.
pub fn asks(act: Act, c: Option<&Content>, calendar: bool) -> bool {
    c.is_some_and(|c| target(act, c, calendar).is_some())
}

/// Whether the line is a statement of this file's: a quality of the day, told ("It is cold today.").
pub fn tells(act: Act, c: Option<&Content>) -> bool {
    act == Act::Assert && c.is_some_and(|c| matches!(target(act, c, false), Some(Target::Sky(_))))
}

/// "It is noon.", "It is afternoon.": the part of the day as people tell it.
pub(super) fn the_part(now: GameTime) -> Say {
    let concept = match now.hour() {
        12 => Concept::Noon,
        5..=11 => Concept::Morning,
        13..=17 => Concept::Afternoon,
        18..=21 => Concept::Evening,
        _ => Concept::Night,
    };
    Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Bare(concept))
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one. What is
/// not known is "I don't know."
#[cfg(test)]
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    reply_in(0, a, act, c)
}

/// What is true of a day, from its weather and its season: the one table that pairs them (the world holds no
/// temperature). The first quality is the one the day is told with ("How is the weather?"); the others are what a
/// question about the day ("Is it cold?", "Is it nice?") is answered from.
fn day_qualities(w: Weather, season: Season) -> &'static [Quality] {
    use Quality::*;
    match (w, season) {
        (Weather::Clear, Season::Summer) => &[Warm, Hot, Fine, Good, Dry],
        (Weather::Clear, Season::Winter) => &[Cold, Fine, Good, Dry],
        (Weather::Clear, Season::Spring) => &[Fine, Good, Warm, Dry],
        (Weather::Clear, Season::Autumn) => &[Fine, Good, Cool, Dry],
        (Weather::Cloudy, Season::Summer) => &[Cloudy, Warm, Dry],
        (Weather::Cloudy, Season::Winter) => &[Cloudy, Cold, Dry],
        (Weather::Cloudy, _) => &[Cloudy, Cool, Dry],
        (Weather::Rain, Season::Summer) => &[Rainy, Warm, Wet],
        (Weather::Rain, Season::Winter) => &[Rainy, Cold, Wet],
        (Weather::Rain, _) => &[Rainy, Cool, Wet],
        (Weather::Snow, _) => &[Snowy, Cold, Wet],
        (Weather::Fog, Season::Summer) => &[Foggy, Warm, Wet],
        (Weather::Fog, Season::Winter) => &[Foggy, Cold, Wet],
        (Weather::Fog, _) => &[Foggy, Cool, Wet],
    }
}

/// The quality that says the weather of a day in a season.
fn weather_quality(w: Weather, season: Season) -> Quality {
    day_qualities(w, season)[0]
}

/// Whether a quality is one a day has (a question about it is the weather's).
fn is_sky(q: Quality) -> bool {
    use Quality::*;
    matches!(q, Hot | Cold | Warm | Cool | Wet | Dry | Fine | Good | Cloudy | Rainy | Snowy | Foggy)
}

/// Whether the clause is about the weather itself (the theme the reader gives "It is cold today.").
fn is_weather(a: &Arg) -> bool {
    matches!(a, Arg::Thing { concept: Concept::Weather, .. })
}

/// The day a question about the weather is of: today, or yesterday (known); tomorrow's is not known to a resident.
fn day_of(now: GameTime, t: &Time) -> Option<GameTime> {
    match t {
        Time::Yesterday => now.0.checked_sub(GameTime::DAY).map(GameTime),
        Time::Tomorrow | Time::Later | Time::Day(_) | Time::Weekday(_) | Time::Until(_) => None,
        _ => Some(now),
    }
}

/// What is said of a quality of the weather: the fact stated ("It is cold.", "It isn't cold."), or "I don't know." of a
/// day that is not known. A question that finds the quality false is followed by the day's weather (`sky_more`).
fn sky(seed: u64, a: &Ask, q: Quality, t: &Time, told: bool) -> SpeechPlan {
    let Some(day) = day_of(a.now, t) else {
        return crate::answers::nonanswer::not_known(None, a.reg);
    };
    let held = day_qualities(weather_of(seed, day.day(), day.season()), day.season());
    let yes = held.contains(&q);
    // A statement that is false is met with the weather as it is.
    let (said, neg) = if told && !yes { (held[0], false) } else { (q, !yes) };
    let mut say = Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(said).negated(neg);
    if *t == Time::Yesterday {
        say = say.time(Time::Yesterday);
    }
    say.certainty(Certainty::Sure).register(a.reg).said()
}

/// The sentence after "It isn't cold.": the weather of the day as it is.
pub fn sky_more(seed: u64, a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let Some(Target::Sky(q)) = target(act, c, a.calendar) else { return None };
    let day = day_of(a.now, &c.time).filter(|_| act == Act::AskIf)?;
    let held = day_qualities(weather_of(seed, day.day(), day.season()), day.season());
    if held.contains(&q) {
        return None;
    }
    let mut say = Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(held[0]);
    if c.time == Time::Yesterday {
        say = say.time(Time::Yesterday);
    }
    Some(say.certainty(Certainty::Sure).register(a.reg).said())
}

/// "What was your worst day?": a past day of the one asked, set above or below the others.
pub(crate) fn ranks_a_day(m: &lingua::mcl::Message) -> bool {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role, Tense};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    m.act == MAct::AskWh && legend::name_of(*concept) == "Be" && !attrs.negative && matches!(attrs.tense, Some((Tense::Past, _)))
        && at(Role::Quality) == Some(&Node::En(Ent::Asked))
        && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, qualities, of: Some(o), .. }))
            if legend::name_of(*concept) == "Day" && !qualities.is_empty() && m.nodes.get(usize::from(o.0)) == Some(&Node::En(Ent::Addressee)))
}

/// "How many days until winter?", "How long until evening?": counted from the clock and the calendar.
pub(crate) fn until(a: &Ask, m: &lingua::mcl::Message) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Ent, Modality, Node, Role, Tense};
    if let Some(said) = sun(a, m) {
        return Some(said);
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let name = |r: Role| match at(r) { Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)), _ => None };
    if m.act != MAct::AskWh || legend::name_of(*concept) != "Have" || attrs.negative || attrs.modality != Modality::None
        || !matches!(attrs.tense, Some((Tense::Now, _))) || at(Role::Agent) != Some(&Node::En(Ent::Unknown))
        || at(Role::Amount) != Some(&Node::En(Ent::Asked)) || !matches!(name(Role::Theme), Some("Day" | "Duration")) {
        return None;
    }
    let goal = name(Role::Until)?;
    let season = ["Spring", "Summer", "Autumn", "Winter"].iter().position(|s| *s == goal);
    let text = if let Some(goal) = season {
        let now = match a.now.season() { Season::Spring => 0, Season::Summer => 1, Season::Autumn => 2, Season::Winter => 3 };
        let seasons = match (goal + 4 - now) % 4 { 0 => 4, n => n } as u64;
        let days = seasons * GameTime::DAYS_PER_SEASON - a.now.day() % GameTime::DAYS_PER_SEASON;
        format!("{days} day{}", if days == 1 { "" } else { "s" })
    } else {
        // the hour each part of the day begins (as `when::part` has it)
        let part = match goal { "Morning" => Part::Morning, "Evening" => Part::Evening, "Night" => Part::Night, _ => return None };
        let start = super::when::begins(part);
        let hours = match (start + 24 - a.now.hour()) % 24 { 0 => 24, n => n };
        format!("{hours} hour{}", if hours == 1 { "" } else { "s" })
    };
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(text)).certainty(Certainty::Sure).register(a.reg).said())
}

/// "What time does the sun come up?", "When does the sun go down?": the sun is up while the clock is not in the night,
/// from the hour the morning begins to the hour the night does (`when::part`).
fn sun(a: &Ask, m: &lingua::mcl::Message) -> Option<SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    if m.act != MAct::AskWh || attrs.negative || at(Role::Time) != Some(&Node::En(Ent::Asked)) {
        return None;
    }
    let sun = match at(Role::Agent) {
        Some(Node::En(Ent::Desc { concept, .. })) => legend::name_of(*concept) == "Sun",
        Some(Node::En(Ent::Entry(k))) => worldgraph::graph().by_key(*k).is_some_and(|n| worldgraph::graph().node(n).id == "sun"),
        _ => false,
    };
    // "When does it get dark?": the same hours, asked of the sky and not of the sun
    let turns = match at(Role::Quality) {
        Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Dark" => Some(Part::Night),
        Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Light" => Some(Part::Morning),
        _ => None,
    };
    let hour = super::when::begins(match legend::name_of(*concept) {
        "Come" | "Rise" if sun => Part::Morning,
        "Go" | "Set" if sun => Part::Night,
        "Become" => turns?,
        _ => return None,
    });
    let text = format!("at {hour} o'clock");
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(text)).certainty(Certainty::Sure).register(a.reg).said())
}

/// `reply` for the world of a seed: the weather is that world's (`reply` uses seed 0, for a caller
/// that has no world to hand).
pub fn reply_in(seed: u64, a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let t = target(act, c, a.calendar)?;
    // The calendar is known a day ahead: "What day is tomorrow?" (the weather is not).
    let ahead = c.time == Time::Tomorrow && matches!(t, Target::Day | Target::Weekday);
    let now = if ahead { GameTime(a.now.0 + GameTime::DAY) } else { a.now };
    let say = match t {
        Target::Sky(q) => return Some(sky(seed, a, q, &c.time, act == Act::Assert)),
        Target::Part => the_part(now),
        // Year 0 of the world is year 1.
        Target::Year => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(format!("year {}", now.year() + 1))),
        Target::Season => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(season_word(now.season()).to_string())),
        Target::Late => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(Quality::Late).negated(!matches!(part(now), Concept::Evening | Concept::Night)),
        Target::Day if a.calendar => {
            let (d, s) = (now.weekday().name(), season_word(now.season()));
            let text = format!("{d}, the {} day of {s}", ordinal(now.day_of_season_from_one()));
            // the day asked is the subject
            let subject = if ahead { Np::Name(lingua::mcl::legend::name_of(lingua::mcl::legend::concept("Tomorrow")?).to_string()) } else { Np::Third(2) };
            Say::new(Act::Assert, Concept::Be).agent(subject).thing(Np::Name(text))
        }
        Target::Weekday | Target::Day => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(now.weekday().name().to_string())),
        // The weather of the day asked: a day that has not come is not known.
        Target::Weather => {
            let Some(day) = day_of(now, &c.time) else { return Some(crate::answers::nonanswer::not_known(None, a.reg)) };
            let q = weather_quality(weather_of(seed, day.day(), day.season()), day.season());
            let say = Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(q);
            if c.time == Time::Yesterday { say.time(Time::Yesterday) } else { say }
        }
    };
    Some(say.certainty(Certainty::Sure).register(a.reg).said())
}

#[cfg(test)]
#[path = "time_tests.rs"]
mod tests;
