//! The instruction set: fifteen operations, each with one exact effect and no free text.

use know::claim::Claim;
use kernel::PersonId;
use talk::{Act, Tone};
use world::items::Item;
use world::{Frame, Mode, Names, Ref, Skill, Thing, When, Where};

/// One part of how a person stands toward another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bond {
    Familiarity,
    Liking,
    Trust,
}

/// One part of tension.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strand {
    Anxiety,
    Irritability,
    Suspicion,
}

/// One operation. Amounts are in points: relation points from -100 to 100,
/// percent for tension, confidence and rumour strength.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Op {
    /// The deciding mind answers with an act, a tone and perhaps a topic. `SAY tell warm steal(...)`
    Say { act: Act, tone: Tone, topic: Option<Frame> },
    /// `from` states a frame to `to`, who takes it as `know::Minds::tell` decides. `TELL edda you steal(...)`
    Tell { from: PersonId, to: PersonId, claim: Frame },
    /// Moves the confidence of a belief already held. `BELIEVE edda steal(...) -15`
    Believe { who: PersonId, claim: Frame, by: i8 },
    /// Moves one part of a relation. `REL edda you trust +6`
    Relate { from: PersonId, to: PersonId, bond: Bond, by: i8 },
    /// Moves one part of a person's tension. `TENSE edda irritability +4`
    Tense { who: PersonId, strand: Strand, by: i8 },
    /// Moves the strength of a frame in the town's talk. `RUMOUR steal(...) +6`
    Rumour { claim: Frame, by: i8 },
    /// A person stores what they just saw or underwent. `REMEMBER edda insult(agent:you patient:edda place:at(p2) time:d0)`
    Remember { who: PersonId, claim: Frame },
    /// The deciding mind ends the talk. `END`
    End,
    /// Moves `n` of an item from one holder to another. `GIVE edda you bread 1`
    Give { from: PersonId, to: PersonId, item: Item, n: u16 },
    /// Moves coins from one purse to another. `PAY you edda 5`
    Pay { from: PersonId, to: PersonId, n: u32 },
    /// A person uses an item: eats or drinks it, wields it or wears it. `USE you draught`
    Use { who: PersonId, item: Item },
    /// A person used a skill well and moves toward growing it. `PRACTISE you charm`
    Practise { who: PersonId, skill: Skill },
    /// A person loses health, as from a beast's tusk. `WOUND you 12`
    Wound { who: PersonId, by: u8 },
    /// A person takes `n` of an item from the land, as from a beast they killed. `TAKE you meat 4`
    Take { who: PersonId, item: Item, n: u16 },
    /// A person puts `n` of an item into the town's common store. `STORE you meat 2`
    Store { from: PersonId, item: Item, n: u16 },
}

/// An item in one short token.
pub fn item_word(i: Item) -> &'static str {
    match i {
        Item::Knife => "knife",
        Item::Spear => "spear",
        Item::Bow => "bow",
        Item::Jerkin => "jerkin",
        Item::Coat => "coat",
        Item::Draught => "draught",
        Item::Tonic => "tonic",
        Item::Bread => "bread",
        Item::Meat => "meat",
        Item::Hide => "hide",
    }
}

fn skill_word(s: Skill) -> &'static str {
    match s {
        Skill::Read => "read",
        Skill::Speak => "speak",
        Skill::Charm => "charm",
        Skill::Guile => "guile",
        Skill::Grit => "grit",
        Skill::Lore => "lore",
    }
}

pub(crate) fn act_word(a: Act) -> String {
    a.name().replace(' ', "-")
}

fn tone_word(t: Tone) -> &'static str {
    match t {
        Tone::Plain => "plain",
        Tone::Warm => "warm",
        Tone::Firm => "firm",
        Tone::Sly => "sly",
    }
}

const COMPASS: [&str; 8] = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];

/// A word as one token: spaces joined by dashes, lower case.
fn token(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase()
}

fn spell_ref(r: Ref, n: &dyn Names) -> String {
    match r {
        Ref::Unknown => "unknown".into(),
        Ref::Someone => "someone".into(),
        Ref::SomeBeast => "some-beast".into(),
        Ref::Unspecified => "unspecified".into(),
        Ref::Kind(k) => format!("a-{}", token(&n.kind(k))),
        Ref::Person(p) => token(&n.person(p)),
        Ref::Beast(b) => token(&n.beast(b)),
        Ref::Town => "town".into(),
    }
}

fn spell_thing(t: Thing, n: &dyn Names) -> String {
    match t {
        Thing::None => "none".into(),
        Thing::Item(i) => token(&n.item(i)),
        Thing::Coins(c) => format!("{c}-coins"),
        Thing::Fields => "fields".into(),
        Thing::Stores => "stores".into(),
        Thing::Help => "help".into(),
        Thing::Work => "work".into(),
        Thing::Feeling(f) => token(&n.feeling(f)),
    }
}

fn spell_where(w: Where, n: &dyn Names) -> String {
    match w {
        Where::Unknown => "unknown".into(),
        Where::Outside => "outside".into(),
        Where::InTown => "intown".into(),
        Where::Wild(d) => format!("wild-{}", COMPASS[usize::from(d % 8)]),
        Where::Near(p) => format!("near({})", token(&n.place(p))),
        Where::At(p) => format!("at({})", token(&n.place(p))),
    }
}

fn spell_when(t: When) -> String {
    match t {
        When::Unknown => "unknown".into(),
        When::LongAgo => "longago".into(),
        When::Lately => "lately".into(),
        When::About(d) => format!("about(d{d})"),
        When::Day(d) => format!("d{d}"),
    }
}

