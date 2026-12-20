//! A request that is not read keeps the requests before it (S1.4, F064/F065).

use super::*;

#[test]
fn an_unread_second_question_keeps_the_first_and_is_named_by_a_gap_over_its_words() {
    let line = "Where is the mill and who runs it?";
    let who = line.find("who runs").expect("the second request");
    let (read, _) = read_turn(line, &LanguageContext::everything());
    let turn = read.turns.first().unwrap_or_else(|| panic!("the first question is kept: {read:?}"));
    assert!(!turn.moves.is_empty() && turn.moves.iter().all(|mv| !mv.can_act()), "{turn:?}");
    assert!(line[turn.moves[0].source.clone()].starts_with("Where"), "{turn:?}");
    if turn.moves.len() == 1 {
        assert!(
            read.gaps.iter().any(|g| matches!(g, Gap::Conversion(r) if r.start <= who && r.end > who)),
            "the second question is named, not dropped: {read:?}"
        );
    }
    assert!(turn.moves.iter().all(|mv| line.get(mv.source.clone()).is_some()), "{turn:?}");
}
