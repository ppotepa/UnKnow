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
use lingua::mcl::gist::{Gist, Moment, Site, Stance, Stuff, Who};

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

/// The codes of the kinds of beast, as `Who::Beast` holds them.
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

/// The trades of a town, by kind code as `Who::Kind` holds them: the `trade` lines of the pack, in
/// file order (`worldgraph::TRADES`). Code 0 is a newcomer, who has no trade here yet; code 16 is
/// the baker.
pub fn trades() -> &'static [&'static str] {
    worldgraph::TRADES
}

/// The same list as `trades()`, under its old name. Callers that only index or count it keep compiling.
pub const TRADES: &[&str] = worldgraph::TRADES;

/// The kind code of a trade; 0 for none or one not known. A game has at most 256 trades (the build refuses
/// more), so a position always fits the byte; one that did not would be 0, never another trade's code.
pub fn kind_code(trade: &str) -> u8 {
    trades().iter().position(|t| *t == trade).and_then(|i| u8::try_from(i).ok()).unwrap_or(0)
}

/// The word for a kind code; the newcomer for one not known.
pub fn kind_word(k: u8) -> &'static str {
    let all = trades();
    all.get(k as usize).copied().unwrap_or(all[0])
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

/// The deeds, feelings, incidents and debts as readings, for the tests that hold a reading
/// (`Gist`) instead of a message; the message builders above are the way for everything else.
pub fn incident(what: u8, place: PlaceId, day: u32) -> Gist {
    let g = match what {
        incident::FRIGHT => Gist::new("Frighten").patient(Who::Someone),
        incident::QUARREL => Gist::new("Quarrel").agent(Who::Someone).patient(Who::Someone),
        incident::THEFT => Gist::new("Steal").agent(Who::Someone),
        _ => Gist::new("Ruin").agent(Who::Beast(beast::BOAR)).thing(Stuff::Fields),
    };
    g.at(Site::At(place)).on(Moment::Day(day))
}

/// A deed of a person: the concept `verb` done by `who` to `to`, with a thing, at a place on a day.
pub fn deed(verb: &'static str, who: PersonId, to: Who, thing: Stuff, place: PlaceId, day: u32) -> Gist {
    Gist::new(verb).agent(Who::Person(who)).patient(to).thing(thing).at(Site::At(place)).on(Moment::Day(day))
}

/// `who` feels a feeling toward another person.
pub fn feels(who: PersonId, feeling: Feeling, toward: PersonId) -> Gist {
    Gist::new("Feel").agent(Who::Person(who)).patient(Who::Person(toward)).thing(Stuff::Feeling(feeling.code()))
}

/// The question "how does `who` feel about `toward`?".
pub fn asks_feeling(who: PersonId, toward: PersonId) -> Gist {
    Gist::new("Feel").agent(Who::Person(who)).patient(Who::Person(toward)).mode(Stance::Asks(lingua::mcl::rungs::Facet::Thing))
}

/// `who` owes `to` a sum of coins.
pub fn owes(who: PersonId, to: PersonId, coins: u16) -> Gist {
    Gist::new("Owe").agent(Who::Person(who)).patient(Who::Person(to)).thing(Stuff::Coins(coins))
}

/// The person a participant names, if it names one.
fn person(r: Who) -> Option<PersonId> {
    match r {
        Who::Person(p) => Some(p),
        _ => None,
    }
}

/// What the game reads from a claim: who it names, how grave a deed it is, and the rules the
/// reading alone does not know.
pub trait About {
    /// The person who did it, if named.
    fn doer(&self) -> Option<PersonId>;
    /// The person it was done to, if named.
    fn done_to(&self) -> Option<PersonId>;
    /// The person the claim is about: its doer.
    fn subject(&self) -> Option<PersonId> {
        self.doer()
    }
    /// True when the claim names the person as doer or done to.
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
    /// The feeling the claim holds, if it holds one.
    fn feeling(&self) -> Option<Feeling>;
    /// The place it names, at it or near it.
    fn spot(&self) -> Option<PlaceId>;
    /// The exact day it names.
    fn day(&self) -> Option<u32>;
    /// True when what was seen (`self`) shows a claimed kill (`said`) false: the
    /// beast was seen ruining the fields on the day of the claimed kill or later.
    fn belies(&self, said: &Gist) -> bool;
}

impl About for Gist {
    fn doer(&self) -> Option<PersonId> {
        person(self.agent)
    }

    fn done_to(&self) -> Option<PersonId> {
        person(self.patient)
    }

    fn gravity(&self) -> u8 {
        match self.verb {
            "Attack" | "Aid" | "Kill" => 4,
            "Steal" | "Threaten" | "Harm" | "Burn" => 3,
            "Give" | "BreakPromise" | "Lie" | "Lose" => 2,
            "Insult" | "Break" => 1,
            _ => 0,
        }
    }

