//! What can be said and known: frames of meaning (from `lingua`) with the
//! game's own rules about them, one holder's belief in a frame, the deeds a
//! reputation starts from, and how one person stands toward another
//! (FOUNDATION 7.1, 7.4).
//!
//! The frame itself knows nothing of the game. Here the game gives its codes a
//! meaning: which kinds of people there are (trades), which beasts, which
//! feelings, which incidents the simulation reports, and how grave a deed is.

use crate::Pos;
use kernel::{PersonId, PlaceId, Unit};
use lingua::mcl::edit::{self, Val};
use lingua::mcl::{Message, Role as MRole};
use lingua::{Frame, Mode, Ref, Thing, Verb, When, Where};

/// The codes of the incidents the simulation reports, and of the trouble.
/// `incident_message` turns one into a message.
pub mod incident {
    pub const FRIGHT: u8 = 0;
    pub const QUARREL: u8 = 1;
    pub const THEFT: u8 = 2;
    /// The boar was seen ruining the fields.
    pub const BOAR: u8 = 3;
    /// How many codes there are.
    pub const COUNT: u8 = 4;
}

/// The codes of the kinds of beast, as `Ref::Beast` holds them.
pub mod beast {
    pub const BOAR: u8 = 0;
    pub const SQUIRREL: u8 = 1;

    /// The word for a kind of beast.
    pub fn word(b: u8) -> &'static str {
        match b {
            BOAR => "boar",
            SQUIRREL => "squirrel",
            _ => "beast",
        }
    }
}

/// The trades of a town, by kind code as `Ref::Kind` holds them. Code 0 is a
/// newcomer, who has no trade here yet.
pub const TRADES: [&str; 16] = [
    "newcomer", "host", "cook", "keeper", "clerk", "warden", "acolyte", "smith", "carpenter", "farmer",
    "stallkeeper", "weaver", "potter", "tailor", "cooper", "basketmaker",
];

/// The kind code of a trade; 0 for none or one not known.
pub fn kind_code(trade: &str) -> u8 {
    TRADES.iter().position(|t| *t == trade).unwrap_or(0) as u8
}

/// The word for a kind code.
pub fn kind_word(k: u8) -> &'static str {
    TRADES.get(k as usize).copied().unwrap_or(TRADES[0])
}

/// A feeling one person has toward another. Its code is what `Thing::Feeling` holds.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Feeling {
    Liking,
    Trust,
    Contempt,
    Fear,
}

impl Feeling {
    pub const ALL: [Feeling; 4] = [Feeling::Liking, Feeling::Trust, Feeling::Contempt, Feeling::Fear];

    /// The code in a frame.
    pub const fn code(self) -> u8 {
        self as u8
    }

    /// The feeling of a code; liking for one not known.
    pub fn from_code(c: u8) -> Feeling {
        Feeling::ALL.get(c as usize).copied().unwrap_or(Feeling::Liking)
    }

    /// The noun for the feeling.
    pub const fn word(self) -> &'static str {
        match self {
            Feeling::Liking => "liking",
            Feeling::Trust => "trust",
            Feeling::Contempt => "contempt",
            Feeling::Fear => "fear",
        }
    }
}

/// The incident of a code at a place on a day, as a message built role by role (13.8): no person
/// is named in it, and a theft says nothing of what was taken.
pub fn incident_message(what: u8, place: PlaceId, day: u32) -> Message {
    let someone = edit::bare("Person");
    let (concept, agent, patient, thing) = match what {
        incident::FRIGHT => ("Frighten", Val::Absent, someone, Val::Absent),
        incident::QUARREL => ("Quarrel", someone.clone(), someone, Val::Absent),
        incident::THEFT => ("Steal", someone, Val::Absent, Val::Absent),
        _ => ("Ruin", edit::beast(beast::BOAR), Val::Absent, edit::bare("Field")),
    };
    event(concept, agent, patient, thing, Some(place), Some(day))
}

/// A deed of a person: the MCL concept `what` ("Kill", "Give", "Aid", ...) done by `who` to `to`,
/// with a thing, at a place on a day. `to` and `thing` are the values of `lingua::mcl::edit`
/// (`edit::person`, `edit::beast`, `edit::item`, `edit::coins`, `edit::bare`, or `Val::Absent`).
pub fn deed_message(what: &str, who: PersonId, to: &Val, thing: &Val, place: PlaceId, day: u32) -> Message {
    event(what, edit::person(who.0), to.clone(), thing.clone(), Some(place), Some(day))
}

