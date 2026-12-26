//! What the visitor confides or tells, checked on the words said (`answers/statement/confided.rs`).
use super::*;

fn said_to(line: &str) -> String {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic::all());
    asked(&mut f, line)
}

fn never_bare(lines: &[&str]) {
    for line in lines {
        let said = said_to(line);
        println!("CONF {line} => {said}");
    }
    for line in lines {
        let said = said_to(line);
        assert!(!said.is_empty() && !said.ends_with("I see.") && !said.contains("do you mean"), "{line} -> {said}");
    }
}

#[test]
fn a_feeling_is_not_taken_for_a_fact() {
    never_bare(&["I have been sad since my brother left.", "I feel lost since the storm broke my cart.", "I am so tired."]);
}

#[test]
fn a_wrong_regretted_is_answered() {
    never_bare(&["I should not have taken the bread.", "I am not proud of my temper.", "I should not have hit my brother."]);
}

#[test]
fn a_wish_or_an_offer_on_a_condition_is_answered_as_itself() {
    never_bare(&["I'd like to buy a pot if you have one.", "I'd like two, if they're not too dear.", "I want some bread if you have it."]);
}

#[test]
fn what_nobody_does_for_the_speaker_is_met_with_sorrow() {
    for line in ["Nobody here talks to me.", "Nobody helps me."] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("sorry"), "{line} -> {said}");
    }
}

#[test]
fn a_kind_word_on_the_talk_is_returned() {
    for line in ["It was nice talking to you.", "It was good talking with you."] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("Thank"), "{line} -> {said}");
    }
}

#[test]
fn the_one_shown_where_they_are_is_not_refused_help_after_it() {
    for line in ["I'm lost, can you help me?", "I am lost. Can you help me?"] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("at") && !said.contains("won't help"), "{line} -> {said}");
    }
}

#[test]
fn the_slips_of_what_is_confided_are_gone() {
    for line in ["I am sad.", "I feel lost.", "I am worried he might know me.", "I am so tired of this town.", "I have a secret.", "Keep this to yourself.",
        "Could you keep it aside, I'll pay you tomorrow?", "I could try to kill it, if it means a meal afterwards.", "Forget I said that, I was rude and tired.",
        "What is a pitchfork made of?", "What day is it today?"] {
        let said = said_to(line);
        println!("SLIP {line} => {said}");
        for never in ["does it happen", "Too bad", "Well, It", "managing", "Someone makes", "promise for"] {
            assert!(!said.contains(never), "{line} -> {said}");
        }
    }
}

#[test]
fn a_liar_denies_the_lying_and_the_robbed_are_asked() {
    for (line, words) in [("You're a liar.", "lie"), ("You are a liar.", "lie"), ("You are dishonest.", "lie"), ("Someone took my purse last night.", "Where were you?"), ("Someone stole my knife yesterday.", "Where were you?")] {
        let said = said_to(line);
        println!("LAST {line} => {said}");
        assert!(said.contains(words), "{line} -> {said}");
    }
}

#[test]
fn a_plan_of_the_speakers_is_not_merely_seen() {
    for line in ["I will try the lane first.", "I can help you carry the sacks.", "I'll bring the tray back.", "I might ask about it tomorrow."] {
        let said = said_to(line);
        println!("LAST {line} => {said}");
        assert!(!said.ends_with("I see."), "{line} -> {said}");
    }
}

/// The line composed from a meaning a plan is made of reads back with that act and that event.
fn reads_back(sentence: &str, meant: &str) {
    use lingua::mcl::{Context, Manner, Message};
    let tongue = crate::speech::default_tongue();
    let meant = Message::parse(meant).expect("the meaning of the test");
    let manner = Manner { register: Register::Plain, brevity: 0, broken: false, cut_off: false };
    let worded = tongue.word(&meant, &Context::default(), manner).expect("a wording");
    assert_eq!(worded.text, sentence);
    let read = tongue.read(sentence, &Context::default());
    let read = read.candidates.first().map(|c| c.meaning.clone()).unwrap_or_else(|| panic!("{sentence} is not read back"));
    assert_eq!((read.act, read.nodes.first()), (meant.act, meant.nodes.first()), "{sentence}");
}

#[test]
fn a_composed_question_or_refusal_reads_back_as_planned() {
    reads_back("What happened?", "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen topic:n1 t:past | n1 En asked");
    reads_back("I cannot promise that.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Promise agent:n1 recipient:n2 topic:n3 neg m:can | n1 En speaker | n2 En addressee | n3 Nx 0+0");
    reads_back("I do not lie.",
        "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Lie agent:n1 recipient:n2 t:now neg | n1 En speaker | n2 En unknown");
}

#[test]
fn a_denied_premise_is_not_given_as_a_cause() {
    for line in ["Why are you so cross this morning?", "Why are you angry?", "Why are you so sad today?"] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(!(said.starts_with("Because") && said.contains("not ")), "{line} -> {said}");
    }
}

