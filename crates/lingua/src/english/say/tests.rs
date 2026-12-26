use super::*;
use crate::english::adapt::reading_to_mcl;
use crate::english::Reading;

/// The adapter's message of the plan with the native message taken out.
fn adapters(plan: &SpeechPlan) -> Message {
    let mut p = plan.clone();
    if let Some(c) = p.utt.content.as_mut() {
        if let Some(f) = c.frame.as_mut() {
            f.message = None;
        }
    }
    let (m, _lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
    m
}

/// Whether the line says "it" (`Third(2)`): the native message gives it a referent, the adapter does not.
fn has_it(s: &Say) -> bool {
    format!("{s:?}").contains("Third(2)")
}

/// Every shape the town's self-started lines and its repair lines use.
fn shapes() -> Vec<Say> {
    use EConcept as C;
    let mut v = vec![
        Say::bare(Act::Greet),
        Say::bare(Act::Thank),
        Say::bare(Act::Apologize).register(Register::Warm),
        Say::bare(Act::Clarify),
        Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).qty(3),
        Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).no(),
        Say::new(Act::Exclaim, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).no(),
        Say::new(Act::Assert, C::Have).agent(Np::The(C::Farm)).thing(Np::Bare(C::Wheat)).qty(6).certainty(Certainty::Heard),
        Say::new(Act::Assert, C::Have).agent(Np::Name("Hera Jorlley".into())).thing(Np::Bare(C::Wood)).qty(2),
        Say::new(Act::AskIf, C::Have).agent(Np::The(C::Shop)).thing(Np::Bare(C::Wheat)),
        Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Wheat)),
        Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Fire)),
        Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Sleep)),
        Say::new(Act::Assert, C::Want).agent(Np::Speaker).thing(Np::Bare(C::Sleep)),
        Say::new(Act::Assert, C::Want).agent(Np::Speaker).thing(Np::Bare(C::Eat)),
        Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Food)),
        Say::new(Act::Assert, C::Bring).agent(Np::They).patient(Np::Speaker).thing(Np::Bare(C::Wheat)).no().time(Time::Now),
        Say::new(Act::Request, C::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Some(C::Wheat)),
        Say::new(Act::Request, C::Bring).agent(Np::Addressee).patient(Np::Speaker).thing(Np::Bare(C::Wheat)).qty(4),
        Say::new(Act::Assert, C::Be).agent(Np::This(C::Morning)).quality(Quality::Fine),
        Say::new(Act::Assert, C::Be).agent(Np::The(C::Day)).quality(Quality::Good),
        Say::new(Act::Assert, C::Be).agent(Np::The(C::Work)).quality(Quality::Good),
        Say::new(Act::Exclaim, C::Be).agent(Np::The(C::Price)).quality(Quality::Bad),
        Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Work)),
        Say::new(Act::Assert, C::WorkV).agent(Np::Speaker).time(Time::Today),
        Say::new(Act::Assert, C::Look).agent(Np::Speaker),
    ];
    v.push(Say::new(Act::Clarify, C::Look).agent(Np::Addressee).patient(Np::Speaker).ongoing());
    v.push(Say::new(Act::Clarify, C::Be).thing(Np::Asked));
    v.push(Say::new(Act::AskWh(Wh::What), C::Have).agent(Np::Addressee).thing(Np::Asked));
    v.push(Say::new(Act::AskWh(Wh::What), C::Have).agent(Np::Addressee));
    v.push(Say::new(Act::AskWh(Wh::Where), C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::AskWh(Wh::HowMuch), C::Cost).thing(Np::The(C::Bread)));
    v.push(Say::new(Act::AskWh(Wh::When), C::Go).agent(Np::Addressee).place(Np::Name("Inn Row".into())));
    v.push(Say::new(Act::AskWh(Wh::Why), C::Go).agent(Np::Addressee));
    v.push(Say::new(Act::AskWh(Wh::Who), C::Sell).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::AskWh(Wh::What), C::Do).agent(Np::Addressee).ongoing());
    v.push(Say::new(Act::Refuse, C::Buy).agent(Np::Speaker).thing(Np::Bare(C::Bread)).coins(5));
    v.push(Say::new(Act::Assert, C::Sell).agent(Np::Speaker).patient(Np::Addressee).thing(Np::A(C::Bread)).coins(2).qty(2));
    let walks = || Say::new(Act::Assert, C::Go).agent(Np::Speaker).place(Np::The(C::Town));
    v.push(Say::new(Act::Assert, C::Need).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).because(walks()));
    v.push(Say::new(Act::Refuse, C::Buy).agent(Np::Speaker).thing(Np::Bare(C::Bread)).because(Say::new(Act::Assert, C::Be).agent(Np::The(C::Price)).quality(Quality::Bad)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Name("Ilse Brandt".into())).thing(Np::Bare(C::Bread)).said_by(Np::Name("Ilse Brandt".into())));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::The(C::Farm)).thing(Np::Bare(C::Wheat)).qty(4).said_by(Np::Addressee));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Wheat)).said_by(Np::The(C::Baker)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).link(Op::And, vec![walks()], None));
    v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).link(Op::If(crate::mcl::IfKind::Open), vec![Say::new(Act::Assert, C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread))], None));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).link(Op::Believes, vec![], Some(Np::Name("Hera Jorlley".into()))));
    v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).link(Op::Before, vec![Say::new(Act::Assert, C::Sleep).agent(Np::Speaker)], None));
    v.push(Say::new(Act::AskIf, C::Have).agent(Np::Addressee).thing(Np::Bare(C::Bread)).owner(Np::Name("Hera Jorlley".into())));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Bread)).owner(Np::Addressee));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).owner(Np::Addressee));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Third(2)).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Third(3)).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::AskIf, C::Have).agent(Np::Det(C::Baker, Det::The, Some(7))).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Det(C::Farm, Det::The, Some(7))).thing(Np::Bare(C::Bread)));
    v.push(Say::new(Act::AskIf, C::Have).agent(Np::Addressee).thing(Np::Det(C::Bread, Det::Your, None)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Det(C::Bread, Det::My, None)).qty(2));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Det(C::Bread, Det::His, None)));
    v.push(Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Name("Hera Jorlley".into())).qty(2));
    v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).verb_group(Some(Tense::Past), None, Modality::None));
    v.push(Say::new(Act::Assert, C::Go).agent(Np::Speaker).time(Time::Tomorrow).verb_group(Some(Tense::Future), Some(Aspect::Done), Modality::Can));
    v.push(Say::new(Act::AskIf, C::Go).agent(Np::Addressee).verb_group(None, None, Modality::Should));
    v.push(Say::new(Act::Assert, C::Be).agent(Np::Unknown).place(Np::The(C::Town)).quality(Quality::Near));
    v.push(Say::new(Act::Assert, C::Name).owner(Np::Speaker).thing(Np::Name("Ilka Brandt".into())));
    v.push(Say::new(Act::Assert, C::Name).owner(Np::Speaker).thing(Np::Name("ilka".into())));
    v.push(Say::new(Act::AskWh(Wh::What), C::Name).owner(Np::Addressee).thing(Np::Asked));
    v.push(Say::new(Act::Assert, C::Name).agent(Np::Speaker));
    v.push(Say::new(Act::Assert, C::Own).agent(Np::Speaker).thing(Np::Det(C::Farm, Det::The, Some(4))));
    v.push(Say::new(Act::Assert, C::Own).agent(Np::Name("Hera Jorlley".into())).thing(Np::Det(C::Bread, Det::The, Some(4))));
    v.push(Say::new(Act::Assert, C::Own).agent(Np::Name("hera".into())).thing(Np::The(C::Farm)));
    v.push(Say::bare(Act::Apologize).register(Register::Curt).certainty(Certainty::Think));
    v
}

