use super::children::can_reuse_classes;
use super::*;

#[test]
fn preferred_local_forms_preserve_ties_and_reject_a_partially_represented_rank() {
    use dialogue::{Candidate, Form, Hours, Work};
    use super::super::Concept;

    let parse = dialogue::candidates("Is the inn open?").into_iter().next().unwrap().parse;
    let site = |place| Form::Work(Work::Hours { place: Some(place), when: Hours::Now });
    let supported = |form: &Form| matches!(form, Form::Work(Work::Hours { .. }));
    let inn = site(Concept::Inn);
    let shrine = site(Concept::Shrine);
    let unprojected = Form::Work(Work::Open(Some(Concept::Inn)));
    let candidates = |forms: &[Form]| Some(forms.iter().cloned().map(|form| Candidate { form, parse: parse.clone() }).collect());

    let forms = preferred_forms(candidates(&[inn.clone(), inn.clone(), shrine.clone()]), supported).unwrap().unwrap();
    assert_eq!(forms.into_iter().map(|(_, form)| form).collect::<Vec<_>>(), [inn.clone(), shrine]);
    assert!(matches!(preferred_forms(candidates(&[inn, unprojected]), supported), Some(Err(()))));
}

#[test]
fn contextual_sites_keep_the_child_span_and_compatibility_form() {
    use dialogue::{Form, Hours, Route};

    for (input, child, direct, expected) in [
        ("Hi, is it open?", "is it open", "Is it open?", Form::SiteHours(Hours::Now)),
        ("Do you know whether it is open at night?", "whether it is open at night",
            "Is it open at night?", Form::SiteHours(Hours::Night)),
        ("Hi, when does it open?", "when does it open", "When does it open?",
            Form::SiteHours(Hours::Opening)),
        ("Where is the well and is it nearby?", "is it nearby", "Is it nearby?",
            Form::Route { query: Route::Near, destination: None }),
        ("Could you tell me whether it is nearby?", "whether it is nearby", "Is it nearby?",
            Form::Route { query: Route::Near, destination: None }),
        ("Could you tell me how far it is?", "how far it is", "How far is it?",
            Form::Route { query: Route::Distance, destination: None }),
        ("Hi, how long is the walk?", "how long is the walk", "How long is the walk?",
            Form::Route { query: Route::Duration, destination: None }),
    ] {
        let turn = parse(input).unwrap_or_else(|| panic!("{input}"));
        let question = turn.questions.last().unwrap();
        let tree = &turn.parse.tree;
        let node = tree.kid(0, "second").or_else(|| tree.kid(0, "first")).unwrap();
        let local = local_questions(tree, &classify(input), node).unwrap().unwrap();
        assert!(!turn.is_incomplete(), "{input}");
        assert_eq!(input.get(question.span.0..question.span.1), Some(child));
        assert_eq!(question.surface(input), Some(direct));
        assert!(question.analysis().is_none(), "{input}");
        assert_eq!(dialogue::construction(direct).as_ref(), Some(&expected));
        assert_eq!(question.form.as_ref().map(|(_, form)| form), Some(&expected));
        assert!(local.iter().any(|(_, form)| form == &expected), "{input}");
    }
}

#[test]
fn expletive_it_keeps_its_ordinary_reading_without_a_site() {
    let input = "Could you tell me whether it is late?";
    let turn = parse(input).unwrap();
    let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
    let tree = &turn.parse.tree;
    assert!(local_questions(tree, &classify(input), tree.kid(0, "first").unwrap()).is_none());
    assert!(!turn.is_incomplete());
    assert_eq!(&input[question.span.0..question.span.1], "whether it is late");
    assert_eq!(question.surface(input), Some("whether it is late"));
    assert_eq!(question.completion(input), Some("Is it late?"));
    assert!(question.form.is_none());
    let content = |r: &super::super::Reading| r.utt.content.as_ref().map(|c| (r.utt.act, c.pred, c.agent.clone(), c.quality));
    assert_eq!(question.reading().and_then(content), content(&super::super::speech::late_query()));
}

