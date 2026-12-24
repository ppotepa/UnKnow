//! Questions about the time, the day and the season, answered from what the world models (masterplan
//! 4S5; docs/lingua.md 13.6 for the answer). The world models the hour (`GameTime`), the day (counted
//! as the status line counts it: the first day of the game is day 61) and the four seasons of 28 days.
//! The weather is the day's (`sim::weather`, a function of the seed, the day and the season), said
//! with the qualities the language has: fine (warm in summer, cold in winter) for a clear day, cloudy, rainy,
//! snowy and foggy.
//!
//! Parts of the day are the town's own (as `motive.rs` and `speech.rs` keep them): morning from 5 to
//! 10, day from 11 to 16, evening from 17 to 20, night otherwise. "Late" is evening or night.
//!
//! The language gives a reading of each of these lines (the reader of `lingua/.../read.rs`, or the
//! older parser for "Is it late?"), so each is answered: "What time is it?", "What
//! day is it?", "What season is it?", "Is it winter?", "Is it summer?" and "Is it late?". "Will it rain?"
//! and "How is the weather?" are read too (the reader's rain and weather), and answered with the
//! day's weather ("It is wet."). No time line is unread. The realizer has no season or weather word as a predicate:
//! a season is named as a name ("It is summer.").
//! The answer to a yes-or-no question is the fact stated ("It is late.", "It isn't late."), since no
//! plan says "Yes, it is evening.": "Yes" comes with no clause, and a bare part of the day plural.
use kernel::time::Weekday;
use kernel::{GameTime, Season};
use sim::weather::{weather_of, Weather};
use super::Said;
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

/// The name of a day of the week.
fn weekday_word(d: Weekday) -> &'static str {
    match d {
        Weekday::Monday => "Monday",
        Weekday::Tuesday => "Tuesday",
        Weekday::Wednesday => "Wednesday",
        Weekday::Thursday => "Thursday",
        Weekday::Friday => "Friday",
        Weekday::Saturday => "Saturday",
        Weekday::Sunday => "Sunday",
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
    matches!(c, Concept::Morning | Concept::Day | Concept::Evening | Concept::Night)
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

/// A statement "It is the morning." (or "It is the winter.") of a part or a season.
fn the(concept: Concept) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::The(concept))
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
        let start = match goal { "Morning" => 5, "Evening" => 17, "Night" => 21, _ => return None };
        let hours = match (start + 24 - a.now.hour()) % 24 { 0 => 24, n => n };
        format!("{hours} hour{}", if hours == 1 { "" } else { "s" })
    };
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
        Target::Part => the(part(now)),
        Target::Weekday => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(weekday_word(now.weekday()).to_string())),
        // Year 0 of the world is year 1.
        Target::Year => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(format!("year {}", now.year() + 1))),
        Target::Season => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(season_word(now.season()).to_string())),
        Target::Late => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(Quality::Late).negated(!matches!(part(now), Concept::Evening | Concept::Night)),
        Target::Day if a.calendar => {
            let (d, s) = (weekday_word(now.weekday()), season_word(now.season()));
            let text = format!("{d}, the {} day of {s}", ordinal(now.day_of_season_from_one()));
            // the day asked is the subject
            let subject = if ahead { Np::Name(lingua::mcl::legend::name_of(lingua::mcl::legend::concept("Tomorrow")?).to_string()) } else { Np::Third(2) };
            Say::new(Act::Assert, Concept::Be).agent(subject).thing(Np::Name(text))
        }
        Target::Day => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(format!("day {}", super::when::displayed_day(now.day())))),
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
mod tests {
    use super::*;
    use lingua::marks::Det;
    use lingua::speech_plan::LanguageContext;
    use sim::Sim;
    use world::Params;

    const DAY: u64 = GameTime::DAY;
    const HOUR: u64 = GameTime::HOUR;
    const DONT: &str = "I don't know.";

    /// Seed 1, its own clock: the start is day 60 at 06:00 (`START_DAY`), the first day of the game.
    fn sim() -> Sim {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        Sim::new(world)
    }