#[test]
fn a_coin_loan_has_the_money_itself_as_theme() {
    for pred in [EConcept::Lend, EConcept::Borrow] {
        let s = Say::new(Act::Request, pred).agent(Np::Speaker).patient(Np::Addressee).coins(7);
        let m = s.message();
        assert!(s.lossless() && m.validate().is_ok(), "{}", m.spell());
        assert_eq!(m, adapters(&s.plan()));
        let (plan, _) = crate::english::adapt::mcl_to_plan(&m);
        assert_eq!(plan.unwrap().utt.content.unwrap().coins, Some(7));
    }
}

#[test]
fn the_native_message_is_the_adapters() {
    for s in shapes() {
        let plan = s.plan();
        // what the adapter loses is what the builder drops (an "it" is the one thing the adapter
        // does not form: it gives an unknown and says it lost a pronoun; the native message has the referent)
        let mut p = plan.clone();
        if let Some(c) = p.utt.content.as_mut() {
            if let Some(f) = c.frame.as_mut() {
                f.message = None;
            }
        }
        let (_, lost) = reading_to_mcl(&Reading { utt: p.utt, confidence: 100, certainty: p.certainty });
        if has_it(&s) {
            assert!(!lost.0.is_empty() && s.lossless(), "{s:?} {lost:?}");
        } else {
            assert_eq!(s.message(), adapters(&plan), "{s:?}");
            assert_eq!(lost.0.is_empty(), s.lossless(), "{s:?} {lost:?}");
        }
        assert_eq!(s.message().validate(), Ok(()), "{s:?}");
    }
}

