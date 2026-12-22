//! The clause plan and the trait of a language module (docs/lingua.md section 8.1).
//!
//! A language is a module of constant tables behind [`Language`]. Only MCL, the plan and text
//! cross the trait; every notion of a language (determiners, pronoun codes, prepositions) stays
//! inside its own module, as `english::plan` keeps them.

use crate::mcl::{Context, Manner, Message, Role};

pub mod listener;
pub mod turn;
#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod fixture_tests;
#[cfg(test)]
mod marks_tests;
#[cfg(test)]
mod standing_tests;
#[cfg(test)]
mod validate_tests;

pub use listener::{
    Attachment, ListenerFacts, ListenerHints, ListenerReading, ListenerView, MentionKind, PartOfDay, Standing, ViewMention,
    ViewReferent,
};
pub use turn::TurnReadings;

/// One grounded interpretation of a span. Alternatives can share a span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub source: std::ops::Range<usize>,
    pub meaning: Message,
    /// Confidence on a scale from 0 to 100.
    pub confidence: u8,
}

/// Why a search of a line stopped before it finished. A budget ran out of work (insertions, edge visits, derivations or
/// peak items); a cap stopped the enumeration (visits, depth, cycle, or the number of alternatives). Neutral: the
/// grammar's own names stay in `english::graph`, which maps them here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStop {
    Insertions,
    EdgeVisits,
    Derivations,
    PeakItems,
    Visits,
    Depth,
    Cycle,
    Alternatives,
}

/// A limitation in a reading, with offsets into the original input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    Unknown(std::ops::Range<usize>),
    ClassOnly(std::ops::Range<usize>),
    Unsupported(std::ops::Range<usize>),
    Conversion(std::ops::Range<usize>),
    /// A search stopped at its limit (`SearchStop`) over this span: nothing it found is taken as the whole answer.
    SearchLimit(std::ops::Range<usize>, SearchStop),
    Missing(Role),
    AmbiguousReference,
    AmbiguousReading(std::ops::Range<usize>),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Readings {
    pub candidates: Vec<Candidate>,
    pub gaps: Vec<Gap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wording {
    pub text: String,
    pub lost: Vec<Role>,
}

/// A part of a turn as it was really said: the wording, the graph that wording carries and whether it may still lead to a
/// deed. When the wording drops roles (`Wording::lost`), what the listener is told and remembers is `said`, never the
/// message that was planned; and when what was dropped is a term of a deal (a price, a quantity, a time, a deadline) of an
/// act that proposes or settles something, `deed` is false: the part carries no deed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Said {
    pub wording: Wording,
    /// The graph the words say.
    pub said: Message,
    pub deed: bool,
}

impl Said {
    /// The part as a move of the turn the listener hears, said for itself, with what the wording dropped marked on it
    /// (`turn::Marks::lost`), so that `TurnReadings::protects_deeds` refuses a deal that lost a term.
    pub fn as_move(&self, source: std::ops::Range<usize>) -> turn::Move {
        turn::Move {
            source,
            scope: turn::Scope::Direct,
            meaning: self.said.clone(),
            slots: Vec::new(),
            marks: turn::Marks { lost: self.wording.lost.clone(), ..turn::Marks::default() },
        }
    }
}

/// The message without the roles of its event that a language cannot say, or none when it is no longer valid.
pub fn without_roles(message: &Message, lost: &[Role]) -> Option<Message> {
    let mut out = message.clone();
    let Some(crate::mcl::Node::Ev { roles, .. }) = out.nodes.first_mut() else { return None };
    roles.retain(|(r, _)| !lost.contains(r));
    let out = out.canonical();
    out.validate().ok()?;
    Some(out)
}

/// What a part of a reply is to the part before it. It is given by the caller: a language never guesses it
/// from the order of the parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    /// The first part of the turn, or one that stands alone.
    First,
    /// Goes on from the part before, with nothing to say about how.
    Next,
    /// Stands against the part before ("But ...").
    Contrast,
    /// Says why the part before is so ("That's why ..." for a result, "Because ..." in the language's own way).
    Reason,
    /// Takes back or mends the part before ("No, ...").
    Correction,
    /// Goes back to what was said before the part before ("As I was saying, ...").
    Resume,
}

/// One part of the reply of one turn: what it says and what it is to the part before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TurnPart<'a> {
    pub message: &'a Message,
    pub link: Link,
}

/// What a listener wants clarified in a line it heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clarification<'a> {
    Word { start: usize, end: usize, class_only: bool },
    Reference,
    Alternative(&'a str),
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClarificationStyle {
    Standard,
    NameGap { variant: u64 },
    NoStock,
    /// A thing the listener knows nothing of, said as what its event asks: a holder or a place is not known.
    Unknown(Unasked),
}

/// What a line asked of a thing the listener knows nothing of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unasked {
    /// Who has it, or who sells it.
    Holder { sells: bool },
    /// Where it is.
    Place,
    /// Whether there is one here.
    Exists,
    /// What it is, or what it is like: the thing itself is not known.
    Being,
}

