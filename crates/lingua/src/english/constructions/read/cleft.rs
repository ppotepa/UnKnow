//! A cleft to its plain clause (packet 5L4): "It was Bran who took the bread." and "What I need is
//! a warm bed." say that Bran took the bread and that I need a warm bed. MCL has no focus, so the
//! reading is the clause, the bench counts this as the meaning, and the emphasis is manner.
//!
//! What the cleft put forward is not thrown away (R3): [`detect`] finds the words that were put first, and
//! [`place`] puts them on a node of the move's message as a `Focus` of kind `Cleft` (`plan::turn::Marks`), beside the
//! meaning, never in it. When the words cannot be put on one node of the message, the move says so with
//! `Marks::focus_lost`: an explicit loss, not a silent one.

use super::super::super::segment::{Comp, ClauseForm, Link, Segmentation};
use super::*;
use crate::mcl::{select, Message, Role};
use crate::plan::turn::{Focus, FocusKind, Marks};

/// A cleft found in a line: the plain clause it says and the words it put first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::english) struct Cleft {
    pub text: String,
    pub focus: Vec<String>,
}

/// "it was X who ..." or "it is X that ...": X and the relative clause's words.
fn it_cleft(s: &Segmentation, r: usize) -> Option<Cleft> {
    let own = own_words(s, r);
    let lc: Vec<String> = own.iter().map(|w| w.to_lowercase()).collect();
    if lc.len() < 3 || lc[0] != "it" || !matches!(lc[1].as_str(), "was" | "is") {
        return None;
    }
    let kid = children(s, r).into_iter().find(|k| matches!(s.segments[*k].link, Link::Relative("who" | "that")))?;
    let mut words: Vec<String> = own[2..].to_vec();
    words.extend(own_words(s, kid));
    Some(Cleft { text: sentence(&words, '.'), focus: own[2..].to_vec() })
}

/// "What I need is X": the clause of "what" with X for what it asks.
fn wh_cleft(s: &Segmentation, r: usize) -> Option<Cleft> {
    let kid = children(s, r).into_iter().find(|k| s.segments[*k].as_subject && s.segments[*k].link == Link::Complement(Comp::Wh("what")))?;
    let mut clause = own_words(s, kid);
    // the clause of "what" lacks its object, which is what comes after "is"
    if clause.first().map(|w| w.to_lowercase()).as_deref() == Some("what") {
        clause.remove(0);
    }
    let own = own_words(s, r);
    let at = own.iter().position(|w| matches!(w.to_lowercase().as_str(), "is" | "was"))?;
    let focus = own[at + 1..].to_vec();
    let mut words = clause;
    words.extend(focus.iter().cloned());
    Some(Cleft { text: sentence(&words, '.'), focus })
}

fn cleft_of(s: &Segmentation) -> Option<Cleft> {
    let r = root(s)?;
    if s.segments[r].form != ClauseForm::Statement {
        return None;
    }
    it_cleft(s, r).or_else(|| wh_cleft(s, r))
}

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let text = cleft_of(s)?.text;
    let sub = ctx.sub(&text)?;
    Some(built("cleft", sub.reading.utt.clone(), sub.reading.certainty, &[&sub]))
}

/// The cleft a line is, in the first cutting that finds one.
pub(in crate::english) fn detect(text: &str, cx: &LanguageContext) -> Option<Cleft> {
    Ctx::new(text, cx).segs.iter().find_map(cleft_of)
}

/// The focus of a cleft on a node of the message read from the line, or the loss of it. The words put first are read
/// as an argument; the role of the plain clause they fill (agent, patient, thing, place) names the node of the message's
/// event. Anything else (the words are not read, they fill no role or more than one, the message has no such role) is
/// `focus_lost`.
pub(in crate::english) fn place(cleft: &Cleft, cx: &LanguageContext, meaning: &Message) -> Marks {
    let lost = Marks { focus_lost: Some(FocusKind::Cleft), ..Marks::default() };
    let ctx = Ctx::new(&cleft.text, cx);
    let (Some(arg), Some(sub)) = (arg_of_words(&cleft.focus, cx), ctx.sub(&cleft.text)) else { return lost };
    let Some(content) = sub.content() else { return lost };
    let slots = [
        (&content.agent, Role::Agent),
        (&content.patient, Role::Patient),
        (&content.thing, Role::Theme),
        (&content.place, Role::Place),
    ];
    let mut filled = slots.iter().filter(|(a, _)| **a == arg).map(|(_, r)| *r);
    let (Some(role), None) = (filled.next(), filled.next()) else { return lost };
    let Some((ev, _)) = select::root_event(meaning) else { return lost };
    let Some(crate::mcl::Node::Ev { roles, .. }) = meaning.nodes.get(usize::from(ev.0)) else { return lost };
    match roles.iter().find(|(r, _)| *r == role) {
        Some((_, node)) => Marks { focus: Some(Focus { kind: FocusKind::Cleft, node: *node }), ..Marks::default() },
        None => lost,
    }
}

#[cfg(test)]
#[path = "cleft_tests.rs"]
mod tests;
