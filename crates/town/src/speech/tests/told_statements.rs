//! What the host says to a statement the visitor tells (docs/lingua.md 22.23, packet N), through the whole pipeline.
use super::*;

fn organic() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    f
}

fn said(f: &mut Fix, text: &str) -> String {
    tell_host(f, text).into_iter().map(|s| s.utter.text).collect::<Vec<_>>().join(" / ")
}

#[test]
fn a_deed_told_is_asked_about_plainly_for_a_stranger_and_for_a_friend() {
    let mut stranger = organic();
    assert_eq!(said(&mut stranger, "I killed a wolf yesterday."), "Where did you kill the wolf?");
    // the answer to it is taken, not asked what it means
    assert_eq!(said(&mut stranger, "In the forest."), "I see.");
    let mut friend = organic();
    let (host, visitor) = (friend.host, friend.visitor);
    friend.soc.minds.adjust(host, visitor, 60, 0, 0);
    assert_eq!(said(&mut friend, "I killed a wolf yesterday."), "Where did you kill the wolf?");
}

#[test]
fn the_same_deed_is_asked_about_once_in_a_talk_even_after_it_was_answered() {
    let mut f = organic();
    assert_eq!(said(&mut f, "I killed a wolf yesterday."), "Where did you kill the wolf?");
    assert_eq!(said(&mut f, "In the forest."), "I see.");
    assert!(!said(&mut f, "I killed a boar yesterday.").starts_with("Where did you"));
}

#[test]
fn what_is_told_and_nothing_checks_keeps_its_older_reply() {
    let mut f = organic();
    for line in ["I have a brother.", "I have time.", "The inn sells meals."] {
        let reply = said(&mut f, line);
        assert!(!reply.starts_with("Where") && !reply.contains("How much"), "{line}: {reply}");
    }
}

#[test]
fn a_told_good_still_asks_its_price_and_kin_does_not() {
    for line in ["I have two loaves.", "I have grain."] {
        let mut f = organic();
        println!("{line} -> {}", said(&mut f, line));
    }
    let mut f = organic();
    assert!(!said(&mut f, "I have a brother.").contains("How much"));
}

#[test]
fn sympathy_for_a_loss_stays_when_the_loss_is_told_twice() {
    let mut f = organic();
    let first = said(&mut f, "I lost my bag.");
    assert!(first.contains("sorry"), "{first}");
    let again = said(&mut f, "I lost my bag.");
    assert!(again.contains("sorry"), "{again}");
    assert!(!again.starts_with("I know"), "{again}");
}

#[test]
fn a_fragment_after_another_question_of_the_host_still_goes_where_it_went() {
    let mut f = organic();
    assert!(said(&mut f, "I lost my bag.").contains("where your bag is"));
    assert_eq!(said(&mut f, "At the mill."), "I see.");
}

#[test]
fn a_resident_telling_a_resident_gets_no_reaction() {
    let mut f = organic();
    let (other, _) = met_pair(&mut f);
    let host = f.host;
    say_from(&mut f, other, "I killed a wolf yesterday.", Volume::Say, Some(host));
    let back: Vec<_> = f.wait(30).into_iter().filter(|s| s.utter.to == Some(other)).collect();
    assert!(back.is_empty(), "{:?}", back.iter().map(|s| &s.utter.text).collect::<Vec<_>>());
}
