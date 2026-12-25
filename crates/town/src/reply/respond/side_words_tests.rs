//! A word the listener does not know blocks an answer only when it stands in a main role of the reading.

use super::*;
use crate::test_tongue::tongue;
use lingua::speech_plan::LanguageContext;

fn read(line: &str) -> (Analysis, Reading) {
    let heard = tongue().analyze(line, &LanguageContext::everything());
    let reading = heard.readings.first().cloned().expect("a reading");
    (heard, reading)
}

#[test]
fn a_side_word_does_not_block_and_a_word_in_a_main_role_does() {
    let (mut heard, reading) = read("Do you sell bread?");
    assert!(side_words_only(&heard, Some(&reading)));
    // a word left over beside a reading whose roles are all said
    heard.unknown = vec![(0, 2)];
    assert!(side_words_only(&heard, Some(&reading)));
    assert!(!side_words_only(&heard, None));
    // the word stands where the thing sold belongs
    let (heard, reading) = read("Do you sell zorps?");
    assert!(!heard.unknown.is_empty());
    assert!(!side_words_only(&heard, Some(&reading)));
}
