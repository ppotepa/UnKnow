use crate::test_tongue::tongue;
use super::*;

#[test]
fn the_selected_language_handles_age_location_and_clarification_in_the_live_reply() {
    use lingua::mcl::{Context, Ent, Manner, Message, Node};
    use lingua::plan::{Clarification, ClarificationStyle, ClarificationWords, LanguagePort, Readings, Wording};

    struct Alternate { custom_words: bool }
    impl LanguagePort for Alternate {
        fn read(&self, line: &str, _: &Context) -> Readings {
            let meaning = match line {
                "Your years count?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Year | n3 En asked",
                "The well lies where?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 | n1 En D Well given | n2 En asked",
                "Your occupation, please?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked",
                "Family, if I may ask?" => "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Family",
                "Ena kora?" | "Hello, how old are you?" => "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Like agent:n1 theme:n2 | n1 En addressee | n2 En D Bread",
                _ => return Readings::default(),
            };
            let meaning = Message::parse(meaning).unwrap();
            Readings { candidates: vec![lingua::plan::Candidate { source: 0..line.len(), meaning, confidence: 90 }], gaps: Vec::new() }
        }

        fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
            if message.act == lingua::mcl::Act::Greet {
                return Some(Wording { text: "Friend, hail.".into(), lost: Vec::new() });
            }
            if message.nodes.iter().any(|node| matches!(node, Node::En(Ent::Desc { concept, .. })
                if lingua::mcl::legend::entry(*concept).class == lingua::mcl::legend::Class::Trade)) {
                return self.custom_words.then(|| Wording { text: "My occupation is so recorded.".into(), lost: Vec::new() });
            }
            if message.act == lingua::mcl::Act::Assert && message.nodes.iter().any(|node| {
                matches!(node, Node::En(Ent::Desc { concept, .. }) if matches!(
                    lingua::mcl::legend::name_of(*concept), "Family" | "Spouse" | "Child"
                ))
            }) {
                return self.custom_words.then(|| Wording { text: "My household is so recorded.".into(), lost: Vec::new() });
            }
            let years = message.nodes.iter().find_map(|node| match node {
                Node::En(Ent::Desc { concept, count: Some(n), .. })
                    if lingua::mcl::legend::name_of(*concept) == "Year" => Some(n),
                _ => None,
            })?;
            Some(Wording { text: format!("Years lived: {years}."), lost: Vec::new() })
        }

        fn clarify(&self, line: &str, request: Clarification<'_>, _: ClarificationStyle) -> Option<ClarificationWords> {
            let Clarification::Word { start, end, .. } = request else { return None };
            let word = line.get(start..end)?;
            Some(ClarificationWords { text: format!("That word, {word}?"), clause: false, asks: true })
        }
    }

    let run = |alternate, custom_words| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        if alternate {
            f.life.chat.language = crate::test_tongue::over(Alternate { custom_words });
        }
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        let age = only(tell_host(&mut f, if alternate { "Your years count?" } else { "How old are you?" }));
        let mixed = only(tell_host(&mut f, "Hi, how old are you?"));
        let route = only(tell_host(&mut f, if alternate { "The well lies where?" } else { "Where is the well?" }));
        let follow = only(tell_host(&mut f, "Is it nearby?"));
        let occupation = only(tell_host(&mut f, if alternate { "Your occupation, please?" } else { "What do you do?" }));
        let family = only(tell_host(&mut f, if alternate { "Family, if I may ask?" } else { "Do you have a family?" }));
        let repair = asked(&mut f, "Do you have any zorbleberries?");
        assert!(f.life.take_deed_trace().is_empty());
        let years = f.sim.world().people[f.host.index()].age;
        (age, mixed, route, follow, occupation, family, repair, years)
    };
    let (english, english_mixed, english_route, english_follow, english_occupation, english_family, _, years) = run(false, false);
    let (alternate, mixed, route, follow, occupation, family, repair, _) = run(true, true);
    let (_, _, _, _, fallback, family_fallback, _, _) = run(true, false);
    assert_eq!(alternate.utter.text, format!("Years lived: {years}."));
    assert_eq!(mixed.utter.text, format!("Friend, hail. Years lived: {years}."));
    assert_eq!(mixed.delivered_parts, english_mixed.delivered_parts);
    assert_eq!(mixed.delivered_parts.len(), 2);
    assert_eq!(mixed.delivered_parts[0].1.act, lingua::mcl::Act::Greet);
    assert_eq!(alternate.delivered_parts, english.delivered_parts);
    assert!(route.utter.text.to_ascii_lowercase().contains("well"), "{}", route.utter.text);
    assert!(!route.delivered_parts.is_empty());
    assert_eq!(route.delivered_parts, english_route.delivered_parts);
    assert_eq!(follow.utter.text, english_follow.utter.text);
    assert!(!occupation.delivered_parts.is_empty());
    assert_eq!(occupation.delivered_parts, english_occupation.delivered_parts);
    assert_eq!(occupation.utter.text, "My occupation is so recorded.");
    assert_eq!(fallback.utter.text, english_occupation.utter.text);
    assert_eq!(fallback.delivered_parts, english_occupation.delivered_parts);
    assert!(!family.delivered_parts.is_empty());
    assert_eq!(family.delivered_parts, english_family.delivered_parts);
    assert_eq!(family.utter.text, "My household is so recorded.");
    assert_eq!(family_fallback.utter.text, english_family.utter.text);
    assert_eq!(family_fallback.delivered_parts, english_family.delivered_parts);
    assert_eq!(repair, "That word, zorbleberries?");
    let ask_liking = |line: &str, alternate| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        if alternate {
            f.life.chat.language = crate::test_tongue::over(Alternate { custom_words: false });
        }
        let answer = only(tell_host(&mut f, line));
        assert!(f.life.take_deed_trace().is_empty());
        // liked, or what it is when it holds nothing for or against ("It is bread."): never a made-up dislike
        assert!(matches!(answer.plan.utt.content.as_ref().map(|content| content.pred), Some(Concept::Like | Concept::Be)));
        (answer.utter.text, answer.delivered_parts)
    };
    let english_liking = ask_liking("Do you like bread?", false);
    assert_eq!(ask_liking("Ena kora?", true), english_liking);
    assert_eq!(ask_liking("Hello, how old are you?", true), english_liking);
}