#[test]
fn every_form_of_a_miss_is_said_in_every_manner() {
    use lingua::mcl::Message;
    let which = |thing: &str| format!("n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D {thing}");
    let forms = [
        ("n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past neg | n1 En unknown | n2 En speaker | n3 Nx 0+0".to_string(), "Nobody told me why."),
        (which("Place"), "I do not know where."),
        (which("Person"), "I do not know who."),
        (which("Day"), "I do not know when."),
        (which("Coin"), "I do not know how much."),
        (which("Duration"), "I do not know how long."),
        ("n0 Ev Know agent:n1 topic:n2 t:fut neg | n1 En unknown | n2 Nx 0+0".to_string(), "Nobody knows that yet."),
        ("n0 Ev See agent:n1 theme:n2 t:fut | n1 En speaker | n2 En unknown".to_string(), "We will see."),
        ("n0 Ev Say agent:n1 topic:n2 neg m:can | n1 En speaker | n2 Nx 0+0".to_string(), "I could not say."),
        (which("Thing"), "I have no idea."),
    ];
    let was = composed(Some(true));
    let tongue = crate::speech::default_tongue();
    let mut wrong = Vec::new();
    for (nodes, text) in &forms {
        let m = Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).expect("a message");
        for reg in [Register::Plain, Register::Curt, Register::Polite, Register::Warm] {
            let mut plan = tongue.plan_of(&m, reg).expect("a plan");
            plan.certainty = lingua::marks::Certainty::DontKnow;
            let said = tongue.realize(&plan, &LanguageContext::everything()).text;
            if said != *text {
                wrong.push(format!("{reg:?} {text} -> {said}"));
            }
        }
    }
    composed(was);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn no_miss_sends_the_asker_to_a_person() {
    let was = composed(Some(true));
    let said: Vec<String> = [
        "Do you need a helper?", "Is that man over there your neighbour?", "Are you afraid of Wila Woldham?",
        "Do you make them all by hand?", "Why do you look at me like that?", "Who broke the fence?",
        "Would the warden help a beggar?", "What do you think of a man who lies like that?",
        "Who did you get the new barrels from?", "When will the snow come?",
    ].iter().map(|line| said_to(line)).collect();
    composed(was);
    println!("MISS {said:?}");
    assert!(said.iter().all(|s| !s.contains("a person") && !s.contains("Nobody told me why")), "{said:?}");
}

#[test]
fn a_quarrel_or_a_loss_of_the_speakers_is_met_with_sorrow() {
    for line in ["I quarrelled with my sister yesterday.", "I had a quarrel with the smith.", "I quarrelled with the smith last week."] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(said.contains("sorry"), "{line} -> {said}");
    }
}

#[test]
fn a_complement_that_names_nobody_is_not_repeated() {
    for line in ["Did anyone see her go out?", "Did anybody hear him come in?", "Has someone watched them leave?"] {
        let said = said_to(line);
        println!("CONF {line} => {said}");
        assert!(!said.contains("if someone") && !said.contains("that someone"), "{line} -> {said}");
    }
}

#[test]
fn misses_running_are_not_worded_alike() {
    let was = composed(Some(true));
    let talks = [
        ["Who broke the fence?", "Who broke the gate?", "Who broke the cart?", "Who broke the wheel?"],
        ["Why is the well dry?", "Why is the moon pale?", "Would the warden help a beggar?", "Why do you look at me like that?"],
        ["Who did you get the new barrels from?", "Where did the first stone come from?", "Who counted the stars?", "Do you make them all by hand?"],
    ];
    let mut wrong = Vec::new();
    for talk in talks {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic::all());
        let said: Vec<String> = talk.iter().map(|line| asked(&mut f, line)).collect();
        println!("MISS {said:?}");
        let bare: Vec<String> = said.iter().map(|s| s.trim_start_matches("Well, ").to_lowercase()).collect();
        if bare.windows(2).any(|w| w[0] == w[1]) {
            wrong.push(said);
        }
    }
    composed(was);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_miss_is_worded_as_english_in_a_whole_reply() {
    let was = composed(Some(true));
    let lines = [
        "How long does a chair take you to make?", "How long does one basket take you?", "How long do the days last in summer here?",
        "Is it going to be sunny for the harvest tomorrow?", "How long does the bread take to bake in the morning?",
        "What do you carry on your belt for trouble?", "Is it going to be too windy for the market tomorrow?",
    ];
    let mut said = Vec::new();
    for who in 1..5 {
        let mut f = at_the_counter(who);
        f.life.set_organic(crate::features::Organic::all());
        said.extend(lines.iter().map(|line| format!("{line} => {}", asked(&mut f, line))));
    }
    composed(was);
    println!("MISS {said:#?}");
    let bad = ["of any", "Someone will", "how much", "will be a wind"];
    let wrong: Vec<&String> = said.iter().filter(|s| bad.iter().any(|b| s.split("=> ").nth(1).is_some_and(|r| r.contains(b)))).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_line_of_several_things_not_followed_is_asked_about_as_them() {
    for line in ["Of your tongs under so was.", "Of the jokes from under was so."] {
        let said = said_to(line);
        println!("THEM {line} => {said}");
        assert!(!said.contains("about it"), "{line} -> {said}");
    }
}

/// Turns the composer of the thread on or off, and gives how it was.
fn composed(on: Option<bool>) -> Option<bool> {
    let tongue = crate::speech::default_tongue();
    let was = tongue.switches().composer;
    tongue.apply(&lingua::bridge::Switches { composer: on, ..Default::default() });
    was
}
