//! The files of the world as they are written by hand, read and checked (world/FORMAT.md).
//!
//! Only `std` and the two modules of the crate that the build script reads too (`forms`, `recipe`): the build script reads
//! this file and its parts, so a mistake in a data file stops the build and names its file and line.

//! The parts are one module each, by `#[path]` so that the build script finds them where the library does: this file
//! holds the format (what a file may say, and which files there are); `read` reads the lines, `lookup` finds things in
//! what was read, `check` and its `entries`, `game` and `words` compare the parts with each other, and `notes` says
//! what is worth a look.

#[path = "source/check.rs"]
mod check;
#[path = "source/entries.rs"]
mod entries;
#[path = "source/game.rs"]
mod game;
#[path = "source/lookup.rs"]
mod lookup;
#[path = "source/notes.rs"]
mod notes;
#[path = "source/read.rs"]
mod read;
#[path = "source/words.rs"]
mod words;

use std::collections::BTreeMap;
use std::fmt;

#[allow(unused_imports)]
use lookup::{names_in, unknown, unknown_or};
#[allow(unused_imports)]
pub use lookup::nearest;
pub(crate) use lookup::not_known;

/// Where something is written: the index of the file in [`Source::files`], and the line from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct At {
    pub file: u16,
    pub line: u32,
}

/// One mistake in a data file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub file: String,
    pub line: u32,
    pub text: String,
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimKind {
    /// One value at a time, ordered from the least to the most.
    Scale,
    /// One value at a time, in no order.
    Choice,
    /// Any number of values, any word.
    Feature,
    /// A mark with no value.
    Flag,
}

/// What `has:` may say: a dimension and, for a scale or a choice, its values.
#[derive(Clone, Debug)]
pub struct Dim {
    pub name: String,
    pub kind: DimKind,
    pub values: Vec<String>,
    pub at: At,
}

/// A link from one concept to another, with the kinds it may start from and point to.
#[derive(Clone, Debug)]
pub struct Relation {
    pub name: String,
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// The dimension a link also describes the concept in: `lives_in: cave` gives `lives:cave`.
    pub dim: String,
    /// It holds both ways: written in one entry, said of both.
    pub mutual: bool,
    pub at: At,
}

/// A whole number the game counts with (`coins: 12`), or a yes or no (`opens: yes`), and the kinds
/// that may have it. A concept has its kind's number unless its entry gives another.
#[derive(Clone, Debug)]
pub struct Number {
    pub name: String,
    pub yesno: bool,
    pub of: Vec<String>,
    pub at: At,
}

