//! Tests of the English port (moved out of port.rs in R3 to keep it under the line limit).

use super::*;

#[test]
fn listener_and_turn_share_the_same_vocabulary_and_source() {
    let adapter = English::without_settings();
    let context = Context::default();
    let mut listener = LanguageContext::everything();
    let line = "Do you have bread?";
    let full = adapter.read_english(line, &context, &listener);
    assert_eq!(full.0, adapter.read_turn(line, &context));
    listener.knows.clear();
    let limited = adapter.read_english(line, &context, &listener);
    assert_eq!(limited.1, Engine.analyze(line, &listener));
    assert_eq!(limited.0, English::new(&listener).read_turn(line, &context));
    assert_ne!(limited.1, full.1);
}

struct Alternate;

fn greeting() -> Message {
    Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap()
}

impl LanguagePort for Alternate {
    fn read(&self, text: &str, _: &Context) -> Readings {
        if text == "Friend, hail." {
            Readings {
                candidates: vec![Candidate { source: 0..text.len(), meaning: greeting(), confidence: 100 }],
                gaps: Vec::new(),
            }
        } else {
            Readings { candidates: Vec::new(), gaps: vec![Gap::Unsupported(0..text.len())] }
        }
    }

    fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
        (message == &greeting()).then(|| Wording { text: "Friend, hail.".into(), lost: Vec::new() })
    }
}

#[test]
fn two_adapters_expose_the_same_greeting_without_sharing_syntax() {
    let settings = LanguageContext::everything();
    let english = English::new(&settings);
    let context = Context::default();
    for (port, line) in [(&english as &dyn LanguagePort, "Hello."), (&Alternate, "Friend, hail.")] {
        let result = port.read(line, &context);
        assert!(result.gaps.is_empty(), "{result:?}");
        let candidate = &result.candidates[0];
        assert_eq!(candidate.meaning, greeting());
        assert_eq!(line.get(candidate.source.clone()), Some(line));
        let said = port.word(&candidate.meaning, &context, super::super::manner::WHOLE).unwrap();
        assert!(said.lost.is_empty(), "{said:?}");
        assert_eq!(port.read(&said.text, &context).candidates[0].meaning, candidate.meaning);
    }
}

#[test]
fn graph_participants_survive_wording_or_defer_the_line() {
    let mut settings = LanguageContext::everything();
    settings.says = super::super::Concept::every();
    settings.says.sort();
    let english = English::new(&settings);
    let context = Context::default();
    for (event, object, kind, role, phrase, named_phrase) in [
        ("Buy", "theme", "Bread", "beneficiary", "for you", "for john"),
        ("Fight", "patient", "Wolf", "side", "on your side", "on the side of john"),
    ] {
        let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev {event} agent:n1 {object}:n2 {role}:n3 | n1 En speaker | n2 En D {kind} | n3 En addressee");
        let message = Message::parse(&line).unwrap();
        let manner = super::super::manner::WHOLE;
        let said = english.word(&message, &context, manner).unwrap_or_else(|| panic!("no wording for {event}"));
        assert!(said.text.to_lowercase().contains(phrase), "{said:?}");
        assert!(said.lost.is_empty());
        let named = Message::parse(&line.replace("n3 En addressee", "n3 En name:0 | names John")).unwrap();
        let said = english.word(&named, &context, manner).unwrap();
        assert!(said.text.to_lowercase().contains(named_phrase), "{said:?}");
        let missing = Message::parse(&line.replace("n3 En addressee", "n3 En unknown")).unwrap();
        assert!(english.word(&missing, &context, manner).is_none());
        assert!(english.word(&message, &context, Manner { cut_off: true, ..manner }).is_none());
    }
}

