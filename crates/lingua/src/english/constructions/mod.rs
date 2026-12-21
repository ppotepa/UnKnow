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
pub(crate) mod joined;
pub mod read;
mod register;
mod simple;
pub mod spoken;
mod voice;
pub mod errors;

pub use voice::{Idiom, Setting, IDIOM_SIZES};
pub(in crate::english) use simple::with_recipient_after_to;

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
use crate::mcl::{Act, Concept, Ent, Message};

/// What is said: a fixed formula ("Hello.", "Thank you."), a clause, or a sentence whose words
/// [`joined`] has put in order (a fronted if clause, a list, an infinitive), already capitalised and
/// with its full stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Formula(&'static str),
    Clause(Clause),
    Text(String),
}

/// Who the speaker, the addressee and others are, for pronouns: an entity's sex if known.
pub struct Who<'a> {
    pub speaker: &'a Ent,
    pub addressee: &'a Ent,
    pub sex: &'a dyn Fn(&Ent) -> Option<bool>,
    /// The name of an entity the message names only by a description ("the name of the speaker"): the
    /// world knows it, the message does not.
    pub name: &'a dyn Fn(&Ent) -> Option<String>,
}

/// A world that names no one: the name of a description is then a gap.
pub fn nobody(_: &Ent) -> Option<String> {
    None
}

/// Why a message is not worded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gap {
    /// No construction serves the act with this shape of message.
    NoConstruction(Act),
    /// The lexicon has no English word for the concept.
    NoWord(Concept),
    /// An event holds a proposition as an argument (a clause inside an event), which is not written yet.
    TwoPropositions,
    /// Something not written yet, in a few words.
    Unsupported(&'static str),
}

/// A joined construction (packet 4L8): the act it is said under and an example, at level B1.
const fn cons_joined(id: &'static str, act: Act, example: &'static str) -> Construction {
    Construction { id, act, level: "B1", example }
}

/// One construction: the act it serves and the shape of its proposition, as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Construction {
    pub id: &'static str,
    pub act: Act,
    pub level: &'static str,
    pub example: &'static str,
}

const fn cons(id: &'static str, act: Act, level: &'static str, example: &'static str) -> Construction {
    Construction { id, act, level, example }
}

/// One construction for each act, in the order of `Act::ALL`; then the joined constructions (packet
/// 4L8), each with the act it is said under. With the switch `realize::set_from_grammar` on, a row of the
/// grammar with `direction both|output` speaks its meaning first; the entries of this table that no such row
/// covers are `spoken::without_row()`, and they stay the only speaker of those messages.
pub const CONSTRUCTIONS: &[Construction] = &[
    cons("greet", Act::Greet, "A1", "Hello."),
    cons("farewell", Act::Farewell, "A1", "Goodbye."),
    cons("thank", Act::Thank, "A1", "Thank you."),
    cons("apologise", Act::Apologise, "A1", "Sorry."),
    cons("introduce", Act::Introduce, "A1", "My name is Anna."),
    cons("praise", Act::Praise, "A2", "Well done."),
    cons("comfort", Act::Comfort, "A2", "Do not worry."),
    cons("tease", Act::Tease, "B1", "Just kidding."),
    cons("insult", Act::Insult, "A2", "Get lost."),
    cons("exclaim", Act::Exclaim, "A2", "Oh! The bread is good."),
    cons("assert", Act::Assert, "A1", "I have bread."),
    cons("report", Act::Report, "A1", "He eats bread."),
    cons("confirm", Act::Confirm, "A1", "Yes. I have bread."),
    cons("deny", Act::Deny, "A1", "I don't have bread."),
    cons("correct", Act::Correct, "A2", "No. The bread is good."),
    cons("warn", Act::Warn, "A2", "Be careful. The river is dangerous."),
    cons("announce", Act::Announce, "A2", "The bread costs two coins."),
    cons("doubt", Act::Doubt, "A2", "He does not have the axe."),
    cons("ask-wh", Act::AskWh, "A1", "Where is the inn?"),
    cons("ask-if", Act::AskIf, "A1", "Do you have bread?"),
    cons("clarify", Act::Clarify, "A2", "What do you mean?"),
    cons("request", Act::Request, "A2", "Can you give me bread?"),
    cons("order", Act::Order, "A1", "Give me bread."),
    cons("permit", Act::Permit, "A2", "You can come."),
    cons("forbid", Act::Forbid, "A2", "Do not come."),
    cons("advise", Act::Advise, "B1", "You should see the baker."),
    cons("invite", Act::Invite, "A2", "Come to the inn."),
    cons("dismiss", Act::Dismiss, "A2", "Go away."),
    cons("threaten", Act::Threaten, "B1", "You will regret it."),
    cons("insist", Act::Insist, "B1", "I insist."),
    cons("offer", Act::Offer, "B1", "I can help you."),
    cons("promise", Act::Promise, "A2", "I will bring bread."),
    cons("propose", Act::Propose, "A2", "We could build a wall."),
    cons("accept", Act::Accept, "A1", "Yes."),
    cons("refuse", Act::Refuse, "A1", "No."),
    cons("cancel", Act::Cancel, "A2", "Never mind."),
    cons("not-understood", Act::NotUnderstood, "A2", "I don't follow."),
    cons_joined("and", Act::Assert, "I am tired and I need a bed."),
    cons_joined("or", Act::Assert, "I have bread or I have flour."),
    cons_joined("list", Act::Assert, "I have bread, I have flour, and I have an axe."),
    cons_joined("because", Act::Assert, "I am tired because I ate bread."),
    cons_joined("so-that", Act::Assert, "I come so that I can eat bread."),
    cons_joined("before", Act::Assert, "I eat bread before I go."),
    cons_joined("after", Act::Assert, "I go after I eat bread."),
    cons_joined("while", Act::Assert, "I eat bread while I stay."),
    cons_joined("if-open", Act::Assert, "If you come, I will stay."),
    cons_joined("if-unlikely", Act::Assert, "If you came, I would stay."),
    cons_joined("if-counter", Act::Assert, "If you had come, I would have stayed."),
    cons_joined("not-because", Act::Assert, "The bread is not ready because the baker is tired."),
    cons_joined("says-that", Act::Assert, "She says that the shop is ready."),
    cons_joined("said-that", Act::Report, "She said that the shop was ready."),
    cons_joined("knows-that", Act::Assert, "She knows that the shop is ready."),
    cons_joined("believes-that", Act::Assert, "She believes that the shop is ready."),
    cons_joined("not-says", Act::Assert, "She doesn't say that the shop is ready."),
    cons_joined("wants-to", Act::Assert, "She wants to go."),
    cons_joined("wants-you-to", Act::Assert, "She wants you to go."),
];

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

