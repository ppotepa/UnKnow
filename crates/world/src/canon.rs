//! The canon: typed facts about what lies beyond the simulation (the capital, the king, the sea, the mountains, the
//! dragons, legends and the forebears of some of the old). It is a pure function of the seed (`genesis::canon`), it is
//! in no hash and no save, and the world crate does not know the language, so a fact is typed here and the town turns it
//! into a message (docs/lingua.md section 22.16).
use kernel::PersonId;

use crate::Kin;

/// The number of an entry of the canon.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct CanonId(pub u32);

/// What an entry is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanonKind {
    Person,
    Place,
    Creature,
    Legend,
}

/// How an entry stands to the simulation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reality {
    /// Lives somewhere the town does not reach.
    Offstage,
    /// Is gone; only the telling is left.
    Past,
    /// May come to the town on a rare day (`appears`).
    Rare,
}

/// A direction of the compass.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dir {
    North,
    East,
    South,
    West,
}

impl Dir {
    /// The name of the legend concept of the direction.
    pub fn concept(self) -> &'static str {
        match self {
            Dir::North => "North",
            Dir::East => "East",
            Dir::South => "South",
            Dir::West => "West",
        }
    }
}

/// What a fact says of its subject.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rel {
    /// The subject rules the object.
    Rules,
    /// The subject lives in the object.
    LivesIn,
    /// The subject lies toward a direction.
    LiesToward(Dir),
    /// The subject saw the object.
    Saw,
    /// The subject is a forebear of `who`, in the line of parents (`kin` is what the subject is to `who`).
    KinOf { who: PersonId, kin: Kin },
    /// The subject is there at all (object `None`): most people know that there is a king, few who.
    Exists,
    /// The subject came to the object.
    CameTo,
    /// The subject fought the object.
    Fought,
    /// The subject killed the object.
    Killed,
    /// The subject fled from the object.
    FledFrom,
    /// The subject died, at the object when there is one.
    Died,
    /// The subject was born in the object.
    BornIn,
    /// The subject left the object.
    Left,
}

/// One thing of the canon.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub id: CanonId,
    pub kind: CanonKind,
    /// The legend concept, by name: "King", "Dragon", "Sea".
    pub concept: &'static str,
    pub name: Option<String>,
    pub reality: Reality,
    /// How many days it takes to get there; 0 when it is not a place one goes to.
    pub days_away: u8,
    /// For a rare creature, how many in a thousand days it shows itself.
    pub rarity_permille: u16,
}

/// Whom a fact is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Subject {
    Canon(CanonId),
    Person(PersonId),
}

/// One fact of the canon.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Fact {
    pub id: u32,
    pub subject: Subject,
    pub rel: Rel,
    pub object: Option<CanonId>,
    /// How long ago it happened; 0 for a standing state.
    pub years_ago: u16,
    /// 0 to 100: how widely it is known.
    pub reach: u8,
}

/// An old story as it is told: facts about one hero, in the order of telling.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tale {
    pub legend: CanonId,
    pub facts: Vec<u32>,
}

/// The canon of one world.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Canon {
    pub entries: Vec<Entry>,
    pub facts: Vec<Fact>,
    pub tales: Vec<Tale>,
}

impl Canon {
    /// The entry with this number.
    pub fn entry(&self, id: CanonId) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// The entries of a legend concept, in order of number.
    pub fn by_concept(&self, concept: &str) -> Vec<&Entry> {
        self.entries.iter().filter(|e| e.concept == concept).collect()
    }

    /// The tale of a legend.
    pub fn tale_of(&self, legend: CanonId) -> Option<&Tale> {
        self.tales.iter().find(|t| t.legend == legend)
    }

    /// The tale a fact is a part of, and its place in the telling.
    pub fn tale_with(&self, fact: u32) -> Option<(&Tale, usize)> {
        self.tales.iter().find_map(|t| t.facts.iter().position(|&f| f == fact).map(|i| (t, i)))
    }

    /// The facts whose subject is this.
    pub fn facts_of(&self, subject: Subject) -> impl Iterator<Item = &Fact> {
        self.facts.iter().filter(move |f| f.subject == subject)
    }
}

/// True when a rare entry shows itself in the town on this day: a pure draw of the seed, the entry and the day. Nothing in
/// the simulation calls it yet.
pub fn appears(seed: u64, day: u32, e: &Entry) -> bool {
    e.reality == Reality::Rare
        && kernel::draw_below(seed, kernel::stream::CANON, u64::from(e.id.0), u64::from(day), 1, 1000) < u32::from(e.rarity_permille)
}
