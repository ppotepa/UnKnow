//! `English` as `Speaking`: each method delegates to the function its doc names.

use crate::concepts::Concept;
use crate::english::{lead, reference};
use crate::mentions::Mention;
use crate::response::Leaving;
use crate::speech_plan::Utterance;
use crate::verdict::Trouble;

impl crate::bridge::Speaking for crate::english::port::English<'_> {
    fn note_mentions(&self, records: &mut Vec<Mention>, u: &Utterance) {
        reference::note(records, u)
    }
    fn note_people(&self, records: &mut Vec<Mention>, line: &str, people: &[(u32, &str)]) {
        reference::note_people(records, line, people)
    }
    fn parting(&self, thanks: bool) -> &'static str {
        lead::parting(thanks)
    }
    fn woken(&self) -> &'static str {
        lead::woken()
    }
    fn prompt(&self) -> &'static str {
        lead::prompt()
    }
    fn closing(&self) -> &'static str {
        lead::closing()
    }
    fn returned(&self, question: &str, topic: Option<Concept>) -> String {
        lead::returned(question, topic)
    }
    fn leaving(&self, why: Leaving) -> &'static str {
        lead::leaving(why)
    }
    fn trouble_question(&self, t: &Trouble, line: &str) -> Option<String> {
        // A word asked about is a whole word of the line as typed: a span that cuts one names nothing.
        if let crate::english::graph::verdict::Kind::Unknown { span, .. } = &t.kind {
            if !crate::english::clarify::on_boundaries(line, *span) {
                return None;
            }
        }
        crate::english::graph::verdict::question(t, line)
    }
}
