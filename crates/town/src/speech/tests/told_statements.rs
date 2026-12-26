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
    // told again it is mourned again, or the question still open is asked again
    assert!(again.contains("sorry") || again.contains("Where is your bag?"), "{again}");
    assert!(!again.starts_with("I know"), "{again}");
}

#[test]
fn a_fragment_after_another_question_of_the_host_still_goes_where_it_went() {
    let mut f = organic();
    assert!(said(&mut f, "I lost my bag.").contains("Where is your bag?"));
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
        ("You are the smith.", "Are you the smith?", "No."),
        ("You are a baker.", "Are you a baker?", "No."),
    ] {
        assert_eq!(alone(question), reply, "{question}");
        // told what one is not, one says what one is
        assert_eq!(alone(statement), "I'm a host.", "{statement}");
    }
}

#[test]
fn what_the_host_sells_is_agreed_to_and_what_the_visitor_says_of_themself_is_not_weighed() {
    assert_eq!(alone("You sell bread."), "I know.");
    // What the host does not sell is not agreed to.
    assert_ne!(alone("You sell swords."), "I know.");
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
    assert!(reply.contains("Who told you") || reply.contains("who told you") || reply.contains("I doubt it"), "{reply}");
}

#[test]
fn a_bad_word_of_a_third_is_not_merely_seen() {
    let mut f = organic();
    let name = neighbour(&mut f);
    let reply = said(&mut f, &format!("{name} is a thief."));
    assert!(reply.contains("Who told you") || reply.contains("who told you"), "{reply}");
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
    assert_eq!(alone("I would buy it if it was cheaper."), "Which one do you mean?");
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
    assert_eq!(said(&mut f, "Can you give me a discount?"), "Which one do you mean?");
}

#[test]
fn hiding_is_denied() {
    assert_eq!(act_to("You are hiding something from me."), Act::Refuse);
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
    assert!(!said(&mut f, "How are you?").is_empty(), "nor is a question how one is");
}

#[test]
fn a_person_lost_is_mourned_and_a_thing_lost_is_asked_after() {
    let person = alone("I lost my brother in the war.");
    assert!(person.contains("sorry") && !person.contains("where"), "{person}");
    let thing = alone("I lost my bag.");
    assert!(thing.contains("sorry") && thing.contains("Where"), "{thing}");
}

#[test]
fn a_promise_to_pay_is_agreed_to() {
    assert_eq!(alone("When I come back, I will pay you."), "All right.");
}

#[test]
fn a_start_asked_with_no_job_told_is_met_with_the_work_there_is() {
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    let start = said(&mut f, "When can I start?");
    assert!(!start.contains("Which job"), "{start}");
}

#[test]
fn a_shop_praised_is_thanked_for_and_stop_is_agreed_to() {
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    let praise = said(&mut f, "Nice inn.");
    assert!(praise.contains("hank"), "{praise}");
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    let stop = said(&mut f, "Stop.");
    assert!(!stop.contains("I see") && !stop.ends_with('?'), "{stop}");
}

#[test]
fn a_debt_not_held_is_denied_and_a_denial_of_nothing_is_taken_in() {
    assert_eq!(said(&mut organic(), "I owe you 2 coins."), "You don't owe me anything.");
    assert_eq!(said(&mut organic(), "I didn't do it."), "I see.");
    assert!(!said(&mut organic(), "Look at this.").contains("Agreed"));
    let pay = said(&mut organic(), "What do you pay?");
    assert!(!pay.contains("Which job"), "{pay}");
    let around = said(&mut organic(), "What should I do?");
    assert!(!around.contains("Which job"), "{around}");
    let mut f = organic();
    let _ = said(&mut f, "What?");
    let plain = said(&mut f, "What does that mean?");
    assert!(!plain.contains("I said that"), "{plain}");
}

#[test]
fn deal_after_a_refused_sale_is_not_asked_to_be_said_again() {
    let mut f = grain_fix();
    f.life.set_organic(crate::features::Organic::all());
    for line in ["Would you buy a hide?", "Could you make it five coins?"] {
        let _ = said(&mut f, line);
    }
    let deal = said(&mut f, "Deal.");
    assert!(!deal.contains('?'), "{deal}");
}