#[test]
fn projected_embedded_preference_preserves_the_direct_answer() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        let answer = only(tell_host(&mut f, line));
        // liked, or what it is when it holds nothing for or against ("It is bread."): never a made-up dislike
        assert!(matches!(answer.plan.utt.content.as_ref().map(|content| content.pred), Some(Concept::Like | Concept::Be)));
        assert!(!answer.delivered_parts.is_empty());
        assert!(f.life.take_deed_trace().is_empty());
        answer.delivered_parts
    };
    let embedded = "Could you tell me whether you like bread?";
    let parsed = crate::test_tongue::parse_turn(embedded).expect("embedded construction");
    let question = &parsed.questions[0];
    assert_eq!(&embedded[question.span.0..question.span.1], "whether you like bread");
    assert_eq!(question.surface(embedded), Some("whether you like bread"));
    let direct = "Do you like bread?";
    let standalone = lingua::tongues::graph_read(direct, &LanguageContext::everything()).unwrap();
    let meaning = |reading| tongue().heard(reading).0.canonical();
    assert_eq!(meaning(question.reading().unwrap()), meaning(&standalone.readings[0]));
    assert_eq!(run(embedded), run(direct));
    // "Do you know whether you want to sell bread?" is no compatibility construction since the to-infinitive question has a recipe (W8-S17).
    for line in [
        "Do you know whether it is open?",
        "Do you know whether you like it?",
    ] {
        let turn = crate::test_tongue::parse_turn(line).expect("compatibility construction");
        assert!(turn.questions[0].analysis().is_none(), "{line}");
    }
}

