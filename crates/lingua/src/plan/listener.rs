//! What a listener's reading of a line gives besides the turn graph (packet L06, stage 2).
//!
//! [`ListenerReading`] is the neutral replacement for the pair `(TurnReadings, english::Analysis)` that the older
//! `read_listener` handed over (removed in packet B02C). The hints name only what is unclear about the line, in
//! neutral terms (spans of the text and MCL roles); no language's own syntax crosses the port. [`ListenerView`] is
//! what the port is given about the listener: the same neutral terms, borrowed (contract C2).

use super::TurnReadings;
use crate::concepts::Concept;
use crate::mcl::{Message, Role};
use std::ops::Range;

/// What is unclear about a line for one listener: the notions the town needs to ask about it, with no
/// reading attached.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerHints {
    /// Spans of words the listener does not understand.
    pub unknown: Vec<Range<usize>>,
    /// Spans of words known only by their class, so that no reply commits to what rests on them.
    pub class_only: Vec<Range<usize>>,
    /// Roles the best reading needs and does not have.
    pub missing: Vec<Role>,
    /// What was caught of a line with no reading. None when the line was read, or when nothing was caught.
    pub partial: Option<Partial>,
}

/// What a listener catches of a line it cannot read: what is named in it and whom it is about. No role is guessed and no message made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Partial {
    /// The line asks something.
    pub asks: bool,
    /// The question word of the fragment carries the role of a place.
    pub asks_where: bool,
    /// The question word of the fragment carries the role of a person (who does, or to whom).
    pub asks_who: bool,
    /// The question word asks the manner ("how"): of a place, with the speaker in it, that is the way there.
    pub asks_how: bool,
    pub about_addressee: bool,
    pub about_speaker: bool,
    /// The concepts of the words the lexicon holds, with their spans, in the order of the line.
    pub concepts: Vec<(Concept, Range<usize>)>,
    pub names: Vec<(String, Range<usize>)>,
    /// The qualities said, with their spans. They are no concepts of the lexicon.
    pub qualities: Vec<(crate::marks::Quality, Range<usize>)>,
}

/// What a line that was not followed still holds that can be asked about: its things and names in the order said, and the
/// deeds named, with whether the one asked is spoken of. Words of the lexicon and the dictionary only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Caught {
    pub things: Vec<CaughtThing>,
    pub deeds: Vec<crate::concepts::Concept>,
    pub about_you: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaughtThing {
    /// As it is asked back: "The well", "My work", "Horses", "Venner Farm".
    pub asked: String,
    /// "What about them?" rather than "it".
    pub them: bool,
    /// Set for a name: whether it is known is for the one who listens to say.
    pub name: Option<String>,
    /// It stands after a preposition ("for my pony"), or is a kind of place: the line is less likely about it.
    pub after: bool,
    pub place: bool,
}

impl ListenerHints {
    pub fn is_empty(&self) -> bool {
        self.unknown.is_empty() && self.class_only.is_empty() && self.missing.is_empty() && self.partial.is_none()
    }
}

/// What the adapter did with a line, as far as another reader may be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// The adapter gave at least one turn.
    Read,
    /// The adapter covers the line and gave no turn: a gap, or a search cut short, is its answer. No other reader
    /// is asked in its place.
    Refused,
    /// The adapter does not cover this kind of line at all (no turn, and no gap but a `Gap::Conversion`): another reader
    /// may be asked, and the adapter's own attached reading, if any, stays.
    PassedOn,
}

/// What an adapter keeps beside its reading for its own consumers (the English adapter keeps its `Analysis`).
/// It is no part of what a reading is: two readings are equal whatever they carry, and nothing neutral looks inside.
#[derive(Clone, Default)]
pub struct Attachment(Option<std::sync::Arc<dyn std::any::Any + Send + Sync>>);

impl Attachment {
    pub fn of<T: std::any::Any + Send + Sync>(value: T) -> Self {
        Self(Some(std::sync::Arc::new(value)))
    }

    /// The attached value, when there is one of type `T`.
    pub fn get<T: std::any::Any>(&self) -> Option<&T> {
        self.0.as_deref()?.downcast_ref()
    }

    /// Whether nothing is attached.
    pub fn is_empty(&self) -> bool {
        self.0.is_none()
    }
}

impl std::fmt::Debug for Attachment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(if self.0.is_some() { "Attachment(..)" } else { "Attachment(none)" })
    }
}

impl PartialEq for Attachment {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Attachment {}

/// A line read for one listener: the graph of the adapter and the hints about what is unclear.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerReading {
    pub turns: TurnReadings,
    pub hints: ListenerHints,
    /// The adapter's own working, for its consumers; empty for an adapter that keeps none.
    pub attached: Attachment,
}

impl ListenerReading {
    /// Whether the adapter read the line, refused it, or passed it on. It read it when at least one turn has the
    /// shape of a turn. A refusal is every other answer that is an answer: gaps (but a conversion gap alone), a search cut
    /// short, or turns that none is a turn. Only an answer of nothing at all, or of a conversion gap alone, passes the
    /// line on, and nothing revives a refusal.
    pub fn standing(&self) -> Standing {
        self.turns.standing()
    }
}