#[test]
fn the_text_of_the_message_is_the_text_the_town_says_today() {
    use crate::english::{LanguageContext, Variation};
    let cx = LanguageContext::everything();
    // the shapes are independent: each is checked on a thread of the pool
    crate::testpar::in_parallel(&shapes(), |s| {
        // a message that says less than the plan (a role it has no form for) words less: not compared
        if !s.lossless() {
            return;
        }
        let plan = s.plan();
        for phrase in [0, 1, 5] {
            let var = Variation { greeting: (phrase % 4) as u8, item: phrase as u8, ..Default::default() };
            // the message alone is worded as the plan that carries it (None: the composer has a gap for it)
            let Some(got) = crate::english::speech::realize_message(&s.message(), plan.register, &cx, var, phrase) else { continue };
            let want = crate::english::realize::realize_by(&plan, &cx, var, phrase, true);
            assert_eq!((got.text, got.lost.is_empty()), (want.text, want.lost.is_empty()), "{s:?} {phrase}");
        }
    });
}

#[test]
fn the_plan_carries_the_native_message_and_equals_the_plain_plan() {
    for s in shapes() {
        let plan = s.plan();
        let (m, lost) = reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty });
        assert_eq!(m, s.message());
        assert_eq!(lost.0.is_empty(), s.lossless());
    }
}

/// 6L5 step 3: a clause the town copied as `Content` is said with `Say::of_content`, whose message is the
/// adapter's for every clause of the baseline lines and the development corpus that the adapter turns whole.
#[test]
fn of_content_gives_the_adapters_message() {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    let cx = LanguageContext::everything();
    let lines: Vec<&str> = include_str!("../../../../../docs/chat-english-baseline.tsv").lines().skip(1).filter_map(|l| l.split('\t').nth(1)).collect();
    assert!(lines.len() >= 100);
    let (mut same, mut differ) = (0, Vec::new());
    for l in lines {
        let Some(r) = Engine.analyze(l, &cx).readings.into_iter().next() else { continue };
        let Some(c) = r.utt.content.clone() else { continue };
        let mut plain = r.clone();
        if let Some(c) = plain.utt.content.as_mut() {
            c.frame = c.frame.take().map(|f| Frame { message: None, ..f });
        }
        let (want, lost) = reading_to_mcl(&plain);
        let say = Say::of_content(r.utt.act, &c).certainty(r.certainty);
        // the name of "this place" is asked by a message the flat plan has no slot for
        if !lost.0.is_empty() || !say.lossless() || l == "What is this place called?" {
            continue;
        }
        if say.message() == want {
            same += 1;
        } else {
            differ.push(l);
        }
    }
    assert!(same > 20, "{same}");
    assert!(differ.is_empty(), "{differ:?} {:?}", differ.first().map(|l| { let r = Engine.analyze(l, &cx).readings.into_iter().next().unwrap(); let c = r.utt.content.clone().unwrap(); format!("{c:?}") }));
}

#[test]
fn np_it_is_lossless_and_composes_it_costs_while_keeping_referent() {
    use crate::english::{LanguageContext, Variation};
    let s = Say::new(Act::Assert, EConcept::Cost).thing(Np::It(EConcept::Bread, 42)).coins(2);
    assert!(s.lossless());
    let m = s.message();
    assert_eq!(m.validate(), Ok(()));
    assert!(m.nodes.contains(&Node::En(Ent::Thing(42))), "{m:?}");
    let plan = s.plan();
    let c = plan.utt.content.as_ref().expect("content");
    assert_eq!(c.thing, Arg::Thing { concept: EConcept::Bread, det: Det::The, referent: Some(42) });
    let cx = LanguageContext::everything();
    assert_eq!(crate::english::realize::realize_by(&plan, &cx, Variation::default(), 0, true).text, "It costs 2 coins.");
}

#[test]
fn a_duration_held_as_a_thing_keeps_its_role() {
    use crate::english::{Engine, LanguageContext, LanguageEngine};
    use crate::mcl::{Node, Role};

    let cx = LanguageContext::everything();
    let read = |text| {
        let mut reading = Engine.analyze(text, &cx).readings.into_iter().next().unwrap();
        if let Some(frame) = reading.utt.content.as_mut().and_then(|content| content.frame.as_mut()) {
            frame.message = None;
        }
        let (message, lost) = reading_to_mcl(&reading);
        assert!(lost.0.is_empty(), "{text}: {:?}", lost.0);
        message
    };
    let has_role = |message: &crate::mcl::Message, role| {
        matches!(message.nodes.first(), Some(Node::Ev { roles, .. }) if roles.iter().any(|(held, _)| *held == role))
    };
    for text in ["Do you have a minute?", "I have two hours.", "I need a minute.", "Could you give me a minute?"] {
        let message = read(text);
        assert!(has_role(&message, Role::Theme), "{text}: {message:?}");
        assert!(!has_role(&message, Role::Time), "{text}: {message:?}");
    }
    for text in ["I waited a minute.", "How long have you had that axe?"] {
        let message = read(text);
        assert!(has_role(&message, Role::Time), "{text}: {message:?}");
    }
}
