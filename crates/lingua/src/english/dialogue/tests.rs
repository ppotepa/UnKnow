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
        // a row that supplies words to a phrase asked alone declares no form: it gives the whole question (`supply.rs`)
        if row.means.starts_with("supply ") {
            for text in &row.examples {
                assert!(!super::supplied(text).is_empty(), "{}: {text}", row.name);
            }
            continue;
        }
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
fn quote_questions_keep_scope_without_consent() {
    use crate::asked::QuoteAsk;
    for (line, scope) in [
        ("How much altogether?", QuoteAsk::Total),
        ("How much is that in total?", QuoteAsk::Total),
        ("What is the total?", QuoteAsk::Total),
        ("How much each?", QuoteAsk::Unit),
        ("How much is that per item?", QuoteAsk::Unit),
        ("How many is that for?", QuoteAsk::Quantity),
    ] {
        let form = construction(line).expect(line);
        assert_eq!(form, Form::QuoteAsk(scope), "{line}");
        assert!(form.needs_context());
        let alternatives = meant(line);
        assert_eq!(alternatives.len(), 1, "{line}");
        assert!(alternatives[0].1.is_none(), "no lot is known yet: {line}");
    }
    assert_eq!(construction("How much for two loaves?"),
        Some(Form::Goods { action: Goods::Price, item: Some(Concept::Bread), count: Some(2) }));
    assert_eq!(construction("How much is the second one?"), Some(Form::PriceSelected));
    for line in ["How much?", "How much for two?", "How many?", "How much each...",
        "How much each? Yes!", "How much altogether if I buy two?", "I will take two."] {
        assert!(!candidates(line).iter().any(|c| matches!(c.form, Form::QuoteAsk(_))), "{line}");
    }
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

#[test]
fn a_keeper_of_a_named_site_is_the_owner_whatever_the_verb() {
    for text in ["Who runs the inn?", "Who keeps the inn?", "Who owns the inn?", "Who keeps this inn?", "Who runs the mill?"] {
        let site = if text.contains("mill") { Concept::Mill } else { Concept::Inn };
        assert_eq!(construction(text), Some(Form::Work(Work::Owner(site))), "{text}");
    }
    assert_eq!(construction("Who runs the inn?"), construction("Who keeps the inn?"));
}

#[test]
fn a_keeper_of_it_is_the_site_owner_as_owning_it_is() {
    for text in ["Who runs it?", "Who keeps it?", "Who owns it?"] {
        assert_eq!(construction(text), Some(Form::SiteOwner), "{text}");
    }
}

#[test]
fn run_with_this_stays_the_manager_question() {
    assert_eq!(construction("Who runs this shop?"), Some(Form::Work(Work::Manager(Concept::Shop))));
}

#[test]
fn she_runs_fast_is_not_a_keeper_question() {
    for text in ["She runs fast.", "Who runs fast?", "Runs the inn?"] {
        assert!(!matches!(construction(text), Some(Form::Work(_) | Form::SiteOwner)), "{text}");
    }
}

#[test]
fn where_is_the_mill_and_who_runs_it_keeps_the_first_request_and_names_the_second() {
    // "who runs it" (a keeper question of "it") is an open reader gap: the grammar's keeper-question takes "who runs the mill"
    // and "who runs it" only through a chart reading the turn path does not yet convert. The first request is a move, and the
    // second is a typed gap over its words, never silently dropped (partial-turn rule, turns/links.rs `composed_part`).
    let line = "Where is the mill and who runs it?";
    let who = line.find("who runs").expect("the second request");
    let (read, _) = crate::english::turns::read_turn(line, &crate::english::LanguageContext::everything());
    let turn = read.turns.first().unwrap_or_else(|| panic!("a turn: {read:?}"));
    assert!(turn.moves.iter().all(|mv| mv.scope == crate::plan::turn::Scope::Direct && !mv.can_act()), "{turn:?}");
    assert!(line[turn.moves[0].source.clone()].starts_with("Where"), "{:?}", &line[turn.moves[0].source.clone()]);
    match turn.moves.get(1) {
        Some(second) => {
            assert!(turn.moves[0].source.end <= second.source.start && second.source.end <= line.len(), "{turn:?}");
            assert!(line[second.source.clone()].contains("who runs"), "{:?}", &line[second.source.clone()]);
        }
        None => assert!(
            read.gaps.iter().any(|g| matches!(g, crate::plan::Gap::Unknown(r) | crate::plan::Gap::Unsupported(r) | crate::plan::Gap::Conversion(r) if r.start <= who && r.end > who)),
            "the second request is neither a move nor a gap: {read:?}"
        ),
    }
}

#[test]
fn an_agreement_opens_a_count() {
    assert_eq!(construction("Fine, give me one."), Some(Form::TakeCount(1)));
}

#[test]
fn another_news_skips_delivered_readings() {
    for line in ["Any other news?", "Any more news?", "Any other gossip?", "Any more rumours?"] {
        assert_eq!(construction(line), Some(Form::Notice(Notice::More)), "{line}");
    }
    assert_eq!(construction("Anything else?"), Some(Form::Story(Story::Next)));
    assert_eq!(construction("Repeat that."), Some(Form::Repeat));
    assert_eq!(construction("Any news?"), Some(Form::Notice(Notice::News)));
    for line in ["Any other jobs?", "Any other bread?", "Any other news from the farm?"] {
        assert_ne!(construction(line), Some(Form::Notice(Notice::More)), "{line}");
    }
}

#[test]
fn graded_attitude_reading() {
    use crate::english::port::English;
    use crate::mcl::{legend, Context, Ent, Node, Role, Tense};
    use crate::plan::LanguagePort;
    let reader = English::without_settings();
    for (line, event, person, negative, past) in [
        ("I like you.", "Like", true, false, false),
        ("I love you.", "Love", true, false, false),
        ("I dislike you.", "Dislike", true, false, false),
        ("I hate you.", "Hate", true, false, false),
        ("I do not hate you.", "Hate", true, true, false),
        ("I like bread.", "Like", false, false, false),
        ("I love bread.", "Love", false, false, false),
        ("I dislike bread.", "Dislike", false, false, false),
        ("I hate bread.", "Hate", false, false, false),
        ("I loved you.", "Love", true, false, true),
    ] {
        let read = reader.read_turn(line, &Context::default());
        let message = &read.turns.first().expect(line).moves.first().expect(line).meaning;
        let Some(Node::Ev { concept, roles, attrs }) = message.nodes.first() else {
            panic!("{line}: {}", message.spell());
        };
        assert_eq!(legend::name_of(*concept), event, "{line}");
        assert_eq!(attrs.negative, negative, "{line}");
        assert_eq!(matches!(attrs.tense, Some((Tense::Past, _))), past, "{line}");
        let at = |role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| message.nodes.get(usize::from(id.0)));
        assert_eq!(at(Role::Agent), Some(&Node::En(Ent::Speaker)), "{line}");
        let target = at(Role::Patient).or_else(|| at(Role::Theme));
        if person {
            assert_eq!(target, Some(&Node::En(Ent::Addressee)), "{line}");
        } else {
            assert!(matches!(target, Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Bread"), "{line}");
        }
    }
}

#[test]
fn acknowledge_requires_coverage_of_the_purchase_lead() {
    for line in ["Two.", "Two, please.", "2", "Two bags.", "Okay, two."] {
        let form = construction(line).expect(line);
        assert_eq!(form, Form::QuantityOnly(2), "{line}");
        assert!(form.needs_context());
    }
    for line in ["I'll take two.", "Fine, give me two."] {
        assert_eq!(construction(line), Some(Form::TakeCount(2)), "{line}");
    }
    assert!(!matches!(construction("0."), Some(Form::TakeCount(_) | Form::QuantityOnly(_))));
}