    /// What `me` hears answered to a line, read by the reader, at the moment `at`: the realised text.
    fn ask(line: &str, at: GameTime) -> String {
        let analysis = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
        let a = Ask { now: at, reg: Register::Plain, calendar: false };
        let r = analysis.readings.first();
        match r.and_then(|r| r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c))) {
            Some(plan) => crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text,
            None => "(not a question of the time)".to_string(),
        }
    }

    fn at(day: u64, hour: u64) -> GameTime {
        GameTime(day * DAY + hour * HOUR)
    }

    #[test]
    fn the_part_of_the_day_is_told_and_asked() {
        let morning = at(60, 9);
        let evening = at(60, 19);
        // "When is it?" is answered with the part now.
        assert_eq!(ask("When is it?", morning), "It is morning.");
        assert_eq!(ask("When is it?", evening), "It is evening.");
        // "Is it evening?" is answered with the part now, which is not the one asked.
        assert_eq!(ask("Is it evening?", morning), "It is morning.");
        assert_eq!(ask("Is it the morning?", morning), "It is morning.");
        assert_eq!(ask("Is it day now?", at(60, 12)), "It is the day.");
        assert_eq!(ask("Is it night now?", at(60, 2)), "It is night.");
    }

    #[test]
    fn late_is_evening_and_night() {
        assert_eq!(ask("Is it late?", at(60, 9)), "It isn't late.");
        assert_eq!(ask("Is it late?", at(60, 19)), "It is late.");
        assert_eq!(ask("Is it late?", at(60, 2)), "It is late.");
        assert_eq!(ask("Is it too late?", at(60, 19)), "It is late.");
    }

    #[test]
    fn the_day_is_counted_as_the_status_line_counts_it() {
        // The first day of the game (day 60 of the world) is day 61 on the screen.
        assert_eq!(ask("What is the day?", at(60, 9)), "It is day 61.");
        assert_eq!(ask("What is the day now?", at(65, 9)), "It is day 66.");
    }

    #[test]
    fn the_season_is_modelled_and_told() {
        // The content is built as the reader gives "Is it winter?" (`read.rs`: "is it winter, is it
        // evening"): the shape of "Is it morning?" with a season.
        let mut k = Content::new(Concept::Be);
        k.agent = Arg::Third(2);
        k.thing = Arg::Thing { concept: Concept::Winter, det: Det::Bare, referent: None };
        // Day 28 is the first day of summer: the world models it, so the answer is the season, not "I don't know."
        let a = Ask { now: at(28, 9), reg: Register::Plain, calendar: false };
        let plan = reply(&a, Act::AskIf, &k).expect("a question of the time");
        assert_eq!(crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text, "It is summer.");
        let a = Ask { now: at(0, 9), reg: Register::Plain, calendar: false };
        assert_eq!(crate::test_tongue::tongue().realize(&reply(&a, Act::AskIf, &k).expect("a question"), &LanguageContext::everything()).text, "It is spring.");
    }

    #[test]
    fn the_weather_is_told_from_the_day() {
        // "Will it rain?" is read (`read.rs`: the rain of an `AskIf`) and answered with the day's weather.
        let mut k = Content::new(Concept::Be);
        k.agent = Arg::Third(2);
        k.thing = Arg::Thing { concept: Concept::Rain, det: Det::Bare, referent: None };
        assert!(asks(Act::AskIf, Some(&k), false));
        let a = Ask { now: at(60, 9), reg: Register::Plain, calendar: false };
        assert_ne!(crate::test_tongue::tongue().realize(&reply(&a, Act::AskIf, &k).expect("a question"), &LanguageContext::everything()).text, DONT);
    }

    /// What `me` hears said of a line at a moment of the world of seed 1, the second sentence after the first.
    fn said_in(line: &str, at: GameTime) -> String {
        let analysis = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
        let a = Ask { now: at, reg: Register::Plain, calendar: false };
        let Some(r) = analysis.readings.first() else { return "(unread)".to_string() };
        let Some(c) = r.utt.content.as_ref() else { return "(no content)".to_string() };
        let Some(plan) = reply_in(1, &a, r.utt.act, c) else { return "(not of the time)".to_string() };
        let mut text = crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text;
        if let Some(more) = sky_more(1, &a, r.utt.act, c) {
            text = format!("{text} {}", crate::test_tongue::tongue().realize(&more, &LanguageContext::everything()).text);
        }
        text
    }

    /// Four days of seed 1 of different weather and season, found with `weather_of`.
    fn four_days() -> Vec<u64> {
        let mut found: Vec<(Weather, Season, u64)> = Vec::new();
        for d in 0..112 {
            let (w, s) = (weather_of(1, d, at(d, 9).season()), at(d, 9).season());
            if !found.iter().any(|f| f.0 == w) {
                found.push((w, s, d));
            }
        }
        assert!(found.len() >= 4, "four kinds of weather in a year");
        found.iter().take(4).map(|f| f.2).collect()
    }

    #[test]
    fn a_question_of_a_quality_gets_the_fact_of_the_day() {
        for d in four_days() {
            let now = at(d, 9);
            let held = day_qualities(weather_of(1, d, now.season()), now.season());
            for (line, q, word) in [("Is it cold?", Quality::Cold, "cold"), ("Is it cold today?", Quality::Cold, "cold"), ("Is it hot?", Quality::Hot, "hot"), ("Is it wet?", Quality::Wet, "wet"), ("Is it dry?", Quality::Dry, "dry"), ("Is it warm?", Quality::Warm, "warm")] {
                let said = said_in(line, now);
                if held.contains(&q) {
                    assert_eq!(said, format!("It is {word}."), "{line} on day {d}");
                } else {
                    // no, then the weather as it is
                    assert!(said.starts_with(&format!("It isn't {word}. It is ")), "{line} on day {d}: {said}");
                }
            }
        }
    }

    #[test]
    fn a_statement_and_its_question_read_as_one_event() {
        let read = |line: &str| {
            let a = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
            let c = a.readings.first().and_then(|r| r.utt.content.clone()).expect(line);
            (c.pred, c.agent, c.quality)
        };
        let said = read("It is cold.");
        assert_eq!(said, read("Is it cold?"));
        assert_eq!(said, read("Is it cold today?"));
        assert!(is_weather(&said.1), "{:?}", said.1);
        assert_eq!(read("It is hot.").2, read("Is it hot?").2);
    }

    #[test]
    fn a_statement_is_agreed_with_or_met_with_the_weather() {
        // Find a cold day and a day that is not cold.
        let cold = (0..112).find(|d| day_qualities(weather_of(1, *d, at(*d, 9).season()), at(*d, 9).season()).contains(&Quality::Cold)).expect("a cold day");
        let warm = (0..112).find(|d| !day_qualities(weather_of(1, *d, at(*d, 9).season()), at(*d, 9).season()).contains(&Quality::Cold)).expect("a day not cold");
        assert_eq!(said_in("It is cold today.", at(cold, 9)), "It is cold.");
        let head = weather_quality(weather_of(1, warm, at(warm, 9).season()), at(warm, 9).season());
        let said = said_in("It is cold today.", at(warm, 9));
        assert!(!said.contains("isn't"), "{said}");
        let word = crate::test_tongue::tongue().realize(&Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(head).said(), &LanguageContext::everything()).text;
        assert_eq!(said, word, "a false statement is met with the weather as it is");
    }

    #[test]
    fn three_ways_to_ask_the_weather_get_one_reply() {
        let now = at(60, 9);
        let how = said_in("How is the weather?", now);
        assert_ne!(how, DONT);
        assert_eq!(said_in("What is the weather like?", now), how);
        assert_eq!(said_in("Tell me about the weather.", now), how);
    }

    #[test]
    fn yesterday_is_known_and_tomorrow_is_not() {
        let now = at(60, 9);
        let yesterday = said_in("Was it cold yesterday?", now);
        assert!(yesterday.contains("was") || yesterday.contains("wasn't"), "{yesterday}");
        assert_eq!(said_in("Is it cold tomorrow?", now), DONT);
    }

    #[test]
    fn the_reader_reads_the_questions_of_time_and_weather() {
        // 5L3: the lines of the gap list, now read, are answered from the clock and the calendar.
        assert_eq!(ask("What time is it?", at(60, 9)), "It is morning.");
        assert_eq!(ask("What time is it?", at(60, 19)), "It is evening.");
        assert_eq!(ask("What day is it?", at(60, 9)), "It is day 61.");
        assert_eq!(ask("Is it winter?", at(28, 9)), "It is summer.");
        assert_ne!(ask("Will it rain?", at(60, 9)), DONT);
        assert_ne!(ask("How is the weather?", at(60, 9)), DONT);
    }

    #[test]
    fn other_questions_are_not_taken() {
        assert_eq!(ask("Where do you work?", at(60, 9)), "(not a question of the time)");
        // A quality that is no quality of a day is the talk's "it", not the weather's.
        assert_eq!(ask("Is it far?", at(60, 9)), "(not a question of the time)");
        assert_eq!(ask("Is it good?", at(60, 9)), "(not a question of the time)");
        // 5L3b: the season is read, and told from the calendar of the world.
        assert_eq!(ask("What season is it?", at(60, 9)), "It is autumn.");
        assert_eq!(ask("What season is it?", at(28, 9)), "It is summer.");
    }

    #[test]
    fn the_clock_of_seed_one_is_told_at_start_and_at_evening() {
        // Seed 1 at its start (06:00 of day 60), then at 19:00 of the same day. The answer depends on the
        // clock alone, so every villager who is asked gives the same line.
        let mut s = sim();
        for hours in [0u64, 13] {
            if hours > 0 {
                s.advance((hours * HOUR) as u32);
            }
            let now = s.now();
            for line in ["When is it?", "Is it late?", "What is the day?"] {
                let said = ask(line, now);
                println!("TIME seed 1 at {:02}:00 day {}: {line:?} -> {said:?}", now.hour(), now.day() + 1);
            }
        }
        assert_eq!(ask("When is it?", s.now()), "It is evening.");
        assert_eq!(ask("Is it late?", s.now()), "It is late.");
    }

    /// A question of the calendar built by hand, as the reader gives "What day of the week is it?"
    /// (`agent` the concept asked for, `thing` the asked part).
    fn asked(agent: Concept) -> Content {
        let mut k = Content::new(Concept::Be);
        k.agent = Arg::Thing { concept: agent, det: Det::Bare, referent: None };
        k.thing = Arg::Asked;
        k
    }

    /// What is told to a question built by hand, at a moment, with the calendar told or not.
    fn told(now: GameTime, calendar: bool, k: &Content) -> String {
        let a = Ask { now, reg: Register::Plain, calendar };
        let plan = reply_in(0, &a, Act::AskWh(Wh::What), k).expect("a question of the calendar");
        crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text
    }

    #[test]
    fn the_day_is_told_with_its_weekday_and_season_when_the_calendar_is_told() {
        // Day 60 of the world at 09:00 is a Friday, the 5th day of autumn (days from 0; the season is 28 days).
        assert_eq!(told(at(60, 9), true, &asked(Concept::Day)), "It is Friday, the 5th day of autumn.");
        // Without the calendar the day is told as today: "It is day 61." (the status line's count).
        assert_eq!(told(at(60, 9), false, &asked(Concept::Day)), "It is day 61.");
        assert_eq!(told(at(0, 9), true, &asked(Concept::Day)), "It is Monday, the 1st day of spring.");
        assert_eq!(told(at(27, 9), true, &asked(Concept::Day)), "It is Sunday, the 28th day of spring.");
        assert_eq!(told(at(28, 9), true, &asked(Concept::Day)), "It is Monday, the 1st day of summer.");
    }

    #[test]
    fn the_weekday_and_the_year_are_told_from_the_calendar() {
        assert_eq!(told(at(60, 9), true, &asked(Concept::Week)), "It is Friday.");
        assert_eq!(told(at(60, 9), true, &asked(Concept::Year)), "It is year 1.");
        // Day 112 is the first day of the next year: a Monday, and year 2 (year 0 is year 1).
        assert_eq!(told(at(112, 9), true, &asked(Concept::Week)), "It is Monday.");
        assert_eq!(told(at(112, 9), true, &asked(Concept::Year)), "It is year 2.");
    }

    #[test]
    fn the_calendar_questions_are_not_taken_without_the_calendar() {
        for agent in [Concept::Week, Concept::Year] {
            let k = asked(agent);
            assert!(asks(Act::AskWh(Wh::What), Some(&k), true));
            assert!(!asks(Act::AskWh(Wh::What), Some(&k), false));
            let a = Ask { now: at(60, 9), reg: Register::Plain, calendar: false };
            assert!(reply_in(0, &a, Act::AskWh(Wh::What), &k).is_none());
        }
    }

    #[test]
    fn ordinals_end_as_they_are_read() {
        let words: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 23, 28].iter().map(|&n| ordinal(n)).collect();
        assert_eq!(words.join(" "), "1st 2nd 3rd 4th 11th 12th 13th 21st 22nd 23rd 28th");
    }
}
