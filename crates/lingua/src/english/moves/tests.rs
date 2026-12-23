#[test]
fn a_day_account_asks_for_past_actions_by_the_addressee() {
    use super::super::dialogue::{construction, Form};
    use super::{adapt, day_account, Act, Arg, Concept, Time, Wh};

    for (text, yesterday, day, time) in [
        ("What did you do today?", false, "Today", Time::Today),
        ("What did you do yesterday?", true, "Yesterday", Time::Yesterday),
        ("Yesterday, what did you do?", true, "Yesterday", Time::Yesterday),
    ] {
        assert_eq!(construction(text), Some(Form::DayAccount { yesterday }), "{text}");
        let analysis = day_account(yesterday);
        let reading = &analysis.readings[0];
        assert_eq!(reading.utt.act, Act::AskWh(Wh::What));
        let content = reading.utt.content.as_ref().unwrap();
        assert_eq!(content.pred, Concept::Do);
        assert_eq!(content.agent, Arg::Addressee);
        assert_eq!(content.thing, Arg::Asked);
        assert_eq!(content.time, time);
        let (meaning, _) = adapt::reading_to_mcl(reading);
        assert!(meaning.validate().is_ok());
        assert_eq!(meaning.spell(), format!(
            "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D {day}"
        ));
    }
    for text in [
        "What do you do today?",
        "What did I do yesterday?",
        "What did you do tomorrow?",
        "What did you buy yesterday?",
        "What did you do yesterday, and who was there?",
    ] {
        assert!(!matches!(construction(text), Some(Form::DayAccount { .. })), "{text}");
    }
}

#[test]
fn seller_ware_role_preserves_noun_reading_and_recovery() {
    use super::super::{dialogue::{construction, Form}, Engine, LanguageContext, LanguageEngine};
    use super::{local_seller, Concept};

    for ware in ["bread", "wood", "a hammer", "an apple", "the apples", "apples", "apple", "loaves", "a coin", "coins", "farmer"] {
        let input = format!("Who sells {ware} around here?");
        let Some(Form::LocalSeller { ware, completion }) = construction(&input) else {
            panic!("expected a seller construction for {input}");
        };
        let mut context = LanguageContext::everything();
        for knows_bread in [true, false] {
            if !knows_bread { context.knows.retain(|concept| *concept != Concept::Bread); }
            let expected = Engine.analyze(&completion, &context);
            let actual = local_seller(&ware, &completion, &context);
            // the seller is named without a parse, so the two are the same meaning with what a question implies written out
            let meaning = |analysis: &super::Analysis| analysis.readings.iter()
                .map(|reading| crate::mcl::implied::fill(super::adapt::reading_to_mcl(reading).0).spell())
                .collect::<Vec<_>>();
            assert_eq!(meaning(&actual), meaning(&expected), "{input}");
            assert_eq!(actual.unknown, expected.unknown, "{input}");
            assert_eq!(actual.class_only, expected.class_only, "{input}");
            assert_eq!(actual.missing, expected.missing, "{input}");
        }
    }
}
#[test]
fn fixed_aliases_match_the_previous_question_readings() {
    use super::super::{Engine, LanguageContext, LanguageEngine};
    use super::{alias, Alias};

    for kind in [Alias::PreviousAnswer, Alias::Thanks, Alias::Tired, Alias::Help, Alias::Clock, Alias::Calendar] {
        let expected = Engine.analyze(kind.surface(), &LanguageContext::everything());
        let actual = alias(kind);
        // the same line said, whichever reader read it: how sure the two are may differ
        let said = |readings: &[super::super::Reading]| readings.iter().map(|r| crate::mcl::implied::fill(super::adapt::reading_to_mcl(r).0).spell()).collect::<Vec<_>>();
        assert_eq!(said(&actual.readings), said(&expected.readings), "{kind:?}");
        assert_eq!(said(&actual.sentences), said(&expected.sentences), "{kind:?}");
        assert_eq!(actual.missing, expected.missing, "{kind:?}");
    }
}
#[test]
fn typed_detail_matches_the_previous_question_readings() {
    use super::super::{Engine, LanguageContext, LanguageEngine};
    use super::{detail, Detail};

    for kind in [Detail::Name, Detail::Age, Detail::Profession, Detail::Occupation] {
        let expected = Engine.analyze(kind.question(), &LanguageContext::everything());
        let actual = detail(kind);
        assert_eq!(actual.readings, expected.readings, "{kind:?}");
        assert_eq!(actual.sentences, expected.sentences, "{kind:?}");
        assert_eq!(actual.missing, expected.missing, "{kind:?}");
    }
}
use super::*;

fn heard(a: &Analysis, act: Act) -> Message {
    assert_eq!(a.readings.len(), 1);
    assert_eq!(a.sentences, a.readings);
    assert_eq!(a.readings[0].utt.act, act);
    let (message, lost) = super::super::speech::heard(&a.readings[0]);
    message.validate().unwrap();
    assert!(lost.0.is_empty(), "{lost:?}");
    assert!(message.names.is_empty());
    assert!(!message.nodes.iter().any(|node| matches!(
        node,
        Node::En(Ent::Person(_) | Ent::Place(_) | Ent::Thing(_))
    )));
    message
}

#[test]
fn challenge_asks_about_a_possible_lie_and_leaves_the_claim_open() {
    for why in [false, true] {
        for past in [false, true] {
            let act = if why { Act::AskWh(Wh::Why) } else { Act::AskIf };
            let message = heard(&challenge(why, past, None), act);
            let text = message.spell();
            assert!(
                text.contains("Ev Lie agent:")
                    && text.contains("En addressee")
                    && text.contains("En speaker")
            );
            assert!(text.contains("Nx 0+0"));
            assert_eq!(text.contains("t:past"), past);
            assert_eq!(text.contains("t:now"), !past);
            assert_eq!(text.contains("En asked"), why);
        }
    }
}

#[test]
fn invitation_is_a_question_of_interest_without_a_good_or_a_price() {
    let message = heard(&invitation(), Act::AskIf);
    assert_eq!(message.act, mcl::Act::AskIf);
    let text = message.spell();
    let seller = message.nodes.iter().find_map(|n| match n {
        Node::Ev { concept, roles, .. } if legend::name_of(*concept) == "Sell" =>
            roles.iter().find(|r| r.0 == Role::Agent).map(|r| &message.nodes[r.1.0 as usize]),
        _ => None,
    });
    assert_eq!(seller, Some(&Node::En(Ent::Unknown)));
    assert!(
        text.contains("Ev Want") && text.contains("Ev Sell") && text.contains("En unknown")
    );
    assert!(!message
        .nodes
        .iter()
        .any(|node| matches!(node, Node::Nu { .. } | Node::En(Ent::Desc { .. }))));
}

#[test]
fn referral_asks_why_instead_of_putting_a_person_or_story_in_the_reply() {
    let message = heard(&referral(Concept::Clerk), Act::AskWh(Wh::Why));
    let text = message.spell();
    for part in ["Ev Ask", "m:should", "En D Clerk", "En asked", "En unknown"] {
        assert!(text.contains(part), "{part}: {text}");
    }
    let unfinished = heard(&fragment(), Act::Clarify);
    assert_eq!(unfinished.act, mcl::Act::Clarify);
    assert_eq!(unfinished.nodes, vec![Node::En(Ent::Unknown)]);
    assert_eq!(heard(&referral(Concept::Bread), Act::Clarify), unfinished);
}
