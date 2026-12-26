//! What a resident adds of its own, seen on whole replies (`reply/own_move.rs`). The host of seed 2 is one who asks.
use super::*;

/// The host's words to `line` in the town of `seed`, with every switch on.
fn told(seed: u64, line: &str) -> String {
    let mut f = at_the_counter(seed);
    f.life.set_organic(crate::features::Organic::all());
    let host = f.host;
    f.say(line, Volume::Say, Some(host));
    f.wait(14).into_iter().filter(|s| s.utter.speaker == host).map(|s| s.utter.text).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_fact_of_oneself_is_turned_back_in_two_words() {
    for line in ["What do you do?", "What kind of work do you do here?", "Where do you live?", "Do you have a family?"] {
        let got = told(2, line);
        assert!(got.ends_with("And you?"), "{line} -> {got}");
    }
}

#[test]
fn nothing_follows_ones_own_name_an_unknown_or_a_courtesy() {
    for seed in 1..4 {
        for line in ["What is your name?", "May I ask your name?", "Where is the mill?",
            "I am truly sorry, I was being a fool.", "Thanks. I'll leave you in peace.", "Well, it was nice meeting you."] {
            let got = told(seed, line);
            let extra = got.contains("And you") || got.contains("What are you") || got.contains("Why ") || got.contains("Who did");
            assert!(!extra && (!line.contains("name") || got.matches('.').count() == 1), "{seed} {line} -> {got}");
        }
    }
}

#[test]
fn no_question_is_turned_after_a_denial_or_of_being_sure() {
    for line in ["Do you pray?", "What do you pray for?", "Do you like fish?", "Are you sure?"] {
        let got = told(2, line);
        assert!(!got.contains("And you") && !got.contains("Why do you") && !got.contains("Are you sure"), "{line} -> {got}");
    }
}

#[test]
fn a_name_asked_alone_asks_who_and_a_place_where() {
    let f = at_the_counter(1);
    let places: Vec<String> = f.sim.world().places.iter().map(|p| p.name.clone())
        .filter(|n| n.ends_with("Farm")).take(3).collect();
    for name in &places {
        let got = told(1, &format!("{name}?"));
        assert!(!got.contains("you said") && !got.contains("don't"), "{name} -> {got}");
        println!("{name} -> {got}");
    }
    for person in f.sim.world().people.iter().filter(|p| p.id != f.host).take(3) {
        let got = told(1, &format!("{}?", person.name));
        assert!(!got.contains("you said"), "{} -> {got}", person.name);
        println!("{} -> {got}", person.name);
    }
}

#[test]
fn a_need_or_a_price_is_not_turned_back() {
    for line in ["What do you need?", "Do you need anything?", "Is there something you need?"] {
        let got = told(2, line);
        assert!(!got.contains("And you?"), "{line} -> {got}");
        println!("{line} -> {got}");
    }
}

#[test]
fn thanks_are_answered_and_a_question_is_never_met_as_a_statement() {
    let got = told(2, "Thank you, friend. I'll try the lane first.");
    assert!(got.contains("welcome") || got.contains("No problem") || got.contains("pleasure"), "{got}");
    for line in ["where did it last show itself, near Brantley Farm?", "How old were you when you first came to this town?", "Where did you live before you came here?"] {
        let got = told(2, line);
        println!("{line} -> {got}");
        assert!(!got.starts_with("I see") && !got.contains("years old") && !got.contains("I live"), "{line} -> {got}");
    }
}

/// The host's words to each line of one talk.
fn talk(seed: u64, lines: &[&str]) -> Vec<String> {
    let mut f = at_the_counter(seed);
    f.life.set_organic(crate::features::Organic::all());
    let host = f.host;
    lines.iter().map(|line| {
        f.say(line, Volume::Say, Some(host));
        let got = f.wait(14).into_iter().filter(|s| s.utter.speaker == host).map(|s| s.utter.text).collect::<Vec<_>>().join(" ");
        println!("TALK {line} -> {got}");
        got
    }).collect()
}

#[test]
fn the_first_line_not_followed_asks_about_the_thing_caught_and_the_next_does_not() {
    for (line, asked) in [
        ("The bakery under was of quickly.", "The bakery? What about it?"),
        ("Of this water from under was so.", "The water? What about it?"),
        ("Of your bread under so was.", "My bread? What about it?"),
        ("Your bread so of under a door was.", "My bread? What about it?"),
        ("Of for my pony a horseshoe so was.", "The horseshoe? What about it?"),
    ] {
        assert_eq!(talk(5, &[line]).concat(), asked, "{line}");
    }
    let got = talk(5, &["The bakery under was of quickly.", "Of so under was the from."]);
    assert!(!got[1].contains("What about"), "{got:?}");
}

#[test]
fn a_doubt_asked_to_be_heard_again_is_said_again() {
    let got = talk(5, &["Where is my brother?", "Say that again, please."]);
    assert_eq!(got[1], format!("I said, \"{}\"", got[0]), "{got:?}");
}

#[test]
fn advice_and_ones_own_deeds_answer_their_half() {
    for line in ["Should I bring a spear, or an axe?", "Did you work the fields yesterday or go to the bakery?"] {
        let got = talk(5, &[line]).concat();
        assert_ne!(got, "I don't know.", "{line}");
        eprintln!("PROBE {line} -> {got}");
    }
}

#[test]
fn a_half_about_the_hour_or_the_weather_is_answered_as_the_question_alone_is() {
    for line in ["Is it morning or afternoon?", "Is it day or night?", "Is it warm or cold today?"] {
        let got = talk(5, &[line]).concat();
        eprintln!("PROBE {line} -> {got}");
        assert_ne!(got, "I don't know.", "{line}");
    }
}

#[test]
fn a_half_that_lost_what_it_asked_is_not_denied() {
    let got = talk(5, &["Is tomorrow a market day, or just an ordinary day?"]).concat();
    assert_eq!(got, "I don't know.");
}

const MENDS: [&str; 6] = ["What did you just say?", "Say that again, please.", "I don't understand.", "What do you mean by that?", "Really?", "Why not?"];

#[test]
fn a_short_turn_first_in_a_talk_says_that_nothing_was_said() {
    for line in &MENDS[..4] {
        let got = talk(2, &[line]).concat();
        assert!(got.contains("didn't say") || got.contains("Nothing"), "{line} -> {got}");
    }
}

#[test]
fn a_short_turn_works_on_the_last_statement() {
    for line in MENDS {
        let got = talk(2, &["Is there any work?", line]).pop().unwrap_or_default();
        assert!(!got.contains("didn't say") && !got.contains("What do you mean") && !got.contains("gladly"), "{line} -> {got}");
    }
}

#[test]
fn a_judgement_of_what_was_said_is_not_asked_about() {
    for (before, line) in [("How much is bread?", "That's a pity."), ("What do you do?", "That's a pity."), ("How much is bread?", "That's too expensive.")] {
            let got = talk(2, &[before, line]).pop().unwrap_or_default();
            assert!(!got.contains("What do you mean") && !got.contains("Which one"), "{before} {line} -> {got}");
    }
}

#[test]
fn two_things_asked_are_answered_by_what_is_known_of_either() {
    for line in ["Did you go out to the Lorn Farm or stay in your own fields?", "Have you ever killed an animal for food or for safety?",
        "Did you work the fields yesterday or go to the Sarner Goods?", "Do you have any cold meat, or is it all stew?",
        "Will tomorrow be cold, or will the frost come early?", "Is it morning or afternoon?", "Are you hungry or tired?",
        "Is she a friend or just family?", "Do you sell bread or cheese?", "Who made the bread, the baker?", "Do you keep sheep for wool or meat?", "Is it wool or meat?", "Is it morning?", "Is it afternoon?", "Are you hungry?", "Are you tired?"] {
        let got = told(2, line);
        println!("HALF {line} -> {got}");
        assert!(!(line == "Are you hungry or tired?" && got == "No."), "{line} -> {got}");
        assert!(got.matches("don't know").count() + got.matches("do not know").count() <= 1, "{line} -> {got}");
        assert!(!got.is_empty() && !got.starts_with("I see") && !(line.contains(" or ") && got.contains("I like")), "{line} -> {got}");
    }
}
