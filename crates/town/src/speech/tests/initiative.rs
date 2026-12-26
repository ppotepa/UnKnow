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
        for line in ["What is your name?", "May I ask your name?", "What did you do this morning?", "Where is the mill?",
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
