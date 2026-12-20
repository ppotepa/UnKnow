use super::*;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

#[test]
fn a_line_that_was_not_heard_asks_for_the_line_again() {
    for line in ["Pardon?", "Pardon me?", "Sorry?", "Come again?", "I didn't catch that.", "Sorry, I didn't hear you.", "I did not hear that."] {
        assert_eq!(repair_request(line, &cx()), Some(RepairRequest::Repeat), "{line}");
    }
}

#[test]
fn a_line_that_was_heard_and_not_taken_in_asks_for_the_same_thing_made_plainer() {
    for line in ["I don't follow.", "I don't follow you.", "I do not follow that.", "I don't get it."] {
        assert_eq!(repair_request(line, &cx()), Some(RepairRequest::Reword), "{line}");
    }
}

#[test]
fn the_two_kinds_are_two_typed_values_and_a_line_about_something_else_is_neither() {
    assert_ne!(RepairRequest::Repeat, RepairRequest::Reword);
    for line in ["Do you have bread?", "I want the bread.", "I follow the baker.", "Follow me.", "Hello.", "Sorry, I am late."] {
        assert_eq!(repair_request(line, &cx()), None, "{line}");
    }
}