#[test]
fn deferred_embedded_preference_keeps_its_topic_and_role_in_both_ports() {
    use lingua::mcl::{Ent, Node, Role};

    let run = |line: &str, alternate| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        if alternate { f.life.chat.language = crate::test_tongue::over(DecliningLanguage); }
        only(tell_host(&mut f, "Do you have bread?"));
        f.life.set_lab(true);
        let answer = only(tell_host(&mut f, line));
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        let [reading] = report.analysis.readings.as_slice() else { panic!("{:?}", report.analysis.readings); };
        let (meaning, loss) = tongue().heard(reading);
        assert!(loss.0.is_empty(), "{line}: {loss:?}");
        let content = reading.utt.content.as_ref().unwrap();
        assert_eq!(content.agent, lingua::say::Arg::Addressee);
        let object = match &content.patient {
            lingua::say::Arg::None => &content.thing,
            patient => patient,
        };
        let lingua::say::Arg::Thing { concept, referent, .. } = object else {
            panic!("expected a thing as the object of liking: {content:?}");
        };
        assert_eq!(*concept, Concept::Bread);
        let Node::Ev { roles, .. } = &meaning.nodes[0] else { panic!("expected a liking question"); };
        let patient = roles.iter().find(|(role, _)| *role == Role::Patient).unwrap().1;
        let patient = &meaning.nodes[usize::from(patient.0)];
        if line.contains("like it") {
            let id = referent.expect("a resolved reference to the bread in the previous exchange");
            assert_eq!(*patient, Node::En(Ent::Thing(id)));
        } else {
            assert!(matches!(patient, Node::En(Ent::Desc { concept, .. }) if *concept == Concept::Bread.mcl()));
        }
        assert!(f.life.take_deed_trace().is_empty());
        let spans: Vec<_> = report.child_spans.iter().map(|&(i, j)| line[i..j].to_owned()).collect();
        (meaning.canonical(), answer.utter.text, answer.delivered_parts, spans)
    };

    let (_, text, parts, _) = run("Do you like bread?", false);
    let embedded = "Do you know whether you like it?";
    let turn = crate::test_tongue::parse_turn(embedded).unwrap();
    let [question] = turn.questions.as_slice() else { panic!("expected a deferred child"); };
    assert!(question.analysis().is_none());
    let (start, end) = question.span;
    assert_eq!(&embedded[start..end], "whether you like it");
    let english = run(embedded, false);
    assert_eq!(english.3, ["whether you like it"]);
    assert_eq!(english.1, text);
    assert_eq!(english.2, parts);
    assert_eq!(run(embedded, true), english);
}

#[test]
fn projected_embedded_hours_use_the_direct_site_policy() {

    struct Alternate;
    impl lingua::plan::LanguagePort for Alternate {
        fn read(&self, _: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
            lingua::plan::Readings::default()
        }

        fn word(
            &self, message: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner,
        ) -> Option<lingua::plan::Wording> {
            use lingua::mcl::{Ent, Node, Role};
            let [Node::Ev { roles, .. }, ..] = message.nodes.as_slice() else { return None };
            let (_, site) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
            if !matches!(message.nodes[site.0 as usize], Node::En(Ent::Place(_))) { return None; }
            let Some((_, until)) = roles.iter().find(|(role, _)| *role == Role::Until) else {
                return Some(lingua::plan::Wording {
                    text: "Here is the current schedule.".into(), lost: Vec::new(),
                });
            };
            let Node::En(Ent::Desc { concept, count: Some(hour), .. }) = &message.nodes[until.0 as usize]
                else { return None };
            if lingua::mcl::legend::name_of(*concept) != "ClockHour" { return None; }
            Some(lingua::plan::Wording {
                text: format!("At night, the inn stays open until {hour}:00."), lost: Vec::new(),
            })
        }
    }

    let run = |line: &str, alternate: bool| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        if alternate { f.life.chat.language = crate::test_tongue::over(Alternate); }
        let contextual = line.contains("whether it is open");
        if contextual {
            let _ = only(tell_host(&mut f, "Where is the inn?"));
            f.life.take_lab();
            assert!(f.life.take_deed_trace().is_empty());
        }
        let answer = only(tell_host(&mut f, line));
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        let form = if contextual { "opening-there" } else { "opening" };
        assert_eq!(report.graph.as_deref(), Some(form), "{line}: {}", answer.utter.text);
        if contextual {
            use lingua::mcl::{Ent, Node, Role};
            let [(start, end)] = report.child_spans.as_slice() else { panic!("expected one child"); };
            assert_eq!(&line[*start..*end], "whether it is open");
            let reading = report.analysis.readings.first().expect("bound hours reading");
            let selected = tongue().heard(reading).0;
            let Node::Ev { roles, .. } = &selected.nodes[0] else { panic!("expected the bound question"); };
            let theme = roles.iter().find(|(role, _)| *role == Role::Theme).unwrap().1;
            assert!(matches!(&selected.nodes[theme.0 as usize], Node::En(Ent::Desc { concept, .. })
                if *concept == Concept::Inn.mcl()), "{selected:?}");
        }
        assert!(f.life.take_deed_trace().is_empty());
        let inn = f.sim.world().person(f.host).work;
        let [(_, message)] = answer.delivered_parts.as_slice() else {
            panic!("{line}: {:?}", answer.delivered_parts);
        };
        assert!(message.nodes.iter().any(|node| matches!(node,
            lingua::mcl::Node::En(lingua::mcl::Ent::Place(id)) if *id == inn.0)), "{message:?}");
        if line.contains("at night") {
            let (_, closes) = crate::public_hours(f.sim.world(), &f.soc, inn).unwrap();
            assert!(message.nodes.iter().any(|node| matches!(node,
                lingua::mcl::Node::En(lingua::mcl::Ent::Desc { concept, count: Some(hour), .. })
                    if lingua::mcl::legend::name_of(*concept) == "ClockHour" && *hour == u16::from(closes)
            )), "{message:?}");
            let quote = only(tell_host(&mut f, "And what did you say?"));
            assert_eq!(quote.utter.text, tongue().reported_answer(&answer.utter.text));
            let expected = tongue().report_plan(message).expect("reportable schedule");
            let [(_, delivered_report)] = quote.delivered_parts.as_slice() else {
                panic!("{line}: {:?}", quote.delivered_parts);
            };
            let expected = expected.utt.content.and_then(|c| c.frame).and_then(|f| f.message)
                .expect("reported schedule meaning");
            assert_eq!(delivered_report, expected.as_ref());
            assert!(f.life.take_deed_trace().is_empty());
        }
        (answer.utter.text, answer.delivered_parts)
    };
    for (embedded, child, direct) in [
        ("Do you know whether the inn is open?", "whether the inn is open", "Is the inn open?"),
        ("Do you know whether the inn is open at night?", "whether the inn is open at night", "Is the inn open at night?"),
    ] {
        let turn = crate::test_tongue::parse_turn(embedded).expect("embedded hours construction");
        let [question] = turn.questions.as_slice() else { panic!("{embedded}"); };
        assert_eq!(question.surface(embedded), Some(child));
        assert!(question.analysis().is_some());
        assert_eq!(question.form.as_ref().map(|(_, form)| form.clone()), tongue().form_of(direct));
        assert_eq!(run(embedded, false), run(direct, false));
    }
    let line = "Is the inn open at night?";
    let (words, delivered) = run(line, true);
    assert!(words.starts_with("At night, the inn stays open until "), "{words}");
    assert_eq!(delivered, run(line, false).1);
    let line = "Is the inn open?";
    let (words, delivered) = run(line, true);
    assert_eq!(words, "Here is the current schedule.");
    assert_eq!(delivered, run(line, false).1);
    let line = "Do you know whether it is open?";
    let (words, delivered) = run(line, true);
    assert_eq!(words, "Here is the current schedule.");
    assert_eq!(delivered, run(line, false).1);
}

