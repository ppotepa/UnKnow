use super::*;

/// A clause the reader marked with an unplaced participant role is not said whole by a message: the line must not claim it is.
#[test]
fn a_clause_with_an_unplaced_participant_is_not_lossless_while_the_same_clause_without_it_is() {
    let mut c = Content::new(EConcept::Come);
    c.agent = Arg::Speaker;
    c.place = Arg::Thing { concept: EConcept::Farm, det: Det::The, referent: None };
    let placed = Say::of_content(Act::Assert, &c);
    assert!(placed.lossless(), "the control clause loses nothing");
    c.open_participant = true;
    let open = Say::of_content(Act::Assert, &c);
    assert!(!open.lossless(), "the open role is a loss the message cannot hide");
    let plan = open.plan();
    let kept = plan.utt.content.as_ref().expect("the clause is kept in the plan");
    assert!(kept.open_participant, "the plan still names the open role");
    assert!(kept.frame.as_ref().map_or(true, |f| f.message.is_none()), "no native message is attached to a lossy line");
}
