//! A garbled age is checked back, and kept only when it is confirmed (RAPORT A4). "How old I am 42 years old" is read by no
//! reader; the number it seems to give (`Hearing::guessed_age`) is put back as a question ("You have 42 years?")
//! and a plain "yes" next turns the line into the statement of the age, which the player-facts path then keeps like any told age.
//! Nothing is stored from the guess itself.

use super::*;
use lingua::say::{Np, Say};
use lingua::concepts::Concept;
use lingua::marks::Det;
use lingua::say::Arg;
use lingua::speech_plan::{Content, Reading, Utterance};

/// "You are 42 years old?": the age the line seemed to give, asked back as a yes-or-no question about the speaker's years.
pub(super) fn check_back(years: u32, reg: Register) -> SpeechPlan {
    Say::new(Act::AskIf, Concept::Have).agent(Np::Addressee).thing(Np::Bare(Concept::Year)).qty(years).register(reg).plan()
}

/// The years an age check-back asks about, when the plan is one.
fn checked(plan: &SpeechPlan) -> Option<u32> {
    let c = plan.utt.content.as_ref()?;
    (plan.utt.act == Act::AskIf && c.pred == Concept::Have && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept: Concept::Year, .. }))
        .then_some(c.qty)
        .flatten()
}

/// Whether a reply made of `plan` as its main part is the bare acknowledgement or the bare "what?", the answers to a line nothing
/// read: those are the ones a check-back replaces. A question that names somebody ("Do you mean Ada or Bran?") or a kind
/// ("Which place do you mean?") asks something.
pub(super) fn is_blank_answer(plan: &SpeechPlan) -> bool {
    let said = crate::speech::default_tongue().said(plan).0;
    matches!(plan.utt.act, Act::Exclaim | Act::Clarify) && plan.utt.content.as_ref().is_none_or(|c| c.pred == Concept::See || c.pred == Concept::Be)
        && said.names.is_empty() && !said.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { .. })))
}

impl Chat {
    /// A plain "yes" to the resident's own age check-back is the speaker's statement of that age: the reading is replaced by
    /// `Assert Have speaker qty Year`, as `about_me` reads "I am 42 years old.".
    pub(super) fn confirm_age(&mut self, p: &mut Pending, ci: usize) {
        let Some(years) = self.convs[ci].last_said.as_ref().filter(|(who, _)| *who == p.me).and_then(|(_, plan)| checked(plan)) else { return };
        if learning::answer_of(self.tongue(), &p.line) != Some(learning::Answer::Yes) {
            return;
        }
        let mut c = Content::new(Concept::Have);
        c.agent = Arg::Speaker;
        c.qty = Some(years);
        c.thing = Arg::Thing { concept: Concept::Year, det: Det::Bare, referent: None };
        let said = Reading { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, confidence: 80, certainty: lingua::marks::Certainty::Sure };
        p.heard.readings = vec![said.clone()];
        p.heard.sentences = vec![said];
        p.heard.unknown.clear();
        p.heard.unsupported = None;
        p.reconstructed = true;
        p.understood = true;
        self.convs[ci].last_said = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_check_back_is_a_yes_or_no_question_about_the_years_and_is_read_back() {
        let plan = check_back(42, Register::Plain);
        assert_eq!(plan.utt.act, Act::AskIf);
        assert_eq!(checked(&plan), Some(42));
        assert_eq!(checked(&Say::new(Act::AskIf, Concept::Have).agent(Np::Addressee).thing(Np::Bare(Concept::Bread)).plan()), None);
    }

    #[test]
    fn only_the_blank_answers_are_replaced() {
        assert!(is_blank_answer(&Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).plan()));
        assert!(is_blank_answer(&Say::bare(Act::Clarify).plan()));
        assert!(!is_blank_answer(&check_back(42, Register::Plain)));
    }
}
