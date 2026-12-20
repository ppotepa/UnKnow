//! A greeting is a formula only when it is the whole line; a request that contains one is no formula (F077).

use super::*;

#[test]
fn a_greeting_alone_is_a_formula_and_an_action_request_that_contains_one_is_not() {
    for greeting in ["Hello", "Hello!", "Good morning.", "hello there"] {
        let found = formula(greeting).unwrap_or_else(|| panic!("{greeting}: the table lists it"));
        assert_eq!(found.kind, Kind::Greeting, "{greeting}");
    }
    let requests = ["Hello, bring me bread.", "Good morning, sell me two loaves.", "Hello there, I want to buy bread.", "Bring me bread, hello."];
    for line in requests {
        assert!(formula(line).is_none(), "{line}: a line with an act after the greeting is not read whole as the greeting");
    }
    // the first words of a request are a formula of their own, which is why the line must be looked up whole
    assert!(formula("Hello").is_some() && formula("Hello, bring me bread").is_none());
}
