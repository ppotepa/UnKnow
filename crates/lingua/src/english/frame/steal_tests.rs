use super::*;
use crate::english::{read, Engine, LanguageEngine};

/// The name of the event of the message the reader gives a line, and whether the line is negated.
fn event_name(line: &str) -> (String, bool) {
    let a = Engine.analyze(line, &LanguageContext::everything());
    let r = a.readings.first().unwrap_or_else(|| panic!("no reading of {line}"));
    let m = r.utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref()).unwrap_or_else(|| panic!("no message of {line}"));
    m.nodes
        .iter()
        .find_map(|n| match n {
            Node::Ev { concept, attrs, .. } => Some((legend::name_of(*concept).to_string(), attrs.negative)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no event in {line}"))
}

#[test]
fn a_theft_stays_a_theft_in_the_message_and_a_taking_stays_a_taking() {
    assert_eq!(event_name("Mara stole the bread.").0, "Steal");
    assert_eq!(event_name("Mara took the bread.").0, "Take");
}

#[test]
fn a_taking_that_is_not_a_theft_is_not_collapsed_into_one() {
    // The older reading says Steal for the theft; it is not accepted as the line's event for a taking, nor the other way.
    let cx = LanguageContext::everything();
    let stole = read::analyze_piece("Mara stole the bread.", &cx);
    let took = read::analyze_piece("Mara took the bread.", &cx);
    assert!(!collapsed(stole.readings.first().expect("a reading"), "Mara stole the bread."));
    assert!(!collapsed(took.readings.first().expect("a reading"), "Mara took the bread."));
    assert!(collapsed(took.readings.first().expect("a reading"), "Mara stole the bread."));
}