#[test]
fn embedded_workplace_question_preserves_the_direct_answer() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let name = f.sim.world().place(f.sim.world().person(f.host).work).name.clone();
        let spoken = only(tell_host(&mut f, line));
        assert!(spoken.utter.text.contains(name.as_str()), "{}: {}", line, spoken.utter.text);
        assert!(!spoken.delivered_parts.is_empty());
        assert!(f.life.take_deed_trace().is_empty());
        spoken.delivered_parts
    };
    assert_eq!(run("Where do you work?"), run("Do you know where you work?"));
}

#[test]
fn the_language_port_can_word_a_farewell_while_town_closes_the_conversation() {
    use lingua::mcl::{Context, Manner, Message};
    use lingua::plan::{LanguagePort, Readings, Wording};
    struct Alternate;

    impl LanguagePort for Alternate {
        fn read(&self, text: &str, context: &Context) -> Readings {
            if text != "I bid you adieu." { return Readings::default(); }
            let mut readings = crate::test_tongue::tongue().read_direct("Goodbye.", context);
            for candidate in &mut readings.candidates {
                candidate.source = 0..text.len();
            }
            readings
        }

        fn word(&self, meaning: &Message, _: &Context, _: Manner) -> Option<Wording> {
            (meaning.act == lingua::mcl::Act::Farewell).then(|| Wording {
                text: "Fare thee well.".into(), lost: Vec::new(),
            })
        }
    }

    let run = |alternate| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let _ = asked(&mut f, "Hello.");
        f.life.set_lab(true);
        if alternate { f.life.chat.language = crate::test_tongue::over(Alternate); }
        let spoken = only(tell_host(&mut f, if alternate { "I bid you adieu." } else { "Goodbye." }));
        let operations = f.life.take_deed_trace();
        assert!(matches!(operations.as_slice(), [DeedTrace { deed: Deed::Leave, outcome: DeedOutcome::Applied, .. }]));
        assert!(f.life.chat.convs.iter().any(|conversation| conversation.closed));
        assert!(spoken.delivered_parts.iter().any(|(_, meaning)| meaning.act == lingua::mcl::Act::Farewell));
        spoken
    };
    let english = run(false);
    let alternate = run(true);
    assert_eq!(alternate.utter.text, "Fare thee well.");
    assert_eq!(alternate.delivered_parts, english.delivered_parts);
}

