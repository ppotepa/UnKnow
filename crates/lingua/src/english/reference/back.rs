//! An explicit pointer back to an earlier question ("About the bread you asked, it costs two coins.", "Back to the price -").
//!
//! The chart vouches for the lead-in (`back-reference-about`, `back-reference-to` of `languages/en/grammar.txt`); this reads
//! what it points at as a typed [`BackReference`]: the topic, who asked, and the rest of the line. It decides nothing about
//! the question itself: the town keeps the open questions, picks the ones the pointer [`BackReference::points_to`] and binds
//! an answer only when exactly one is left and it has not expired (`speech/expect.rs` `bind_referred`, `lapsed`).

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

/// The pointer a line makes back to an earlier question, or none when the line has no such lead-in. Needs the reader's grammar to
/// accept the lead-in as one of the two constructions, and a topic it can name (a known noun group or a name).
pub fn back_reference(text: &str, cx: &LanguageContext) -> Option<BackReference> {
    let (lead, rest) = cut(text);
    let lead = lead.trim().trim_end_matches(|c: char| c.is_ascii_punctuation() || c == '\u{2014}' || c == '\u{2013}' || c == '\u{2026}' || c.is_whitespace());
    let shape = super::super::graph::view(&format!("{lead}."), cx).construction?;
    let words: Vec<(String, String)> = tokenize(lead).into_iter().filter(|t| matches!(t.k, TK::Word)).map(|t| (t.t, t.orig)).collect();
    let (asker, topic) = match (shape.as_str(), words.as_slice()) {
        ("back-reference-about", [(about, _), topic @ .., (who, _), (asked, _)]) if about == "about" && asked == "asked" => {
            (if who == "you" { Asker::Listener } else { Asker::Speaker }, topic)
        }
        ("back-reference-to", [(back, _), (to, _), topic @ ..]) if back == "back" && to == "to" => (Asker::Unsaid, topic),
        _ => return None,
    };
    let topic = super::super::read::arg_of_text(&topic.iter().map(|(_, o)| o.clone()).collect::<Vec<_>>(), cx)?;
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