pub struct ClarificationWords {
    pub text: String,
    pub clause: bool,
    pub asks: bool,
}

/// The application-facing boundary. Language-specific clause plans stay
/// inside an adapter. Readers describe meaning without authorising actions.
pub trait LanguagePort {
    /// The line read for one listener: the adapter's own graph and neutral hints about what is unclear (contract C2).
    /// The default asks the adapter once (`read_turn`), has no hints and ignores the listener; it never runs another
    /// language's engine, so a refusal by an adapter stays a refusal. An adapter that overrides it answers with
    /// [`ListenerReading::checked`] for the same text, so that no turn that breaks the shape of a turn reaches a caller.
    fn read_for_listener(&self, text: &str, context: &Context, _listener: &ListenerView<'_>) -> ListenerReading {
        let read = ListenerReading { turns: self.read_turn(text, context), hints: ListenerHints::default(), attached: Attachment::default() }.checked(text);
        // the implied defaults are a property of MCL: the message of an adapter is filled as English's is
        ListenerReading { turns: read.turns.implied(), ..read }
    }

    fn read(&self, text: &str, context: &Context) -> Readings;
    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording>;

    /// Word a live reply, or defer when the adapter lacks its turn settings.
    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.word(message, context, manner)
    }

    /// Word the parts of one turn together, in order: one wording for each part, each of whole sentences, so that
    /// a listener who hears only the first has heard it whole. None when a part cannot be said. The default
    /// words each part by itself.
    fn word_turn(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Wording>> {
        parts.iter().map(|part| self.word_in_turn(part.message, context, manner)).collect()
    }

    /// [`LanguagePort::word_turn`], with for each part the graph that was really said and whether it may still lead to a
    /// deed ([`Said`]). The default takes the wordings as they are: a part whose wording lost roles is said as the message
    /// without them (none when that is no valid message), and a deal that lost a term carries no deed.
    fn word_turn_said(&self, parts: &[TurnPart<'_>], context: &Context, manner: Manner) -> Option<Vec<Said>> {
        let words = self.word_turn(parts, context, manner)?;
        parts
            .iter()
            .zip(words)
            .map(|(part, wording)| {
                let said = if wording.lost.is_empty() { part.message.clone() } else { without_roles(part.message, &wording.lost)? };
                let deed = !turn::loses_deal(part.message, &wording.lost);
                Some(Said { wording, said, deed })
            })
            .collect()
    }

    /// The text of a part led by what the part is to the part before, for a part that was worded by itself. `names`
    /// are the names the part says, which keep their capital. The default knows no such words.
    fn led(&self, text: &str, _link: Link, _names: &[String]) -> String {
        text.to_string()
    }

    /// Direct questions in the migrated families. An adapter may use a cheap local reader.
    fn read_direct(&self, text: &str, context: &Context) -> Readings {
        self.read(text, context)
    }

    /// The whole line as moves with their scope and open roles. An adapter without such a reader
    /// gives each direct reading as a turn of one move, so that lines it does not cover stay declined.
    fn read_turn(&self, text: &str, context: &Context) -> TurnReadings {
        TurnReadings::of(self.read_direct(text, context))
    }

    fn clarify(&self, _line: &str, _request: Clarification<'_>, _style: ClarificationStyle) -> Option<ClarificationWords> {
        None
    }

    /// Whether every word of `text` is a word of the language, with a meaning held for it or not. An adapter that cannot
    /// tell says no, so that the word is asked about.
    fn knows_words(&self, _text: &str) -> bool {
        false
    }

    /// Recognises the language's compatibility vocabulary for named goods without world IDs.
    fn unmodelled_goods(&self, _line: &str, _request: Clarification<'_>) -> bool {
        false
    }
}

/// The bytes of the text a plan was read from: where it starts and how long it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub start: u16,
    pub len: u16,
}

/// The trait of a language: MCL, the plan and text, and nothing else.
pub trait Language {
    /// The language's own abstract syntax: a predicate with its arguments by function.
    type Plan;
    /// MCL to a clause plan, or none when the language cannot say the message.
    fn plan(&self, m: &crate::mcl::Message, cx: &crate::mcl::Context, manner: crate::mcl::Manner) -> Option<Self::Plan>;
    /// The plan to text.
    fn words(&self, p: &Self::Plan) -> String;
    /// Text to plans, one per sentence or reading, each with the span it was read from.
    fn read(&self, text: &str, cx: &crate::mcl::Context) -> Vec<(Self::Plan, Span)>;
    /// A plan back to MCL.
    fn meaning(&self, p: &Self::Plan, cx: &crate::mcl::Context) -> crate::mcl::Message;
}