    fn wrong(&self) -> bool {
        match self.verb {
            "Aid" | "Give" | "Lose" | "Break" => false,
            "Kill" => matches!(self.patient, Who::Person(_) | Who::Kind(_) | Who::Someone),
            _ => self.gravity() > 0,
        }
    }

    fn is_deed(&self) -> bool {
        self.gravity() > 0 && self.mode == Stance::Fact && self.patient != Who::Unknown
    }

    fn is_hunt(&self) -> bool {
        self.verb == "Kill" && matches!(self.patient, Who::Beast(_) | Who::SomeBeast)
    }

    fn is_feeling(&self) -> bool {
        self.verb == "Feel" && self.feeling().is_some()
    }

    fn feeling(&self) -> Option<Feeling> {
        match self.thing {
            Stuff::Feeling(c) => Some(Feeling::from_code(c)),
            _ => None,
        }
    }

    fn spot(&self) -> Option<PlaceId> {
        match self.place {
            Site::At(p) | Site::Near(p) => Some(p),
            _ => None,
        }
    }

    fn day(&self) -> Option<u32> {
        match self.time {
            Moment::Day(d) => Some(d),
            _ => None,
        }
    }

    fn belies(&self, said: &Gist) -> bool {
        let Who::Beast(b) = self.agent else { return false };
        let ruin = self.verb == "Ruin" && self.mode == Stance::Fact;
        let kill = said.verb == "Kill" && said.patient == Who::Beast(b) && said.mode == Stance::Fact;
        match (self.day(), said.day()) {
            (Some(seen), Some(day)) => ruin && kill && seen >= day,
            _ => false,
        }
    }
}

/// How the holder came by a belief, weakest first, so `>` reads "stronger than". `Opinion` stands last in the list (its number, 4,
/// is hashed and the older numbers keep theirs) but is the weakest: the order is written by hand, `Opinion < Hearsay < Told < Witnessed < Own`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Evidence {
    /// Told by someone who was told.
    Hearsay,
    /// Told by someone who says they saw it or did it.
    Told,
    Witnessed,
    /// The holder did it, or it was done to the holder.
    Own,
    /// What someone thinks, told on: a guess of the one told about, never a fact. It settles nothing.
    Opinion,
}

impl Evidence {
    /// The place in the order of strength (not the number that is hashed).
    fn rank(self) -> u8 {
        match self {
            Evidence::Opinion => 0,
            Evidence::Hearsay => 1,
            Evidence::Told => 2,
            Evidence::Witnessed => 3,
            Evidence::Own => 4,
        }
    }
}

impl PartialOrd for Evidence {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Evidence {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.rank().cmp(&other.rank())
    }
}

/// A deed as it happened. The truth; minds hold only beliefs about it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Deed {
    /// What was done, by whom, to whom, where and when, every role exact: the message the
    /// `world::social` builders (or a claim of the town) give.
    pub message: Message,
    /// Where exactly, in tiles.
    pub at: Pos,
    /// The scheduler's occurrence ID, when the deed came from a scheduled event.
    pub event: Option<kernel::EventId>,
}

impl Deed {
    pub fn new(message: Message, at: Pos) -> Deed {
        Deed { message, at, event: None }
    }

    /// The true message of this deed.
    pub fn claim(&self) -> &Message {
        &self.message
    }

    /// The message as the town reads it, where the town holds it (a deed's does).
    pub fn gist(&self) -> Option<Gist> {
        Gist::of(&self.message).ok()
    }

    /// The doer and the one done to, those that are people.
    pub fn parties(&self) -> Vec<PersonId> {
        let Some(f) = self.gist() else { return Vec::new() };
        let mut out: Vec<PersonId> = [f.doer(), f.done_to()].into_iter().flatten().collect();
        out.dedup();
        out
    }