#[test]
fn the_neutral_port_preserves_age_and_honours_brevity() {
    let context = Context::default();
    let settings = LanguageContext::everything();
    let english = English::new(&settings);
    let plan = super::super::speech::age_plan(47, true, Register::Plain);
    let (meaning, brevity) = super::super::speech::age_wording_request(&plan).unwrap();
    let long = super::super::manner::WHOLE;
    let brief = Manner { brevity, ..long };
    assert_eq!(english.word(&meaning, &context, brief).unwrap().text, "I am 47.");
    assert_eq!(english.word(&meaning, &context, long).unwrap().text, "I am 47 years old.");
}

#[test]
fn a_named_availability_graph_keeps_the_polar_question() {
    let context = Context::default();
    let language = English::without_settings();
    let availability = language.read_direct("Do you have bread?", &context);
    let quantity = language.read_direct("How many hammers do you have?", &context);
    assert_eq!(availability.candidates.len(), 1);
    assert_eq!(quantity.candidates.len(), 1);
    assert_eq!(availability.candidates[0].meaning.act, crate::mcl::Act::AskIf);
    assert_eq!(quantity.candidates[0].meaning.act, crate::mcl::Act::AskWh);
    assert_eq!(availability.candidates[0].source, 0..18);
}

#[test]
fn recognising_a_ware_does_not_decide_whether_to_deny_stock() {
    let line = "Do you have cheese?";
    let stock = Clarification::Word { start: 12, end: 18, class_only: false };
    let language = English::without_settings();
    assert!(language.unmodelled_goods(line, stock));
    // a word of the language is not asked about
    assert!(language.clarify(line, stock, ClarificationStyle::NameGap { variant: 0 }).is_none());
    let denial = language.clarify(line, stock, ClarificationStyle::NoStock).unwrap();
    assert!(!denial.asks);
    assert_eq!(denial.text, "I don't have cheese.");
}

#[test]
fn a_turn_is_said_as_the_graph_its_words_carry_and_a_lost_term_of_a_deal_leaves_no_deed() {
    let mut settings = LanguageContext::everything();
    settings.says = super::super::Concept::every();
    settings.says.sort();
    let english = English::new(&settings);
    let context = Context::default();
    let manner = super::super::manner::WHOLE;
    let sale = Message::parse("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 | n1 En speaker | n2 En D Flour | n3 En addressee | n4 Nu 3c").unwrap();
    let greeting = greeting();
    let parts = [
        TurnPart { message: &greeting, link: Link::First },
        TurnPart { message: &sale, link: Link::Next },
    ];
    let words = english.word_turn(&parts, &context, manner).expect("the turn is said");
    let said = english.word_turn_said(&parts, &context, manner).expect("the turn is said");
    assert_eq!(said.iter().map(|s| s.wording.clone()).collect::<Vec<_>>(), words, "one wording for both entry points");
    for (part, s) in parts.iter().zip(&said) {
        assert!(s.said.validate().is_ok());
        assert_eq!(s.deed, !crate::plan::turn::loses_deal(part.message, &s.wording.lost));
        if s.wording.lost.is_empty() {
            assert_eq!(&s.said, part.message, "nothing lost: the planned graph is the said one");
        } else {
            assert_ne!(&s.said, part.message, "{:?} lost: the said graph is the shorter one", s.wording.lost);
        }
    }
}

#[test]
fn a_day_word_is_said_once_in_a_turn() {
    let mut settings = LanguageContext::everything();
    settings.says = super::super::Concept::every();
    settings.says.sort();
    let english = English::new(&settings);
    let went = |day: &str| Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Labour agent:n1 time:n2 t:past | n1 En speaker | n2 En D {day}")).unwrap();
    let turn = |second: &str| {
        let (one, two) = (went("Today"), went(second));
        let parts = [TurnPart { message: &one, link: Link::First }, TurnPart { message: &two, link: Link::Next }];
        let words = english.word_turn(&parts, &Context::default(), super::super::manner::WHOLE).expect("the turn is said");
        words.iter().map(|w| format!("{w:?}").to_lowercase()).collect::<Vec<_>>()
    };
    assert!(!turn("Today")[1].contains("today"), "{:?}", turn("Today"));
    assert!(turn("Yesterday")[1].contains("yesterday"), "{:?}", turn("Yesterday"));
}
