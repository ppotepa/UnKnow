//! Constructions as data for simple clauses (packet 4L7, docs/lingua.md section 8.1): a message of
//! MCL with at most one proposition becomes a clause plan, or a fixed formula, for every act of the
//! legend. This is the first half of the composer's path: mind, MCL, construction, clause plan, words.
//!
//! The event concept becomes the verb (its lemma from the lexicon); its roles become functions of
//! the clause by the verb's valency; the attributes become the verb group; the speaker is "I", the
//! addressee "you" and anyone else a pronoun by the sex [`Who`] gives, or a name, or a noun group.
//! What each act does with its proposition is the table [`SHAPES`]; [`CONSTRUCTIONS`] lists one
//! construction for each act, with the level at which a learner meets it and an example.
//!
//! Joined and embedded propositions (packet 4L8) are in [`joined`]: and, or, because, the time
//! clauses, the three kinds of if, "that" clauses under says, believes and knows, and wants. The
//! speaker's attitude as a main clause ("I think ...", packet 4L9) gives a [`Gap`] in a joined
//! message, and is worded in a simple assertion.
//!
//! The register (plain, warm, curt, polite) and the wording of certainty and source (packet 4L9)
//! are in [`register`], as families of paraphrase read from the table. [`say`] and [`construct`]
//! are the plain register; [`say_in`] and [`construct_in`] take another.

pub(crate) mod challenge;
pub(crate) mod introduced;
pub(crate) mod joined;
pub mod read;
pub(in crate::english) mod set_lines;
mod register;
pub(in crate::english) mod simple;
pub mod spoken;
mod voice;
pub mod errors;

pub use voice::{Idiom, Setting, IDIOM_SIZES};
pub(in crate::english) use joined::with_merged_values;
pub(in crate::english) use simple::{recipient_after_to, with_recipient_after_to};

/// Whether no speaker's setting, merging of values or forced row stands over the composer: it words a message as it
/// does for a reader, from the message and the switches set from outside.
pub(in crate::english) fn composer_bare() -> bool {
    voice::current().is_none() && !joined::merging() && !spoken::forcing()
}

/// The verb that says an event of the legend.
pub(in crate::english) fn lemma_of(event: crate::mcl::Concept) -> Option<&'static str> {
    simple::verb_lemma(event)
}

/// Whether the line is being composed in the town's voice, which contracts only a negation ("don't"),
/// never "I'm" or "I'll".
pub fn town_voice() -> bool {
    voice::current().is_some()
}

#[cfg(test)]
mod intro_tests;
#[cfg(test)]
mod joined_tests;
#[cfg(test)]
mod register_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod b2_tests;

use super::compose::{compose, Style};
use super::plan::{Clause, Modal};
use crate::english::Register;
use crate::mcl::{Act, Message};

/// What is said: a fixed formula ("Hello.", "Thank you."), a clause, or a sentence whose words
/// [`joined`] has put in order (a fronted if clause, a list, an infinitive), already capitalised and
/// with its full stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Formula(&'static str),
    Clause(Clause),
    Text(String),
}

pub use crate::voice::{nobody, Who};

pub use crate::voice::Gap;

/// One construction: the act it serves and the shape of its proposition, as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Construction {
    pub id: &'static str,
    pub act: Act,
    pub level: &'static str,
    pub example: &'static str,
}

// The rows of the acts and the set words of the package (languages/en/formulas/acts.ron): `CONSTRUCTIONS` (one for each
// act, in the order of `Act::ALL`; then the joined constructions, each with the act it is said under), `SHAPES` and the
// wordings. With the switch `realize::set_from_grammar` on, a row of the grammar with `direction both|output` speaks its
// meaning first; the constructions that no such row covers are `spoken::without_row()`.
include!(concat!(env!("OUT_DIR"), "/acts.rs"));