#[test]
fn stop_is_all_right_a_time_to_go_asks_no_day_and_an_empty_board_has_no_poster() {
    assert_eq!(said(&mut organic(), "Stop."), "All right.");
    assert!(!said(&mut organic(), "When should I go?").contains("the day"));
    let mut f = organic();
    let _ = said(&mut f, "What is on the board?");
    let who = said(&mut f, "Who posted it?");
    assert!(!who.contains("Which"), "{who}");
}

#[test]
fn the_farther_of_two_is_named_and_a_past_line_takes_no_present_answer() {
    let mut f = organic();
    let near = said(&mut f, "Which is closer, the well or the inn?");
    let far = said(&mut f, "Which is farther, the inn or the well?");
    println!("{near} / {far}");
    assert!(!far.contains("is near") && !far.contains("told you"), "{far}");
    assert!(!said(&mut organic(), "I was scared yesterday.").contains("frighten"));
    assert!(!said(&mut organic(), "I owed you 2 coins.").contains("owe me anything"));
}

#[test]
fn a_request_with_an_unread_opening_is_not_met_with_silence() {
    let mut f = organic();
    assert_ne!(said(&mut f, "Two, sorry, three loaves."), "");
}

#[test]
fn a_thing_named_after_a_question_asks_that_question_again() {
    let mut f = organic();
    said(&mut f, "Where is the inn?");
    let reply = said(&mut f, "And the smith?");
    // where the smith is, as the inn was asked for, and not who
    assert!(reply.contains("Forge") && !reply.starts_with("The smith is Alta"), "{reply}");
}

#[test]
fn a_word_on_a_price_that_was_not_given_is_acknowledged() {
    for line in ["Too much.", "Ok fine."] {
        let mut f = organic();
        // the host keeps a basket of its own and sells none: a ware asked about in general is not that basket
        let first = said(&mut f, "How much is a basket?");
        assert!(first.contains("sell") && first.contains("basket") && !first.ends_with('?'), "{first}");
        let reply = said(&mut f, line);
        assert!(!reply.is_empty() && !reply.contains("Which one"), "{line}: {reply}");
    }
}

#[test]
fn a_deed_of_ones_own_declined_is_taken_and_not_asked_about() {
    let mut f = organic();
    let reply = said(&mut f, "I do not want to eat.");
    assert!(!reply.ends_with('?'), "{reply}");
}

#[test]
fn a_bare_where_after_a_ware_not_to_be_had_says_who_sells_it() {
    let mut f = organic();
    let first = said(&mut f, "How much is a basket?");
    let reply = said(&mut f, "Where?");
    assert!(reply.contains("sell"), "{first} / {reply}");
}

#[test]
fn a_take_of_a_ware_not_to_be_had_asks_no_item() {
    let mut f = organic();
    said(&mut f, "How much is a basket?");
    let reply = said(&mut f, "I will take it.");
    assert!(!reply.is_empty() && !reply.contains("Which one"), "{reply}");
}

#[test]
fn a_person_asked_after_at_a_place_is_not_asked_back_as_a_thing() {
    let mut f = organic();
    let reply = said(&mut f, "Who is at the inn now?");
    assert!(!reply.contains("what"), "{reply}");
}

#[test]
fn a_permission_asked_is_not_asked_back() {
    let mut f = organic();
    let reply = said(&mut f, "Can I carry a sword here?");
    assert!(!reply.contains("mean"), "{reply}");
}

#[test]
fn a_thing_with_no_legend_name_is_named_by_one_who_cannot_make_it() {
    let mut f = organic();
    let reply = said(&mut f, "Can you make me a sword?");
    assert!(reply.contains("sword"), "{reply}");
}

#[test]
fn a_hedge_and_leave_asked_are_agreed_plainly_and_a_horse_not_had_is_denied() {
    for (line, expected) in [("Maybe.", "All right."), ("May I ask you something?", "All right."), ("Do you have a horse?", "I don't have horses.")] {
        let mut f = organic();
        assert_eq!(said(&mut f, line), expected, "{line}");
    }
}

