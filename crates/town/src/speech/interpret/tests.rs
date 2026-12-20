use super::*;

fn choice(dialogue: Dialogue, attention: u8) -> Choice {
    Choice {
        analysis: moves::fragment(),
        reading: Reading { dialogue, before: Before { attention, ..Before::default() }, ..Reading::default() },
        trace: None,
    }
}

#[test]
fn competing_constructions_need_a_clear_lead_to_change_the_meaning() {
    let ordinary = Dialogue::Ordinary;
    let other = Dialogue::WhichQuestion;
    assert!(select_questions(vec![choice(ordinary, 50), choice(other, 50)]).is_none());
    assert!(select_questions(vec![choice(ordinary, 50), choice(other, 43)]).is_none());
    assert!(select_questions(vec![choice(ordinary, 50), choice(ordinary, 50)]).is_some());
    let selected = select_questions(vec![choice(ordinary, 42), choice(other, 50)]).unwrap();
    assert_eq!(selected.reading.dialogue, other);
}

#[test]
fn attention_selects_the_place_bound_within_each_candidate() {
    let line = "Where is the inn and is it open?";
    let turn = lingua::english::composition::parse(line).unwrap();
    let [first, second] = turn.questions.as_slice() else { panic!("expected a question pair"); };
    let route = |destination| Dialogue::Route { destination, query: Route::Location };
    let hours = |place| dialogue::Work::Hours { place: Some(place), when: dialogue::Hours::Now };
    let response = |analysis, dialogue, level| Choice {
        analysis,
        reading: Reading { dialogue, level: Some(level), ..Reading::default() },
        trace: Some(String::new()),
    };
    super::super::tests::with_counter_ground(|chat, listener, ground| {
        let bind = |destination, attention| chat.bind_questions(&turn, listener, Profile::default(), ground, |question, site| {
            if question.span == first.span {
                assert!(site.is_none());
                return Some(response(moves::route(Route::Location, destination), route(destination), attention));
            }
            assert_eq!(question.span, second.span);
            let query = hours(site.and_then(Anchor::site).expect("first child's site"));
            Some(response(moves::work(query), Dialogue::Work(query, None), 96))
        }).unwrap();
        let select = |inn, shrine| select_questions(vec![bind(Concept::Inn, inn), bind(Concept::Shrine, shrine)]);
        for (inn, shrine, place) in [(96, 72, Concept::Inn), (72, 96, Concept::Shrine)] {
            let winner = select(inn, shrine).unwrap();
            assert_eq!(winner.reading.dialogue, Dialogue::Work(hours(place), None));
            assert_eq!(winner.reading.before.question.as_deref().map(|(_, dialogue)| *dialogue), Some(route(place)));
            assert_eq!(winner.reading.before.spans, [first.span, second.span]);
        }
        assert!(select(96, 89).is_none());
    });
}

#[test]
fn question_choice_compares_roles_even_when_graph_node_numbers_differ() {
    let q = |text| {
        let frame = lingua::mcl::Message::parse(text).unwrap();
        let mut analysis = Engine.analyze("Do you have bread?", &LanguageContext::everything());
        let frame = lingua::english::Frame {
            tense: None, aspect: None, modality: lingua::mcl::Modality::None,
            act: None, message: Some(Box::new(frame)),
        };
        analysis.readings[0].utt.content.as_mut().unwrap().frame = Some(frame.clone());
        analysis.sentences[0].utt.content.as_mut().unwrap().frame = Some(frame);
        Choice { analysis, ..choice(Dialogue::Ordinary, 100) }
    };
    let left = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread");
    let right = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n2 theme:n1 | n1 En D Bread | n2 En addressee");
    let different = q("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n2 theme:n1 | n1 En D Grain | n2 En addressee");
    assert!(same_questions(&left, &right));
    assert!(!same_questions(&left, &different));
    assert!(select_questions(vec![left, right]).is_some());
}

#[test]
fn unresolved_roles_do_not_merge_when_the_projection_loses_them() {
    let with_pronoun = |pronoun| {
        let mut analysis = Engine.analyze("Do you have bread?", &LanguageContext::everything());
        for reading in analysis.readings.iter_mut().chain(analysis.sentences.iter_mut()) {
            let content = reading.utt.content.as_mut().unwrap();
            content.frame = None;
            content.thing = lingua::english::Arg::Third(pronoun);
        }
        Choice { analysis, ..choice(Dialogue::Ordinary, 100) }
    };
    let first = with_pronoun(0);
    let second = with_pronoun(1);
    assert_eq!(message(&first.analysis), message(&second.analysis));
    assert!(!same_questions(&first, &second));
    assert!(select_questions(vec![first, second]).is_none());
}
#[test]
fn question_identity_ignores_paraphrasing_and_keeps_time_and_participants() {
    let context = LanguageContext::everything();
    let question = |line: &str| Choice {
        analysis: Engine.analyze(line, &context),
        ..choice(Dialogue::Ordinary, 100)
    };
    let age = question("How old are you?");
    assert!(same_answer_issue(&age, &question("How old are you")));
    assert!(!same_answer_issue(&age, &question("How old am I?")));
    let today = question("Did I ask you this morning about bread?");
    let same = Choice {
        analysis: read::implicit_recall("Did I ask this morning about bread?", &context).unwrap(),
        ..choice(Dialogue::Ordinary, 100)
    };
    let yesterday = question("Did I ask you about bread yesterday?");
    assert!(same_answer_issue(&today, &same));
    assert!(same_answer_issue(&yesterday, &yesterday));
    assert!(!same_answer_issue(&today, &yesterday));
}

#[test]
fn a_selection_needs_a_candidate_and_one_supported_candidate_wins_alone() {
    assert!(select_questions(Vec::new()).is_none(), "no compatible role, no choice");
    let alone = select_questions(vec![choice(Dialogue::WhichItem, 0)]).expect("one supported role is a choice");
    assert_eq!(alone.reading.dialogue, Dialogue::WhichItem);
    // Equal confidence and the same question: the first of them stands and the order does not matter.
    let both = select_questions(vec![choice(Dialogue::Ordinary, 60), choice(Dialogue::Ordinary, 60)]).expect("the same question twice is one");
    assert_eq!(both.reading.dialogue, Dialogue::Ordinary);
}
