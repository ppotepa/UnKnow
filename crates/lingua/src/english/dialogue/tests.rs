use super::*;

#[test]
fn personal_detail_aliases_select_the_typed_question() {
    for (text, detail) in [
        ("Profession?", Detail::Profession),
        ("Is that your real name?", Detail::Name),
        ("What do you do there?", Detail::Profession),
        ("Is that your trade?", Detail::Profession),
        ("Actually what do you do?", Detail::Profession),
        ("And your name?", Detail::Name),
        ("Your name?", Detail::Name),
    ] {
        assert_eq!(construction(text), Some(Form::Alias(Alias::Detail(detail))), "{text}");
    }
}

#[test]
fn a_name_fragment_asks_the_listener_only_as_a_complete_question() {
    for text in [
        "My name?",
        "Your name.",
        "Your name is Rowan.",
        "Your name or your job?",
        "If I ask your name, will you tell me?",
    ] {
        assert!(!candidates(text).iter().any(|candidate| candidate.name() == "another-name"), "{text}");
    }
}

#[test]
fn each_turn_example_has_its_declared_graph_and_no_empty_semantics() {
    for row in grammar().constructions() {
        assert!(!row.examples.is_empty(), "{}", row.name);
        for text in &row.examples {
            assert!(candidates(text).iter().any(|c| c.name() == row.name), "{}: {text}", row.name);
        }
    }
}

#[test]
fn a_repair_must_follow_the_actual_prefix_and_end_at_the_gap() {
    for (text, detail) in [("What is your proffession?", Detail::Profession),
        ("What is your naem?", Detail::Name), ("What is your ocupation?", Detail::Occupation)] {
        assert_eq!(suggest(text, (13, text.len() - 1)), Some(detail));
    }
    for text in ["What is your caat?", "What is your namme today?", "What is your naymme?",
        "What is your proffession? Yes!", "What is your 'proffession'?", "What is your proffession..."] {
        assert_eq!(suggest(text, (13, text.len() - 1)), None);
    }
    assert_eq!(suggest("I want breaad.", (7, 13)), None);
    assert_eq!(construction("The inn."), Some(Form::Nominal(Concept::Inn)));
    assert_eq!(construction("Bread."), Some(Form::Nominal(Concept::Bread)));
}

#[test]
fn scoped_amounts_and_goods_are_not_defaulted() {
    assert_eq!(construction("How much for six?"), Some(Form::Goods { action: Goods::Price, item: None, count: Some(6) }));
    assert_eq!(construction("How many hammers have you got?"), Some(Form::Goods {
        action: Goods::Stock, item: Some(Concept::Hammer), count: None }));
    assert_eq!(construction("How much for zero?"), None);
    assert_eq!(construction("I'll take them tomorrow."), None);
    assert_eq!(construction("I won't take both."), None);
    assert_eq!(construction("He said, 'I'll take both.'"), None);
}

#[test]
fn invitations_leave_the_trade_unspecified() {
    for text in [
        "Do you want to trade?", "Barter?", "Would you like to barter with me?",
        "Can we trade?", "Let’s trade.", "Trade?", "Shall we barter", "Could I trade with you?",
    ] {
        assert_eq!(construction(text), Some(Form::Trade { barter: text.to_ascii_lowercase().contains("barter") }), "{text}");
    }
}

#[test]
fn challenges_keep_the_question_and_time() {
    for (text, why, past, aspect) in [
        ("Did you lie to me?", false, true, None), ("Are you lying?", false, false, Some(Aspect::Ongoing)),
        ("Why do you lie?", true, false, Some(Aspect::Habit)), ("Why did you lie to me?", true, true, None),
        ("Why were you lying?", true, true, Some(Aspect::Ongoing)), ("Have you lied?", false, true, Some(Aspect::Done)),
    ] {
        assert_eq!(construction(text), Some(Form::Challenge { why, past, aspect }), "{text}");
    }
}

#[test]
fn reads_short_trade_labels_quantifiers_and_incomplete_rephrasing() {
    for (text, form) in [
        ("Why clerk?", Form::WhyTrade(Concept::Clerk)),
        ("Why?", Form::Why), ("And wood?", Form::Topic(Concept::Wood)),
        ("How about the bread?", Form::Topic(Concept::Bread)),
        ("Why the smith?", Form::WhyTrade(Concept::Smith)),
        ("Why warden?", Form::WhyTrade(Concept::Guard)),
        ("Why merchant?", Form::WhyTrade(Concept::Trader)),
        ("Every single one.", Form::All), ("All of them.", Form::All),
        ("I mean that...", Form::Rephrase), ("I mean…", Form::Rephrase),
    ] {
        assert_eq!(construction(text), Some(form), "{text}");
    }
}

#[test]
fn finds_only_questions_about_the_speakers_own_past_act_of_asking() {
    for text in [
        "Did I ask about bread?", "Did I ask the smith about bread?",
        "What did I ask Wina about?", "When have I asked you about bread?",
        "What did I last ask you?",
        "Did I ask Wina about bread and wood?", "Did I ask Wina about bread at 9?",
    ] {
        assert!(personal_ask(text), "{text}");
    }
    for text in [
        "Did you ask about bread?", "Did I buy bread?", "Can I ask you about bread?",
        "Did I ask you about bread? Is it stale?", "Did I ask you and did you answer?",
        "“Did I ask you about bread?”", "Did I ask whether bread is fresh?",
    ] {
        assert!(!personal_ask(text), "{text}");
    }
}

#[test]
fn leaves_unrelated_and_more_specific_turns_to_the_general_reader() {
    for text in [
        "Can we trade bread for wood?", "Trade with me for an axe.", "Would she like to trade?",
        "Can you barter with him?", "Don't trade.", "Trade? Go on.", "\"Trade?\"", "“Trade”?",
        "Did you lie to him?", "Did you not lie to me?", "Why did she lie?", "You lied to me.",
        "Why did you lie about bread?", "Why bread?", "Why the man?", "Why the smith and the clerk?",
        "I mean that bread is stale.", "All of them are stale.", "I mean that? Trade?", "All.", "Every one.",
    ] {
        assert_eq!(construction(text), None, "{text}");
    }
}
