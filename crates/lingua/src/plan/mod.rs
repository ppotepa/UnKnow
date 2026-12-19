//! The clause plan and the trait of a language module (docs/lingua.md section 8.1).
//!
//! A language is a module of constant tables behind [`Language`]. Only MCL, the plan and text
//! cross the trait; every notion of a language (determiners, pronoun codes, prepositions) stays
//! inside its own module, as `english::plan` keeps them.

use crate::mcl::{Context, Manner, Message, Role};

pub mod turn;

pub use turn::TurnReadings;

/// One grounded interpretation of a span. Alternatives can share a span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub source: std::ops::Range<usize>,
    pub meaning: Message,
    /// Confidence on a scale from 0 to 100.
    pub confidence: u8,
}

/// A limitation in a reading, with offsets into the original input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    Unknown(std::ops::Range<usize>),
    ClassOnly(std::ops::Range<usize>),
    Unsupported(std::ops::Range<usize>),
    Conversion(std::ops::Range<usize>),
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
}

pub struct ClarificationWords {
    pub text: String,
    pub clause: bool,
    pub asks: bool,
}

/// The application-facing boundary. Language-specific clause plans stay
/// inside an adapter. Readers describe meaning without authorising actions.
pub trait LanguagePort {
    fn read(&self, text: &str, context: &Context) -> Readings;
    fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording>;

    /// Word a live reply, or defer when the adapter lacks its turn settings.
    fn word_in_turn(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
        self.word(message, context, manner)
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
