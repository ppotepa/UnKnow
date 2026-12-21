//! A request to mend the talk, through real talk at the counter (card B05D, O03.03 and O03.09): "Pardon?" says exactly what was last
//! delivered; "I don't follow." says the same message in plainer words. The comparison is of typed plans, never of strings: the
//! claim, the thing, the price and the doubt are those of the line said first, and only the wording plan differs.

use super::*;

fn counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f
}

#[test]
fn pardon_says_exactly_the_last_delivered_reply_again() {
    let mut f = counter();
    let first = only(tell_host(&mut f, "How much for three loaves?"));
    assert!(first.plan.utt.content.is_some(), "a quoted price is a plan with a content");
    let again = only(tell_host(&mut f, "Pardon?"));
    // "Pardon?" and "Say that again." read alike; since the report of the last answer (explicit_report: false) a request to hear it again
    // quotes the delivered words, so what is said again is the very text of the first reply, in a quotation.
    assert_eq!(again.utter.text, crate::test_tongue::tongue().reported_answer(&first.utter.text), "the last reply, said again whole");
}

#[test]
fn i_do_not_follow_says_the_same_message_in_the_plain_register_with_nothing_dropped() {
    let mut f = counter();
    let first = only(tell_host(&mut f, "How much for three loaves?"));
    let plainer = only(tell_host(&mut f, "I don't follow."));
    // The claim is unchanged: the same act, the same message of the plan, the same price and amount.
    assert_eq!(plainer.plan.utt, first.plan.utt, "the same content, reason and price");
    assert_eq!(plainer.plan.certainty, first.plan.certainty);
    assert_eq!(plainer.plan.register, Register::Plain);
    let (before, after) = (first.plan.utt.content.as_ref().expect("a content"), plainer.plan.utt.content.as_ref().expect("a content"));
    assert_eq!((before.coins, before.qty), (after.coins, after.qty));
    assert!(before.coins.is_some(), "a price was said and is said again, not dropped");
}
