//! What a time word means, given the hour at which it was heard (brief section 6.3).
//!
//! Pure: no clock, no world, no memory. A word becomes a `Span` of game seconds at the hour it was
//! heard, and `label` says that span in words at a later hour, so a day named before midnight is still
//! the same day after it.
//!
//! Conventions:
//! - `Time::Day(n)` is the absolute day index of `GameTime` (day 0 is the first day of spring, year 0),
//!   the index `Time::Day` carries. English numbers the days from one and converts at its text boundary.
//! - Parts of the day: morning 05:00 to 11:00, day 11:00 to 17:00, evening 17:00 to 21:00, night
//!   21:00 to 05:00 of the next day. A night belongs to the day it starts on.
//! - "Tonight" is the night of the day heard, and before dawn the night that is still going on. "Last
//!   night" is the night of yesterday, which the reader gives as `Time::Yesterday`.
//! - "Now" is the second heard. "Until X" runs from the hour heard to the start of X.
//! - "On Monday" is the coming Monday, today counted.
//! - "Later", "earlier" and no time at all give no span.
//!
//! `day.rs`, `recall.rs`, `time.rs` and `work.rs` of this directory go through it.
#![allow(dead_code)]

use kernel::time::DAYS_PER_WEEK;
use kernel::GameTime;
use lingua::concepts::Concept;
use lingua::marks::{Daypart, Time};

/// A stretch of game time, half open: `from` is in, `to` is not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Span {
    pub from: GameTime,
    pub to: GameTime,
}

/// The three ways a word gives no span.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum NotATime {
    /// Before the first day of the world: "yesterday" heard on day 0.
    BeforeTheWorld,
    /// Past what `u64` seconds can count.
    TooFar,
    /// A word with no day or hour behind it: "later", "earlier", or none at all.
    Vague,
}

impl Span {
    /// Whether `t` is in the span.
    pub(crate) fn contains(self, t: GameTime) -> bool {
        self.from <= t && t < self.to
    }

    /// The day the whole span is in; none when the span is empty or crosses midnight.
    pub(crate) fn day(self) -> Option<u64> {
        let last = GameTime(self.to.0.checked_sub(1)?);
        (last >= self.from && last.day() == self.from.day()).then(|| self.from.day())
    }
}

/// The parts of the day, as the town keeps them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Part {
    Morning,
    Day,
    Evening,
    Night,
}

impl Part {
    /// The concept the language names this part with (`answers/time.rs` returns this).
    pub(crate) fn concept(self) -> Concept {
        match self {
            Part::Morning => Concept::Morning,
            Part::Day => Concept::Day,
            Part::Evening => Concept::Evening,
            Part::Night => Concept::Night,
        }
    }

    /// The name of this part in the English plan (`speech.rs` returns this).
    pub(crate) fn daypart(self) -> Daypart {
        match self {
            Part::Morning => Daypart::Morning,
            Part::Day => Daypart::Day,
            Part::Evening => Daypart::Evening,
            Part::Night => Daypart::Night,
        }
    }

    /// The hours of the part from the start of its day, half open. Night ends at 29, which is 05:00 of the next day.
    fn hours(self) -> (u64, u64) {
        match self {
            Part::Morning => (5, 11),
            Part::Day => (11, 17),
            Part::Evening => (17, 21),
            Part::Night => (21, 29),
        }
    }
}

/// The part of the day an hour falls in. Every hour falls in one part. The hours 00:00 to 04:59 are the
/// night of the day before, so `part_span(Part::Night, day)` does not contain them on `day` itself.
pub(crate) fn part(time: GameTime) -> Part {
    match time.hour() {
        5..=10 => Part::Morning,
        11..=16 => Part::Day,
        17..=20 => Part::Evening,
        _ => Part::Night,
    }
}

/// The hour at which a part of the day begins.
pub(super) fn begins(part: Part) -> u32 {
    part.hours().0 as u32
}

/// The game second `hour` hours after the start of `day`. Hours past 24 run into the next day.
fn at(day: u64, hour: u64) -> Result<GameTime, NotATime> {
    let start = day.checked_mul(GameTime::DAY).ok_or(NotATime::TooFar)?;
    let offset = hour.checked_mul(GameTime::HOUR).ok_or(NotATime::TooFar)?;
    start.checked_add(offset).map(GameTime).ok_or(NotATime::TooFar)
}

/// The span of `part` on `day`. A night on `day` runs from 21:00 of `day` to 05:00 of `day + 1`.
pub(crate) fn part_span(part: Part, day: u64) -> Result<Span, NotATime> {
    let (from, to) = part.hours();
    Ok(Span { from: at(day, from)?, to: at(day, to)? })
}

/// The day whose night "tonight" is at `time`: before dawn it is the night that began the evening before.
fn night_of(time: GameTime) -> Option<u64> {
    if time.hour() < 5 { time.day().checked_sub(1) } else { Some(time.day()) }
}