/// A frame in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say
/// nothing are left out; a mode other than fact wraps the frame, as in
/// `not(...)`, `maybe(...)`, `wants(edda kill(...))`, `ask(agent attack(...))`.
pub fn spell_frame(f: &Frame, n: &dyn Names) -> String {
    spell_view(f, n)
}

/// A claim spelled with names: the text of its view, as `spell_frame` gives it.
pub fn spell_claim(c: &Claim, n: &dyn Names) -> String {
    spell_view(c.view(), n)
}

fn spell_view(f: &Frame, n: &dyn Names) -> String {
    let mut args: Vec<String> = Vec::new();
    if f.agent != Ref::Unknown {
        args.push(format!("agent:{}", spell_ref(f.agent, n)));
    }
    if f.patient != Ref::Unknown {
        args.push(format!("patient:{}", spell_ref(f.patient, n)));
    }
    if f.thing != Thing::None {
        args.push(format!("thing:{}", spell_thing(f.thing, n)));
    }
    if f.place != Where::Unknown {
        args.push(format!("place:{}", spell_where(f.place, n)));
    }
    if f.time != When::Unknown {
        args.push(format!("time:{}", spell_when(f.time)));
    }
    let body = format!("{}({})", f.verb.name(), args.join(" "));
    match f.mode {
        Mode::Fact => body,
        Mode::Not => format!("not({body})"),
        Mode::Maybe => format!("maybe({body})"),
        Mode::Wants(r) => format!("wants({} {body})", spell_ref(r, n)),
        Mode::Asks(role) => format!("ask({} {body})", role.name()),
        Mode::AsksIf => format!("askif({body})"),
    }
}

impl Bond {
    pub fn word(self) -> &'static str {
        match self {
            Bond::Familiarity => "familiarity",
            Bond::Liking => "liking",
            Bond::Trust => "trust",
        }
    }
}

impl Strand {
    pub fn word(self) -> &'static str {
        match self {
            Strand::Anxiety => "anxiety",
            Strand::Irritability => "irritability",
            Strand::Suspicion => "suspicion",
        }
    }
}

impl Op {
    /// `Say`, its topic stored as the claim's view.
    pub fn say(act: Act, tone: Tone, topic: Option<&Claim>) -> Op {
        Op::Say { act, tone, topic: topic.map(|c| *c.view()) }
    }

    pub fn tell(from: PersonId, to: PersonId, claim: &Claim) -> Op {
        Op::Tell { from, to, claim: *claim.view() }
    }

    pub fn believe(who: PersonId, claim: &Claim, by: i8) -> Op {
        Op::Believe { who, claim: *claim.view(), by }
    }

    pub fn rumour(claim: &Claim, by: i8) -> Op {
        Op::Rumour { claim: *claim.view(), by }
    }

    pub fn remember(who: PersonId, claim: &Claim) -> Op {
        Op::Remember { who, claim: *claim.view() }
    }

    /// The claim of `Tell`, `Believe`, `Rumour` and `Remember`; the topic of `Say`.
    pub fn claim(&self) -> Option<Claim> {
        match self {
            Op::Say { topic, .. } => topic.as_ref().map(Claim::from_frame),
            Op::Tell { claim, .. } | Op::Believe { claim, .. } | Op::Rumour { claim, .. } | Op::Remember { claim, .. } => {
                Some(Claim::from_frame(claim))
            }
            _ => None,
        }
    }

    /// The one-line spelling for the log, with names from `n`.
    pub fn spell(&self, n: &dyn Names) -> String {
        let name = |p: PersonId| token(&n.person(p));
        match *self {
            Op::Say { act, tone, topic } => {
                let topic = topic.map_or(String::new(), |c| format!(" {}", spell_claim(&Claim::from_frame(&c), n)));
                format!("SAY {} {}{}", act_word(act), tone_word(tone), topic)
            }
            Op::Tell { from, to, claim } => format!("TELL {} {} {}", name(from), name(to), spell_claim(&Claim::from_frame(&claim), n)),
            Op::Believe { who, claim, by } => format!("BELIEVE {} {} {:+}", name(who), spell_claim(&Claim::from_frame(&claim), n), by),
            Op::Relate { from, to, bond, by } => format!("REL {} {} {} {:+}", name(from), name(to), bond.word(), by),
            Op::Tense { who, strand, by } => format!("TENSE {} {} {:+}", name(who), strand.word(), by),
            Op::Rumour { claim, by } => format!("RUMOUR {} {:+}", spell_claim(&Claim::from_frame(&claim), n), by),
            Op::Remember { who, claim } => format!("REMEMBER {} {}", name(who), spell_claim(&Claim::from_frame(&claim), n)),
            Op::End => "END".to_string(),
            Op::Give { from, to, item, n } => format!("GIVE {} {} {} {}", name(from), name(to), item_word(item), n),
            Op::Pay { from, to, n } => format!("PAY {} {} {}", name(from), name(to), n),
            Op::Use { who, item } => format!("USE {} {}", name(who), item_word(item)),
            Op::Practise { who, skill } => format!("PRACTISE {} {}", name(who), skill_word(skill)),
            Op::Wound { who, by } => format!("WOUND {} {}", name(who), by),
            Op::Take { who, item, n } => format!("TAKE {} {} {}", name(who), item_word(item), n),
            Op::Store { from, item, n } => format!("STORE {} {} {}", name(from), item_word(item), n),
        }
    }
}