#[test]
fn normalized_questions_without_dialogue_forms_keep_their_child_readings() {
    // these pin the shapes of words that read a child before the chart does
    set_graph_children(false);
    use super::super::{speech, Concept};

    for (input, child, completion, expected) in [
        ("I was wondering if you sell bread.", "if you sell bread", "Do you sell bread?",
            speech::sell_query(Concept::Bread)),
        ("Who are you and what do you do?", "Who are you", "Who are you?",
            speech::who_are_you_query()),
    ] {
        let turn = parse(input).unwrap();
        let question = &turn.questions[0];
        assert!(question.form.is_none());
        assert_eq!(question.surface(input), Some(child));
        assert_eq!(question.completion(input), Some(completion));
        assert_eq!(question.reading(), Some(&expected));
    }
}

#[test]
fn normalized_child_forms_keep_selected_roles_and_compatibility_wording() {
    // these pin the shapes of words that read a child before the chart does
    set_graph_children(false);
    use super::super::speech;
    let cases = [
        ("Good morning, ", "do you have any bread", "Do you have any bread?", "stock-available", "AskIf", 80,
            "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread given"),
        ("Could you tell me ", "whether you have bread", "Do you have bread?", "stock-available", "AskIf", 80,
            "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread given"),
        ("Excuse me, ", "which way to the inn", "Which way to the inn?", "ask-way", "AskWh", 80,
            "n0 Ev Be theme:n1 place:n2 t:now a:state | n1 En D Inn given | n2 En asked"),
        ("Hello, ", "are you married", "Are you married?", "marriage", "AskIf", 80,
            "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Spouse q:Plural"),
        ("Can you tell me ", "if you have children", "Do you have children?", "children", "AskIf", 80,
            "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Child q:Plural"),
        ("Can you tell me ", "who lives with you", "Who lives with you?", "housemates", "AskWh", 80,
            "n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En asked | n2 En D Home of:n3 given | n3 En addressee"),
        ("Please tell me ", "what your name is", "What is your name?", "personal-detail", "AskWh", 92,
            "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En asked"),
        ("Tell me ", "who runs this shop", "Who runs this shop?", "manage-workplace", "AskWh", 80,
            "n0 Ev Labour agent:n1 place:n2 t:now | n1 En asked | n2 En D Shop given"),
        ("Do you know ", "whether you work at the forge", "Do you work at the forge?", "work-at", "AskIf", 80,
            "n0 Ev Labour agent:n1 place:n2 t:now | n1 En addressee | n2 En D Forge given"),
        ("Could you tell me ", "whether anyone is in trouble", "Is anyone in trouble?", "need-help", "AskWh", 92,
            "n0 Ev Need agent:n1 theme:n2 t:now a:state | n1 En asked | n2 En D Help"),
        ("Hi, ", "where is your home", "Where is your home?", "where-home", "AskWh", 80,
            "n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En addressee | n2 En asked"),
        ("Hi, ", "how are you today", "How are you today?", "ask-condition-today", "AskWh", 80,
            "n0 Ev Be theme:n1 time:n2 quality:n3 t:now a:state | n1 En addressee | n2 En D Today | n3 En asked"),
    ];
    for (prefix, child, completion, label, act, confidence, roles) in cases {
        let input = format!("{prefix}{child}?");
        let turn = parse(&input).unwrap_or_else(|| panic!("{input}"));
        let words = classify(&input);
        let tree = &turn.parse.tree;
        let tokens = tokens(grammar(), &words);
        let mut clause = direct_words(tree, &words, &tokens, tree.kid(0, "first").unwrap()).unwrap();
        assert!(can_reuse_classes(&clause), "{input}");
        clause.push(synthetic("?", (input.len(), input.len())));
        assert_eq!(preferred_forms(dialogue::child_candidates(&clause), |_| true),
            preferred_forms(dialogue::child_candidates(&classify(completion)), |_| true), "{input}");
        let [question] = turn.questions.as_slice() else { panic!("{input}") };
        assert_eq!(question.span, (prefix.len(), prefix.len() + child.len()), "{input}");
        assert_eq!(question.surface(&input), Some(child), "{input}");
        assert_eq!(question.completion(&input), Some(completion), "{input}");
        assert_eq!(question.form.as_ref().map(|(name, _)| name.as_str()), Some(label), "{input}");
        let reading = question.reading().unwrap_or_else(|| panic!("{input}"));
        assert_eq!(reading.confidence, confidence, "{input}");
        let expected = crate::mcl::Message::parse(&format!(
            "mcl1 {act} sp:speaker ad:addressee c:DontKnow s:None | {roles}"
        )).unwrap();
        assert_eq!(speech::heard(reading).0.canonical(), expected.canonical(), "{input}");
    }
}

