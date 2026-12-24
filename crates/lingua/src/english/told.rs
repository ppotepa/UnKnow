//! A message told on a later day than the one its day words were meant for (packet P24b).
//!
//! A message says "today", "tomorrow" or a tense with a day, counted from the day it was made. The message has
//! no hour of saying, so the day of telling is a field of the wording, not of the message: the number of days
//! between the day the words were meant and the day of telling. A day word is moved by it ("I made bread today",
//! told the next day, is "yesterday"); a thing meant for a day that has passed since is said as intended
//! ("I will sell tomorrow", told two days later, is "I was going to sell yesterday").

use crate::mcl::legend;
use crate::mcl::{Ent, Message, Modality, Node, NodeId, Role, Tense};

/// The day a word of the day stands for, counted from the day it was made.
fn day_of(name: &str) -> Option<i32> {
    match name {
        "Today" => Some(0),
        "Tomorrow" => Some(1),
        "Yesterday" => Some(-1),
        _ => None,
    }
}

/// The word for a day, or none when no word says it.
fn word_of(day: i32) -> Option<&'static str> {
    match day {
        0 => Some("Today"),
        1 => Some("Tomorrow"),
        -1 => Some("Yesterday"),
        d if d < -1 => Some("Earlier"),
        _ => None,
    }
}

/// The message as it is told `days` days after its day words were meant. The message itself when it needs no
/// change, when it names no day, or when the change would not be valid.
pub(super) fn retold(message: &Message, days: u16) -> Message {
    if days == 0 {
        return message.clone();
    }
    let mut out = message.clone();
    let mut changed = false;
    for i in 0..out.nodes.len() {
        let Node::Ev { roles, attrs, .. } = &out.nodes[i] else { continue };
        let time: Option<NodeId> = roles.iter().find(|(r, _)| *r == Role::Time).map(|(_, n)| *n);
        let named = time.and_then(|n| match out.nodes.get(usize::from(n.0)) {
            Some(Node::En(Ent::Desc { concept, count: Some(n), .. })) if legend::name_of(*concept) == "Earlier" => Some(-i32::from(*n)),
            Some(Node::En(Ent::Desc { concept, .. })) => day_of(legend::name_of(*concept)),
            _ => None,
        });
        let day = match attrs.tense {
            Some((_, Some(d))) => i32::from(d),
            _ => match named {
                Some(d) => d,
                None => continue,
            },
        };
        let old = attrs.tense.map(|(t, _)| t);
        let new = day - i32::from(days);
        let kind = if new < 0 {
            Tense::Past
        } else if new > 0 {
            Tense::Future
        } else {
            old.unwrap_or(Tense::Now)
        };
        let Ok(new_day) = i16::try_from(new) else { continue };
        let intended = old == Some(Tense::Future) && kind == Tense::Past;
        if let Node::Ev { attrs, roles, .. } = &mut out.nodes[i] {
            attrs.tense = Some((kind, Some(new_day)));
            if intended && attrs.modality == Modality::None {
                attrs.modality = Modality::Intend;
            }
            if time.is_some() && word_of(new).is_none() {
                roles.retain(|(r, _)| *r != Role::Time);
            }
        }
        if let (Some(n), Some(name)) = (time, word_of(new)) {
            if let (Some(Node::En(Ent::Desc { concept, .. })), Some(c)) = (out.nodes.get_mut(usize::from(n.0)), legend::concept(name)) {
                *concept = c;
            }
        }
        changed = true;
    }
    if !changed {
        return message.clone();
    }
    let out = out.canonical();
    if out.validate().is_ok() {
        out
    } else {
        message.clone()
    }
}
