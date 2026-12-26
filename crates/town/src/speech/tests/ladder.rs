//! The ladder of misses (#220): lines in a row that are not followed are not met with the same "what?" again and again.

use super::*;

#[test]
fn a_second_and_a_third_miss_in_a_row_get_another_reply_than_the_first() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { initiative: true, repair: true, ..conversation_on() });
    let replies: Vec<String> = ["Zorb the quux of blee.", "Frim wozzle dant sprole.", "Glorp nib tazzy wen."]
        .iter().map(|line| asked(&mut f, line)).collect();
    assert!(replies.iter().all(|r| !r.is_empty()), "{replies:?}");
    assert_ne!(replies[1], replies[0], "{replies:?}");
    assert_ne!(replies[2], replies[1], "{replies:?}");
    assert!(!replies[1].contains("Then") && !replies[2].contains('?'), "one clean statement: {replies:?}");
    assert!(replies[2].to_lowercase().contains("news"), "the third names what it can talk about: {replies:?}");
}
