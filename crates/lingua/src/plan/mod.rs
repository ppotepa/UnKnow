//! The clause plan and the trait of a language module (docs/lingua.md section 8.1).
//!
//! A language is a module of constant tables behind [`Language`]. Only MCL, the plan and text
//! cross the trait; every notion of a language (determiners, pronoun codes, prepositions) stays
//! inside its own module, as `english::plan` keeps them.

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
