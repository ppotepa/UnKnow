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
        crate::english::graph::verdict::question(t, line)
    }
}