#[test]
fn the_visitors_age_is_neither_the_residents_age_nor_an_item() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let answer = asked(&mut f, "Can you tell me how old I am?");
    assert!(answer.contains("know") && !answer.contains("year") && !answer.contains("41"), "{answer}");
}

#[test]
fn a_repeated_age_question_is_answered_once_but_distinct_subjects_are_both_answered() {
    for (line, distinct) in [
        ("How old are you and how old are you?", false),
        ("How old are you and how old am I?", true),
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
        let years = f.sim.world().people[f.host.index()].age.to_string();
        let answer = asked(&mut f, line);
        assert_eq!(answer.matches(&years).count(), 1, "{line}: {answer}");
        assert_eq!(answer.contains("know"), distinct, "{line}: {answer}");
        let trace = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        assert_eq!(trace.child_spans.len(), 2);
        assert_eq!(trace.earlier.is_some(), distinct);
    }
}

#[test]
fn two_questions_keep_local_answers_and_a_later_recall_can_find_the_first() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let answer = asked(&mut f, "Do you have bread and where can I sleep?");
    assert!(answer.contains("loaves") && answer.contains("sleep"), "{answer}");
    let remember = asked(&mut f, "Did I ask you about bread?");
    assert!(remember.contains("Yes") || remember.contains("ago") || remember.contains("think so"), "{remember}");
}

#[test]
fn projected_locations_use_the_same_route_policy_under_an_opening_or_request() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let spoken = only(tell_host(&mut f, line));
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        assert_eq!(report.graph.as_deref(), Some("locate-place"));
        assert!(spoken.utter.text.to_ascii_lowercase().contains("well"), "{}", spoken.utter.text);
        let mut meanings = spoken.delivered_parts.into_iter().map(|(_, meaning)| meaning);
        if line.starts_with("Hi,") {
            assert_eq!(meanings.next().unwrap().act, lingua::mcl::Act::Greet);
        }
        let route = meanings.next().expect("a delivered route answer");
        assert!(meanings.next().is_none());
        route
    };
    assert_eq!(run("Hi, where is the well?"), run("Do you know where the well is?"));
}

#[test]
fn a_coordinated_hours_reference_uses_the_site_of_its_first_child() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let answer = only(tell_host(&mut f, line));
        assert!(f.life.take_deed_trace().is_empty());
        assert_eq!(answer.delivered_parts.len(), 2, "{}", answer.utter.text);
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        assert_eq!(report.child_spans.len(), 2);
        let tail = report.child_spans[1];
        (answer.delivered_parts, line[tail.0..tail.1].to_owned())
    };
    let (bound, tail) = run("Where is the inn and is it open?");
    assert_eq!(tail, "is it open");
    let (explicit, _) = run("Where is the inn and is the inn open?");
    assert_eq!(bound, explicit);
}

#[test]
fn a_coordinated_nearby_question_uses_its_own_destination() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        only(tell_host(&mut f, "Where is the inn?"));
        f.life.set_lab(true);
        let answer = only(tell_host(&mut f, line));
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        assert_eq!(report.child_spans.len(), 2);
        let (start, end) = report.child_spans[1];
        assert!(f.life.take_deed_trace().is_empty());
        (answer.delivered_parts, line[start..end].to_owned())
    };
    let (bound, tail) = run("Where is the well and is it nearby?");
    let (explicit, _) = run("Where is the well and is the well nearby?");
    assert_eq!(tail, "is it nearby");
    assert_eq!(bound.len(), 2);
    assert_eq!(bound, explicit);
}

#[test]
fn a_projected_name_question_keeps_its_pending_completion() {
    let line = "Could you tell me what your name is?";
    let turn = crate::test_tongue::parse_turn(line).unwrap();
    let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
    assert!(question.analysis().is_some());
    assert_eq!(question.surface(line), Some("what your name is"));

    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.say(line, Volume::Say, Some(f.host));
    let pending = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor)
        .expect("the keeper has a reply due");
    assert_eq!(pending.completed.as_deref(), Some("What is your name?"));
}

