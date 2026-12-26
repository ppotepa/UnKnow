//! What a villager remembers, asked about: "Did I ask you about apples?", "What did I ask you?", "Did you see me
//! today?", "Did you sell me bread?", "Have we met before?", "Do you remember me?", and the rest of the past:
//! "Where did you see me?", "Who did you see today?", "Did you see Alta today?", "Who bought bread today?", "How much
//! did I pay?", "Do I owe you anything?", "Was I here yesterday?", "How often do I come here?", and the statements
//! about a shared past ("You sold me bread yesterday.") (docs/lingua.md 18.3, 18.4 and 19, FOUNDATION decisions 58
//! and 59). The answer is read from the records of events only (`crate::memory`), never made up: a record that is
//! not there is a "No, I don't think so.", and the wording of a record that is there follows how sure the holder is
//! (`lead::recalled`, `lead::recalled_when`, `lead::recalled_where`, `lead::recalled_who`, `lead::confirmed`,
//! `lead::often_said`).
//!
//! The question is the message the reader makes of the line (`speech::heard`): `speaker` is the asker and
//! `addressee` is the one asked. The plan returned carries the meaning (an acceptance or a refusal with the
//! certainty of the wording); [`said`] gives the line itself, which replaces the composer's text at delivery.
use std::collections::BTreeSet;

use kernel::{GameTime, PersonId, PlaceId};
use lingua::response::Recall;
use lingua::say::Say;
use lingua::acts::Act;
use lingua::marks::{Certainty, Register};
use lingua::speech_plan::{LanguageContext, SpeechPlan};
use lingua::mcl::{legend, Act as MAct, Concept as MConcept, Ent, Message, Node, NodeId, Role};

use super::Said;
use crate::memory::{self, Cue, Kind, Memory, Profile, When};
use crate::speech::Ground;
use world::PlaceKind;

pub struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    /// The hour the question was heard: the days a time word names ("today", "yesterday", "this morning") are those of
    /// this hour, whenever the answer is given (`when.rs`). `now` stays the hour of the answer.
    pub heard: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub memory: &'a Memory,
    /// When the talk now going on began.
    pub since: Option<GameTime>,
    pub last_question: Option<u64>,
    /// The record of the asker's last statement or promise of this talk.
    pub last_told: Option<u64>,
    /// The record of the asker's last line of this talk, of any act.
    pub last_heard: Option<u64>,
    /// Whether "Why did you refuse?" is answered from the decisions remembered (`Organic.basis`).
    pub basis: bool,
    /// Whether the resident has said something in this talk before the question.
    pub said: bool,
}

/// A question about who: of the people seen, of those at a kind of place, of the buyers of a thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Crowd {
    Saw,
    At,
    Bought,
}

/// What the question is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Shape {
    /// "Did you see me today?", "Where was Alta this morning?": `who` is seen by the one asked.
    See(PersonId),
    /// "I saw you at the well.": the one asked was seen, and keeps no record of it.
    SeenBy,
    /// "Did we talk yesterday?", "Have we met before?", "Did we quarrel?".
    Together,
    /// A named third party. An absent talk is inconclusive, even if they are familiar.
    Encounter(PersonId),
    /// "Did I ask you about apples?", "What did I tell you?".
    Line,
    /// A nested question about the name this visitor supplied.
    QuotedName,
    /// "Did you sell me bread?", "When did I buy bread?", "How much did I pay?".
    Trade,
    /// "Do you remember me?".
    Remember(PersonId),
    /// "Who did you see today?", "Who was at the market this morning?", "Who bought bread today?".
    Crowd(Crowd),
    /// "Do I owe you anything?".
    Owe,
    /// "How often do I come here?": the place; none when the question says only "here", which is where the one asked is.
    Often(Option<u32>),
}

/// What is asked of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Wants {
    /// Whether it happened.
    Whether,
    /// When it happened.
    When,
    /// What it was.
    What,
    /// Where it happened.
    Where,
    /// How much was paid.
    How,
    /// Who it was (the answer of a [`Crowd`]).
    Who,
}

/// The time a question names, as a hard range of days and a soft part of the day.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Named {
    Today,
    Yesterday,
    Part(u16, u16),
}

/// A question read as far as the memory answers it.
struct Want {
    shape: Shape,
    event: &'static str,
    wants: Wants,
    time: Option<Named>,
    /// The concepts the record should hold: the theme of a sale, the topic of a line.
    mentions: Vec<MConcept>,
    /// The kind of place named ("at the market").
    place: Option<MConcept>,
    /// The place named by its own id ("here").
    at: Option<u32>,
    /// Whether the one asked did it (for a sale): the record then is `did`, else `got`.
    by_me: bool,
    /// A statement, not a question: the answer is `lead::confirmed`.
    assert: bool,
    /// The count a statement gives of the goods ("two loaves").
    stated: Option<u16>,
    stated_coins: Option<u32>,
    /// "What did I ask you first?": the oldest record, not the likeliest.
    first: bool,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(id.0 as usize)
}

