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
    assert_eq!(ask("Is it day now?", at(60, 12)), "It is noon.");
    assert_eq!(ask("What time is it?", at(60, 14)), "It is afternoon.");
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
fn the_day_is_named_by_its_place_in_the_week() {
    assert_eq!(ask("What is the day?", at(60, 9)), "It is Friday.");
    assert_eq!(ask("What is the day now?", at(65, 9)), "It is Wednesday.");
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
    assert_eq!(ask("What day is it?", at(60, 9)), "It is Friday.");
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
    // Without the calendar the day is told as today: "It is Friday.".
    assert_eq!(told(at(60, 9), false, &asked(Concept::Day)), "It is Friday.");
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
