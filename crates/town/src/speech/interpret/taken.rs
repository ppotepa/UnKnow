//! A short move with nothing in it says what the other one last held out: the answer to a question, the plan to go where told.

use super::*;
use lingua::speech_plan::{Content, Reading, Utterance};

/// What "Yes." or "No." says after a yes-or-no question of the other one (the thing asked, or its denial) and "All right."
/// after a direction (the plan to go there). None when nothing held out is taken up this way.
pub(super) fn taken_up(current: Option<&Conv>, preceding: Anchor, said: &Reading) -> Option<Analysis> {
    let refused = said.utt.act == Act::Refuse;
    let asked = current.and_then(|c| c.last.as_ref()).filter(|u| u.act == Act::AskIf).and_then(|u| u.content.as_ref());
    let (act, content) = if let Some(asked) = asked {
        let mut c = asked.clone();
        c.frame = None;
        // the one asked answers: "you" of the question is "I"
        for a in [&mut c.agent, &mut c.patient, &mut c.owner, &mut c.place, &mut c.thing, &mut c.source] {
            *a = match std::mem::replace(a, Arg::None) {
                Arg::Speaker => Arg::Addressee,
                Arg::Addressee => Arg::Speaker,
                other => other,
            };
        }
        c.neg = asked.neg != refused;
        (Act::Assert, c)
    } else {
        let Anchor::Place { destination, id, .. } = preceding else { return None };
        if refused {
            return None;
        }
        let mut c = Content::new(Concept::Go);
        c.agent = Arg::Speaker;
        c.place = Arg::Thing { concept: destination, det: lingua::marks::Det::The, referent: id };
        (Act::Promise, c)
    };
    let utt = Utterance { act, content: Some(content), cue: None };
    Some(Analysis::from_reading(Reading { utt, certainty: said.certainty, confidence: said.confidence }))
}
