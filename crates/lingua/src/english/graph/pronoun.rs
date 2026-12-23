//! The pronoun a construction could not give a thing for.

use super::classes::Word;
use crate::english::{Arg, Content};

/// The pronoun of a line whose thing the talk does not give: the message has it as unknown, and the content says which word it
/// was, as the older reader does, so that it is asked for or filled from the talk. Only a line with one such word says which.
pub(super) fn point_back(c: &mut Content, words: &[Word]) {
    let third = |w: &Word| match w.text.as_str() {
        "him" | "he" => Some(0),
        "she" | "her" => Some(1),
        "it" => Some(2),
        "them" => Some(3),
        _ => None,
    };
    let mut said = words.iter().filter_map(third);
    let (Some(k), None) = (said.next(), said.next()) else { return };
    let has = |said: &[&str]| words.iter().any(|w| said.contains(&w.text.as_str()));
    let slots = if has(&["he", "she"]) && c.agent == Arg::Unknown {
        vec![&mut c.agent]
    } else if has(&["it"]) {
        vec![&mut c.agent, &mut c.thing, &mut c.patient]
    } else {
        vec![&mut c.thing, &mut c.patient]
    };
    let mut open: Vec<_> = slots.into_iter().filter(|a| **a == Arg::Unknown).collect();
    let [one] = open.as_mut_slice() else { return };
    **one = Arg::Third(k);
    // "him" and "her" are persons, and a person an event is done to is its patient ("Where can I find him?")
    if has(&["him", "her"]) && c.thing == Arg::Third(k) && c.patient == Arg::None {
        c.patient = std::mem::replace(&mut c.thing, Arg::None);
    }
}