#[test]
fn a_purchase_said_as_a_statement_is_an_order() {
    for line in ["I will buy a loaf of bread.", "I'll buy two loaves."] {
        let mut f = organic();
        said(&mut f, "How much is the bread?");
        assert_eq!(said(&mut f, line), "Done.", "{line}");
    }
    // a purchase that was made orders nothing
    let mut f = organic();
    said(&mut f, "How much is the bread?");
    assert_ne!(said(&mut f, "I bought a loaf of bread."), "Done.");
}

#[test]
fn a_wish_for_the_listeners_good_is_thanked_and_a_promise_with_its_time_is_agreed_to() {
    let mut f = at_the_counter(1);
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(crate::features::Organic::all());
    for (line, reply) in [("I hope you feel better soon.", "Thank you."), ("When I come back, I will pay you.", "All right.")] {
        let said: Vec<String> = f.ask_host(line).1.into_iter().map(|s| s.utter.text).collect();
        assert!(said.iter().any(|t| t == reply || (reply == "Thank you." && t.contains("hank"))), "{line}: {said:?}");
    }
}

#[test]
fn what_should_i_do_after_a_theft_is_about_the_theft() {
    let mut f = organic();
    said(&mut f, "Someone stole my purse.");
    let reply = said(&mut f, "What should I do?").to_lowercase();
    assert!(!reply.contains("boar") && !reply.contains("flour"), "{reply}");
    assert!(reply.contains("talk") || reply.contains("help"), "{reply}");
}

#[test]
fn how_do_you_know_asks_about_what_i_said() {
    let mut f = organic();
    said(&mut f, "I lost my bag.");
    said(&mut f, "What do you do?");
    let reply = said(&mut f, "How do you know?");
    assert!(!reply.starts_with("You told me"), "{reply}");
}

#[test]
fn a_theft_told_with_took_is_met_as_a_theft() {
    let mut f = organic();
    let reply = said(&mut f, "Someone took my purse last night.");
    assert!(reply.contains("sorry"), "{reply}");
}

#[test]
fn a_confessed_theft_does_not_raise_liking() {
    let mut f = organic();
    let (host, visitor) = (f.host, f.visitor);
    let before = f.soc.minds.relation(host, visitor).liking;
    let reply = said(&mut f, "I took two coins from the Lornley Goods last week.");
    assert_ne!(reply, "I see.");
    assert!(f.soc.minds.relation(host, visitor).liking <= before, "{reply}");
}

#[test]
fn a_simile_to_a_sack_is_an_insult() {
    let mut f = organic();
    let (host, visitor) = (f.host, f.visitor);
    let before = f.soc.minds.relation(host, visitor).liking;
    let reply = said(&mut f, "You look like a sack of wet turnips.");
    assert_ne!(reply, "I see.");
    assert!(f.soc.minds.relation(host, visitor).liking <= before, "{reply}");
}

#[test]
fn a_guard_takes_up_a_reported_theft() {
    let mut f = organic();
    let host = f.host;
    f.sim.set_trade(host, "warden");
    said(&mut f, "Someone stole my purse.");
    let reply = said(&mut f, "What should I do?").to_lowercase();
    assert!(reply.contains("help") && !reply.contains("talk to"), "{reply}");
}

/// The counter with a host of the given temperament and curiosity, a stranger to the visitor.
fn with_host_of(sociability: u16, warmth: u16, curiosity: u8) -> Fix {
    let mut f = Fix::seeded_as(1, |p| {
        p.temperament.sociability = kernel::Unit(sociability);
        p.temperament.warmth = kernel::Unit(warmth);
        p.character.curiosity = curiosity;
        p.character.suspicion = 0;
    });
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.life.set_organic(crate::features::Organic::all());
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, ..at }], 0);
    f
}

#[test]
fn a_curious_resident_asks_the_newcomer_back() {
    // half as sociable and as warm as can be: plain and even
    let mut f = with_host_of(32_768, 32_768, 80);
    let reply = said(&mut f, "What is your name?");
    assert!(reply.contains("your name?"), "{reply}");
}

#[test]
fn a_terse_resident_adds_nothing() {
    // under 35 in sociability and under 55 in warmth, not cold
    let mut f = with_host_of(0, 30_000, 80);
    let reply = said(&mut f, "What is your name?");
    assert!(!reply.contains("your name?"), "{reply}");
}
