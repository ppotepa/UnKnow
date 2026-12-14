//! What can be said and known: claims from a closed vocabulary, one holder's
//! belief in a claim, the deeds a reputation starts from, and how one person
//! stands toward another (FOUNDATION 7.1, 7.4).

use crate::Pos;
use kernel::{GameTime, PersonId, PlaceId, Unit};

/// Something done that others would care about.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum DeedKind {
    Beating,
    Theft,
    Rescue,
    Gift,
    BrokenPromise,
    Insult,
    Lie,
    /// Killed the beast that troubled the town: the deed that ends a trouble.
    Hunt,
}

impl DeedKind {
    /// How much people care, from 1 to 5.
    pub const fn gravity(self) -> u8 {
        match self {
            DeedKind::Beating | DeedKind::Rescue | DeedKind::Hunt => 4,
            DeedKind::Theft => 3,
            DeedKind::Gift | DeedKind::BrokenPromise | DeedKind::Lie => 2,
            DeedKind::Insult => 1,
        }
    }

    /// True for a deed that harms someone.
    pub const fn wrong(self) -> bool {
        !matches!(self, DeedKind::Rescue | DeedKind::Gift | DeedKind::Hunt)
    }
}

/// The codes of `Claim::Happened::what`: first the simulation's incidents, then the trouble.
pub mod incident {
    pub const FRIGHT: u8 = 0;
    pub const QUARREL: u8 = 1;
    pub const THEFT: u8 = 2;
    /// The boar was seen ruining the fields.
    pub const BOAR: u8 = 3;
    /// How many codes there are.
    pub const COUNT: u8 = 4;
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Feeling {
    Liking,
    Trust,
    Contempt,
    Fear,
}

/// A statement the engine can compare, contradict and pass on without reading prose.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Claim {
    /// `who` did `what`, perhaps to someone, at a place on a day.
    Did { who: PersonId, what: DeedKind, to: Option<PersonId>, place: PlaceId, day: u32 },
    /// `who` feels something toward another person.
    Feels { who: PersonId, feeling: Feeling, toward: PersonId },
    /// An incident of some kind took place.
    Happened { what: u8, place: PlaceId, day: u32 },
    /// `who` owes `to`.
    Owes { who: PersonId, to: PersonId },
}

impl Claim {
    /// The person the claim is about, if it is about one.
    pub fn subject(&self) -> Option<PersonId> {
        match *self {
            Claim::Did { who, .. } | Claim::Feels { who, .. } | Claim::Owes { who, .. } => Some(who),
            Claim::Happened { .. } => None,
        }
    }

    /// True when what was seen (`self`) shows a claimed hunt (`said`) false:
    /// the boar was seen ruining the fields on the day of the claimed kill or later.
    pub fn belies(&self, said: &Claim) -> bool {
        match (*self, *said) {
            (Claim::Happened { what, day: seen, .. }, Claim::Did { what: DeedKind::Hunt, day, .. }) => what == incident::BOAR && seen >= day,
            _ => false,
        }
    }

    /// How concrete the claim is: one point each for a named person, a place and a day.
    pub fn specificity(&self) -> u8 {
        match self {
            Claim::Did { .. } => 3,
            Claim::Happened { .. } => 2,
            Claim::Feels { .. } | Claim::Owes { .. } => 1,
        }
    }
}

/// How the holder came by a belief, weakest first, so `>` reads "stronger than".
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Evidence {
    /// Told by someone who was told.
    Hearsay,
    /// Told by someone who says they saw it or did it.
    Told,
    Witnessed,
    /// The holder did it, or it was done to the holder.
    Own,
}

/// One holder's copy of a claim. The holder is whoever's mind stores it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belief {
    pub claim: Claim,
    pub confidence: Unit,
    pub evidence: Evidence,
    /// Who told the holder, if anyone.
    pub teller: Option<PersonId>,
    /// Who the teller had it from, as far as the holder knows.
    pub via: Option<PersonId>,
    /// Tellings between the event and the holder: 0 for own and witnessed.
    pub hops: u8,
    pub acquired: GameTime,
}

/// A deed as it happened. The truth; minds hold only beliefs about it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deed {
    pub who: PersonId,
    pub what: DeedKind,
    pub to: Option<PersonId>,
    pub place: PlaceId,
    /// Where exactly, in tiles.
    pub at: Pos,
    pub day: u32,
}

impl Deed {
    /// The true claim about this deed.
    pub fn claim(&self) -> Claim {
        Claim::Did { who: self.who, what: self.what, to: self.to, place: self.place, day: self.day }
    }
}

/// How one person stands toward another. It is one-sided: the other's view is a separate value.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Relation {
    /// From 0 (never met) to 100.
    pub familiarity: u8,
    /// From -100 to 100.
    pub liking: i8,
    /// From -100 to 100.
    pub trust: i8,
}

impl Relation {
    pub const STRANGER: Relation = Relation { familiarity: 0, liking: 0, trust: 0 };

    /// Social distance: whole for a stranger, shorter with familiarity and liking, never under 5%.
    pub fn distance(self) -> Unit {
        let near = self.familiarity as u32 * 6 / 10 + self.liking.max(0) as u32 * 35 / 100;
        Unit(((100 - near.min(95)) * 65535 / 100) as u16)
    }
}
