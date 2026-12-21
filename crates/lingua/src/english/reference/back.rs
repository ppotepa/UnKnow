//! An explicit pointer back to an earlier question ("About the bread you asked, it costs two coins.", "Back to the price -").
//!
//! The chart vouches for the lead-in (`back-reference-about`, `back-reference-to` of `languages/en/constructions/chart-*.ron`); this reads
//! what it points at as a typed [`BackReference`]: the topic, who asked, and the rest of the line. It decides nothing about
//! the question itself: the town keeps the open questions, picks the ones the pointer [`BackReference::points_to`] and binds
//! an answer only when exactly one is left and it has not expired (`speech/expect.rs` `bind_referred`, `lapsed`).

use super::chart;
use super::super::token::{tokenize, TK};
use super::*;
use crate::mcl::{Ent, Message, Node};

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

/// The lead-in of a line, the line cut at the first mark of punctuation that something is said after, and what is said after it.
fn cut(text: &str) -> (&str, Option<&str>) {
    let tokens = tokenize(text);
    let at = tokens.iter().enumerate().find(|(i, t)| {
        matches!(t.k, TK::Punct(',' | ':' | ';' | '-' | '.')) && tokens[i + 1..].iter().any(|n| matches!(n.k, TK::Word | TK::Num(_)))
    });
    match at {
        Some((_, t)) => (&text[..t.s], Some(text[t.e..].trim()).filter(|r| !r.is_empty())),
        None => (text, None),
    }
}

/// The constructions of the grammar that are a lead-in pointing back (`languages/en/constructions/chart-*.ron`).
const LEAD_INS: [&str; 2] = ["back-reference-about", "back-reference-to"];

/// What the parse of a lead-in holds in its typed slots: the words under the topic slot (`o`) and, when the construction has
/// one, under the asker slot (`a`). Nothing is read by position or by the word.
struct Slots {
    topic: Vec<String>,
    asker: Option<Vec<String>>,
}

/// The slots of the chart's parse of a lead-in as one of the two constructions; none when the chart accepts it as neither.
fn slots_of(lead: &str) -> Option<Slots> {
    chart::picked(&format!("{lead}."), &LEAD_INS, |_, tree, words| {
        let topic = chart::said_under(tree, words, "o")?;
        Some(Slots { topic, asker: chart::said_under(tree, words, "a") })
    })
}

/// The pointer a line makes back to an earlier question, or none when the line has no such lead-in. Needs the reader's grammar to
/// accept the lead-in as one of the two constructions, and a topic it can name (a known noun group or a name). The topic and the
/// asker are the words of the construction's own slots, read as arguments; the lead-in is not sliced by position.
pub fn back_reference(text: &str, cx: &LanguageContext) -> Option<BackReference> {
    let (lead, rest) = cut(text);
    let lead = lead.trim().trim_end_matches(|c: char| c.is_ascii_punctuation() || c == '\u{2014}' || c == '\u{2013}' || c == '\u{2026}' || c.is_whitespace());
    let slots = slots_of(lead)?;
    // a construction with no asker slot ("Back to the price") does not say who asked; one with it names the asker as an argument
    let asker = match slots.asker.as_deref().map(|said| super::super::read::arg_of_text(said, cx)) {
        None => Asker::Unsaid,
        Some(Some(Arg::Addressee)) => Asker::Listener,
        Some(Some(Arg::Speaker)) => Asker::Speaker,
        Some(_) => return None,
    };
    let topic = super::super::read::arg_of_text(&slots.topic, cx)?;
    matches!(topic, Arg::Thing { .. } | Arg::Name(_)).then_some(())?;
    Some(BackReference { topic, asker, rest: rest.map(str::to_string) })
}

impl BackReference {
    /// Whether an earlier question is about the topic: an entity of that concept or name in it, its event of that concept, or, for
    /// "the price", an amount it asks for. Only typed parts of the message count; the words of the question are not looked at.
    /// The caller passes the questions that are open, and decides who asked and whether the question has expired.
    pub fn points_to(&self, asked: &Message) -> bool {
        match &self.topic {
            Arg::Thing { concept, .. } => {
                let topic = concept.mcl();
                let price = *concept == Concept::Price;
                asked.nodes.iter().any(|n| match n {
                    Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => *concept == topic,
                    Node::Ev { concept, roles, .. } => {
                        *concept == topic || (price && roles.iter().any(|(r, _)| *r == crate::mcl::Role::Amount))
                    }
                    _ => false,
                })
            }
            Arg::Name(name) => asked.names.iter().any(|n| n.eq_ignore_ascii_case(name)),
            _ => false,
        }
    }
}

#[cfg(test)]
mod back_tests;
