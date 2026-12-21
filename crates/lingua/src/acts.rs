//! The acts of typed speech, as the English reader reads them, and how each maps onto MCL.
//!
//! [`Act`] is what a line does: greets, asks, offers. [`Wh`] is what a question asks for. The
//! legend of acts is `mcl::Act`; every act here maps onto one of its acts, and every question
//! word onto the role it asks for. The English act keeps its shape (`AskWh` carries the word that
//! was asked) because the reader and the realizer match on it; the core only needs the act and
//! the role.

use crate::mcl;

/// What kind of thing is being done with the words.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Greet,
    Farewell,
    Thank,
    Apologize,
    Assert,
    AskWh(Wh),
    AskIf,
    Request,
    Offer,
    Promise,
    Propose,
    Accept,
    Refuse,
    Clarify,
    Exclaim,
    /// A warning of a danger: "Watch out for the river." Its content is a `Be` clause whose agent is the danger, with a `quality` when one was said.
    Warn,
    /// "Well done.": the praise of a deed. Last in the order, so that the places of the others stay.
    Praise,
}

/// What a question asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wh {
    Who,
    What,
    Whose,
    Where,
    When,
    Why,
    HowMuch,
    HowMany,
}

impl Wh {
    /// Every question word.
    pub const ALL: [Wh; 8] = [Wh::Who, Wh::What, Wh::Whose, Wh::Where, Wh::When, Wh::Why, Wh::HowMuch, Wh::HowMany];

    /// The role of an MCL event that the question asks for (the one marked `asked`).
    pub const fn role(self) -> mcl::Role {
        match self {
            // "Who sells bread?": the doer. Once the doer is given ("Who did you meet?") the
            // content says which role is open; the word itself asks for a person in the agent's place.
            Wh::Who => mcl::Role::Agent,
            // "What do you need?": the thing the event is about.
            Wh::What => mcl::Role::Theme,
            // "Whose axe is it?": the holder, which an event reaches as the one the thing is from.
            Wh::Whose => mcl::Role::Source,
            // "Which place do you live in?": the place.
            Wh::Where => mcl::Role::Place,
            // "When do you open?": the time.
            Wh::When => mcl::Role::Time,
            // "Why did he leave?": the cause.
            Wh::Why => mcl::Role::Cause,
            // "How much is the bread?" and "How many loaves?": the amount.
            Wh::HowMuch | Wh::HowMany => mcl::Role::Amount,
        }
    }
}

impl Act {
    /// Every act, each question word counted: 16 acts and the 8 questions, 24 in all.
    pub const ALL: [Act; 24] = [
        Act::Greet,
        Act::Farewell,
        Act::Thank,
        Act::Apologize,
        Act::Assert,
        Act::AskWh(Wh::Who),
        Act::AskWh(Wh::What),
        Act::AskWh(Wh::Whose),
        Act::AskWh(Wh::Where),
        Act::AskWh(Wh::When),
        Act::AskWh(Wh::Why),
        Act::AskWh(Wh::HowMuch),
        Act::AskWh(Wh::HowMany),
        Act::AskIf,
        Act::Request,
        Act::Offer,
        Act::Promise,
        Act::Propose,
        Act::Accept,
        Act::Refuse,
        Act::Clarify,
        Act::Exclaim,
        Act::Warn,
        Act::Praise,
    ];

    /// The MCL act. Total: every English act is one of the legend's. All eight questions are the
    /// one act `AskWh`; the role asked is [`Wh::role`].
    pub const fn mcl(self) -> mcl::Act {
        match self {
            Act::Greet => mcl::Act::Greet,
            Act::Farewell => mcl::Act::Farewell,
            Act::Thank => mcl::Act::Thank,
            Act::Apologize => mcl::Act::Apologise,
            Act::Assert => mcl::Act::Assert,
            Act::AskWh(_) => mcl::Act::AskWh,
            Act::AskIf => mcl::Act::AskIf,
            Act::Request => mcl::Act::Request,
            Act::Offer => mcl::Act::Offer,
            Act::Promise => mcl::Act::Promise,
            Act::Propose => mcl::Act::Propose,
            Act::Accept => mcl::Act::Accept,
            Act::Refuse => mcl::Act::Refuse,
            Act::Clarify => mcl::Act::Clarify,
            Act::Exclaim => mcl::Act::Exclaim,
            Act::Warn => mcl::Act::Warn,
            Act::Praise => mcl::Act::Praise,
        }
    }
}

/// Whether a reading of this act, with a word known only by its class in the line, must be asked
/// about before it is answered: every act but the formulas of greeting, farewell, thanks, apology and exclamation
/// ("Cheers!"), which a class word cannot change.
pub fn rests_on_class(act: Act) -> bool {
    !matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Praise | Act::Apologize | Act::Exclaim)
}