#[test]
fn normalized_words_reclassify_names_lexical_units_and_contractions() {
    let phrase = |words: &[&str]| words.iter().map(|word| synthetic(word, (0, word.len()))).collect::<Vec<_>>();
    assert!(can_reuse_classes(&phrase(&["what", "is", "your", "name"])));
    assert!(!can_reuse_classes(&phrase(&["where", "is", "Sarner", "Goods"])));
    assert!(!can_reuse_classes(&phrase(&["where", "is", "the", "notice", "board"])));
    let mut words = phrase(&["what", "is", "your", "name"]);
    words[1].orig = "'s".into();
    assert!(!can_reuse_classes(&words));
}

#[test]
fn normalized_contextual_forms_remain_compatibility_children() {
    // these pin the shapes of words that read a child before the chart does
    set_graph_children(false);
    use dialogue::{Form, Residence};
    for (input, surface, form) in [
        ("Could you tell me whether you live here?", "Do you live here?", Form::Residence(Residence::Here)),
        ("Excuse me, did I ask you about bread?", "Did I ask you about bread?",
            Form::Memory { event: super::super::Concept::Ask, item: Some(super::super::Concept::Bread) }),
    ] {
        let turn = parse(input).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("{input}") };
        assert!(question.analysis().is_none(), "{input}");
        assert_eq!(question.form.as_ref().map(|(_, form)| form), Some(&form), "{input}");
        assert_eq!(question.surface(input), Some(surface), "{input}");
        assert_eq!(question.completion(input), Some(surface), "{input}");
    }
    assert!(!can_reuse_classes(&classify("Who runs North Market?")));
    assert!(!can_reuse_classes(&classify("What's got in?")));
}

#[test]
fn modal_exchange_children_keep_selected_roles_form_and_original_span() {
    use dialogue::{Form, Goods, Payment};
    use super::super::{speech, Concept};

    let borrow = Form::Goods { action: Goods::Borrow { yours: true }, item: Some(Concept::Hammer), count: None };
    let borrow_meaning = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Borrow agent:n1 theme:n2 source:n3 | n1 En speaker | n2 En D Hammer of:n3 given | n3 En addressee";
    let pay_meaning = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Pay agent:n1 recipient:n2 t:fut | n1 En speaker | n2 En addressee";
    for (input, child, name, form, meaning, embedded) in [
        ("Hi, may I borrow your hammer?", "may I borrow your hammer", "ask-loan", borrow.clone(), borrow_meaning, false),
        ("I wonder if I can borrow your hammer.", "if I can borrow your hammer", "ask-loan", borrow, borrow_meaning, true),
        ("Do you know whether I can pay later?", "whether I can pay later", "deferred-pay", Form::Payment(Payment::Later), pay_meaning, true),
        ("Hi, can I pay later?", "can I pay later", "deferred-pay", Form::Payment(Payment::Later), pay_meaning, false),
    ] {
        let turn = parse(input).unwrap_or_else(|| panic!("{input}"));
        let [question] = turn.questions.as_slice() else { panic!("{input}"); };
        let tree = &turn.parse.tree;
        let local = local_questions(tree, &classify(input), tree.kid(0, "first").unwrap()).unwrap().unwrap();
        assert_eq!(local, [(name.to_owned(), form.clone())]);
        assert_eq!(question.form, Some((name.to_owned(), form)));
        assert_eq!(turn.is_embedded(), embedded);
        assert_eq!(&input[question.span.0..question.span.1], child);
        assert_eq!(question.surface(input), Some(child));
        let reading = question.reading().expect("projected child");
        let (selected, lost) = speech::heard(reading);
        assert_eq!(reading.confidence, 80);
        assert!(lost.0.is_empty());
        assert_eq!(selected.canonical(), crate::mcl::Message::parse(meaning).unwrap().canonical());
    }
}