#[test]
fn an_unbound_hours_child_requests_clarification_without_a_deed() {
    let run = |alternate| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        if alternate { f.life.chat.language = crate::test_tongue::over(DecliningLanguage); }
        let answer = only(tell_host(&mut f, "Do you know whether it is open?"));
        let report = f.life.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        let [reading] = report.analysis.readings.as_slice() else {
            panic!("expected one repair reading, got {:?}", report.analysis.readings);
        };
        assert_eq!(reading.utt.act, Act::Clarify);
        assert!(reading.utt.content.is_none());
        assert!(answer.utter.text.ends_with('?'), "{}", answer.utter.text);
        assert!(f.life.take_deed_trace().is_empty());
        (answer.utter.text, answer.delivered_parts)
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn projected_sleep_questions_deliver_the_same_place_without_a_deed() {
    let run = |line: &str| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let answer = only(tell_host(&mut f, line));
        assert!(answer.utter.text.contains("sleep"), "{}", answer.utter.text);
        assert!(f.life.take_deed_trace().is_empty());
        let mut meanings = answer.delivered_parts.into_iter().map(|(_, meaning)| meaning);
        let meaning = meanings.next().expect("delivered sleep answer");
        assert!(meanings.next().is_none());
        (answer.utter.text, meaning)
    };
    assert_eq!(run("Where can I sleep?"), run("Would you tell me where I can sleep?"));
}

/// An adapter that covers no line: it refuses every one with a gap, or (with `gap` false) declines it with none, and
/// counts the turns it was asked to read.
struct Refusing {
    gap: bool,
    turns_read: std::rc::Rc<std::cell::Cell<usize>>,
}

impl lingua::plan::LanguagePort for Refusing {
    fn read(&self, text: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
        let gaps = if self.gap { vec![lingua::plan::Gap::Unsupported(0..text.len())] } else { Vec::new() };
        lingua::plan::Readings { candidates: Vec::new(), gaps }
    }

    fn read_turn(&self, text: &str, context: &lingua::mcl::Context) -> lingua::plan::TurnReadings {
        self.turns_read.set(self.turns_read.get() + 1);
        lingua::plan::TurnReadings::of(self.read(text, context))
    }

    fn word(&self, _: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner)
        -> Option<lingua::plan::Wording> { None }
}

/// What the host read of "Do you have bread?" with the given adapter (`None`: the English one): the readings the
/// English analysis held, the number of lines the lab recorded for the line, and the adapter's turn reads.
fn l41_read(language: Option<Refusing>) -> (usize, usize, usize) {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let counter = language.as_ref().map(|l| l.turns_read.clone());
    if let Some(language) = language { f.life.chat.language = crate::test_tongue::over(language); }
    // Counted at the line itself: a listener may hear it in part (another text in its trace), and the replies that
    // follow are read by their own listeners.
    let to = Some(f.host);
    f.say("Do you have bread?", Volume::Say, to);
    let asked = counter.map_or(0, |c| c.get());
    let reads = f.life.take_lab();
    let host = reads.iter().find(|r| r.listener == f.host).expect("the host read the line");
    (host.analysis.readings.len(), reads.len(), asked)
}

/// Card L41: a refusal with a gap reaches the NPC as a refusal: no English reading of the line is made for it, while
/// a line the adapter only passes on is still read by English and English itself reacts as before.
#[test]
fn a_port_refusal_with_a_gap_leaves_no_english_reading_but_a_pass_and_english_still_read() {
    let (english, _, _) = l41_read(None);
    assert!(english > 0, "English reads the line");
    let counter = || std::rc::Rc::new(std::cell::Cell::new(0));
    let (refused, _, _) = l41_read(Some(Refusing { gap: true, turns_read: counter() }));
    assert_eq!(refused, 0, "no English reading behind a refusal");
    let (passed, _, _) = l41_read(Some(Refusing { gap: false, turns_read: counter() }));
    assert!(passed > 0, "a line the adapter passes on is read by English");
}

/// The adapter is asked once for each listener of a line, whichever way it answers, and a second listener's refusal
/// does not carry a reading over (each read is its own).
#[test]
fn the_adapter_is_asked_once_for_each_listener_and_nothing_leaks_between_them() {
    for gap in [true, false] {
        let turns_read = std::rc::Rc::new(std::cell::Cell::new(0));
        let (_, listeners, asked) = l41_read(Some(Refusing { gap, turns_read: turns_read.clone() }));
        assert!(listeners >= 1);
        assert_eq!(asked, listeners, "gap {gap}: one read of the adapter for each listener's trace");
    }
}