/// What people say of a number: a thing of 30 to 99 coins is dear. The dimension is made from the
/// number, so no entry writes it.
#[derive(Clone, Debug)]
pub struct Band {
    pub dim: String,
    pub number: String,
    pub steps: Vec<Step>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Step {
    pub value: String,
    pub from: u32,
    pub to: u32,
    pub weight: u8,
}

/// What the game's code calls something the files describe: one line of a game file.
#[derive(Clone, Debug)]
pub struct GameName {
    /// The list the code keeps the name in: legend, thing, item ...
    pub list: String,
    pub name: String,
    /// A concept, or a feature for a quality (`size:big`). `None`: the code keeps it to itself.
    pub target: Option<String>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Link {
    pub rel: String,
    pub to: String,
    pub weight: u8,
    pub at: At,
}

/// One entry of a concepts file.
#[derive(Clone, Debug)]
pub struct Concept {
    pub id: String,
    pub pack: String,
    pub parent: Option<(String, At)>,
    pub reality: Option<(String, At)>,
    /// Names it had before, so that what was saved under them is still found.
    pub was: Vec<(String, At)>,
    pub has: Vec<(String, u8, At)>,
    pub links: Vec<Link>,
    pub numbers: Vec<(String, u32, At)>,
    pub frame: Option<(String, At)>,
    pub roles: Vec<(String, String, At)>,
    pub at: At,
}

#[derive(Clone, Debug)]
pub struct Role {
    pub name: String,
    /// The kinds a filler may belong to, the likeliest first: `material|food`.
    pub ty: Vec<String>,
    /// Features one of which a candidate must have; `prefix:*` takes any value.
    pub need: Vec<String>,
}

// A closed vocabulary keeps spelling and arity checks at the pack boundary.
macro_rules! predicates {
    ($name:ident { $($word:literal => $variant:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            fn parse(word: &str) -> Option<Self> {
                match word {
                    $($word => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

predicates! { Prerequisite {
    "broken" => Broken,
    "in_season" => InSeason,
    "alive" => Alive,
    "unwounded" => Unwounded,
    "accessible" => Accessible,
    "sick_or_wounded" => SickOrWounded,
    "dead" => Dead,
    "single" => Single,
    "unguarded" => Unguarded,
} }

predicates! { Change {
    "created" => Created,
    "consumed" => Consumed,
    "built" => Built,
    "repaired" => Repaired,
    "grown_or_gathered" => GrownOrGathered,
    "fed_and_kept" => FedAndKept,
    "gathered" => Gathered,
    "dead" => Dead,
    "meat_and_trophy" => MeatAndTrophy,
    "caught" => Caught,
    "cut" => Cut,
    "mined" => Mined,
    "safe" => Safe,
    "healthy" => Healthy,
    "calm" => Calm,
    "sated" => Sated,
    "rested" => Rested,
    "grave_dug" => GraveDug,
    "suspected" => Suspected,
    "happy" => Happy,
    "readable" => Readable,
    "remembers_wrong" => RemembersWrong,
    "welcomes_guests" => WelcomesGuests,
    "grateful" => Grateful,
} }

predicates! { RoleRelation {
    "at" => At,
    "owes" => Owes,
    "wounded_either" => WoundedEither,
    "knows" => Knows,
    "may_believe" => MayBelieve,
    "married_to" => MarriedTo,
} }

/// Role indices refer to declarations within the same frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    Owns { actor: usize, object: usize },
    Consents { actor: usize },
    State { role: usize, test: Prerequisite },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transfer { pub object: usize, pub from: usize, pub to: usize }

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Transfer(Transfer),
    State { role: usize, change: Change },
    Relation { subject: usize, object: usize, relation: RoleRelation },
    /// The relation no longer holds between the two roles: `predicts clears owes debtor coin`.
    Clears { subject: usize, object: usize, relation: RoleRelation },
}

#[derive(Clone, Debug, Default)]
pub struct Contract {
    pub views: Vec<(String, usize, At)>,
    pub requires: Vec<Condition>,
    pub effects: Vec<Outcome>,
}

impl Contract {
    pub fn transfers(&self) -> impl Iterator<Item = &Transfer> {
        self.effects.iter().filter_map(|effect| match effect {
            Outcome::Transfer(t) => Some(t),
            _ => None,
        })
    }

    /// Hypothetical only. Ok borrows predictions, Err(Some) identifies a failed
    /// premise, and Err(None) means at least one premise could not be checked.
    pub fn evaluate(&self, mut known: impl FnMut(&Condition) -> Option<bool>) -> Result<&[Outcome], Option<&Condition>> {
        let mut complete = true;
        for premise in &self.requires {
            match known(premise) {
                Some(false) => return Err(Some(premise)),
                Some(true) => {}
                None => complete = false,
            }
        }
        if complete { Ok(&self.effects) } else { Err(None) }
    }
}

#[derive(Clone, Debug)]
pub struct Frame {
    pub name: String,
    pub verb: String,
    pub past: String,
    pub roles: Vec<Role>,
    pub contract: Contract,
    condition_lines: Vec<At>,
    effect_lines: Vec<At>,
    pub at: At,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pos {
    Noun,
    Verb,
    Adj,
    Adv,
    Phrase,
}

impl Pos {
    pub fn parse(s: &str) -> Option<Pos> {
        Some(match s {
            "n" => Pos::Noun,
            "v" => Pos::Verb,
            "adj" => Pos::Adj,
            "adv" => Pos::Adv,
            "phr" => Pos::Phrase,
            _ => return None,
        })
    }

    pub fn code(self) -> &'static str {
        match self {
            Pos::Noun => "n",
            Pos::Verb => "v",
            Pos::Adj => "adj",
            Pos::Adv => "adv",
            Pos::Phrase => "phr",
        }
    }
}

/// One line of a words file: a word of one language, its part of speech and the concept it names.
#[derive(Clone, Debug)]
pub struct Word {
    pub lang: String,
    pub pos: Pos,
    pub lemma: String,
    /// The forms that no rule gives: a noun's plural; a verb's past, or its past and past participle.
    pub forms: Vec<String>,
    pub marks: Vec<String>,
    pub concept: String,
    pub at: At,
}

/// One line of a meanings file: what a concept means, in a few plain words.
#[derive(Clone, Debug)]
pub struct Meaning {
    pub lang: String,
    pub concept: String,
    pub text: String,
    pub at: At,
}

/// Everything the files say, in the order they say it.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub files: Vec<String>,
    pub dims: Vec<Dim>,
    pub relations: Vec<Relation>,
    /// The roles that name the one who does an activity, in the order they are tried.
    pub doer: Vec<String>,
    pub gives: Vec<Gives>,
    pub numbers: Vec<Number>,
    pub bands: Vec<Band>,
    /// The lists of names the game's code keeps.
    pub lists: Vec<String>,
    pub concepts: Vec<Concept>,
    pub frames: Vec<Frame>,
    /// A group of activities and the frame its members follow when their entry names none.
    pub groups: Vec<(String, String, At)>,
    pub words: Vec<Word>,
    pub meanings: Vec<Meaning>,
    /// Other words people use when they tell of a concept.
    pub hints: Vec<Meaning>,
    pub game: Vec<GameName>,
    /// Language and concept of each word line that could not be read, so that the concept is not
    /// also reported as having no word.
    pub spoiled: Vec<(String, String)>,
    /// The rules of forms, where the checks may spell a word's forms: a value that is the "-ing" form of an activity's
    /// verb names that activity. Without them that one check is not made.
    pub morph: Option<crate::forms::Morph>,
}

/// The lines an entry has beside its links.
const LINES: [&str; 5] = ["is", "has", "reality", "frame", "was"];

/// The number of a name, for saved games: it depends on nothing but the name, so no change to the
/// files moves it (FNV-1a, 32 bits). The build refuses two names with one number.
pub fn key(name: &str) -> u32 {
    name.bytes().fold(2_166_136_261, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

/// What an activity's entry says of the concepts in its roles: `gives doer works_at place 90`.
#[derive(Clone, Debug)]
pub struct Gives {
    /// A role of the activity, `doer` for the one who does it, or `activity` for the activity itself.
    pub who: String,
    pub rel: String,
    pub what: String,
    pub weight: u8,
    /// Canonical kinds of the activity and the subject required by a conditional rule.
    pub when: Option<(String, String)>,
    pub at: At,
}

/// A link that no entry writes, because an activity already says it: the baker works at the bakery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Given<'a> {
    pub who: &'a str,
    pub rel: &'a str,
    pub to: &'a str,
    pub weight: u8,
    pub act: &'a str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Schema,
    Concepts,
    Frames,
    Words,
    Meanings,
    Hints,
    Game,
}

/// What a file under `world/` is, by its path with forward slashes, and the pack and language it
/// belongs to. `None` for a file this reader does not read.
pub fn kind(path: &str) -> Option<(Kind, &str, &str)> {
    let p: Vec<&str> = path.split('/').collect();
    match p.as_slice() {
        ["schema.txt"] => Some((Kind::Schema, "", "")),
        ["packs", pack, "schema.txt"] => Some((Kind::Schema, pack, "")),
        ["packs", pack, "frames.txt"] => Some((Kind::Frames, pack, "")),
        ["packs", pack, "game.txt"] => Some((Kind::Game, pack, "")),
        ["packs", pack, "concepts", f] if f.ends_with(".txt") => Some((Kind::Concepts, pack, "")),
        ["packs", pack, lang, f] if part_of(f, "words") => Some((Kind::Words, pack, lang)),
        ["packs", pack, lang, f] if part_of(f, "meanings") => Some((Kind::Meanings, pack, lang)),
        ["packs", pack, lang, f] if part_of(f, "hints") => Some((Kind::Hints, pack, lang)),
        _ => None,
    }
}

/// `meanings.txt`, or one part of a split file, `meanings-1.txt` to `meanings-9.txt`. One digit, so that
/// the parts are read in the order of their names (see [`order`]), which is the order of the single file.
fn part_of(file: &str, stem: &str) -> bool {
    match file.strip_prefix(stem).and_then(|r| r.strip_suffix(".txt")) {
        Some("") => true,
        Some(r) => matches!(r.as_bytes(), [b'-', b'1'..=b'9']),
        None => false,
    }
}

/// The order files are read in: the core pack first, then the others by name, each by file name.
pub fn order(a: &str, b: &str) -> std::cmp::Ordering {
    let key = |p: &str| (kind(p).map(|k| k.1 != "core" && !k.1.is_empty()).unwrap_or(true), p.to_string());
    key(a).cmp(&key(b))
}

/// The marks a word may carry, besides `known <where>`.
pub const MARKS: [&str; 5] = ["mass", "plural", "double", "local", "old"];
pub const REALITIES: [&str; 4] = ["sim", "canon", "belief", "story"];
/// Dimensions the reader makes itself from the roles of an activity; `has:` may not use them.
pub const DERIVED: [&str; 5] = ["frame", "agent", "needs", "target", "theme"];
/// The most `trade` lines of a game: the code of a trade is one byte (0 to 255).
pub const MAX_TRADES: usize = 256;
/// The lists of `game.txt` whose lines have a shape of their own, checked by `Source::check_shapes`:
/// a workplace, a home trade, a recipe and the order in which a cook makes the recipes. They are
/// known to the reader without a line of `schema.txt`, and their values are not concepts.
pub const SHAPED_LISTS: [&str; 4] = ["workplace", "home", "recipe", "cook"];

