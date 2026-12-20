use super::*;
use crate::english::{read, Engine, LanguageEngine};

const SAMPLE: [&str; 8] = [
    "Do you have bread?", "I need ten coins.", "I'm going to the shop.", "Is the bridge safe?",
    "Could I buy wood?", "I can't help you.", "See you.", "Bread can't be good.",
];

#[test]
fn switched_off_the_readings_are_the_older_parsers() {
    let cx = LanguageContext::everything();
    set_enabled(false);
    for l in SAMPLE {
        let off = Engine.analyze(l, &cx).readings;
        let old = read::analyze_piece(l, &cx).readings;
        assert_eq!(off, old, "{l}");
    }
    set_enabled(true);
    assert!(enabled());
    // on: a line the older parser does not read is read
    assert!(!Engine.analyze("Bread can't be good.", &cx).readings.is_empty());
}