/// The span of the whole of `day`.
fn day_span(day: u64) -> Result<Span, NotATime> {
    let next = day.checked_add(1).ok_or(NotATime::TooFar)?;
    Ok(Span { from: at(day, 0)?, to: at(next, 0)? })
}

/// The days of the week from the one day 0 of the calendar was.
const DAYS: [Concept; 7] = [
    Concept::Monday, Concept::Tuesday, Concept::Wednesday, Concept::Thursday, Concept::Friday, Concept::Saturday, Concept::Sunday,
];

/// The place of a day of the week in it, Monday 0; none for any other concept.
pub(crate) fn weekday_index(c: Concept) -> Option<u64> {
    DAYS.iter().position(|d| *d == c).map(|i| i as u64)
}

/// The span a time word gives when it was heard at `heard`.
pub(crate) fn span(time: &Time, heard: GameTime) -> Result<Span, NotATime> {
    let today = heard.day();
    match time {
        Time::None => Err(NotATime::Vague),
        Time::Now => {
            let to = heard.0.checked_add(1).ok_or(NotATime::TooFar)?;
            Ok(Span { from: heard, to: GameTime(to) })
        }
        Time::Today => day_span(today),
        Time::Tonight => part_span(Part::Night, night_of(heard).ok_or(NotATime::BeforeTheWorld)?),
        Time::Tomorrow => day_span(today.checked_add(1).ok_or(NotATime::TooFar)?),
        Time::Yesterday => day_span(today.checked_sub(1).ok_or(NotATime::BeforeTheWorld)?),
        Time::Ago(n) => day_span(today.checked_sub(u64::from(*n)).ok_or(NotATime::BeforeTheWorld)?),
        Time::Day(n) => day_span(u64::from(*n)),
        // "On Monday": the coming one, today counted.
        Time::Weekday(c) => {
            let ahead = (weekday_index(*c).ok_or(NotATime::Vague)? + DAYS_PER_WEEK - today % DAYS_PER_WEEK) % DAYS_PER_WEEK;
            day_span(today.checked_add(ahead).ok_or(NotATime::TooFar)?)
        }
        Time::Later | Time::Earlier => Err(NotATime::Vague),
        // "until X" from the hour heard to the start of X. When X has begun already there is no such stretch.
        Time::Until(inner) => {
            let to = span(inner, heard)?.from;
            if to > heard {
                Ok(Span { from: heard, to })
            } else {
                Err(NotATime::Vague)
            }
        }
    }
}

/// The day word for `day` as seen on the day `now`: today, yesterday, "three days ago", "earlier" for an older one; tomorrow,
/// the day of the week for the six after it, and past those its number.
fn relative(day: u64, now: u64) -> Time {
    if day == now {
        Time::Today
    } else if day.checked_add(1) == Some(now) {
        Time::Yesterday
    } else if now.checked_add(1) == Some(day) {
        Time::Tomorrow
    } else if day < now {
        match now - day {
            n @ 2..=7 => Time::Ago(n as u8),
            _ => Time::Earlier,
        }
    } else if day - now < DAYS_PER_WEEK {
        Time::Weekday(DAYS[(day % DAYS_PER_WEEK) as usize])
    } else {
        u32::try_from(day).map_or(Time::Later, Time::Day)
    }
}

/// The word that says `span` at the later hour `now`. A day named before midnight is still that day
/// after it: heard as "today" before midnight and answered after it, it is "yesterday".
pub(crate) fn label(span: Span, now: GameTime) -> Time {
    let (from, to) = (span.from, span.to);
    // One second: "now" while it is the second, otherwise "earlier" or "later".
    if to.0.checked_sub(from.0) == Some(1) {
        return if span.contains(now) {
            Time::Now
        } else if to <= now {
            Time::Earlier
        } else {
            Time::Later
        };
    }
    // A whole day, from its first second to the first second of the next day.
    if from.second_of_day() == 0 && to.second_of_day() == 0 && from.day().checked_add(1) == Some(to.day()) {
        return relative(from.day(), now.day());
    }
    // A night: "tonight" on its own day, "yesterday" the morning after ("last night").
    if from.second_of_day() == 21 * GameTime::HOUR && to.second_of_day() == 5 * GameTime::HOUR
        && from.day().checked_add(1) == Some(to.day())
    {
        return if night_of(now) == Some(from.day()) { Time::Tonight } else { relative(from.day(), now.day()) };
    }
    // A stretch that began at the hour heard and stops at the start of a day still to come: "until tomorrow".
    if to.second_of_day() == 0 && to.day() > now.day() && from <= now {
        return Time::Until(Box::new(relative(to.day(), now.day())));
    }
    relative(from.day(), now.day())
}

