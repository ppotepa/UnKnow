//! `Over` as `Speaking`: English for every call.

use super::Over;
use lingua::bridge::Speaking;
use lingua::concepts::Concept;
use lingua::mentions::Mention;
use lingua::response::Leaving;
use lingua::speech_plan::Utterance;
use lingua::verdict::Trouble;

impl<P> Speaking for Over<P> {
    fn note_mentions(&self, records: &mut Vec<Mention>, u: &Utterance) { self.english.note_mentions(records, u) }
    fn note_people(&self, records: &mut Vec<Mention>, line: &str, people: &[(u32, &str)]) { self.english.note_people(records, line, people) }
    fn parting(&self, thanks: bool) -> &'static str { self.english.parting(thanks) }
    fn woken(&self) -> &'static str { self.english.woken() }
    fn prompt(&self) -> &'static str { self.english.prompt() }
    fn closing(&self) -> &'static str { self.english.closing() }
    fn returned(&self, question: &str, topic: Option<Concept>) -> String { self.english.returned(question, topic) }
    fn leaving(&self, why: Leaving) -> &'static str { self.english.leaving(why) }
    fn trouble_question(&self, t: &Trouble, line: &str) -> Option<String> { self.english.trouble_question(t, line) }
}
