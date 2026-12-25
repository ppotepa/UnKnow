//! The calls of the speaking side of speech/ (lane T1 of B16-B18), each the neutral form of one `english` function.

use crate::concepts::Concept;
use crate::mentions::Mention;
use crate::response::Leaving;
use crate::speech_plan::Utterance;
use crate::verdict::Trouble;

pub trait Speaking {
    /// Adds what the utterance mentions to the records, newest first (`english::reference::note`).
    fn note_mentions(&self, records: &mut Vec<Mention>, u: &Utterance);
    /// Adds the people of the town a line names, read or not (`english::reference::note_people`).
    fn note_people(&self, records: &mut Vec<Mention>, line: &str, people: &[(u32, &str)]);
    /// The line that parts a talk, thanked or not (`english::lead::parting`).
    fn parting(&self, thanks: bool) -> &'static str;
    /// What a resident woken at night says (`english::lead::woken`).
    fn woken(&self) -> &'static str;
    /// The prompt to a question left unanswered (`english::lead::prompt`).
    fn prompt(&self) -> &'static str;
    /// The closing of a question that stays unanswered (`english::lead::closing`).
    fn closing(&self) -> &'static str;
    /// A cut-off question taken up again, led by its topic (`english::lead::returned`).
    fn returned(&self, question: &str, topic: Option<Concept>) -> String;
    /// The line that ends a talk, with its reason (`english::lead::leaving`).
    fn leaving(&self, why: Leaving) -> &'static str;
    /// The question that asks for what a trouble lacks, when it names one (`english::graph::verdict::question`).
    fn trouble_question(&self, t: &Trouble, line: &str) -> Option<String>;
}