/// The wording of a register among four: plain, warm, polite and curt.
fn by_register(reg: Register, words: &[&'static str; 4]) -> &'static str {
    match reg {
        Register::Plain => words[0],
        Register::Warm => words[1],
        Register::Polite => words[2],
        Register::Curt => words[3],
    }
}

/// The kind of clause an act makes of its proposition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Statement,
    YesNo,
    Wh,
    /// A command to the addressee; to anyone else a statement with "must".
    Command,
    /// No clause: the formula only.
    Formula,
}

/// What an act does with its proposition, as data.
#[derive(Clone, Debug)]
pub(super) struct Shape {
    pub act: Act,
    /// A formula said before the clause.
    pub lead: &'static str,
    /// The formula said when there is no proposition (or all there is, for a formula act).
    pub bare: &'static str,
    pub kind: Kind,
    /// The modal the act adds when the message has none.
    pub modal: Option<Modal>,
    /// The future, when the message gives no tense.
    pub future: bool,
    /// The clause is negated.
    pub negate: bool,
    /// The speaker and the addressee speak as "we".
    pub we: bool,
}

/// The shape of every act, in the order of `Act::ALL`.
pub(super) fn shapes() -> Vec<Shape> {
    SHAPES.to_vec()
}

/// The pieces of a message in the plain register: one proposition (packet 4L7) or joined and
/// embedded ones (packet 4L8).
pub fn construct(m: &Message, who: &Who, style: Style) -> Result<Vec<Piece>, Gap> {
    construct_in(m, who, style, Register::Plain)
}

/// The pieces of a message in a register (packet 4L9). Only the wording changes, never the meaning.
pub fn construct_in(m: &Message, who: &Who, style: Style, reg: Register) -> Result<Vec<Piece>, Gap> {
    // A row of the grammar that says `direction both|output` and fits the message speaks first, when the switch is on
    // (`realize::set_from_grammar`, off by default); [`CONSTRUCTIONS`] and `simple` say whatever has no such row.
    if super::realize::from_grammar() {
        if let Some(pieces) = spoken::construct(m, who, style, reg) {
            return Ok(pieces);
        }
    }
    simple::construct(m, who, style, reg)
}

/// The text of the pieces in the plain register, through `compose::compose`: the pieces in order,
/// one space between them.
pub fn say(m: &Message, who: &Who, style: Style) -> Result<String, Gap> {
    say_in(m, who, style, Register::Plain)
}

/// The text of the pieces as a speaker with a setting says it (packet 4L11): the same as [`say_in`]
/// with the greeting, the second word of an item, the part of the day and the name of the person
/// spoken to that the speaker has, and the wording of the bare acts that the town has always said.
pub fn say_set(m: &Message, who: &Who, style: Style, reg: Register, set: &Setting) -> Result<String, Gap> {
    voice::with(set, || say_in(m, who, style, reg))
}

/// The answer `m` to the question `q` by its asked part alone, in the speaker's setting.
pub(in crate::english) fn short_set(m: &Message, q: &Message, who: &Who, set: &Setting) -> Option<String> {
    voice::with(set, || with_merged_values(|| simple::short_answer(m, q, who)))
}

/// The text of the pieces in a register (packet 4L9).
pub fn say_in(m: &Message, who: &Who, style: Style, reg: Register) -> Result<String, Gap> {
    if let Some(line) = set_lines::wording(m, reg) {
        return Ok(line);
    }
    let sure = from_somebody_named(m).then(|| Message { certainty: crate::mcl::Certainty::Sure, ..m.clone() });
    let m = sure.as_ref().unwrap_or(m);
    let owned = reworded(m);
    let m = owned.as_ref().unwrap_or(m);
    let reg = if set_lines::miss(m) { Register::Plain } else { reg };
    let mut out: Vec<String> = Vec::new();
    for p in construct_in(m, who, style, reg)? {
        match p {
            Piece::Formula(f) => out.push(f.to_string()),
            Piece::Clause(c) => out.push(compose(&c, style).map_err(Gap::Unsupported)?),
            Piece::Text(t) => out.push(t),
        }
    }
    Ok(out.join(" "))
}

/// Whether the message names who it is from: then the line carries no doubt of its own.
fn from_somebody_named(m: &Message) -> bool {
    use crate::mcl::{Ent, Node, Op, Source};
    let named = |e: &Ent| matches!(e, Ent::Name(_) | Ent::Person(_));
    matches!(&m.source, Source::Told(e) if named(e))
        || matches!(m.nodes.first(), Some(Node::Op { op: Op::Says, args }) if args.first().is_some_and(|a| matches!(m.nodes.get(usize::from(a.0)), Some(Node::En(e)) if named(e))))
}

/// What a message of the town is said as where it has no words of its own: a tool that broke is its owner's ("Kana's axe
/// broke.").
fn reworded(m: &Message) -> Option<Message> {
    use crate::mcl::{legend, Ent, Node, Role};
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|x| x.0 == r).map(|x| x.1);
    let agent = role(Role::Agent)?;
    let mut out = m.clone();
    match legend::name_of(*concept) {
        "Break" => {
            let theme = role(Role::Theme)?;
            match out.nodes.get_mut(usize::from(theme.0)) {
                Some(Node::En(Ent::Desc { of, given, .. })) if of.is_none() => (*of, *given) = (Some(agent), true),
                _ => return None,
            }
            if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
                roles.retain(|r| r.0 != Role::Agent);
            }
        }
        _ => return None,
    }
    Some(out.canonical())
}
