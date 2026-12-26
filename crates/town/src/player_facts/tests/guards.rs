//! Lines a new hook must answer, and lines near them it must leave alone.
use super::*;

fn said(line: &str) -> String {
    words(&replied(&[line]))
}

/// Lines that one run of the lab answered beside the point.
#[test]
fn everyday_lines_are_answered_from_what_is_held() {
    assert!(said("I'm thirsty.").contains("drink"));
    let money = said("How much money do you have?");
    assert!(money.contains("coin") && !money.contains(" for "), "{money}");
    assert_eq!(said("Do you pray every day?"), "I don't pray.");
    let avoid = said("Who should I avoid?");
    // whom one would keep from is not told to a stranger, and that is said as the reason; "I don't know you." alone is no answer
    assert_ne!(avoid, "I don't know you.");
    let rich = said("Who is the richest person here?");
    assert!(!rich.contains("the person at"), "{rich}");
    let why = said("Why are you here?");
    assert!(why.contains("work") && !why.contains("the place"), "{why}");
    let mayor = said("Do you trust the mayor?");
    assert!(!mayor.contains("have trust"), "{mayor}");
}

#[test]
fn what_was_told_is_told_back_with_no_doubt() {
    let said = words(&replied(&["Kana owes me five coins.", "Who owes me money?"]));
    assert_eq!(said, "You told me that Kana owes you 5 coins.");
}

#[test]
fn a_count_offered_after_a_price_is_not_a_condition() {
    let said = words(&replied(&["How much is the bread?", "What if I take three?"]));
    assert!(!said.contains("don't know") && !said.contains("do not know"), "{said}");
}

#[test]
fn a_past_question_is_no_invitation_and_no_dare() {
    for line in ["Did you go to the inn?", "Have you been to the inn?", "Did you leave this town?"] {
        assert!(!said(line).contains("won't"), "{line}: {}", said(line));
    }
    assert!(!said("Did you kill a boar?").contains("can"));
}

#[test]
fn a_deed_done_somewhere_is_not_a_place_one_has_been() {
    let answer = said("Did you kill anyone at the inn?");
    assert!(!answer.contains("I killed"), "{answer}");
}

#[test]
fn where_the_priest_is_is_not_who_holds_the_role() {
    let answer = said("Where is the priest?");
    assert!(!answer.contains("is the healer") && !answer.contains("is the priest"), "{answer}");
}

#[test]
fn what_is_bad_about_another_is_not_ones_own_trouble() {
    let answer = said("What is bad about the mayor?");
    assert!(!answer.starts_with("I need") && !answer.contains("I am hungry"), "{answer}");
}

#[test]
fn whom_to_talk_to_about_a_matter_is_not_who_needs_help() {
    let answer = said("Who should I talk to about the theft?");
    assert!(!answer.contains("help"), "{answer}");
}

#[test]
fn missing_others_is_not_missing_ones_own_kin() {
    let answer = said("Do you miss them?");
    assert!(!answer.contains("miss my"), "{answer}");
}

#[test]
fn a_sight_of_another_day_is_not_todays() {
    let answer = said("Did you see the smith yesterday?");
    assert!(!answer.contains("today"), "{answer}");
}

#[test]
fn thirst_is_answered_with_a_drink() {
    assert!(said("I'm thirsty.").contains("drink"));
}

#[test]
fn why_one_is_sad_is_not_why_one_is_here() {
    let answer = said("Why are you sad?");
    assert!(!answer.contains("work at"), "{answer}");
}

#[test]
fn what_one_knows_is_not_the_news() {
    for line in ["What do you know?", "What can I ask you?"] {
        let answer = said(line);
        assert!(answer.contains("I know"), "{line}: {answer}");
    }
}

#[test]
fn will_you_pay_me_with_no_job_is_no_demand_for_one() {
    let answer = said("Will you pay me now?");
    assert!(!answer.contains("Which job"), "{answer}");
}

/// A town whose rooms are bare: the one asked is short of what its work takes.
fn short(who: u32, lines: &[&str]) -> String {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    t.life.living.as_mut().expect("living").things = world::things::Things::new();
    let who = PersonId(who);
    t.stand_by(who);
    let mut out = Vec::new();
    for line in lines {
        out = t.say_to(who, line);
    }
    words(&out)
}

/// The first resident who says it needs something.
fn needy() -> u32 {
    (0..16).find(|&who| {
        !short(who, &["What do you need?"]).contains("don't need")
    }).expect("one is short of a good")
}

mod slow {
    use super::*;

    #[test]
    fn the_need_is_the_work_and_its_price_follows() {
        let work = short(needy(), &["Is there any work?"]);
        assert!(work.starts_with("I need") && !work.contains("I buy"), "{work}");
        let start = short(needy(), &["Is there any work?", "When can I start?"]);
        assert!(start.contains("Come back when you have the goods"), "{start}");
    }
}

#[test]
fn what_is_beside_a_place_and_a_home_told_are_answered() {
    assert!(said("What is near the well?").contains("near"));
    let home = words(&replied(&["I live at the inn.", "Where do I live?"]));
    assert!(home.contains("inn"), "{home}");
    let from = words(&replied(&["I come from the north.", "Where do I live?"]));
    assert!(!from.contains("You live") && !from.contains("inn"), "{from}");
}

#[test]
fn a_rich_town_asked_is_not_that_there_is_one() {
    let answer = said("Is this a rich town?");
    assert!(!answer.starts_with("There is"), "{answer}");
}

