//! Marks of meaning that belong to no language: the determiner, the time, the part of the day and
//! the quality of a clause. A language module words them; none of them holds a word.

use crate::concepts::Concept;

pub use crate::mcl::answer::Register;
pub use crate::mcl::Certainty;

/// A determiner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Det {
    Bare,
    A,
    The,
    This,
    That,
    My,
    Your,
    His,
    Her,
    Their,
    Some,
    /// "something", "someone": a thing or a person left open on purpose, said by the realizer only.
    /// The reader keeps `Some` for these words and the adapter tells them from a plural said.
    Open,
}

/// When.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Time {
    None,
    Now,
    Today,
    Tonight,
    Tomorrow,
    Yesterday,
    /// Two to seven days before now.
    Ago(u8),
    Day(u32),
    /// A day of the week: "on Monday" (the concept is one of `Monday`..`Sunday`).
    Weekday(Concept),
    Later,
    /// Before now, no day given: "earlier", "last week", "last year".
    Earlier,
    Until(Box<Time>),
}

/// The words for a past day up to a week back.
pub const AGO: [&str; 6] = ["two days ago", "three days ago", "four days ago", "five days ago", "six days ago", "seven days ago"];

/// The words of `Time::Ago(n)`; none outside two to seven.
pub fn ago_words(n: u32) -> Option<&'static str> {
    AGO.get(n.checked_sub(2)? as usize).copied()
}

/// The part of the day, for greetings and farewells.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Daypart {
    Morning,
    Day,
    Evening,
    Night,
}

/// A quality said of something with "is": the closed set of predicate adjectives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Quality {
    Good,
    Fine,
    Bad,
    Ready,
    Dangerous,
    Broken,
    /// "You are right", "that is true".
    Right,
    /// "Are you sure?"
    Sure,
    /// "I am well."
    Well,
    // The qualities of the legend that a thing or a person can have, said after "is" or before a noun.
    Hot,
    Cold,
    Warm,
    Cool,
    Shut,
    Full,
    Empty,
    Ill,
    Tired,
    Wet,
    Dry,
    Old,
    New,
    Young,
    Big,
    Small,
    Heavy,
    Light,
    Sharp,
    Blunt,
    Clean,
    Dirty,
    Fresh,
    Stale,
    Quiet,
    Loud,
    Busy,
    Free,
    Kind,
    Cruel,
    Honest,
    Angry,
    Sad,
    Happy,
    Afraid,
    Safe,
    Poor,
    Rich,
    Late,
    Early,
    Far,
    Near,
    Hungry,
    Long,
    Best,
    Better,
    Interesting,
    Hard,
    High,
    Red,
    Cautious,
    Grateful,
    Surprised,
    Rude,
    Lost,
    Hurt,
    Cloudy,
    Foggy,
    Rainy,
    Snowy,
    Nearest,
}
