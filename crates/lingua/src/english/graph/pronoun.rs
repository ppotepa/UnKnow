//! The pronoun a construction could not give a thing for.

use super::classes::Word;
use crate::english::{Arg, Content};

/// The pronoun of a line whose thing the talk does not give: the message has it as unknown, and the content says which word it
/// was, as the older reader does, so that it is asked for or filled from the talk. Only a line with one such word says which.
pub(super) fn point_back(c: &mut Content, words: &[Word]) {
    let third = |w: &Word| match w.text.as_str() {
        "him" | "he" => Some(0),
        "she" => Some(1),
        "it" => Some(2),
        "them" => Some(3),
        _ => None,
    };
    let mut said = words.iter().filter_map(third);
    let (Some(k), None) = (said.next(), said.next()) else { return };
    let subject = words.iter().any(|w| matches!(w.text.as_str(), "he" | "she"));
    let slots = if subject { vec![&mut c.agent] } else { vec![&mut c.thing, &mut c.patient] };
    let mut open: Vec<_> = slots.into_iter().filter(|a| **a == Arg::Unknown).collect();
    if let [one] = open.as_mut_slice() {
        **one = Arg::Third(k);
    }
}
