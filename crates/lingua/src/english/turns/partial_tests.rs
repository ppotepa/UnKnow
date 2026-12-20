//! A request that is not read keeps the requests before it (S1.4, F064/F065).

use super::*;

#[test]
fn an_unread_second_question_keeps_the_first_and_is_named_by_a_gap_over_its_words() {
    // "zorbs" is no verb of the chart, so the second question cannot be read and nothing else can stand in for it
    let line = "Where is the mill and who zorbs it?";
    let who = line.find("who zorbs").expect("the second request");
    let (read, _) = read_turn(line, &LanguageContext::everything());
    let turn = read.turns.first().unwrap_or_else(|| panic!("the first question is kept: {read:?}"));
    assert_eq!(turn.moves.len(), 1, "only the question that was read is kept: {turn:?}");
    assert!(!turn.moves[0].can_act(), "{turn:?}");
    assert!(line[turn.moves[0].source.clone()].starts_with("Where"), "{turn:?}");
    assert!(turn.moves[0].source.end <= who, "the kept move does not reach into the unread question: {turn:?}");
    assert!(
        read.gaps.iter().any(|g| matches!(g, Gap::Conversion(r) if r.start <= who && r.end > who)),
        "the second question is named, not dropped: {read:?}"
    );
}
