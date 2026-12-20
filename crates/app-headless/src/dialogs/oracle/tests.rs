use super::*;

#[test]
fn a_greeting_in_front_and_a_repeated_lead_do_not_change_the_kind_of_answer() {
    let (pass, fail) = (Verdict::Pass, Verdict::Fail("no".into()));
    assert!(invariant("opening", "I am a baker.", "Good day. I am a baker.", &pass, &pass));
    assert!(invariant("address", "I am a baker.", "As I said, I am a baker.", &pass, &pass));
    assert!(!invariant("opening", "I am a baker.", "I am a smith.", &pass, &pass), "other words are another kind");
    assert!(!invariant("greeting", "I am a baker.", "I am a baker.", &pass, &fail), "the oracle must agree");
    assert!(invariant("greeting", "I don't know.", "I don't know.", &fail, &fail), "both fail: the same");
}

#[test]
fn a_habit_gets_another_answer_that_is_not_blind() {
    let pass = Verdict::Pass;
    assert!(invariant("often", "I work at the forge.", "Every day I work at the forge, and the shop too.", &pass, &pass));
    assert!(!invariant("often", "I work at the forge.", "I work at the forge.", &pass, &pass), "the same answer is not an answer to the habit");
    assert!(!invariant("often", "I work at the forge.", "I don't know.", &pass, &pass), "a blind answer fails");
}

fn facts() -> Facts {
    Facts {
        name: "Rosa Marl".into(),
        first: "Rosa".into(),
        trade: "baker".into(),
        age: 34,
        home: "Marl house".into(),
        work: "The Ember Plow".into(),
        places: vec![("The Ember Plow".into(), "tavern".into()), ("Sarner Goods".into(), "store".into())],
        people: vec![("Bedre Harlley".into(), "host".into(), true), ("Tom Ash".into(), "smith".into(), false)],
        goods: vec![("bread".into(), 2)],
        loaf_quotes: vec![3, 4],
        hunger: 80,
        ..Facts::default()
    }
}

fn run(o: Oracle, slots: &[(&str, &str)], at: u64, answer: &str) -> Verdict {
    let s: Slots = slots.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    check(o, &Probe { facts: &facts(), slots: &s, at, answer, before: None, before_line: None })
}

#[test]
fn the_oracles_name_the_fact_they_want() {
    assert!(run(Oracle::Trade, &[], 0, "I am a baker.").pass());
    assert!(!run(Oracle::Trade, &[], 0, "I don't know.").pass());
    assert!(run(Oracle::Name, &[], 0, "I am Rosa.").pass());
    assert!(run(Oracle::Age, &[], 0, "I am 34.").pass() && !run(Oracle::Age, &[], 0, "I am 35.").pass());
    assert!(run(Oracle::Price, &[("good", "bread")], 0, "That is 3 coins.").pass());
    assert!(!run(Oracle::Price, &[("good", "bread")], 0, "That is 9 coins.").pass());
    assert!(run(Oracle::Price, &[("good", "cheese")], 0, "I don't have cheese.").pass());
    assert!(!run(Oracle::Price, &[("good", "cheese")], 0, "Come again?").pass());
    assert!(run(Oracle::Place, &[("place", "Sarner Goods")], 0, "Sarner Goods is by the square.").pass());
    assert!(!run(Oracle::Place, &[("place", "Sarner Goods")], 0, "I don't know.").pass());
    assert!(run(Oracle::Time, &[], 9 * 3600, "It is morning.").pass() && !run(Oracle::Time, &[], 9 * 3600, "It is evening.").pass());
    assert!(run(Oracle::Hunger, &[], 0, "I am hungry.").pass() && !run(Oracle::Hunger, &[], 0, "I am not hungry.").pass());
    assert!(!run(Oracle::Insult, &[], 0, "Thank you, friend.").pass() && run(Oracle::Insult, &[], 0, "That was rude. Leave me.").pass());
}

#[test]
fn dead_ends_are_the_short_answers_with_no_reason() {
    for d in ["I don't know.", "Come again?", "No thanks.", "Sorry, what do you mean?"] {
        assert!(dead_end(d), "{d}");
    }
    assert!(!dead_end("No thanks, I have no use for it because it is old."));
    assert!(!dead_end("I work at the forge."));
}

#[test]
fn the_skeleton_hides_the_residents_own_facts() {
    let f = facts();
    assert_eq!(skeleton(&f, "I am Rosa, a baker in The Ember Plow, 34."), skeleton(&f, "I am Rosa, a baker in The Ember Plow, 40."));
}
