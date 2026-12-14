//! The instruction set: fifteen operations, each with one exact effect and no free text.

use kernel::PersonId;
use talk::{Act, Tone};
use world::items::Item;
use world::{Claim, DeedKind, Feeling, Skill};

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
    /// The deciding mind answers with an act, a tone and perhaps a topic. `SAY tell warm did(...)`
    Say { act: Act, tone: Tone, topic: Option<Claim> },
    /// `from` states a claim to `to`, who takes it as `know::Minds::tell` decides. `TELL edda you did(...)`
    Tell { from: PersonId, to: PersonId, claim: Claim },
    /// Moves the confidence of a belief already held. `BELIEVE edda did(...) -15`
    Believe { who: PersonId, claim: Claim, by: i8 },
    /// Moves one part of a relation. `REL edda you trust +6`
    Relate { from: PersonId, to: PersonId, bond: Bond, by: i8 },
    /// Moves one part of a person's tension. `TENSE edda irritability +4`
    Tense { who: PersonId, strand: Strand, by: i8 },
    /// Moves the strength of a claim in the town's talk. `RUMOUR did(...) +6`
    Rumour { claim: Claim, by: i8 },
    /// A person stores what they just saw or underwent. `REMEMBER edda did(you insult edda p2 d0)`
    Remember { who: PersonId, claim: Claim },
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

fn deed_word(d: DeedKind) -> &'static str {
    match d {
        DeedKind::Beating => "beating",
        DeedKind::Theft => "theft",
        DeedKind::Rescue => "rescue",
        DeedKind::Gift => "gift",
        DeedKind::BrokenPromise => "broken-promise",
        DeedKind::Insult => "insult",
        DeedKind::Lie => "lie",
        DeedKind::Hunt => "hunt",
    }
}

fn feeling_word(f: Feeling) -> &'static str {
    match f {
        Feeling::Liking => "liking",
        Feeling::Trust => "trust",
        Feeling::Contempt => "contempt",
        Feeling::Fear => "fear",
    }
}

/// A claim in one short token, such as `did(tom theft edda p3 d0)`.
pub fn spell_claim(c: &Claim, name: &dyn Fn(PersonId) -> String) -> String {
    match *c {
        Claim::Did { who, what, to, place, day } => {
            let to = to.map_or_else(|| "-".to_string(), name);
            format!("did({} {} {} p{} d{})", name(who), deed_word(what), to, place.0, day)
        }
        Claim::Feels { who, feeling, toward } => format!("feels({} {} {})", name(who), feeling_word(feeling), name(toward)),
        Claim::Happened { what, place, day } => format!("happened({} p{} d{})", what, place.0, day),
        Claim::Owes { who, to } => format!("owes({} {})", name(who), name(to)),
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
    /// The one-line spelling for the log. `name` turns an id into a short name.
    pub fn spell(&self, name: &dyn Fn(PersonId) -> String) -> String {
        match *self {
            Op::Say { act, tone, topic } => {
                let topic = topic.map_or(String::new(), |c| format!(" {}", spell_claim(&c, name)));
                format!("SAY {} {}{}", act_word(act), tone_word(tone), topic)
            }
            Op::Tell { from, to, claim } => format!("TELL {} {} {}", name(from), name(to), spell_claim(&claim, name)),
            Op::Believe { who, claim, by } => format!("BELIEVE {} {} {:+}", name(who), spell_claim(&claim, name), by),
            Op::Relate { from, to, bond, by } => format!("REL {} {} {} {:+}", name(from), name(to), bond.word(), by),
            Op::Tense { who, strand, by } => format!("TENSE {} {} {:+}", name(who), strand.word(), by),
            Op::Rumour { claim, by } => format!("RUMOUR {} {:+}", spell_claim(&claim, name), by),
            Op::Remember { who, claim } => format!("REMEMBER {} {}", name(who), spell_claim(&claim, name)),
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
