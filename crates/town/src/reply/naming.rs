//! Asking for a name (RAPORT A2, A3): "My name is" with no name is met with "What is your name?", a question that waits to be
//! answered by a name (`speech::expect::Open`); a common noun said to it ("Name.") is not a name, and the resident says so and
//! asks again. Every line is built with `Say` and worded by the realizer.

use super::*;
use lingua::acts::Wh;
use lingua::speech_plan::Analysis;

/// "What is your name?": the question for one role, the thing asked, so that it is kept as an open question.
pub(crate) fn ask_name(reg: Register) -> SpeechPlan {
    Say::new(Act::AskWh(Wh::What), Concept::Name).owner(Np::Addressee).thing(Np::Asked).register(reg).plan()
}

/// "It is not a name.": what a common noun is said to be when a name was asked for.
pub(crate) fn not_a_name(reg: Register, latency: u32) -> Turn {
    let no = Say::new(Act::Assert, Concept::Be).agent(Np::Third(2)).thing(Np::A(Concept::Name)).no().register(reg).plan();
    // the question is the main part: it is the one kept open for the next line
    Turn::of(vec![no, ask_name(reg)], 1, None, latency)
}

/// Whether the line is the speaker's own introduction left without its name ("My name is"): the reading says the speaker's name
/// and names none.
pub(crate) fn introduction_without_name(a: &Analysis) -> bool {
    let Some(c) = a.readings.first().filter(|r| r.utt.act == Act::Assert).and_then(|r| r.utt.content.as_ref()) else { return false };
    if c.neg {
        return false;
    }
    let name_thing = |x: &Arg| matches!(x, Arg::Thing { concept: Concept::Name, .. });
    match c.pred {
        Concept::Name => c.owner == Arg::Speaker && !matches!(c.thing, Arg::Name(_)),
        Concept::Have => c.agent == Arg::Speaker && (name_thing(&c.thing) || name_thing(&c.patient)),
        _ => false,
    }
}

#[cfg(test)]
#[path = "naming_tests.rs"]
mod tests;
