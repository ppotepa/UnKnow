//! The kinds of word of talk a mark is, as data. The rows of words stay in `english::peel`.

/// What kind of word of talk a mark is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Before the line: "so", "tell me", "by the way".
    Open,
    /// "hello", "hey", "good morning" before something else.
    Greet,
    /// Who is spoken to: a name, "friend".
    Address,
    /// After the line: "then", "exactly", "if I may ask".
    Tail,
    /// "again" after a question already asked.
    Again,
    /// "..., right?": a statement to be confirmed.
    Tag,
    /// Inside the line: "actually", "the heck".
    Middle,
    /// How often: "usually", "every day".
    Often,
    /// Courtesy round the line: "could you tell me", "..., thanks".
    Soft,
    /// A word mistyped and read as a known form one slip away: `text` is the word read, `span` the word as typed.
    Slip,
}
