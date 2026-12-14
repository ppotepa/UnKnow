//! Writing a frame as one line: with ids to be read back, or with names to be read.

use crate::frame::{Frame, Mode};
use crate::names::Names;
use crate::parts::{Ref, Thing, When, Where};
use crate::verb::{Role, Verb};

const COMPASS: [&str; 8] = [
    "north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest",
];

impl Ref {
    /// The id spelling: `someone`, `kind3`, `P12`, `beast0`, `town`,
    /// `some-beast`, `unspecified`.
    pub fn spell(self) -> String {
        match self {
            Ref::Unknown => "unknown".into(),
            Ref::Someone => "someone".into(),
            Ref::Kind(k) => format!("kind{k}"),
            Ref::Person(p) => format!("P{}", p.0),
            Ref::Beast(b) => format!("beast{b}"),
            Ref::Town => "town".into(),
            Ref::SomeBeast => "some-beast".into(),
            Ref::Unspecified => "unspecified".into(),
        }
    }

    fn named(self, n: &dyn Names) -> String {
        match self {
            Ref::Unknown | Ref::Someone => "someone".into(),
            Ref::Kind(k) => n.kind(k),
            Ref::Person(p) => n.person(p),
            Ref::Beast(b) => n.beast(b),
            Ref::Town => "the town".into(),
            Ref::SomeBeast => "an animal".into(),
            Ref::Unspecified => "something".into(),
        }
    }
}

impl Where {
    fn spell(self) -> String {
        match self {
            Where::Unknown => "unknown".into(),
            Where::Outside => "outside".into(),
            Where::InTown => "intown".into(),
            Where::Wild(d) => format!("wild{d}"),
            Where::Near(p) => format!("near(p{})", p.0),
            Where::At(p) => format!("at(p{})", p.0),
        }
    }

    fn named(self, n: &dyn Names) -> String {
        match self {
            Where::Unknown => String::new(),
            Where::Outside => "outside the town".into(),
            Where::InTown => "in town".into(),
            Where::Wild(d) => format!("in the wild to the {}", COMPASS[usize::from(d % 8)]),
            Where::Near(p) => format!("near {}", n.place(p)),
            Where::At(p) => format!("at {}", n.place(p)),
        }
    }
}

impl When {
    fn spell(self) -> String {
        match self {
            When::Unknown => "unknown".into(),
            When::LongAgo => "longago".into(),
            When::Lately => "lately".into(),
            When::About(d) => format!("about(d{d})"),
            When::Day(d) => format!("d{d}"),
        }
    }

    fn named(self) -> String {
        match self {
            When::Unknown => String::new(),
            When::LongAgo => "long ago".into(),
            When::Lately => "lately".into(),
            When::About(d) => format!("around day {d}"),
            When::Day(d) => format!("on day {d}"),
        }
    }
}

impl Thing {
    fn spell(self) -> String {
        match self {
            Thing::None => "none".into(),
            Thing::Item(k) => format!("item{k}"),
            Thing::Coins(n) => format!("coins{n}"),
            Thing::Fields => "fields".into(),
            Thing::Stores => "stores".into(),
            Thing::Help => "help".into(),
            Thing::Work => "work".into(),
            Thing::Feeling(k) => format!("feeling{k}"),
        }
    }

    fn named(self, n: &dyn Names) -> String {
        match self {
            Thing::None => String::new(),
            Thing::Item(k) => n.item(k),
            Thing::Coins(c) => format!("{c} coins"),
            Thing::Fields => "the fields".into(),
            Thing::Stores => "the stores".into(),
            Thing::Help => "help".into(),
            Thing::Work => "work".into(),
            Thing::Feeling(k) => n.feeling(k),
        }
    }
}

impl Verb {
    /// The past phrase, and the word before the patient ("" when the patient
    /// is the direct object, and so comes before the thing).
    fn phrase(self) -> (&'static str, &'static str) {
        match self {
            Verb::Attack => ("attacked", ""),
            Verb::Flee => ("fled", "from"),
            Verb::Kill => ("killed", ""),
            Verb::Hunt => ("hunted", ""),
            Verb::Steal => ("stole", "from"),
            Verb::Give => ("gave", "to"),
            Verb::Rescue => ("rescued", ""),
            Verb::Insult => ("insulted", ""),
            Verb::Lie => ("lied", "to"),
            Verb::BreakPromise => ("broke a promise", "to"),
            Verb::Trespass => ("trespassed", ""),
            Verb::Quarrel => ("quarrelled", "with"),
            Verb::Fright => ("frightened", ""),
            Verb::Ruin => ("ruined", ""),
            Verb::Feel => ("felt", "about"),
            Verb::Owe => ("owes", "to"),
            Verb::Need => ("needs", ""),
            Verb::Offer => ("offered", "to"),
            Verb::Seek => ("seeks", "from"),
            Verb::Dwell => ("was found", ""),
        }
    }
}

impl Frame {
    /// One line of ids that `parse` reads back exactly. Roles that say
    /// nothing are left out.
    pub fn spell(&self) -> String {
        let mut args: Vec<String> = Vec::new();
        let mut add = |role: Role, absent: bool, v: String| {
            if !absent {
                args.push(format!("{}:{v}", role.name()));
            }
        };
        add(Role::Agent, self.is_absent(Role::Agent), self.agent.spell());
        add(Role::Patient, self.is_absent(Role::Patient), self.patient.spell());
        add(Role::Thing, self.is_absent(Role::Thing), self.thing.spell());
        add(Role::Place, self.is_absent(Role::Place), self.place.spell());
        add(Role::Time, self.is_absent(Role::Time), self.time.spell());
        let body = format!("{}({})", self.verb.name(), args.join(" "));
        match self.mode {
            Mode::Fact => body,
            Mode::Not => format!("not({body})"),
            Mode::Maybe => format!("maybe({body})"),
            Mode::Wants(r) => format!("wants({} {body})", r.spell()),
            Mode::Asks(role) => format!("ask({} {body})", role.name()),
            Mode::AsksIf => format!("askif({body})"),
        }
    }

    /// One line of short words for people to read, for example
    /// "beast 0 attacked person 12 near place 4 on day 61". An unknown agent
    /// reads as "someone".
    pub fn spell_named(&self, n: &dyn Names) -> String {
        let (phrase, prep) = self.verb.phrase();
        let patient = if self.is_absent(Role::Patient) { String::new() } else { self.patient.named(n) };
        let thing = self.thing.named(n);
        let mut words = vec![self.agent.named(n), phrase.to_string()];
        if prep.is_empty() {
            words.extend([patient, thing]);
        } else {
            words.push(thing);
            if !patient.is_empty() {
                words.extend([prep.to_string(), patient]);
            }
        }
        words.extend([self.place.named(n), self.time.named()]);
        let body = words.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
        match self.mode {
            Mode::Fact => body,
            Mode::Not => format!("not so: {body}"),
            Mode::Maybe => format!("perhaps: {body}"),
            Mode::Wants(r) => format!("{} wants: {body}", r.named(n)),
            Mode::Asks(role) => format!("asks {}: {body}", role.name()),
            Mode::AsksIf => format!("asks whether: {body}"),
        }
    }
}