impl ListenerReading {
    /// The reading with the shape its contract demands: every turn passes [`super::turn::Turn::validate_in`] for this very text, at most
    /// `MAX_TURNS` of them stay, best first. A turn that does not is dropped, never mended, and the reading says a
    /// reading may be missing (`truncated`), so that what is left is never taken for the whole answer. The hints, which
    /// name only what is unclear, are kept. Idempotent.
    pub fn checked(self, text: &str) -> Self {
        Self { turns: self.turns.checked(text), ..self }
    }
}

/// What a listener's own reading of the talk so far is made of, as the town knows it, without a word of any language.
/// The adapter turns it into its own terms; what it cannot, it names as a loss (the English adapter does: `english::port::Loss`).
///
/// Contract C2 (packet B02C).
#[derive(Clone, Copy, Debug)]
pub struct ListenerView<'a> {
    /// What the listener understands, in the order of the concepts. Empty: nothing at all. The order is the list's own.
    pub knows: &'a [Concept],
    /// What the listener can say.
    pub says: &'a [Concept],
    /// What was spoken of and may be pointed back at, most recent last.
    pub referents: &'a [ViewReferent],
    /// What was mentioned in the conversation, newest first.
    pub mentions: &'a [ViewMention],
    /// The last turn of the conversation as meaning. None: there was none, or it is not kept as meaning.
    pub prior: Option<&'a Message>,
    /// None: not known.
    pub speaker_name: Option<&'a str>,
    pub addressee_name: Option<&'a str>,
    /// None: not known, or of no matter to the line.
    pub part_of_day: Option<PartOfDay>,
    /// The place (a world id) the line is said in, for "here". When given it wins over the place of the context's
    /// `SelfRec` record; None leaves the context to say.
    pub here: Option<u32>,
    /// What the adapter itself taught or kept for this listener (ways learned, words coined, its own last utterance). The
    /// town only hands it back: nothing neutral looks inside.
    pub taught: &'a Attachment,
}

impl<'a> ListenerView<'a> {
    /// A listener of whom nothing is known: no words, nothing spoken of, nowhere in particular.
    pub fn bare(taught: &'a Attachment) -> Self {
        Self {
            knows: &[],
            says: &[],
            referents: &[],
            mentions: &[],
            prior: None,
            speaker_name: None,
            addressee_name: None,
            part_of_day: None,
            here: None,
            taught,
        }
    }
}

/// Something spoken of that a pronoun may point back at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewReferent {
    /// The world id of the person, place or thing.
    pub id: u32,
    /// What it is. None: the town has no concept for it, and an adapter whose pronouns go by concept cannot use it.
    pub concept: Option<Concept>,
    /// A person (the id is a person's) and not a place or a thing.
    pub person: bool,
    pub name: Option<String>,
}

/// What a mention is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MentionKind {
    Person,
    Place,
    Thing,
    /// A sum said without a thing.
    Price,
    /// A refusal, kept whole in [`ViewMention::said`].
    Refusal,
    /// The last question or request of the speaker, kept whole in [`ViewMention::said`].
    Asked,
}

/// One thing the conversation has mentioned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ViewMention {
    pub kind: MentionKind,
    pub concept: Concept,
    pub name: Option<String>,
    /// The world id, when it has one.
    pub id: Option<u32>,
    /// The price said of the thing.
    pub coins: Option<u32>,
    /// More than one of it was spoken of.
    pub plural: bool,
    /// The quality said of the thing ("The apple is red."), as the row of the legend that names it; none when none was said.
    /// It tells two things of one concept apart (`the red one`).
    pub quality: Option<crate::mcl::Concept>,
    /// How many lines were said since the last one that spoke of it; 0 for the last line.
    pub ago: u8,
    /// The words of a refusal, in the adapter's own form (the adapter keeps what it needs to answer "Why not?").
    pub said: Attachment,
}

/// The part of the day, for greetings and farewells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartOfDay {
    Morning,
    Afternoon,
    Evening,
    Night,
}

/// The owned form of a [`ListenerView`], for a caller that builds one from parts it does not borrow from elsewhere.
#[derive(Clone, Debug, Default)]
pub struct ListenerFacts {
    pub knows: Vec<Concept>,
    pub says: Vec<Concept>,
    pub referents: Vec<ViewReferent>,
    pub mentions: Vec<ViewMention>,
    pub prior: Option<Message>,
    pub speaker_name: Option<String>,
    pub addressee_name: Option<String>,
    pub part_of_day: Option<PartOfDay>,
    pub here: Option<u32>,
    pub taught: Attachment,
}

impl ListenerFacts {
    /// The borrowed view of these facts.
    pub fn view(&self) -> ListenerView<'_> {
        ListenerView {
            knows: &self.knows,
            says: &self.says,
            referents: &self.referents,
            mentions: &self.mentions,
            prior: self.prior.as_ref(),
            speaker_name: self.speaker_name.as_deref(),
            addressee_name: self.addressee_name.as_deref(),
            part_of_day: self.part_of_day,
            here: self.here,
            taught: &self.taught,
        }
    }
}