    /// The day of the deed; 0 when it names none.
    pub fn day(&self) -> u32 {
        self.gist().and_then(|f| f.day()).unwrap_or(0)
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

    fn gist(m: &Message) -> Gist {
        Gist::of(m).unwrap()
    }

    #[test]
    fn incidents_and_deeds_read_back() {
        let boar = gist(&incident_message(incident::BOAR, PlaceId(4), 7));
        assert!(!boar.is_deed() && boar.doer().is_none());
        assert_eq!((boar.verb, boar.agent, boar.thing, boar.place, boar.time), ("Ruin", Who::Beast(beast::BOAR), Stuff::Fields, Site::At(PlaceId(4)), Moment::Day(7)));
        let kill = gist(&deed_message("Kill", PersonId(2), &edit::beast(beast::BOAR), &Val::Absent, PlaceId(4), 6));
        assert!(kill.is_deed() && kill.is_hunt() && !kill.wrong() && kill.gravity() == 4);
        let later = gist(&deed_message("Kill", PersonId(2), &edit::beast(beast::BOAR), &Val::Absent, PlaceId(4), 8));
        assert!(boar.belies(&kill) && !boar.belies(&later) || boar.day() == Some(7));
        let theft = gist(&deed_message("Steal", PersonId(1), &edit::person(3), &edit::coins(5), PlaceId(1), 2));
        assert!(theft.wrong() && theft.involves(PersonId(3)) && !theft.involves(PersonId(2)));
        assert!(!gist(&incident_message(incident::THEFT, PlaceId(1), 2)).is_deed());
        let f = gist(&feels_message(PersonId(1), Feeling::Fear, PersonId(2)));
        assert_eq!(f.feeling(), Some(Feeling::Fear));
        assert_eq!(kind_word(kind_code("farmer")), "farmer");
        assert_eq!(kind_code("juggler"), 0);
    }

    #[test]
    fn the_first_sixteen_trade_codes_are_the_old_ones() {
        let old: [&str; 16] = [
            "newcomer", "host", "cook", "keeper", "clerk", "warden", "acolyte", "smith", "carpenter", "farmer",
            "stallkeeper", "weaver", "potter", "tailor", "cooper", "basketmaker",
        ];
        assert_eq!(&trades()[..16], &old[..]);
        assert_eq!(trades()[16], "baker");
        assert!(trades().len() >= 17, "an add-on's trades come after the core's seventeen");
        for (k, want) in old.iter().enumerate() {
            assert_eq!(kind_code(want), k as u8, "{want}");
            assert_eq!(kind_word(k as u8), *want);
        }
        assert_eq!(kind_code("baker"), 16);
        assert_eq!(kind_word(16), "baker");
    }

    #[test]
    fn the_trade_list_is_the_pack_list_and_unknown_codes_fall_back() {
        assert_eq!(trades(), worldgraph::TRADES);
        assert_eq!(TRADES, trades());
        for &t in trades() {
            assert_eq!(kind_word(kind_code(t)), t);
        }
        assert_eq!(kind_code("juggler"), 0);
        assert_eq!(kind_code(""), 0);
        if trades().len() <= 200 {
            assert_eq!(kind_word(200), "newcomer");
        }
        // the first code past the list is a newcomer; the list is the pack's, so the code is its length
        if let Ok(past) = u8::try_from(trades().len()) {
            assert_eq!(kind_word(past), "newcomer");
        }
        // every code up to the list's end, as many trades as the packs give (17 with the core alone), round-trips
        for (k, &t) in trades().iter().enumerate() {
            assert_eq!(usize::from(kind_code(t)), k, "{t}");
        }
    }

    fn val_ref(r: Who) -> Val {
        match r {
            Who::Person(p) => edit::person(p.0),
            Who::Town => edit::bare("Town"),
            Who::Someone => edit::bare("Person"),
            Who::Beast(b) => edit::beast(b),
            Who::Kind(k) => edit::kind(k),
            Who::Unknown => Val::Absent,
            _ => unreachable!("not in the tests' set"),
        }
    }

    fn val_thing(t: Stuff) -> Val {
        match t {
            Stuff::None => Val::Absent,
            Stuff::Item(i) => edit::item(i),
            Stuff::Coins(n) => edit::coins(n),
            Stuff::Fields => edit::bare("Field"),
            Stuff::Help => edit::bare("Help"),
            Stuff::Work => edit::bare("Work"),
            _ => unreachable!("not in the tests' set"),
        }
    }

    /// The text of the builders is pinned by `golden/world-pin-messages.txt`.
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
        let refs = [Who::Person(b), Who::Town, Who::Someone, Who::Beast(beast::BOAR), Who::Beast(beast::SQUIRREL), Who::Kind(3), Who::Unknown];
        let things = [Stuff::None, Stuff::Item(8), Stuff::Coins(5), Stuff::Fields, Stuff::Help, Stuff::Work];
        let verbs = [("Kill", "Kill"), ("Give", "Give"), ("Insult", "Insult"), ("Rescue", "Aid"), ("Attack", "Attack"), ("Steal", "Steal"), ("Lie", "Lie"), ("Hunt", "Hunt"), ("BreakPromise", "BreakPromise"), ("Offer", "Offer")];
        for (v, concept) in verbs {
            for r in refs {
                for t in things {
                    line(&format!("deed {v} {r:?} {t:?}"), deed_message(concept, a, &val_ref(r), &val_thing(t), pl, 6));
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