/// `who` feels a feeling toward another person.
pub fn feels_message(who: PersonId, feeling: Feeling, toward: PersonId) -> Message {
    event("Feel", edit::person(who.0), edit::person(toward.0), edit::feeling(feeling.code()), None, None)
}

/// The question "how does `who` feel about `toward`?": the feeling is what is asked.
pub fn asks_feeling_message(who: PersonId, toward: PersonId) -> Message {
    let m = event("Feel", edit::person(who.0), edit::person(toward.0), Val::Absent, None, None);
    edit::ask_role(&m, MRole::Quality)
}

/// `who` owes `to` a sum of coins.
pub fn owes_message(who: PersonId, to: PersonId, coins: u16) -> Message {
    event("Owe", edit::person(who.0), edit::person(to.0), edit::coins(coins), None, None)
}

/// An event of a concept with its agent, patient, thing, place and day, each left out when absent.
fn event(concept: &str, agent: Val, patient: Val, thing: Val, place: Option<PlaceId>, day: Option<u32>) -> Message {
    let m = edit::event(concept);
    let m = edit::with_role(&m, MRole::Agent, &agent);
    let m = edit::with_patient(&m, &patient);
    let m = edit::with_thing(&m, &thing);
    let m = edit::with_role(&m, MRole::Place, &place.map_or(Val::Absent, |p| edit::place(p.0)));
    edit::with_role(&m, MRole::Time, &day.map_or(Val::Absent, edit::day))
}

/// The frame builders the twins replaced (4L1g): tests only, behind the feature `fx`, for the
/// crates whose old tests still build frames. 4L1h deletes this module with the frame.
#[cfg(feature = "fx")]
mod fx {
    use super::{beast, incident as code, Feeling};
    use kernel::PlaceId;
    use kernel::PersonId;
    use lingua::{Frame, Mode, Ref, Thing, Verb, When, Where};

    /// The frame of an incident of a code at a place on a day. No person is named
    /// in it. A theft says nothing of what was taken.
    pub fn incident(what: u8, place: PlaceId, day: u32) -> Frame {
        let f = match what {
            code::FRIGHT => Frame::new(Verb::Fright).patient(Ref::Someone),
            code::QUARREL => Frame::new(Verb::Quarrel).agent(Ref::Someone).patient(Ref::Someone),
            code::THEFT => Frame::new(Verb::Steal).agent(Ref::Someone),
            _ => Frame::new(Verb::Ruin).agent(Ref::Beast(beast::BOAR)).thing(Thing::Fields),
        };
        f.at(Where::At(place)).on(When::Day(day))
    }

    /// A deed of a person: `verb` done by `who` to `to`, with a thing, at a place on a day.
    pub fn deed(verb: Verb, who: PersonId, to: Ref, thing: Thing, place: PlaceId, day: u32) -> Frame {
        Frame::new(verb).agent(Ref::Person(who)).patient(to).thing(thing).at(Where::At(place)).on(When::Day(day))
    }

    /// `who` feels a feeling toward another person.
    pub fn feels(who: PersonId, feeling: Feeling, toward: PersonId) -> Frame {
        Frame::new(Verb::Feel).agent(Ref::Person(who)).patient(Ref::Person(toward)).thing(Thing::Feeling(feeling.code()))
    }

    /// The question "how does `who` feel about `toward`?".
    pub fn asks_feeling(who: PersonId, toward: PersonId) -> Frame {
        Frame::new(Verb::Feel).agent(Ref::Person(who)).patient(Ref::Person(toward)).mode(Mode::Asks(lingua::Role::Thing))
    }

    /// `who` owes `to` a sum of coins.
    pub fn owes(who: PersonId, to: PersonId, coins: u16) -> Frame {
        Frame::new(Verb::Owe).agent(Ref::Person(who)).patient(Ref::Person(to)).thing(Thing::Coins(coins))
    }
}
#[cfg(feature = "fx")]
pub use fx::{asks_feeling, deed, feels, incident, owes};

/// The person a participant names, if it names one.
fn person(r: Ref) -> Option<PersonId> {
    match r {
        Ref::Person(p) => Some(p),
        _ => None,
    }
}