/// The day a time word names when heard at `heard`, when it names exactly one: "today", "yesterday", "day n".
/// "Yesterday" heard on day 0 names none (there was no day before): the honest answer is "no".
pub(crate) fn day_of(time: &Time, heard: GameTime) -> Option<u64> {
    span(time, heard).ok().and_then(Span::day)
}

/// The inclusive range of days a time word covers when heard at `heard`, as a memory cue takes it. A word with no
/// days behind it, or one before the world began, gives the empty range `(1, 0)`.
pub(crate) fn day_range(time: &Time, heard: GameTime) -> (u32, u32) {
    const NONE: (u32, u32) = (1, 0);
    let Ok(s) = span(time, heard) else { return NONE };
    let Some(last) = s.to.0.checked_sub(1).map(GameTime) else { return NONE };
    match (u32::try_from(s.from.day()), u32::try_from(last.day())) {
        (Ok(from), Ok(to)) if from <= to => (from, to),
        _ => NONE,
    }
}

/// The word that says a whole `day` at the hour `now`: today, yesterday, tomorrow or its number.
pub(crate) fn day_word(day: u64, now: GameTime) -> Option<Time> {
    Some(label(day_span(day).ok()?, now))
}

/// Which event days can answer a past question. The absence of a time role is distinct
/// from a time that the retained evidence cannot resolve.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum RequestedDay {
    Unrestricted,
    AskedWhen,
    Exact(Span),
    Unsupported,
}

impl RequestedDay {
    /// Resolve only the time on this clause, at receipt. Keep the existing rules for states
    /// and for other tenses. The reader already converted English day numbers to indices.
    pub(crate) fn of(question: &lingua::mcl::Message, heard: GameTime) -> Self {
        use lingua::mcl::{legend, Ent, Node, Role, Tense};
        let Some(Node::Ev { roles, attrs, .. }) = question.nodes.first() else { return Self::Unrestricted };
        if !matches!(attrs.tense, Some((Tense::Past, _))) {
            return Self::Unrestricted;
        }
        // An event day cannot establish an hour. The reader can put "at noon" in Place.
        if roles.iter().any(|(role, id)| *role == Role::Until || *role == Role::Place
            && matches!(question.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, .. }))
                if matches!(legend::name_of(*concept), "Noon" | "Morning" | "Evening" | "Night"))) {
            return Self::Unsupported;
        }
        let mut times = roles.iter().filter(|(r, _)| *r == Role::Time);
        let Some((_, id)) = times.next() else { return Self::Unrestricted };
        if times.next().is_some() {
            return Self::Unsupported;
        }
        let time = match question.nodes.get(usize::from(id.0)) {
            Some(Node::En(Ent::Asked)) => return Self::AskedWhen,
            Some(Node::Nu { n, coins: false }) => Time::Day(*n),
            Some(Node::En(Ent::Desc { concept, count, qualities, of: None, .. })) if qualities.is_empty() => {
                match (legend::name_of(*concept), *count) {
                    ("Today", None) => Time::Today,
                    ("Yesterday", None) => Time::Yesterday,
                    ("Earlier", Some(n @ 2..=7)) => Time::Ago(n as u8),
                    _ => return Self::Unsupported,
                }
            }
            _ => return Self::Unsupported,
        };
        match span(&time, heard) {
            Ok(s) if s.day().is_some_and(|day| day <= heard.day() && u32::try_from(day).is_ok()) => Self::Exact(s),
            _ => Self::Unsupported,
        }
    }

    pub(crate) fn rejection(self, event_day: Option<u32>) -> Option<&'static str> {
        match (self, event_day) {
            (Self::Unrestricted, _) => None,
            (Self::Unsupported, _) => Some("unsupported-time"),
            (_, None) => Some("undated-event"),
            (Self::Exact(s), Some(d)) if s.day() != Some(u64::from(d)) => Some("outside-day"),
            _ => None,
        }
    }

    pub(crate) fn status(self) -> &'static str {
        match self {
            Self::Unrestricted => "absent",
            Self::AskedWhen => "asked",
            Self::Exact(_) => "checked",
            Self::Unsupported => "unsupported",
        }
    }
}

#[cfg(test)]
mod weekday_tests {
    use super::*;

    #[test]
    fn a_day_of_the_week_is_the_coming_one() {
        // Day 60 is a Friday.
        let heard = GameTime(60 * GameTime::DAY + 9 * GameTime::HOUR);
        assert_eq!(day_of(&Time::Weekday(Concept::Friday), heard), Some(60));
        assert_eq!(day_of(&Time::Weekday(Concept::Monday), heard), Some(63));
        assert_eq!(day_of(&Time::Weekday(Concept::Thursday), heard), Some(66));
        assert!(span(&Time::Weekday(Concept::Bread), heard).is_err());
    }
}
