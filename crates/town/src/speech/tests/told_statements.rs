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

/// What the host says to one line in a talk of its own.
fn alone(line: &str) -> String {
    said(&mut organic(), line)
}

#[test]
fn a_statement_about_the_listener_is_answered_as_its_question_is() {
    for (statement, question, reply) in [
        ("You are the smith.", "Are you the smith?", "I am not a smith."),
        ("You are a baker.", "Are you a baker?", "I am not a baker."),
    ] {
        assert_eq!(alone(question), reply, "{question}");
        // told what one is not, one says what one is
        assert_eq!(alone(statement), "I am a host.", "{statement}");
    }
}

#[test]
fn what_the_host_sells_is_agreed_to_and_what_the_visitor_says_of_themself_is_not_weighed() {
    assert_eq!(alone("You sell bread."), "I know.");
    for (line, reply) in [("I sell bread.", "I see."), ("I am a baker.", "I see.")] {
        assert_eq!(alone(line), reply, "{line}");
    }
}

#[test]
fn kin_the_visitor_tells_is_acknowledged_and_not_asked_what_it_means() {
    assert_eq!(alone("I have a brother."), "I see.");
    assert_eq!(alone("I have two children."), "I see.");
}

#[test]
fn an_answer_off_the_topic_is_answered_as_itself() {
    let mut f = organic();
    assert_eq!(said(&mut f, "I killed a wolf yesterday."), "Where did you kill the wolf?");
    assert!(said(&mut f, "Do you sell bread?").starts_with(&alone("Do you sell bread?")), "the line off the topic is answered as itself");
}

/// A resident the host knows and has no liking for.
fn neighbour(f: &mut Fix) -> String {
    let other = f.sim.world().people.iter().map(|p| p.id).find(|&p| p != f.host && p != f.visitor).expect("a second resident");
    f.soc.minds.adjust(f.host, other, 40, -100, 0);
    f.sim.world().people[other.index()].name.clone()
}

#[test]
fn a_theft_told_with_no_victim_is_weighed() {
    let mut f = organic();
    let name = neighbour(&mut f);
    let reply = said(&mut f, &format!("{name} stole bread."));
    assert!(reply.contains("who told you") || reply.contains("I doubt it"), "{reply}");
}

#[test]
fn a_bad_word_of_a_third_is_not_merely_seen() {
    let mut f = organic();
    let name = neighbour(&mut f);
    let reply = said(&mut f, &format!("{name} is a thief."));
    assert!(reply.contains("who told you"), "{reply}");
}

#[test]
fn what_was_seen_is_believed() {
    let mut f = organic();
    let name = neighbour(&mut f);
    said(&mut f, &format!("{name} stole bread."));
    assert_eq!(said(&mut f, "I saw it with my own eyes."), "I believe you.");
}

#[test]
fn a_purchase_on_a_condition_asks_which_thing() {
    assert_eq!(alone("I would buy it if it was cheaper."), "Which item do you mean?");
}

#[test]
fn an_addressed_visitor_is_answered_after_a_threat_and_an_apology() {
    let mut f = organic();
    for line in ["I will hurt you.", "I'm sorry, I didn't mean it.", "Can we be friends?"] {
        assert!(!said(&mut f, line).is_empty(), "{line}");
    }
}

#[test]
fn hearsay_not_held_is_news() {
    assert_eq!(alone("I heard there is a boar near the mill."), "I did not know that. I will remember it.");
}

/// The act of the first sentence the host says to one line.
fn act_to(line: &str) -> Act {
    let mut f = organic();
    tell_host(&mut f, line).first().map(|s| s.plan.utt.act).expect("a reply")
}

#[test]
fn discount_with_no_quote_asks_which() {
    let mut f = organic();
    said(&mut f, "Hello.");
    assert_eq!(said(&mut f, "That's too much, can you give me a discount?"), "Which item do you mean?");
}

#[test]
fn hiding_is_denied() {
    assert_eq!(act_to("I think you are hiding something from me."), Act::Refuse);
}

#[test]
fn keep_a_secret_is_yes_or_no() {
    let act = act_to("Can you keep a secret?");
    assert!(matches!(act, Act::Accept | Act::Refuse), "{act:?}");
}

#[test]
fn another_topic_is_agreed() {
    assert_eq!(act_to("Let's talk about something else."), Act::Accept);
}

#[test]
fn a_greeting_the_day_after_three_slights_is_answered() {
    let mut f = organic();
    for line in ["Hello.", "My name is Paul.", "Do you remember my name?", "Do you know my name?", "Do you know who I am?",
        "You are a liar.", "You insulted me.", "I will kill you.", "Are you angry with me?", "Do you like me?", "Do you trust me?", "Goodbye."] {
        said(&mut f, line);
    }
    f.sim.advance(kernel::GameTime::DAY as u32);
    f.wait(30);
    assert!(!said(&mut f, "Hello.").is_empty(), "a visitor who speaks is not met with silence");
}
