//! Questions about the time, the day and the season, answered from what the world models (masterplan
//! 4S5; docs/lingua.md 13.6 for the answer). The world models the hour (`GameTime`), the day (counted
//! as the status line counts it: the first day of the game is day 61) and the four seasons of 28 days.
//! The weather is the day's (`sim::weather`, a function of the seed, the day and the season), said
//! with the qualities the language has: fine, warm, cold, dry, wet, cool.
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
//! Missing words, nearest used: the language has no cloudy, foggy, raining or snowing, so a clear day
//! is fine (warm in summer, cold in winter), a cloudy one dry, rain wet, snow cold and fog cool.
use kernel::{GameTime, Season};
use sim::weather::{weather_of, Weather};
use super::Said;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Arg, Certainty, Concept, Content, Det, Quality, Register, SpeechPlan, Utterance, Wh};

/// What the one asked is, and the moment.
pub struct Ask {
    pub now: GameTime,
    pub reg: Register,
}

/// What a question wants to know.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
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
}

/// The part of the day an hour falls in (as `motive.rs` and `speech.rs` have it).
fn part(now: GameTime) -> Concept {
    match now.hour() {
        5..=10 => Concept::Morning,
        11..=16 => Concept::Day,
        17..=20 => Concept::Evening,
        _ => Concept::Night,
    }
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

fn is_part(c: Concept) -> bool {
    matches!(c, Concept::Morning | Concept::Day | Concept::Evening | Concept::Night)
}

fn is_season(c: Concept) -> bool {
    matches!(c, Concept::Spring | Concept::Summer | Concept::Autumn | Concept::Winter)
}

/// What the question wants, when it is one of this file's.
fn target(act: Act, c: &Content) -> Option<Target> {
    if c.pred != Concept::Be {
        return None;
    }
    match act {
        Act::AskWh(Wh::When) if c.agent == Arg::Third(2) => Some(Target::Part),
        Act::AskWh(Wh::What) if c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Day, .. }) => Some(Target::Day),
        // 5L3b: "What season is it?"
        Act::AskWh(Wh::What) if c.thing == Arg::Asked && matches!(c.agent, Arg::Thing { concept: Concept::Season, .. }) => Some(Target::Season),
        Act::AskIf if c.agent == Arg::Third(2) => {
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
pub fn asks(act: Act, c: Option<&Content>) -> bool {
    c.is_some_and(|c| target(act, c).is_some())
}

/// A statement "It is the morning." (or "It is the winter.") of a part or a season.
fn the(concept: Concept) -> Say {
    Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::The(concept))
}

/// The plan of the answer to a question of this file's (`asks`), or none when it is not one. What is
/// not known is "I don't know."
pub fn reply(a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    reply_in(0, a, act, c)
}

/// The quality that says the weather of a day in a season.
fn weather_quality(w: Weather, season: Season) -> Quality {
    match (w, season) {
        (Weather::Clear, Season::Summer) => Quality::Warm,
        (Weather::Clear, Season::Winter) => Quality::Cold,
        (Weather::Clear, _) => Quality::Fine,
        (Weather::Cloudy, _) => Quality::Dry,
        (Weather::Rain, _) => Quality::Wet,
        (Weather::Snow, _) => Quality::Cold,
        (Weather::Fog, _) => Quality::Cool,
    }
}

/// `reply` for the world of a seed: the weather is that world's (`reply` uses seed 0, for a caller
/// that has no world to hand).
pub fn reply_in(seed: u64, a: &Ask, act: Act, c: &Content) -> Option<SpeechPlan> {
    let t = target(act, c)?;
    let now = a.now;
    let say = match t {
        Target::Part => the(part(now)),
        Target::Season => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(season_word(now.season()).to_string())),
        Target::Late => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(Quality::Late).negated(!matches!(part(now), Concept::Evening | Concept::Night)),
        Target::Day => Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::Name(format!("day {}", now.day() + 1))),
        Target::Weather => {
            let q = weather_quality(weather_of(seed, now.day(), now.season()), now.season());
            Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).quality(q)
        }
    };
    Some(say.certainty(Certainty::Sure).register(a.reg).said())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lingua::english::{Engine, LanguageContext, LanguageEngine};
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
        let analysis = Engine.analyze(line, &LanguageContext::everything());
        let a = Ask { now: at, reg: Register::Plain };
        let r = analysis.readings.first();
        match r.and_then(|r| r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c))) {
            Some(plan) => Engine.realize(&plan, &LanguageContext::everything()).text,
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
        assert_eq!(ask("When is it?", morning), "It is the morning.");
        assert_eq!(ask("When is it?", evening), "It is the evening.");
        // "Is it evening?" is answered with the part now, which is not the one asked.
        assert_eq!(ask("Is it evening?", morning), "It is the morning.");
        assert_eq!(ask("Is it the morning?", morning), "It is the morning.");
        assert_eq!(ask("Is it day now?", at(60, 12)), "It is the day.");
        assert_eq!(ask("Is it night now?", at(60, 2)), "It is the night.");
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
        let a = Ask { now: at(28, 9), reg: Register::Plain };
        let plan = reply(&a, Act::AskIf, &k).expect("a question of the time");
        assert_eq!(Engine.realize(&plan, &LanguageContext::everything()).text, "It is summer.");
        let a = Ask { now: at(0, 9), reg: Register::Plain };
        assert_eq!(Engine.realize(&reply(&a, Act::AskIf, &k).expect("a question"), &LanguageContext::everything()).text, "It is spring.");
    }

    #[test]
    fn the_weather_is_told_from_the_day() {
        // "Will it rain?" is read (`read.rs`: the rain of an `AskIf`) and answered with the day's weather.
        let mut k = Content::new(Concept::Be);
        k.agent = Arg::Third(2);
        k.thing = Arg::Thing { concept: Concept::Rain, det: Det::Bare, referent: None };
        assert!(asks(Act::AskIf, Some(&k)));
        let a = Ask { now: at(60, 9), reg: Register::Plain };
        assert_ne!(Engine.realize(&reply(&a, Act::AskIf, &k).expect("a question"), &LanguageContext::everything()).text, DONT);
    }

    #[test]
    fn the_reader_reads_the_questions_of_time_and_weather() {
        // 5L3: the lines of the gap list, now read, are answered from the clock and the calendar.
        assert_eq!(ask("What time is it?", at(60, 9)), "It is the morning.");
        assert_eq!(ask("What time is it?", at(60, 19)), "It is the evening.");
        assert_eq!(ask("What day is it?", at(60, 9)), "It is day 61.");
        assert_eq!(ask("Is it winter?", at(28, 9)), "It is summer.");
        assert_ne!(ask("Will it rain?", at(60, 9)), DONT);
        assert_ne!(ask("How is the weather?", at(60, 9)), DONT);
    }

    #[test]
    fn other_questions_are_not_taken() {
        assert_eq!(ask("Is it cold?", at(60, 9)), "(not a question of the time)");
        assert_eq!(ask("Where do you work?", at(60, 9)), "(not a question of the time)");
        assert_eq!(ask("Is it hot?", at(60, 9)), "(not a question of the time)");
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
        assert_eq!(ask("When is it?", s.now()), "It is the evening.");
        assert_eq!(ask("Is it late?", s.now()), "It is late.");
    }
}
