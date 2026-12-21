//! The candidate meaning of "What happened to the bread?" (`Form::TaskOutcome`, card B05D follow-up of I2).
//!
//! The family answer (`Family::TaskOutcome`) decides what is said; this is the reading the line is held as: a question for what
//! happened (`Concept::Happen`, the thing asked) to the good. It carries no deed and no frame, so nothing binds to it, but unlike
//! the bare fragment it is a typed question of its own: the reader's own tests (`independent`, attention) see what it asks about.

use lingua::acts::{Act, Wh};
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Det};
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Content, Reading, Utterance};

/// "What happened to `good`?" as an analysis of one reading.
pub(super) fn task_outcome(good: Concept) -> Analysis {
    let mut content = Content::new(Concept::Happen);
    content.thing = Arg::Thing { concept: good, det: Det::The, referent: None };
    Analysis::from_reading(Reading {
        utt: Utterance { act: Act::AskWh(Wh::What), content: Some(content), cue: None },
        confidence: 80,
        certainty: Certainty::Sure,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outcome_of_an_errand_is_a_typed_question_about_the_good_and_not_the_bare_fragment() {
        let a = task_outcome(Concept::Bread);
        let first = a.readings.first().expect("one reading");
        assert_eq!(first.utt.act, Act::AskWh(Wh::What));
        let content = first.utt.content.as_ref().expect("a content, which the bare fragment lacks");
        assert_eq!(content.pred, Concept::Happen);
        assert!(matches!(content.thing, Arg::Thing { concept: Concept::Bread, .. }));
        assert_eq!(a.sentences.len(), 1);
        assert!(lingua::english::moves::fragment().readings[0].utt.content.is_none());
        // the good is what tells two questions apart
        let other = task_outcome(Concept::Salt);
        assert_ne!(other.readings[0].utt.content.as_ref().map(|c| c.thing.clone()), Some(content.thing.clone()));
    }
}