#[test]
fn friendship_and_the_weather_are_answered_and_other_lines_are_not() {
    let friend = words(&replied(&["Who is the smith?", "Is she your friend?"]));
    assert!(friend.contains("Vad") || friend.contains("friend"), "{friend}");
    assert_eq!(said("It's a nice day."), "It's rainy.");
    assert!(said("What day is tomorrow?").contains("6th"));
    assert!(!said("What day is it?").contains("6th"));
    assert_eq!(said("Nobody was there."), "I see.");
}

#[test]
fn there_with_nothing_spoken_of_is_asked_back_and_here_is_not() {
    let asked = |line: &str| {
        let mut t = super::counter(1);
        t.life.set_organic(crate::features::Organic::all());
        let host = t.host;
        t.stand_by(host);
        words(&t.say_to(host, line))
    };
    let there = asked("Who lives over there?");
    assert!(there.contains("Which place"), "{there}");
    assert!(!asked("Who lives here?").contains("Which place"));
}

#[test]
fn the_smith_makes_and_mends_as_its_trade_lets_it() {
    let line = |l: &str| {
        let mut t = super::counter(1);
        t.life.set_organic(crate::features::Organic::all());
        let smith = t.sim.world().people.iter().find(|p| p.trade == "smith").expect("a smith").id;
        t.stand_by(smith);
        words(&t.say_to(smith, l))
    };
    assert!(line("What do you make?").contains("xes"));
    assert!(line("Can you fix my axe?").contains("can't mend"));
    assert!(!line("What do you sell?").contains("can't mend"));
    assert_eq!(line("Do you like your work?"), "It's work.");
    assert_eq!(line("What day is tomorrow?").split(' ').next(), Some("Tomorrow"));
}

#[test]
fn the_narrowed_hooks_leave_their_neighbours() {
    let asked = |lines: &[&str]| {
        let mut t = super::counter(1);
        t.life.set_organic(crate::features::Organic::all());
        let host = t.host;
        t.stand_by(host);
        lines.iter().fold(String::new(), |_, line| words(&t.say_to(host, line)))
    };
    assert_eq!(asked(&["Nobody was hurt."]), "I see.");
    assert!(!asked(&["Have you ever lived at the forge?"]).contains("I live there"));
    assert!(!asked(&["Who is the oldest in town?"]).contains("village"));
    assert!(asked(&["Who protects the town?"]).contains("warden"));
    assert!(asked(&["How many houses are there?"]).contains("homes"));
    assert!(!asked(&["How big is the forge in this town?"]).contains("homes"));
    assert!(asked(&["Tell the smith I am looking for him."]).contains("can't"));
    assert!(!asked(&["Tell me about wolves."]).contains("won't help"));
}

#[test]
fn its_own_day_and_the_one_sought_are_answered_from_what_it_holds() {
    let asked = |lines: &[&str]| {
        let mut t = super::counter(1);
        t.life.set_organic(crate::features::Organic::all());
        let host = t.host;
        t.stand_by(host);
        lines.iter().fold(String::new(), |_, line| words(&t.say_to(host, line)))
    };
    assert_eq!(asked(&["What happened yesterday?"]), "Nothing much.");
    assert!(asked(&["Have you seen the hunter today?"]).contains("hunter"));
    let sought = asked(&["I'm looking for my sister.", "Where should I look?"]);
    assert!(sought.contains("your"), "{sought}");
    assert!(!asked(&["Where should I look?"]).contains("your"));
}

#[test]
fn do_you_know_me_and_the_questions_no_older_arm_takes() {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    let host = t.host;
    t.stand_by(host);
    macro_rules! ask { ($line:expr) => { words(&t.say_to(host, $line)) }; }
    assert_eq!(ask!("Do you know me?"), "I don't know you.");
    assert_eq!(ask!("Did you see anything strange?"), "No.");
    let best = ask!("What is your best work?");
    assert!(["I don't know.", "I could not say.", "I have no idea."].contains(&best.as_str()), "{best}");
    assert_ne!(ask!("What's for dinner?"), "A meal is food.");
    t.soc.minds.adjust(t.host, t.player, 5, 0, 0);
    ask!("My name is Paul.");
    let met = ask!("Do you know me?");
    assert!(met.contains("Paul") && !met.contains("don't"), "{met}");
}

#[test]
fn the_count_of_days_the_doer_of_nothing_and_what_it_is_good_at() {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    let host = t.host;
    t.stand_by(host);
    macro_rules! ask { ($line:expr) => { words(&t.say_to(host, $line)) }; }
    let winter = ask!("How many days until winter?");
    assert!(winter.contains("day"), "{winter}");
    let did = ask!("Who did it?");
    assert!(!did.contains("yesterday"), "{did}");
    let good = ask!("What are you good at?");
    assert!(good.contains("host"), "{good}");
    assert!(ask!("Does anyone here sell meat?").contains("meat"));
    assert!(ask!("What did you do yesterday?") != did);
}

#[test]
fn a_ranked_day_and_the_size_of_the_town() {
    let mut t = counter(1);
    t.life.set_organic(crate::features::Organic::all());
    let host = t.host;
    t.stand_by(host);
    macro_rules! ask { ($line:expr) => { words(&t.say_to(host, $line)) }; }
    let worst = ask!("What was your worst day?");
    assert!(["I don't know.", "I could not say.", "I have no idea."].contains(&worst.as_str()), "{worst}");
    assert_ne!(ask!("What day is it?"), "I don't know.");
    let big = ask!("How big is this town?");
    assert!(big.contains("people"), "{big}");
}