#[test]
fn a_borrowed_pronoun_still_needs_listener_context() {
    use dialogue::{Form, Goods};

    let input = "I wonder if I can borrow it.";
    let turn = parse(input).unwrap();
    let [question] = turn.questions.as_slice() else { panic!("expected one child"); };
    assert_eq!(&input[question.span.0..question.span.1], "if I can borrow it");
    assert_eq!(question.surface(input), Some("Can I borrow it?"));
    assert!(question.reading().is_none());
    assert_eq!(question.form, Some(("ask-loan".to_owned(), Form::Goods {
        action: Goods::Borrow { yours: false }, item: None, count: None,
    })));
}

#[test]
fn modal_exchange_forms_keep_ties_at_the_preferred_rank() {
    use dialogue::{Candidate, Form, Goods, Payment};
    use super::super::Concept;

    let parse = dialogue::candidates("Can I borrow your hammer?").into_iter().next().unwrap().parse;
    let borrow = Form::Goods { action: Goods::Borrow { yours: true }, item: Some(Concept::Hammer), count: None };
    let later = Form::Payment(Payment::Later);
    let mut higher = parse.clone();
    higher.penalty += 1;
    let candidates = vec![
        Candidate { form: borrow.clone(), parse: parse.clone() },
        Candidate { form: later.clone(), parse },
        Candidate { form: Form::Payment(Payment::Credit), parse: higher },
    ];
    let forms = preferred_forms(Some(candidates), |_| true).unwrap().unwrap();
    assert_eq!(forms.into_iter().map(|(_, form)| form).collect::<Vec<_>>(), [borrow, later]);
}

