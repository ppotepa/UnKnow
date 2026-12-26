//! How a speaker words what the message leaves open, as data: the setting of a speaker, its idiom, the style and manner of a line
//! and the forms of a word. The words themselves stay in `english`.

use crate::acts::Act;
use crate::marks::Daypart;
use crate::mcl::{Certainty, Ent, Manner};
use crate::speech_plan::{Analysis, Reading, Utterance};

/// Which cultural variant of a greeting and of an item word the speaker uses (organic speech,
/// packet K1b). The default, all zeros, is the plain wording.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct Variation {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Even: the usual word; odd: a synonym of the lexicon where there is one (flour, timber).
    pub item: u8,
    /// The speaker's own turns of phrase (packet OD); the default is the plain wording. Only the composer words them.
    pub idiom: Idiom,
    /// The speaker's language profile (6L3, 6L4); the default is the full speaker, which changes no line.
    pub profile: crate::mcl::profile::Profile,
}

/// How many surface forms a statement, greeting or request has (form 0 is the plain wording).
pub const PHRASES: u32 = 12;

/// How a speaker words things that the message leaves open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setting {
    /// 0 the usual greeting; 1 "greetings"; 2 "hello"; 3 "hey".
    pub greeting: u8,
    /// Odd: the second word of an item that has one (timber).
    pub item: u8,
    /// The part of the day, for greetings and farewells.
    pub daypart: Option<Daypart>,
    /// The name of the person spoken to.
    pub addressee: Option<String>,
    /// The speaker's own turns of phrase (packet OD); all zeros is the plain wording.
    pub idiom: Idiom,
    /// The speaker's language profile (6L3); the default is the full speaker.
    pub profile: crate::mcl::profile::Profile,
    /// The place where the line is said (`LanguageContext::here`): that place is "here", any other "there".
    pub here: Option<u32>,
}

/// A speaker's idiolect: an index for each of the places where a wording is the speaker's own. Zero is
/// the usual wording everywhere; the wordings are read by the reader (`idiom_wordings_read_back`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Idiom {
    /// A filler before a statement: 0 none, 1 "well", 2 "hm", 3 "um", 4 "er".
    pub opener: u8,
    /// A word for yes (plain and warm speech): 0 "yes", 1 "sure", 2 "of course", 3 "certainly", 4 "agreed".
    pub yes: u8,
    /// A word for no: 0 "no", 1 "nope", 2 "no thanks", 3 "no way", 4 "not really".
    pub no: u8,
    /// A way to thank: 0 "thank you", 1 "thanks", 2 "thanks a lot", 3 "thank you kindly", 4 "many thanks".
    pub thanks: u8,
    /// A way to take leave: 0 "goodbye", 1 "bye", 2 "take care", 3 "farewell", 4 "see you", 5 "so long".
    pub farewell: u8,
    /// 1: the speaker hedges as "I believe" where the plain wording says "I think".
    pub hedge: u8,
    /// A formal speaker, who says every word whole. The voice's own: no register and no mood touches it.
    pub formal: bool,
}

// The wording a speaker varies, from `languages/en/variation/wording.ron`: `GREETINGS`, `OPENERS`, `ITEM_SYNONYMS`,
// `SAFE_SYNONYMS` and `IDIOM_SIZES` (how many wordings each place of an idiom has).
use crate::concepts::Concept;
include!(concat!(env!("OUT_DIR"), "/variation.rs"));

/// Who the speaker, the addressee and others are, for pronouns: an entity's sex if known.
pub struct Who<'a> {
    pub speaker: &'a Ent,
    pub addressee: &'a Ent,
    pub sex: &'a dyn Fn(&Ent) -> Option<bool>,
    /// The name of an entity the message names only by a description ("the name of the speaker"): the
    /// world knows it, the message does not.
    pub name: &'a dyn Fn(&Ent) -> Option<String>,
}

/// A world that names no one: the name of a description is then a gap.
pub fn nobody(_: &Ent) -> Option<String> {
    None
}

/// The four forms of a manner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speech {
    Whole,
    Short,
    Broken,
    Cut,
}

/// The form a manner asks for. Cut off beats broken (restarted), and broken beats short, which beats
/// whole: a manner that is both cut off and broken is cut off.
pub fn speech(m: Manner) -> Speech {
    if m.cut_off {
        Speech::Cut
    } else if m.broken {
        Speech::Broken
    } else if m.brevity > 0 {
        Speech::Short
    } else {
        Speech::Whole
    }
}

/// The whole manner: brevity 0, not broken, not cut off. Its register is set by the caller.
pub const WHOLE: Manner = Manner { register: crate::mcl::Register::Plain, brevity: 0, broken: false, cut_off: false };

/// One candidate address found in a line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Vocative {
    /// The name or description as written, without the call or the punctuation.
    pub phrase: String,
    /// At the start of its sentence (else at the end).
    pub at_start: bool,
}

/// How the text is written. Later packets add fields (manner, register).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// Whether speech contractions are written: "don't", "I'm", "they've".
    pub contract: bool,
}

/// The forms of a verb.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum VerbForm {
    Base,
    Third,
    Past,
    Participle,
    Ing,
}

/// The forms of a noun.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NounForm {
    Singular,
    Plural,
}


/// The analysis of a fragment: a bare clarification with no content.
pub fn fragment() -> Analysis {
    Analysis::from_reading(Reading { utt: Utterance { act: Act::Clarify, content: None, cue: None }, confidence: 80, certainty: Certainty::Sure })
}

/// Why a message is not worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    /// No construction serves the act with this shape of message.
    NoConstruction(crate::mcl::Act),
    /// The lexicon has no English word for the concept.
    NoWord(crate::mcl::Concept),
    /// An event holds a proposition as an argument (a clause inside an event), which is not written yet.
    TwoPropositions,
    /// Something not written yet, in a few words.
    Unsupported(&'static str),
}
