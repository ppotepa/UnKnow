//! What was spoken of, as data: the records of a conversation, a pointer back to an earlier question, and a request to mend the
//! talk. The readers of them stay in `english::reference`.

use crate::concepts::Concept;
use crate::marks::Quality;
use crate::say::Arg;
use crate::speech_plan::Utterance;

/// What a mention is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Person,
    Place,
    Thing,
    /// A sum said without a thing.
    Price,
    /// A refusal, kept whole in [`Mention::said`].
    Refusal,
    /// The last question or request of the speaker, kept whole in [`Mention::said`].
    Asked,
}

/// One record of what was spoken of.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Mention {
    pub kind: Kind,
    pub concept: Concept,
    pub name: Option<String>,
    pub id: Option<u32>,
    /// The price said of the thing.
    pub coins: Option<u32>,
    /// More than one of it was spoken of.
    pub plural: bool,
    /// The utterance itself, for a refusal and a kept question.
    pub said: Option<Box<Utterance>>,
    /// The quality said of the thing ("The apple is red."): what tells it from another of its concept, for "the red one"
    /// (`resolve_which_one`). None when no quality was said of it.
    pub quality: Option<Quality>,
    /// How many lines were said since the last one that spoke of it: 0 for the last line. What was spoken of in a later line is
    /// nearer to a pronoun; two things of one line are equally near.
    pub ago: u8,
}

/// How many records a context keeps.
pub const KEEP: usize = 12;

/// Who asked the question pointed back to, as the line says it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asker {
    /// "you asked": the one the line is said to.
    Listener,
    /// "I asked": the one who says the line.
    Speaker,
    /// "Back to the price": the line does not say.
    Unsaid,
}

/// A line that points back to an earlier question.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct BackReference {
    /// What the question was about: a thing of a concept ("the bread", "the price") or a name.
    pub topic: Arg,
    pub asker: Asker,
    /// What follows the lead-in, as typed (the answer or the new line), when anything does.
    pub rest: Option<String>,
}

/// What a line asks of the one who spoke the line before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RepairRequest {
    /// "Pardon?", "Sorry?", "Come again?", "I didn't catch that.": the line was not heard; say it again.
    Repeat,
    /// "I don't follow.", "I don't get it.": the line was heard and not taken in; say the same thing more plainly, or with more.
    Reword,
}