#[test]
fn projected_proximity_and_modal_places_keep_the_selected_meanings() {
    use dialogue::{Form, Route};
    use super::super::{speech, Concept};

    for (direct, embedded, form, confidence, meaning) in [
        ("is the inn nearby", "whether the inn is nearby",
            Some(Form::Route { query: Route::Near, destination: Some(Concept::Inn) }), 80,
            "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Inn given | n2 En D Near"),
        ("where can I eat", "where I can eat", Some(Form::Meal(None)), 80,
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Eat agent:n1 theme:n2 place:n3 t:now | n1 En speaker | n2 En D Food | n3 En asked"),
        ("where can I sleep tonight", "where I can sleep tonight", None, 60,
            "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sleep agent:n1 place:n2 time:n3 t:now m:can | n1 En speaker | n2 En asked | n3 En D Night given"),
    ] {
        let expected = crate::mcl::Message::parse(meaning).unwrap().canonical();
        for (input, child, indirect) in [
            (format!("Hi, {direct}?"), direct, false),
            (format!("Could you tell me {embedded}?"), embedded, true),
        ] {
            let turn = parse(&input).unwrap_or_else(|| panic!("{input}"));
            let [question] = turn.questions.as_slice() else { panic!("{input}"); };
            assert_eq!(turn.is_embedded(), indirect, "{input}");
            assert_eq!(&input[question.span.0..question.span.1], child);
            assert_eq!(question.surface(&input), Some(child));
            assert_eq!(question.form.as_ref().map(|(_, form)| form), form.as_ref());
            let reading = question.reading().expect("projected child");
            let (meaning, lost) = speech::heard(reading);
            assert_eq!(reading.confidence, confidence, "{input}");
            assert!(lost.0.is_empty(), "{input}: {lost:?}");
            assert_eq!(meaning.canonical(), expected, "{input}");
        }
    }
}

#[test]
fn connector_metadata_drives_prediction_and_both_question_forms() {
    let changed = Composition::compile(&SPEC.replace("Connector := \"and\"", "Connector := \"plus\"")).unwrap();
    for (prefix, tail, construction) in [
        ("How old am I", "how old are you?", "coordinated-questions"),
        ("Can you tell me how old I am", "how old you are?", "indirect-questions"),
    ] {
        let question = |word| format!("{prefix} {word} {tail}");
        let result = expectations_with(&changed, prefix);
        // Sentence charts have their own Conj rule. The changed grammar
        // controls the join of this composition, including its labelled form.
        let predicts = |word: &str| {
            let direct = format!("{construction}.join.Connector=\"{word}\"");
            let embedded = format!("{construction}.join=\"{word}\"");
            result.paths.iter().any(|path| path == &direct || path == &embedded)
        };
        assert!(predicts("plus") && !predicts("and"), "{prefix}: {result:?}");
        assert!(result.terminals.iter().any(|t| t == "\"plus\""), "{prefix}: {result:?}");
        assert!(!parses_with(&changed, &question("and")).iter().any(|t| t.questions.len() == 2));
        let turn = parses_with(&changed, &question("plus")).into_iter()
            .find(|t| t.name() == construction).unwrap();
        let agents: Vec<_> = turn.questions.iter().map(|question| {
            question.reading().unwrap().utt.content.as_ref().unwrap().agent.clone()
        }).collect();
        assert_eq!(agents, [super::super::Arg::Speaker, super::super::Arg::Addressee]);
    }
}

#[test]
fn a_misspelled_child_label_is_a_configuration_error() {
    let invalid = SPEC.replace("Direct:second", "Direct:tail");
    assert!(Composition::compile(&invalid).err().unwrap().contains("coordinated-questions"));
}

#[test]
fn projected_ages_keep_their_own_subject_and_original_span() {
    let input = "Can you tell me how old I am and how old you are?";
    let turn = parse(input).unwrap();
    for (question, text, agent) in [
        (&turn.questions[0], "how old I am", super::super::Arg::Speaker),
        (&turn.questions[1], "how old you are", super::super::Arg::Addressee),
    ] {
        assert_eq!(&input[question.span.0..question.span.1], text);
        let analysis = question.analysis().unwrap();
        let reading = &analysis.readings[0];
        assert_eq!(reading.utt.content.as_ref().unwrap().agent, agent);
        assert_eq!(reading.utt.act, super::super::Act::AskWh(super::super::Wh::HowMany));
    }
}

#[test]
fn sleep_place_children_preserve_modality_and_the_source_range() {
    use crate::mcl::{Ent, Modality, Node, Role, Tense};
    for (input, local, modal) in [
        ("Hi, where can I sleep?", "where can I sleep", Modality::Can),
        ("Would you tell me where I can sleep?", "where I can sleep", Modality::Can),
        ("Hi, where may I sleep?", "where may I sleep", Modality::May),
        ("Could you tell me where I may sleep?", "where I may sleep", Modality::May),
    ] {
        let turn = parse(input).unwrap();
        let question = &turn.questions[0];
        assert_eq!(question.surface(input), Some(local));
        let reading = question.reading().expect("projected sleep question");
        let message = super::super::adapt::reading_to_mcl(reading).0;
        assert_eq!(message.act, crate::mcl::Act::AskWh);
        let Node::Ev { concept, roles, attrs } = &message.nodes[0] else { panic!("expected a sleep event"); };
        assert_eq!(*concept, super::super::Concept::Sleep.mcl());
        assert_eq!(attrs.tense, Some((Tense::Now, None)));
        assert_eq!(attrs.modality, modal);
        for (role, expected) in [(Role::Agent, Ent::Speaker), (Role::Place, Ent::Asked)] {
            let id = roles.iter().find(|(candidate, _)| *candidate == role).unwrap().1;
            assert_eq!(message.nodes[id.0 as usize], Node::En(expected));
        }
    }
}

#[test]
fn clock_and_calendar_children_match_direct_roles_and_keep_original_spans() {
    for (input, local, direct) in [
        ("Hi, what time is it?", "what time is it", "What time is it?"),
        ("Please tell me what time it is.", "what time it is", "What time is it?"),
        ("Hi, what day is it?", "what day is it", "What day is it?"),
        ("Do you know what day it is?", "what day it is", "What day is it?"),
    ] {
        let turn = parse(input).unwrap();
        let question = &turn.questions[0];
        assert_eq!(question.surface(input), Some(local));
        let context = super::super::LanguageContext::everything();
        let direct = super::super::read::read_question(direct, &context).unwrap();
        // the embedded order is read by a construction and the direct one by the older reader: the same act and roles
        let meaning = |r: &super::super::Reading| super::super::adapt::reading_to_mcl(r).0.nodes.iter().filter(|n| matches!(n, crate::mcl::Node::En(_))).cloned().collect::<Vec<_>>();
        let child = question.reading().unwrap();
        assert_eq!((child.utt.act, meaning(child)), (direct.utt.act, meaning(&direct)));
    }
}

#[test]
fn location_is_projected_from_direct_and_embedded_tokens() {
    let want = super::super::moves::route(dialogue::Route::Location, super::super::Concept::Inn);
    for (input, local) in [
        ("Hi, where is the inn?", "where is the inn"),
        ("Do you know where the inn is?", "where the inn is"),
    ] {
        let turn = parse(input).unwrap();
        let question = &turn.questions[0];
        assert_eq!(&input[question.span.0..question.span.1], local);
        assert_eq!(question.form, Some(("locate-place".into(), dialogue::Form::Route {
            query: dialogue::Route::Location, destination: Some(super::super::Concept::Inn),
        })));
        assert_eq!(question.analysis().unwrap().readings, want.readings);
    }
}

#[test]
fn an_opening_and_a_conjunction_keep_the_child_predictions() {
    for (prefix, suffix) in [
        ("Hi, how", "first.how-old.degree=\"old\""),
        ("Hi, how old", "first.how-old.x=COP"),
        ("How old are you and how old", "second.how-old.x=COP"),
        ("Can you tell me how old you", "first.aux=COP"),
        ("Can I borrow your", "ask-loan.goods.item=N"),
    ] {
        let found = expectations(prefix);
        assert!(found.paths.iter().any(|p| p.ends_with(suffix)), "{prefix}: {found:?}");
        assert!(!found.terminals.iter().any(|t| t == "\"and\""), "{prefix}: {found:?}");
    }
}

#[test]
fn embedded_order_and_local_spans() {
    for (text, expected, embedded) in [
        (
            "Hi Wina, could you tell me how old you are and what you do?",
            &["how old you are", "what you do"][..],
            true,
        ),
        ("I wonder whether the well is nearby.", &["whether the well is nearby"], true),
        ("Can you tell me how much bread costs?", &["how much bread costs"], true),
        ("Do you know who lives here?", &["who lives here"], true),
        ("Hello! How old are you? Where do you work?", &["How old are you", "Where do you work"], false),
    ] {
        let g = parse(text).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(g.is_embedded(), embedded, "{text}");
        assert_eq!(g.questions.iter().map(|q| q.surface(text).unwrap()).collect::<Vec<_>>(), expected, "{text}");
    }
    let s = "Hi Wina, could you tell me how old you are and what you do?";
    let g = parse(s).unwrap();
    assert_eq!(g.listener.as_deref(), Some("Wina"));
    assert!(g.questions.iter().all(|question| question.surface("").is_none()));
    assert_eq!(
        g.questions.iter().map(|q| &s[q.span.0..q.span.1]).collect::<Vec<_>>(),
        ["how old you are", "what you do"]
    );
}

#[test]
fn occupation_children_keep_their_source_and_person_roles() {
    use crate::mcl::{Context, Ent, Node};
    use crate::plan::LanguagePort;

    let adapter = super::super::port::English::without_settings();
    for (person, agent) in [("you", Ent::Addressee), ("I", Ent::Speaker)] {
        let direct = format!("What do {person} do?");
        let reading = adapter.read_direct(&direct, &Context::default());
        let [candidate] = reading.candidates.as_slice() else { panic!("{direct}: {reading:?}"); };
        assert_eq!(candidate.source, 0..direct.len());
        assert!(candidate.meaning.nodes.contains(&Node::En(agent)));
        for (line, child) in [(format!("Hi, {direct}"), format!("What do {person} do")),
            (format!("Do you know what {person} do?"), format!("what {person} do"))] {
            let turn = parse(&line).unwrap_or_else(|| panic!("{line}"));
            let [question] = turn.questions.as_slice() else { panic!("{line}"); };
            assert_eq!(&line[question.span.0..question.span.1], child);
            let projected = super::super::speech::heard(question.reading().unwrap()).0;
            assert_eq!(projected, candidate.meaning, "{line}");
        }
    }
}

#[test]
fn routine_place_children_keep_the_open_place_role_and_source() {
    use crate::mcl::{Context, Ent, Node, Role};
    use crate::plan::LanguagePort;

    let adapter = super::super::port::English::without_settings();
    for verb in ["work", "live", "sleep"] {
        let direct = format!("Where do you {verb}?");
        let child = format!("where you {verb}");
        let embedded = format!("Could you tell me {child}?");
        let result = adapter.read_direct(&direct, &Context::default());
        let [candidate] = result.candidates.as_slice() else { panic!("{direct}: {result:?}") };
        let graph = parse(&embedded).expect("an embedded routine place");
        let question = &graph.questions[0];
        assert_eq!(&embedded[question.span.0..question.span.1], child);
        let projected = super::super::speech::heard(question.reading().unwrap()).0;
        assert_eq!(projected, candidate.meaning);
        let Node::Ev { roles, .. } = &projected.nodes[0] else { panic!("{projected:?}") };
        assert!(roles.iter().any(|(role, id)| *role == Role::Place
            && projected.nodes[usize::from(id.0)] == Node::En(Ent::Asked)));
    }
}

#[test]
fn kinship_children_preserve_the_source_and_relationship() {
    use crate::mcl::Context;
    use crate::plan::LanguagePort;

    let adapter = super::super::port::English::without_settings();
    for relation in ["family", "child"] {
        let direct = format!("Do you have a {relation}?");
        let reading = adapter.read_direct(&direct, &Context::default());
        let [candidate] = reading.candidates.as_slice() else { panic!("{direct}: {reading:?}"); };
        assert_eq!(candidate.source, 0..direct.len());
        for child in [format!("do you have a {relation}"), format!("whether you have a {relation}")] {
            let prefix = if child.starts_with("do") { "Hi, " } else { "Can you tell me " };
            let line = format!("{prefix}{child}?");
            let turn = parse(&line).unwrap_or_else(|| panic!("{line}"));
            let [question] = turn.questions.as_slice() else { panic!("{line}"); };
            assert_eq!(&line[question.span.0..question.span.1], child);
            let projected = super::super::speech::heard(question.reading().unwrap()).0;
            assert_eq!(projected, candidate.meaning, "{line}");
        }
    }
}

#[test]
fn named_goods_children_keep_the_same_question_and_span() {
    use crate::mcl::Context;
    use crate::plan::LanguagePort;

    let adapter = super::super::port::English::without_settings();
    for (line, child, action) in [
        ("How many hammers do you have?", "how many hammers you have", dialogue::Goods::Stock),
        ("What do you charge for a hammer?", "how much a hammer costs", dialogue::Goods::Price),
    ] {
        let result = adapter.read_direct(line, &Context::default());
        let [candidate] = result.candidates.as_slice() else { panic!("{line}: {result:?}"); };
        assert_eq!(candidate.source, 0..line.len());
        let embedded = format!("Do you know {child}?");
        let turn = parse(&embedded).unwrap();
        let [question] = turn.questions.as_slice() else { panic!("{embedded}"); };
        assert_eq!(&embedded[question.span.0..question.span.1], child);
        assert!(matches!(question.form, Some((_, dialogue::Form::Goods {
            action: selected, item: Some(super::super::Concept::Hammer), count: None,
        })) if selected == action));
        assert_eq!(super::super::speech::heard(question.reading().unwrap()).0, candidate.meaning);
    }
}

#[test]
fn a_conjunction_or_report_alone_cannot_open_another_question() {
    for text in [
        "Where are you and your brother?",
        "Hi, do you have bread and butter?",
        "He asked how old you are.",
        "If you have bread, I'll take two.",
        "Did you say \"How old are you?\"",
        "Can you tell me how old are you?",
        "Hi, how old are you and I'll take it.",
        "I don't know how old you are.",
    ] {
        assert!(parse(text).is_none(), "{text}");
    }
}

#[test]
fn a_hedged_modal_request_is_left_to_the_request_reader_by_the_graph_first_children() {
    super::set_graph_children(true);
    let kept = |input: &str| {
        let turn = parse(input).unwrap();
        turn.questions.iter().all(|q| q.reading().is_none())
    };
    let favour = kept("I was wondering if you could spare some bread.") && kept("I wonder if you would sell me some bread.");
    let question = kept("I was wondering if you sell bread.");
    super::set_graph_children(false);
    assert!(favour, "a polite request is no yes/no question of the chart");
    assert!(!question, "a real question is still read by the chart");
}

#[test]
fn a_polite_asker_has_a_word_that_opens_the_wrapper() {
    // the reader of wrapped questions parses only a line with one of these words
    assert!(listed("Asks").contains(&"telling"));
    assert_eq!(direct_questions("Would you mind telling me where you live?"), Some(vec!["Where do you live?".to_string()]));
}