/// What the game reads from a frame: who it names, how grave a deed it is,
/// and the rules the frame alone does not know.
pub trait About {
    /// The person who did it, if named.
    fn doer(&self) -> Option<PersonId>;
    /// The person it was done to, if named.
    fn done_to(&self) -> Option<PersonId>;
    /// The person the frame is about: its doer.
    fn subject(&self) -> Option<PersonId> {
        self.doer()
    }
    /// True when the frame names the person as doer or done to.
    fn involves(&self, p: PersonId) -> bool {
        self.doer() == Some(p) || self.done_to() == Some(p)
    }
    /// How much people care about the deed, from 1 to 5; 0 when it is no deed.
    fn gravity(&self) -> u8;
    /// True for a deed that harms someone.
    fn wrong(&self) -> bool;
    /// True for a deed done to someone or something, held as so.
    fn is_deed(&self) -> bool;
    /// True for a kill of a beast.
    fn is_hunt(&self) -> bool;
    /// True for a feeling of one person toward another.
    fn is_feeling(&self) -> bool;
    /// The feeling the frame holds, if it holds one.
    fn feeling(&self) -> Option<Feeling>;
    /// The place it names, at it or near it.
    fn spot(&self) -> Option<PlaceId>;
    /// The exact day it names.
    fn day(&self) -> Option<u32>;
    /// True when what was seen (`self`) shows a claimed kill (`said`) false: the
    /// beast was seen ruining the fields on the day of the claimed kill or later.
    fn belies(&self, said: &Frame) -> bool;
}

impl About for Frame {
    fn doer(&self) -> Option<PersonId> {
        person(self.agent)
    }

    fn done_to(&self) -> Option<PersonId> {
        person(self.patient)
    }

    fn gravity(&self) -> u8 {
        match self.verb {
            Verb::Attack | Verb::Rescue | Verb::Kill => 4,
            Verb::Steal => 3,
            Verb::Give | Verb::BreakPromise | Verb::Lie => 2,
            Verb::Insult => 1,
            _ => 0,
        }
    }

    fn wrong(&self) -> bool {
        match self.verb {
            Verb::Rescue | Verb::Give => false,
            Verb::Kill => matches!(self.patient, Ref::Person(_) | Ref::Kind(_) | Ref::Someone),
            _ => self.gravity() > 0,
        }
    }

    fn is_deed(&self) -> bool {
        self.gravity() > 0 && self.mode == Mode::Fact && self.patient != Ref::Unknown
    }

    fn is_hunt(&self) -> bool {
        self.verb == Verb::Kill && matches!(self.patient, Ref::Beast(_) | Ref::SomeBeast)
    }

    fn is_feeling(&self) -> bool {
        self.verb == Verb::Feel && self.feeling().is_some()
    }

    fn feeling(&self) -> Option<Feeling> {
        match self.thing {
            Thing::Feeling(c) => Some(Feeling::from_code(c)),
            _ => None,
        }
    }

    fn spot(&self) -> Option<PlaceId> {
        match self.place {
            Where::At(p) | Where::Near(p) => Some(p),
            _ => None,
        }
    }

    fn day(&self) -> Option<u32> {
        match self.time {
            When::Day(d) => Some(d),
            _ => None,
        }
    }

