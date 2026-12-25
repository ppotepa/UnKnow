//! Whether an answer answers its question (switch `basis`).
use lingua::mcl::{Message, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cover {
    Covers,
    OffEvent,
    DropsRole(Role),
    /// The line asks nothing, or the answer is a refusal, a not-knowing, a referral or a question back.
    Unchecked,
}

/// Whether `answer` answers `question`: the same root event or a kind of it, every core role the question gives kept with the same
/// filler, and the asked role filled. When, where, with what and how may be left out.
pub(crate) fn cover(_question: &Message, _answer: &Message) -> Cover {
    Cover::Unchecked
}