fn role_node(m: &Message, r: Role) -> Option<&Node> {
    match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| node(m, *id)),
        _ => None,
    }
}

/// The two who talk, and how a name in the line is taken for a person.
#[derive(Clone, Copy)]
struct Pair<'a> {
    me: PersonId,
    asker: PersonId,
    resolve: &'a dyn Fn(&str) -> Option<PersonId>,
}

/// The person a role is: the asker, the one asked, or one named by the world's id or by a name of the line.
fn person(w: Pair, m: &Message, n: Option<&Node>) -> Option<PersonId> {
    let Node::En(ent) = n? else { return None };
    person_entity(w, m, ent)
}

fn person_entity(w: Pair, m: &Message, ent: &Ent) -> Option<PersonId> {
    match ent {
        Ent::Speaker => Some(w.asker),
        Ent::Addressee => Some(w.me),
        Ent::Person(p) => Some(PersonId(*p)),
        Ent::Name(k) => (w.resolve)(m.names.get(usize::from(*k))?),
        _ => None,
    }
}

/// A question about the listener's age is encoded as `Have(agent, Year, asked)`.
fn age_question(m: &Message) -> bool {
    if m.act != MAct::AskWh {
        return false;
    }
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
    let current_or_unspecified = matches!(attrs.tense, None | Some((lingua::mcl::Tense::Now, None)));
    !attrs.negative
        && current_or_unspecified
        && !roles.iter().any(|(r, _)| matches!(r, Role::Time | Role::Until))
        && legend::name_of(*concept) == "Have"
        && matches!(
            role_node(m, Role::Theme),
            Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false }))
                if legend::name_of(*concept) == "Year" && qualities.is_empty()
        )
        && is_asked(role_node(m, Role::Amount))
}

/// The `Have` relation must concern the one this resident answered, not merely a message containing a year.
fn asked_about_listener_age(who: Pair, m: &Message) -> bool {
    age_question(m)
        && person(who, m, role_node(m, Role::Agent)) == Some(who.me)
        && person_entity(who, m, &m.addressee) == Some(who.me)
}

/// A stored question has its listener in the message header, even after the exchange-local roles are retained.
fn asked_about_addressee_age(m: &Message) -> bool {
    if !age_question(m) {
        return false;
    }
    match (role_node(m, Role::Agent), &m.addressee) {
        (Some(Node::En(Ent::Addressee)), _) => true,
        (Some(Node::En(Ent::Person(agent))), Ent::Person(addressee)) => agent == addressee,
        _ => false,
    }
}

/// The concepts a node describes (the thing itself and what it belongs to).
fn concepts(m: &Message, n: Option<&Node>, out: &mut Vec<MConcept>) {
    if let Some(Node::En(Ent::Desc { concept, of, .. })) = n {
        out.push(*concept);
        if let Some(of) = of {
            concepts(m, node(m, *of), out);
        }
    }
}

fn is_asked(n: Option<&Node>) -> bool {
    matches!(n, Some(Node::En(Ent::Asked)))
}

fn named_time(n: Option<&Node>) -> Result<Option<Named>, ()> {
    match n {
        None => Ok(None),
        Some(Node::En(Ent::Desc { concept, .. })) => match legend::name_of(*concept) {
            "Today" => Ok(Some(Named::Today)),
            "Yesterday" => Ok(Some(Named::Yesterday)),
            "Morning" => Ok(Some(Named::Part(300, 719))),
            "Afternoon" => Ok(Some(Named::Part(720, 1079))),
            "Evening" => Ok(Some(Named::Part(1080, 1439))),
            "Night" => Ok(Some(Named::Part(0, 299))),
            _ => Err(()),
        },
        _ => Err(()),
    }
}

/// A want with nothing in it but the shape and what is asked.
fn plain(shape: Shape, event: &'static str, wants: Wants) -> Want {
    Want { shape, event, wants, time: None, mentions: Vec::new(), place: None, at: None, by_me: true, assert: false, stated: None, stated_coins: None, first: false }
}

mod wants;
#[allow(unused_imports)]
use wants::*;

mod asks;
#[allow(unused_imports)]
pub use asks::*;

/// What the holder makes of a recall: how sure, and the record when there is one worth saying.
struct Found {
    word: Recall,
    mem: Option<memory::Mem>,
}

mod remember;
#[allow(unused_imports)]
pub use remember::*;

mod lines;
#[allow(unused_imports)]
pub use lines::*;

#[cfg(test)]
mod tests;
