//! The dialogue recipes as a reading of the graph reader (round R3). Written by reading the source; not compiled or run.

use super::dialogue_read::read;
use crate::english::{dialogue, speech, LanguageContext};
use crate::mcl::{Act, Message};

/// Switches the message switch of the dialogue read on for a test and back to the default at its end.
struct Messages(bool);
impl Messages {
    fn set(on: bool) -> Messages {
        let was = dialogue::message_on();
        dialogue::set_message(on);
        Messages(was)
    }
}
impl Drop for Messages {
    fn drop(&mut self) {
        dialogue::set_message(self.0);
    }
}

fn message_of(line: &str) -> Option<Message> {
    let a = read(line, &LanguageContext::everything())?;
    Some(speech::heard(a.readings.first()?).0)
}

#[test]
fn a_line_only_the_dialogue_grammar_reads_is_a_graph_reading_with_the_message_of_its_recipe() {
    let _on = Messages::set(true);
    let m = message_of("Any jobs available?").expect("the dialogue recipe reads the line");
    assert_eq!(m.act, Act::AskIf);
    let crate::mcl::Node::Ev { concept, .. } = &m.nodes[0] else { panic!("no event at the root: {}", m.spell()) };
    let concept = crate::mcl::legend::name_of(*concept);
    assert_eq!(concept, "Exist");
}

#[test]
fn a_line_whose_construction_has_no_recipe_gives_no_graph_reading() {
    let _on = Messages::set(true);
    assert!(message_of("What was the last thing?").is_none(), "story navigation has no message");
}

#[test]
fn with_the_message_switch_off_the_dialogue_gives_no_graph_reading() {
    let _off = Messages::set(false);
    assert!(message_of("Any jobs available?").is_none());
}
