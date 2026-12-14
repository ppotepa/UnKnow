//! The parts a frame is made of: participants, places, times and things.

use kernel::{Hash64, PersonId, PlaceId};

/// A participant, at some level of detail.
///
/// `Unknown` leaves the role absent. `Someone` identifies a person without
/// saying who; `SomeBeast` identifies an animal without saying which.
/// `Unspecified` says a participant exists without identifying its category.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Ref {
    Unknown,
    Someone,
    /// Any one of a kind of people (the code is the game's own).
    Kind(u8),
    Person(PersonId),
    /// A kind of beast (the code is the game's own).
    Beast(u8),
    /// The town as a whole.
    Town,
    /// An animal whose kind is not known. Appended to preserve old tags.
    SomeBeast,
    /// A participant whose category is not known; a neutral required role.
    Unspecified,
}

/// A place, at some level of detail.
///
/// The ladder down is: at the place, near it, in town, unknown; and for the
/// wild: a compass direction, outside, unknown.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Where {
    Unknown,
    /// Somewhere outside the town.
    Outside,
    /// Somewhere in the town.
    InTown,
    /// Outside, in a compass direction from the square, 0 to 7.
    Wild(u8),
    /// In the neighbourhood of a place.
    Near(PlaceId),
    /// Exactly at a place.
    At(PlaceId),
}

/// A time, at some level of detail.
///
/// The ladder down is: the day, about then (within three days), lately, long
/// ago, unknown.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum When {
    Unknown,
    LongAgo,
    Lately,
    /// Within three days of this day.
    About(u32),
    Day(u32),
}

/// What is given, taken, needed, felt.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Thing {
    None,
    Item(u8),
    Coins(u16),
    Fields,
    Stores,
    Help,
    Work,
    /// A feeling (the code is the game's own).
    Feeling(u8),
}

impl Ref {
    /// How much is said: 0 absent, 1 unspecified or unidentified, 2 a kind,
    /// beast or town, 3 a person. Categories remain distinct at equal rank.
    pub fn rank(self) -> u8 {
        match self {
            Ref::Unknown => 0,
            Ref::Someone | Ref::SomeBeast | Ref::Unspecified => 1,
            Ref::Kind(_) | Ref::Beast(_) | Ref::Town => 2,
            Ref::Person(_) => 3,
        }
    }

    /// True when this names one exact person or kind of beast.
    pub fn is_exact(self) -> bool {
        matches!(self, Ref::Person(_) | Ref::Beast(_))
    }

    /// True when this says the same as `o` with equal or more detail. A person
    /// covers any kind, since the kind of a person is not known here.
    pub fn covers(self, o: Ref) -> bool {
        match (self, o) {
            (_, Ref::Unknown) => true,
            (s, Ref::Unspecified) => s != Ref::Unknown,
            (Ref::Someone | Ref::Kind(_) | Ref::Person(_), Ref::Someone) => true,
            (Ref::SomeBeast | Ref::Beast(_), Ref::SomeBeast) => true,
            (Ref::Person(_), Ref::Kind(_)) => true,
            (s, o) => s == o,
        }
    }

    /// The more exact of two compatible participants.
    pub fn merge(self, o: Ref) -> Option<Ref> {
        pick(self, o, Ref::covers)
    }

    pub(crate) fn hash_into(self, h: &mut Hash64) {
        match self {
            Ref::Unknown => h.u8(0),
            Ref::Someone => h.u8(1),
            Ref::Kind(k) => h.u8(2).u8(k),
            Ref::Person(p) => h.u8(3).u32(p.0),
            Ref::Beast(b) => h.u8(4).u8(b),
            Ref::Town => h.u8(5),
            Ref::SomeBeast => h.u8(6),
            Ref::Unspecified => h.u8(7),
        };
    }
}

impl Where {
    /// How much is said: 0 nothing, 1 in town or outside, 2 near or a direction, 3 at.
    pub fn rank(self) -> u8 {
        match self {
            Where::Unknown => 0,
            Where::Outside | Where::InTown => 1,
            Where::Wild(_) | Where::Near(_) => 2,
            Where::At(_) => 3,
        }
    }

    /// True when this says the same as `o` with equal or more detail.
    pub fn covers(self, o: Where) -> bool {
        match (self, o) {
            (_, Where::Unknown) => true,
            (Where::At(p), Where::Near(q)) => p == q,
            (Where::At(_) | Where::Near(_), Where::InTown) => true,
            (Where::Wild(_), Where::Outside) => true,
            (s, o) => s == o,
        }
    }

    /// The more exact of two compatible places.
    pub fn merge(self, o: Where) -> Option<Where> {
        pick(self, o, Where::covers)
    }

    pub(crate) fn hash_into(self, h: &mut Hash64) {
        match self {
            Where::Unknown => h.u8(0),
            Where::Outside => h.u8(1),
            Where::InTown => h.u8(2),
            Where::Wild(n) => h.u8(3).u8(n),
            Where::Near(p) => h.u8(4).u32(p.0),
            Where::At(p) => h.u8(5).u32(p.0),
        };
    }
}

impl When {
    /// How much is said: 0 nothing, 1 long ago, 2 lately, 3 about, 4 the day.
    pub fn rank(self) -> u8 {
        match self {
            When::Unknown => 0,
            When::LongAgo => 1,
            When::Lately => 2,
            When::About(_) => 3,
            When::Day(_) => 4,
        }
    }

    /// True when this says the same as `o` with equal or more detail. Lately
    /// and long ago are rungs of one ladder: a more exact time covers both.
    pub fn covers(self, o: When) -> bool {
        match (self, o) {
            (_, When::Unknown) => true,
            (When::Day(d), When::About(c)) => d.abs_diff(c) <= 3,
            (s, When::Lately | When::LongAgo) => s.rank() >= o.rank(),
            (s, o) => s == o,
        }
    }

    /// The more exact of two compatible times.
    pub fn merge(self, o: When) -> Option<When> {
        pick(self, o, When::covers)
    }

    pub(crate) fn hash_into(self, h: &mut Hash64) {
        match self {
            When::Unknown => h.u8(0),
            When::LongAgo => h.u8(1),
            When::Lately => h.u8(2),
            When::About(d) => h.u8(3).u32(d),
            When::Day(d) => h.u8(4).u32(d),
        };
    }
}

impl Thing {
    /// How much is said: 0 nothing, 1 something.
    pub fn rank(self) -> u8 {
        u8::from(self != Thing::None)
    }

    /// True when this says the same as `o` with equal or more detail.
    pub fn covers(self, o: Thing) -> bool {
        o == Thing::None || self == o
    }

    /// The more exact of two compatible things.
    pub fn merge(self, o: Thing) -> Option<Thing> {
        pick(self, o, Thing::covers)
    }

    pub(crate) fn hash_into(self, h: &mut Hash64) {
        match self {
            Thing::None => h.u8(0),
            Thing::Item(k) => h.u8(1).u8(k),
            Thing::Coins(n) => h.u8(2).u16(n),
            Thing::Fields => h.u8(3),
            Thing::Stores => h.u8(4),
            Thing::Help => h.u8(5),
            Thing::Work => h.u8(6),
            Thing::Feeling(k) => h.u8(7).u8(k),
        };
    }
}

/// Whichever of two values covers the other; none when neither does.
fn pick<T: Copy>(a: T, b: T, covers: fn(T, T) -> bool) -> Option<T> {
    if covers(a, b) {
        Some(a)
    } else if covers(b, a) {
        Some(b)
    } else {
        None
    }
}
