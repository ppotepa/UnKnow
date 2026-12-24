//! The four non-answers, one constructor each. The caller sets the basis: `Inferred("nothing-held")` where nothing is
//! held (the certainty says it otherwise), `Inferred("telling")` for not told, `Inferred("word")` for a word not
//! understood, none for a line not followed.

use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Register};
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;

use super::Said;

/// "I don't know.", with the question said back where the language carries it.
pub(crate) fn not_known(question: Option<Say>, reg: Register) -> SpeechPlan {
    question.and_then(|q| q.register(reg).not_known())
        .unwrap_or_else(|| Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said())
}

/// "I would rather not say."
pub(crate) fn not_told(_reg: Register) -> SpeechPlan {
    // Always worded politely, whatever the manner of the speaker.
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()
}

/// "What do you mean, X?"
pub(crate) fn word_unknown() -> SpeechPlan {
    Say::new(Act::Clarify, Concept::Be).thing(Np::Asked).plan()
}

/// "Do you mean, ...?" where a nearest line is known, else that the line was not followed.
pub(crate) fn not_followed(nearest: Option<String>, reg: Register) -> SpeechPlan {
    // "What?" alone is no reply: a curt speaker says the plain question.
    let reg = if reg == Register::Curt { Register::Plain } else { reg };
    match nearest {
        Some(line) => Response::Means(line).plan(reg),
        None => Say::bare(Act::Clarify).register(reg).plan(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curt_speaker_still_asks() {
        assert_eq!(not_followed(None, Register::Curt).register, Register::Plain);
    }
}
