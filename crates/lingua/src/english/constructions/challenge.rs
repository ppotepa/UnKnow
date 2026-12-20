//! The challenge of a request that rests on what the asker could not know (packet OG, docs/overmind.md#talk-and-answers):
//! "How do you know I have a pen?" (a clarifying question whose event is `Know`, agent the addressee, and
//! the clause known as its reason) and "Who told you?" (event `Tell`, patient the addressee). Both are fixed
//! formulas around one embedded clause, worded here for the four registers.

use crate::english::{Act, Arg, Concept, Content, Register};

/// Whether a line is one of the two challenges.
pub(crate) fn is_challenge(act: Act, k: &Content) -> bool {
    act == Act::Clarify && ((k.pred == Concept::Know && k.agent == Arg::Addressee && k.reason.is_some()) || (k.pred == Concept::Tell && k.patient == Arg::Addressee && k.agent == Arg::Asked))
}

/// The clause known, which the caller words ("I have a pen"), for a "how do you know" line.
pub(crate) fn known_clause(k: &Content) -> Option<&Content> {
    if k.pred == Concept::Know { k.reason.as_deref() } else { None }
}

/// The words and the mark of the challenge; `inner` is the worded clause of a "how do you know" line.
pub(crate) fn wording(k: &Content, inner: Option<&str>, reg: Register) -> Option<(String, char)> {
    if k.pred == Concept::Tell {
        let t = match reg {
            Register::Curt => "who told you",
            Register::Polite => "may i ask who told you that",
            Register::Warm | Register::Plain => "who told you that",
        };
        return Some((t.into(), '?'));
    }
    let inner = inner?;
    let t = match reg {
        Register::Curt | Register::Plain => format!("how do you know {inner}"),
        Register::Polite => format!("may i ask how you know {inner}"),
        Register::Warm => format!("oh, how do you know {inner}"),
    };
    Some((t, '?'))
}

#[cfg(test)]
mod tests {
    use crate::english::{Act, Concept, Engine, LanguageContext, LanguageEngine, Register, Utterance, SpeechPlan};
    use crate::english::say::{Np, Say};

    fn how(thing: Concept, reg: Register) -> String {
        let known = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(thing));
        let plan = Say::new(Act::Clarify, Concept::Know).agent(Np::Addressee).because(known).register(reg).plan();
        Engine.realize(&plan, &LanguageContext::everything()).text
    }

    fn who(reg: Register) -> String {
        let plan = Say::new(Act::Clarify, Concept::Tell).agent(Np::Asked).patient(Np::Addressee).register(reg).plan();
        let plan = SpeechPlan { utt: Utterance { act: Act::Clarify, ..plan.utt }, ..plan };
        Engine.realize(&plan, &LanguageContext::everything()).text
    }

    #[test]
    fn how_do_you_know_is_worded_in_four_registers() {
        assert_eq!(how(Concept::Notebook, Register::Plain), "How do you know I have a notebook?");
        assert_eq!(how(Concept::Axe, Register::Curt), "How do you know I have an axe?");
        assert_eq!(how(Concept::Axe, Register::Polite), "May i ask how you know I have an axe?");
        assert_eq!(how(Concept::Axe, Register::Warm), "Oh, how do you know I have an axe?");
    }

    #[test]
    fn who_told_you_is_worded_in_four_registers() {
        assert_eq!(who(Register::Plain), "Who told you that?");
        assert_eq!(who(Register::Curt), "Who told you?");
        assert_eq!(who(Register::Polite), "May i ask who told you that?");
    }

    #[test]
    fn the_reader_does_not_fail_on_the_challenge() {
        let cx = LanguageContext::everything();
        for line in [how(Concept::Notebook, Register::Plain), who(Register::Plain)] {
            let a = Engine.analyze(&line, &cx);
            // The reader (not touched by OG) may give no reading to the resident's challenge; it must not fail on it.
            let _ = a.readings.len();
        }
    }
}