const fn shape(act: Act, lead: &'static str, bare: &'static str, kind: Kind) -> Shape {
    Shape { act, lead, bare, kind, modal: None, future: false, negate: false, we: false }
}

/// The shape of every act, in the order of `Act::ALL`.
pub(super) fn shapes() -> Vec<Shape> {
    use Act as A;
    let mut v = vec![
        shape(A::Greet, "", "Hello.", Kind::Formula),
        shape(A::Farewell, "", "Goodbye.", Kind::Formula),
        shape(A::Thank, "", "Thank you.", Kind::Formula),
        shape(A::Apologise, "", "Sorry.", Kind::Formula),
        shape(A::Introduce, "", "Nice to meet you.", Kind::Statement),
        shape(A::Praise, "", "Well done.", Kind::Statement),
        shape(A::Comfort, "", "Do not worry.", Kind::Statement),
        shape(A::Tease, "", "Just kidding.", Kind::Statement),
        shape(A::Insult, "", "Get lost.", Kind::Statement),
        shape(A::Exclaim, "Oh!", "Oh!", Kind::Statement),
        shape(A::Assert, "", "", Kind::Statement),
        shape(A::Report, "", "", Kind::Statement),
        shape(A::Confirm, "Yes.", "Yes.", Kind::Statement),
        shape(A::Deny, "", "No.", Kind::Statement),
        shape(A::Correct, "No.", "No.", Kind::Statement),
        shape(A::Warn, "Be careful.", "Be careful.", Kind::Statement),
        shape(A::Announce, "", "Listen.", Kind::Statement),
        shape(A::Doubt, "", "Really?", Kind::Statement),
        shape(A::AskWh, "", "", Kind::Wh),
        shape(A::AskIf, "", "", Kind::YesNo),
        shape(A::Clarify, "", "What do you mean?", Kind::YesNo),
        shape(A::Request, "", "", Kind::YesNo),
        shape(A::Order, "", "", Kind::Command),
        shape(A::Permit, "", "You can.", Kind::Statement),
        shape(A::Forbid, "", "No.", Kind::Command),
        shape(A::Advise, "", "Take care.", Kind::Statement),
        shape(A::Invite, "", "Come in.", Kind::Command),
        shape(A::Dismiss, "", "Go away.", Kind::Formula),
        shape(A::Threaten, "", "You will regret it.", Kind::Statement),
        shape(A::Insist, "", "I insist.", Kind::Statement),
        shape(A::Offer, "", "", Kind::Statement),
        shape(A::Promise, "", "", Kind::Statement),
        shape(A::Propose, "", "Let's go.", Kind::Statement),
        shape(A::Accept, "", "Yes.", Kind::Statement),
        shape(A::Refuse, "", "No.", Kind::Statement),
        shape(A::Cancel, "", "Never mind.", Kind::Formula),
        shape(A::NotUnderstood, "", "I don't follow.", Kind::Formula),
    ];
    for s in &mut v {
        match s.act {
            A::Deny => s.negate = true,
            A::Request => s.modal = Some(Modal::Can),
            A::Order | A::Invite => s.modal = Some(Modal::Must),
            A::Forbid => {
                s.negate = true;
                s.modal = Some(Modal::Must);
            }
            A::Permit | A::Offer => s.modal = Some(Modal::Can),
            A::Advise => s.modal = Some(Modal::Should),
            A::Promise => s.future = true,
            A::Refuse => {
                s.negate = true;
                s.future = true;
            }
            A::Propose => {
                s.modal = Some(Modal::Could);
                s.we = true;
            }
            A::Threaten => s.future = true,
            _ => {}
        }
    }
    v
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

/// The text of the pieces in a register (packet 4L9).
pub fn say_in(m: &Message, who: &Who, style: Style, reg: Register) -> Result<String, Gap> {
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
