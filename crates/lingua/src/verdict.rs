//! What is right or wrong with a line, as data: the slot a line stops at and the trouble with it. The verdict that holds them
//! stays in `english::graph::verdict`.

/// The slot a line stops at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Subject,
    Verb,
    Predicate,
    Noun,
    AfterPrep,
    Complement,
    Other,
}

/// What is the trouble with a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The line stops at an open slot. `said` are its words as written; `verb` and `need` are the verb and
    /// the roles it needs, when the slot is the object of a verb.
    Open { slot: Slot, said: Vec<String>, verb: Option<String>, need: Option<String> },
    /// A word the grammar cannot place, by the class its slot needs.
    Unknown { span: (usize, usize), class: String },
    /// A word the grammar does not expect here.
    Unexpected { span: (usize, usize), expected: Vec<String> },
}

/// The trouble, and whether the reader is sure of it (a certain trouble replaces a reading that is not sure).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    pub kind: Kind,
    pub certain: bool,
}