    fn belies(&self, said: &Frame) -> bool {
        let Ref::Beast(b) = self.agent else { return false };
        let ruin = self.verb == Verb::Ruin && self.mode == Mode::Fact;
        let kill = said.verb == Verb::Kill && said.patient == Ref::Beast(b) && said.mode == Mode::Fact;
        match (self.day(), said.day()) {
            (Some(seen), Some(day)) => ruin && kill && seen >= day,
            _ => false,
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

/// A deed as it happened. The truth; minds hold only beliefs about it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deed {
    /// What was done, by whom, to whom, where and when, every role exact: the message the
    /// `world::social` builders (or a claim of the town) give.
    pub message: Message,
    /// Where exactly, in tiles.
    pub at: Pos,
}

impl Deed {
    pub fn new(message: Message, at: Pos) -> Deed {
        Deed { message, at }
    }

    /// The true message of this deed.
    pub fn claim(&self) -> &Message {
        &self.message
    }

    /// The message as a frame, where a frame holds it (a deed's does); the tests of `know` read
    /// it until 4L1h3 moves them to claims.
    pub fn view(&self) -> Option<Frame> {
        lingua::mcl::frame_conv::to_frame(&self.message).ok()
    }

    /// The doer and the one done to, those that are people.
    pub fn parties(&self) -> Vec<PersonId> {
        let Some(f) = self.view() else { return Vec::new() };
        let mut out: Vec<PersonId> = [f.doer(), f.done_to()].into_iter().flatten().collect();
        out.dedup();
        out
    }

    /// The day of the deed; 0 when it names none.
    pub fn day(&self) -> u32 {
        self.view().and_then(|f| f.day()).unwrap_or(0)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incidents_and_deeds_read_back() {
        let boar = incident(incident::BOAR, PlaceId(4), 7);
        assert_eq!(boar.spell(), "ruin(agent:beast0 thing:fields place:at(p4) time:d7)");
        assert!(!boar.is_deed() && boar.doer().is_none());
        let kill = deed(Verb::Kill, PersonId(2), Ref::Beast(beast::BOAR), Thing::None, PlaceId(4), 6);
        assert!(kill.is_deed() && kill.is_hunt() && !kill.wrong() && kill.gravity() == 4);
        assert!(boar.belies(&kill) && !boar.belies(&kill.on(When::Day(8))));
        let theft = deed(Verb::Steal, PersonId(1), Ref::Person(PersonId(3)), Thing::Coins(5), PlaceId(1), 2);
        assert!(theft.wrong() && theft.involves(PersonId(3)) && !theft.involves(PersonId(2)));
        assert!(!incident(incident::THEFT, PlaceId(1), 2).is_deed());
        let f = feels(PersonId(1), Feeling::Fear, PersonId(2));
        assert_eq!(f.feeling(), Some(Feeling::Fear));
        assert_eq!(kind_word(kind_code("farmer")), "farmer");
        assert_eq!(kind_code("juggler"), 0);
    }

    /// The concept of a verb and the values of a participant and a thing, for the tests that
    /// compare the builders with `event_message`, the frame's own way to a message.
    fn concept(v: Verb) -> &'static str {
        match v {
            Verb::Kill => "Kill",
            Verb::Give => "Give",
            Verb::Insult => "Insult",
            Verb::Rescue => "Aid",
            Verb::Attack => "Attack",
            Verb::Steal => "Steal",
            Verb::Lie => "Lie",
            Verb::Hunt => "Hunt",
            Verb::BreakPromise => "BreakPromise",
            Verb::Offer => "Offer",
            _ => unreachable!("not in the tests' set"),
        }
    }

    fn val_ref(r: Ref) -> Val {
        match r {
            Ref::Person(p) => edit::person(p.0),
            Ref::Town => edit::bare("Town"),
            Ref::Someone => edit::bare("Person"),
            Ref::Beast(b) => edit::beast(b),
            Ref::Kind(k) => edit::kind(k),
            Ref::Unknown => Val::Absent,
            _ => unreachable!("not in the tests' set"),
        }
    }

    fn val_thing(t: Thing) -> Val {
        match t {
            Thing::None => Val::Absent,
            Thing::Item(i) => edit::item(i),
            Thing::Coins(n) => edit::coins(n),
            Thing::Fields => edit::bare("Field"),
            Thing::Help => edit::bare("Help"),
            Thing::Work => edit::bare("Work"),
            _ => unreachable!("not in the tests' set"),
        }
    }

    /// Every builder gives the message the frame's way (`event_message`) gives for the same roles.
    #[test]
    fn the_builders_equal_the_frames_way_to_a_message() {
        use lingua::mcl::frame_conv::event_message;
        let (a, b, pl) = (PersonId(2), PersonId(3), PlaceId(4));
        let refs = [Ref::Person(b), Ref::Town, Ref::Someone, Ref::Beast(beast::BOAR), Ref::Beast(beast::SQUIRREL), Ref::Kind(3), Ref::Unknown];
        let things = [Thing::None, Thing::Item(8), Thing::Coins(5), Thing::Fields, Thing::Help, Thing::Work];
        let verbs = [Verb::Kill, Verb::Give, Verb::Insult, Verb::Rescue, Verb::Attack, Verb::Steal, Verb::Lie, Verb::Hunt, Verb::BreakPromise, Verb::Offer];
        for v in verbs {
            for r in refs {
                for t in things {
                    assert_eq!(
                        deed_message(concept(v), a, &val_ref(r), &val_thing(t), pl, 6),
                        event_message(v, Ref::Person(a), r, t, Some(pl), Some(6), None),
                        "{v:?} {r:?} {t:?}"
                    );
                }
            }
        }
        for fe in Feeling::ALL {
            assert_eq!(feels_message(a, fe, b), event_message(Verb::Feel, Ref::Person(a), Ref::Person(b), Thing::Feeling(fe.code()), None, None, None));
        }
        assert_eq!(asks_feeling_message(a, b), event_message(Verb::Feel, Ref::Person(a), Ref::Person(b), Thing::None, None, None, Some(lingua::Role::Thing)));
        for n in [0, 5, 65535] {
            assert_eq!(owes_message(a, b, n), event_message(Verb::Owe, Ref::Person(a), Ref::Person(b), Thing::Coins(n), None, None, None));
        }
        let (some, boar) = (Ref::Someone, Ref::Beast(beast::BOAR));
        for what in 0..incident::COUNT {
            let want = match what {
                incident::FRIGHT => event_message(Verb::Fright, Ref::Unknown, some, Thing::None, Some(pl), Some(7), None),
                incident::QUARREL => event_message(Verb::Quarrel, some, some, Thing::None, Some(pl), Some(7), None),
                incident::THEFT => event_message(Verb::Steal, some, Ref::Unknown, Thing::None, Some(pl), Some(7), None),
                _ => event_message(Verb::Ruin, boar, Ref::Unknown, Thing::Fields, Some(pl), Some(7), None),
            };
            assert_eq!(incident_message(what, pl, 7), want, "incident {what}");
        }
    }

    /// A deed's message read back as a frame is the frame `deed` builds, for the deeds the
    /// simulation makes: a person does one of six things to another person (what `past` draws).
    #[test]
    fn a_deed_message_reads_back_as_its_frame() {
        use lingua::mcl::frame_conv::to_frame;
        let (a, b, pl) = (PersonId(2), PersonId(3), PlaceId(4));
        let mut cases = Vec::new();
        for v in [Verb::Attack, Verb::Rescue, Verb::BreakPromise, Verb::Insult] {
            cases.push((v, Thing::None));
        }
        cases.extend((2..11).map(|n| (Verb::Steal, Thing::Coins(n))));
        cases.extend((0..8).map(|i| (Verb::Give, Thing::Item(i))));
        let mut bad = Vec::new();
        for (v, t) in cases {
            let (m, f) = (deed_message(concept(v), a, &edit::person(b.0), &val_thing(t), pl, 6), deed(v, a, Ref::Person(b), t, pl, 6));
            if to_frame(&m) != Ok(f) {
                bad.push(format!("{v:?} {t:?}"));
            }
        }
        assert!(bad.is_empty(), "{} differ: {:?}", bad.len(), &bad[..bad.len().min(8)]);
    }

    /// The twins' text, recorded from the frame builders while they stood (4L1g): the spelled
    /// message of every incident, every deed over a set of roles, every feeling, the question
    /// and the debts. The frames are gone; this golden is the oracle that is left.
    #[test]
    fn the_message_builders_say_what_the_frames_said() {
        let (a, b, pl) = (PersonId(2), PersonId(3), PlaceId(4));
        let mut out = String::new();
        let mut line = |name: &str, m: Message| {
            out.push_str(&format!("{name} | {}\n", m.spell()));
        };
        for what in 0..=incident::COUNT {
            for day in [0, 7, 400] {
                line(&format!("incident {what} d{day}"), incident_message(what, pl, day));
            }
        }
        let refs = [Ref::Person(b), Ref::Town, Ref::Someone, Ref::Beast(beast::BOAR), Ref::Beast(beast::SQUIRREL), Ref::Kind(3), Ref::Unknown];
        let things = [Thing::None, Thing::Item(8), Thing::Coins(5), Thing::Fields, Thing::Help, Thing::Work];
        let verbs = [Verb::Kill, Verb::Give, Verb::Insult, Verb::Rescue, Verb::Attack, Verb::Steal, Verb::Lie, Verb::Hunt, Verb::BreakPromise, Verb::Offer];
        for v in verbs {
            for r in refs {
                for t in things {
                    line(&format!("deed {v:?} {r:?} {t:?}"), deed_message(concept(v), a, &val_ref(r), &val_thing(t), pl, 6));
                }
            }
        }
        for fe in Feeling::ALL {
            line(&format!("feels {fe:?}"), feels_message(a, fe, b));
        }
        line("asks_feeling", asks_feeling_message(a, b));
        for n in [0, 5, 65535] {
            line(&format!("owes {n}"), owes_message(a, b, n));
        }
        golden::check("world-pin-messages", &out);
    }
}
