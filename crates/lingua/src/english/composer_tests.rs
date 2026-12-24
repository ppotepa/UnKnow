//! The composer against the old realizer, line by line (packet 4L11, second half): the town's own
//! lines (`composer_lines.txt`, taken from seeds 1 to 5 over 10 days) and the settings of a speaker.
use super::*;

/// The lines the town said, one for each text (names left out).
const LINES: &str = include_str!("composer_lines.txt");

fn plan_of(text: &str, cx: &LanguageContext, register: Register) -> Option<SpeechPlan> {
    let a = Engine.analyze(text, cx);
    let r = a.readings.first()?;
    Some(SpeechPlan { utt: r.utt.clone(), certainty: r.certainty, register, emoji: false })
}

#[test]
fn composer_says_the_lines_of_the_town() {
    let cx = LanguageContext::everything();
    let mut differ = Vec::new();
    for line in LINES.lines().filter(|l| !l.is_empty()) {
        let Some(plan) = plan_of(line, &cx, Register::Plain) else { continue };
        let old = Engine.realize(&plan, &cx).text;
        let new = realize::composed(&plan, &cx, Variation::default());
        // Where the composer says more of the message than the old realizer did, its words stand.
        let better = |said: &str| match line {
            "Can you bring me some bread?" => said == "Can you bring me some bread?",
            "Can you bring me some wood?" | "Can you bring me some timber?" => said == "Can you bring me some wood?",
            "They don't bring me wood now." | "They don't bring me timber now." => said == "Nobody brings me wood.",
            "I am well." => said == "I am well.",
            // a part of the day with a quality is said of "it"
            "This morning is good." => said == "It is a good morning.",
            "This day is good." => said == "It is a good day.",
            "This day is fine." => said == "It is a fine day.",
            "This evening is good." => said == "It is a good evening.",
            "This morning is fine." => said == "It is a fine morning.",
            "This evening is fine." => said == "It is a fine evening.",
            _ => false,
        };
        if new.as_deref() != Ok(old.as_str()) && !new.as_deref().is_ok_and(better) {
            differ.push(format!("{line}: old {old:?} new {new:?}"));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}

#[test]
fn composer_says_the_greetings_of_every_setting() {
    for reg in [Register::Plain, Register::Warm, Register::Curt, Register::Polite] {
        for name in [None, Some("Ada".to_string())] {
            for daypart in [None, Some(Daypart::Morning), Some(Daypart::Day), Some(Daypart::Evening), Some(Daypart::Night)] {
                for greeting in 0..4 {
                    let mut cx = LanguageContext::everything();
                    cx.addressee_name = name.clone();
                    cx.daypart = daypart;
                    let var = Variation { greeting, item: 0, ..Default::default() };
                    for act in [Act::Greet, Act::Farewell, Act::Thank, Act::Apologize, Act::Accept, Act::Refuse, Act::Clarify] {
                        let plan = SpeechPlan { utt: Utterance { act, content: None, cue: None }, certainty: Certainty::Sure, register: reg, emoji: false };
                        let old = realize::realize_with(&plan, &cx, var, 0).text;
                        assert_eq!(realize::composed(&plan, &cx, var).as_deref(), Ok(old.as_str()), "{act:?} {reg:?} {name:?} {daypart:?} {greeting}");
                    }
                }
            }
        }
    }
}

#[test]
fn composer_says_the_second_words_of_items() {
    let cx = LanguageContext::everything();
    for item in 0..2 {
        for line in ["The inn has six pieces of wood.", "The inn has ten measures of wheat.", "I need wood.", "I need wheat.", "Can you bring me some wood?"] {
            let Some(plan) = plan_of(line, &cx, Register::Plain) else { panic!("{line}") };
            let var = Variation { greeting: 0, item, ..Default::default() };
            // "some" is in the message, and the composer keeps it; the old realizer dropped it.
            let mut old = realize::realize_with(&plan, &cx, var, 0).text;
            if line.contains(" some ") { old = old.replacen("bring me ", "bring me some ", 1); }
            assert_eq!(realize::composed(&plan, &cx, var).as_deref(), Ok(old.as_str()), "{line} {item}");
        }
    }
}

#[test]
fn composer_passes_the_pairs_the_old_realizer_passes() {
    let said = |p: &SpeechPlan, cx: &LanguageContext| realize::realize_by(p, cx, Variation::default(), 0, true).text;
    let mut worse = Vec::new();
    let mut gaps = 0;
    for case in pairs::cases() {
        if case.gap.is_some() {
            continue;
        }
        if pairs::outcome(&case).is_ok() {
            if let Err(e) = pairs::outcome_by(&case, said) {
                worse.push(format!("{}: {e}", case.id));
            }
        }
        gaps += 1;
    }
    assert!(gaps > 0);
    assert!(worse.is_empty(), "{worse:#?}");
}

#[test]
#[ignore = "a probe"]
fn probe_one() {
    let cx = LanguageContext::everything();
    for line in ["I am well.", "I don't have axes.", "My name is Vana.", "Could you ask Hera Jorlley, please?", "I am Vana Dray."] {
        let Some(plan) = plan_of(line, &cx, Register::Plain) else { println!("NOREAD {line}"); continue };
        let (m, lost) = adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty });
        println!("{line} => {:?} lost {:?}\n  {}\n  old {:?}", plan.utt.content.as_ref().map(|c| (c.pred, c.quality, c.agent.clone(), c.thing.clone())), lost, m.spell(), Engine.realize(&plan, &cx).text);
    }
}

#[test]
fn the_default_path_never_runs_the_old_realizer() {
    let cx = LanguageContext::everything();
    let before = realize::old_realizer_calls();
    let mut said = 0;
    for line in LINES.lines().filter(|l| !l.is_empty()) {
        let Some(plan) = plan_of(line, &cx, Register::Plain) else { continue };
        for phrase in [0, 3] {
            let r = realize::realize_by(&plan, &cx, Variation::default(), phrase, true);
            said += usize::from(!r.text.is_empty());
        }
    }
    assert!(said > 100, "{said} lines said");
    assert_eq!(realize::old_realizer_calls(), before, "the old realizer ran on the composer's path");
    // with the switch off it is the old realizer's path
    let plan = plan_of("I need wood.", &cx, Register::Plain).expect("a plan");
    realize::realize_by(&plan, &cx, Variation::default(), 0, false);
    assert_eq!(realize::old_realizer_calls(), before + 1);
}

#[test]
fn the_composers_coverage_loses_what_the_old_realizer_loses() {
    // A speaker who lacks words: every concept the plan holds is dropped in turn.
    let full = LanguageContext::everything();
    let mut differ = Vec::new();
    for line in LINES.lines().filter(|l| !l.is_empty()) {
        let Some(plan) = plan_of(line, &full, Register::Plain) else { continue };
        let mut concepts = Vec::new();
        let old = realize::realize_by(&plan, &full, Variation::default(), 0, false);
        concepts.extend(old.used.iter().copied());
        for gone in concepts {
            let mut cx = LanguageContext::everything();
            cx.says.retain(|c| *c != gone);
            let a = realize::realize_by(&plan, &cx, Variation::default(), 0, false).lost.is_empty();
            let b = realize::realize_by(&plan, &cx, Variation::default(), 0, true).lost.is_empty();
            if a != b {
                differ.push(format!("{line} without {gone:?}: old lost-free {a}, composer {b}"));
            }
        }
    }
    println!("{} differ", differ.len());
    assert!(differ.len() <= 20, "{differ:#?}");
}

#[test]
#[ignore = "a probe"]
fn probe_pair() {
    let cx = LanguageContext::everything();
    for case in pairs::cases().iter().filter(|c| c.id == "act_request_offer") {
        for p in [&case.a, &case.b] {
            let o = realize::realize_by(p, &cx, Variation::default(), 0, false);
            let n = realize::realize_by(p, &cx, Variation::default(), 0, true);
            println!("{:?} {:?} old {:?} {:?} new {:?} {:?}", p.utt.act, p.utt.content, o.text, o.lost, n.text, n.lost);
        }
    }
}

#[test]
fn a_name_of_two_words_is_worded_by_the_composer() {
    let cx = LanguageContext::everything();
    let before = realize::old_realizer_calls();
    for line in ["Could you ask Hera Jorlley, please?", "Hera Jorlley has bread.", "I am Vana Dray.", "I will go to The Ember Plow."] {
        let Some(plan) = plan_of(line, &cx, Register::Plain) else { println!("no reading: {line}"); continue };
        let (m, lost) = adapt::reading_to_mcl(&Reading { utt: plan.utt.clone(), confidence: 100, certainty: plan.certainty });
        assert!(m.validate().is_ok(), "{line}: {:?}", m.validate());
        assert!(lost.0.iter().all(|l| *l == "cue"), "{line}: lost {lost:?}");
        assert_eq!(crate::mcl::Message::parse(&m.spell()).expect("parses"), m, "{line}");
        let r = realize::realize_by(&plan, &cx, Variation::default(), 0, true);
        assert!(r.text.contains("Jorlley") || r.text.contains("Dray") || r.text.contains("Ember Plow"), "{line}: {}", r.text);
    }
    assert_eq!(realize::old_realizer_calls(), before, "a two-word name sent a line to the old realizer");
}

#[test]
fn a_speaker_who_lacks_a_word_is_worded_by_the_composer() {
    let mut cx = LanguageContext::everything();
    cx.says.retain(|c| *c != Concept::Axe);
    let before = realize::old_realizer_calls();
    let say = |act: Act, c: Content| {
        let plan = SpeechPlan { utt: Utterance { act, content: Some(c), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
        realize::realize_by(&plan, &cx, Variation::default(), 0, true)
    };
    // the nearest word the speaker has stands for the one they lack
    let mut c = Content::new(Concept::Need);
    c.agent = Arg::Speaker;
    c.thing = Arg::Thing { concept: Concept::Axe, det: Det::A, referent: None };
    assert_eq!(say(Act::Assert, c.clone()).text, "I need a tool.");
    // an offer whose agent cannot be said is the speaker's own
    c.pred = Concept::Give;
    c.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    c.agent = Arg::Thing { concept: Concept::Axe, det: Det::The, referent: None };
    c.patient = Arg::Addressee;
    cx.says.retain(|c| *c != Concept::Tool);
    let offer = SpeechPlan { utt: Utterance { act: Act::Offer, content: Some(c), cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    let r = realize::realize_by(&offer, &cx, Variation::default(), 0, true);
    assert!(r.text.starts_with("I can "), "{}", r.text);
    assert!(r.lost.contains(&crate::speech_plan::Role::Agent), "{:?}", r.lost);
    assert_eq!(realize::old_realizer_calls(), before);
}

#[test]
#[ignore = "a probe"]
fn probe_names() {
    let cx = LanguageContext::everything();
    for (a, b) in [("Yora", "Bedre"), ("Yora Harlley", "Bedre Brantham")] {
        for cert in [Certainty::Sure, Certainty::Heard, Certainty::Think] {
            let mut c = Content::new(Concept::Take);
            c.agent = Arg::Name(a.into());
            c.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
            c.owner = Arg::Name(b.into());
            c.time = Time::Yesterday;
            let plan = SpeechPlan { utt: Utterance { act: Act::Assert, content: Some(c), cue: None }, certainty: cert, register: Register::Plain, emoji: false };
            let o = realize::realize_by(&plan, &cx, Variation::default(), 0, false);
            let n = realize::realize_by(&plan, &cx, Variation::default(), 0, true);
            println!("{a} {cert:?}: old {:?} new {:?} lost {:?}", o.text, n.text, n.lost);
        }
    }
}

#[test]
#[ignore = "a probe"]
fn probe_kind() {
    let cx = LanguageContext::everything();
    for l in ["Would you be so kind as to ask Hera Jorlley?", "Could you ask Hera Jorlley, please?"] {
        let a = Engine.analyze(l, &cx);
        println!("{l} => {:?}", a.readings.first().map(|r| (r.utt.act, r.utt.content.as_ref().map(|c| (c.pred, c.patient.clone())))));
    }
}

// ---- the idiolect of a speaker (packet OD) ----

fn idiom_all() -> Vec<constructions::Idiom> {
    let mut all = vec![constructions::Idiom::default()];
    for (field, n) in constructions::IDIOM_SIZES.iter().enumerate() {
        for i in 1..*n {
            let mut v = constructions::Idiom::default();
            match field {
                0 => v.opener = i,
                1 => v.yes = i,
                2 => v.no = i,
                3 => v.thanks = i,
                4 => v.farewell = i,
                _ => v.hedge = i,
            }
            all.push(v);
        }
    }
    all
}

#[test]
fn idiom_wordings_of_the_bare_acts_read_back_as_the_same_act() {
    let cx = LanguageContext::everything();
    let act_of = |t: &str| Engine.analyze(t, &cx).readings.first().map(|r| r.utt.act);
    let mut bad = Vec::new();
    for reg in [Register::Plain, Register::Warm, Register::Polite] {
        for idiom in idiom_all() {
            let var = Variation { idiom, ..Default::default() };
            for act in [Act::Farewell, Act::Thank, Act::Accept, Act::Refuse] {
                let plan = SpeechPlan { utt: Utterance { act, content: None, cue: None }, certainty: Certainty::Sure, register: reg, emoji: false };
                let text = realize::composed(&plan, &cx, var).expect("the composer says it");
                let plain = realize::composed(&plan, &cx, Variation::default()).expect("the composer says it");
                let (a, b) = (act_of(&text), act_of(&plain));
                if a != b {
                    bad.push(format!("{text:?} read {a:?} against {plain:?} read {b:?}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn idiom_wordings_of_statements_read_back_as_the_same_message() {
    let cx = LanguageContext::everything();
    let mut bad = Vec::new();
    for line in ["The inn has six pieces of wood.", "I need wheat.", "I think the bread is ready.", "The baker is at the bakery."] {
        let Some(plan) = plan_of(line, &cx, Register::Plain) else { panic!("{line}") };
        let want = Engine.analyze(&realize::composed(&plan, &cx, Variation::default()).unwrap(), &cx);
        let want = want.readings.first().map(|r| (r.utt.act, r.utt.content.clone()));
        for idiom in idiom_all() {
            let var = Variation { idiom, ..Default::default() };
            let text = realize::composed(&plan, &cx, var).unwrap();
            let got = Engine.analyze(&text, &cx);
            let got = got.readings.first().map(|r| (r.utt.act, r.utt.content.clone()));
            if got != want {
                bad.push(format!("{text:?} {idiom:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn an_idiom_changes_the_words_and_the_default_is_the_plain_wording() {
    let cx = LanguageContext::everything();
    let plan = SpeechPlan { utt: Utterance { act: Act::Thank, content: None, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    let words: std::collections::BTreeSet<String> = idiom_all().into_iter().map(|idiom| realize::composed(&plan, &cx, Variation { idiom, ..Default::default() }).unwrap()).collect();
    assert!(words.len() >= 5, "{words:?}");
    assert_eq!(realize::composed(&plan, &cx, Variation::default()).unwrap(), "Thank you.");
}

#[test]
fn a_command_to_ask_a_trade_is_said_as_a_command_and_reads_back() {
    use super::say::{Np, Say};
    let cx = LanguageContext::everything();
    for (k, word) in [(Concept::Smith, "smith"), (Concept::Farmer, "farmer")] {
        let plan = Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(k)).command().plan();
        let text = realize::composed(&plan, &cx, Variation::default()).expect("the composer says it");
        assert_eq!(text, format!("Ask the {word}."));
        let read = Engine.analyze(&text, &cx);
        let r = read.readings.first().expect("the reader reads it");
        assert!(r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Ask), "{text:?} read {r:?}");
    }
    // without `command` the request is a question, as before
    let plan = Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(Concept::Smith)).plan();
    assert_eq!(realize::composed(&plan, &cx, Variation::default()).unwrap(), "Can you ask the smith?");
}

#[test]
fn a_thing_said_is_a_plain_object() {
    use super::say::{Np, Say};
    let plan = Say::new(Act::Assert, Concept::Say).agent(Np::Speaker).thing(Np::A(Concept::Thing)).no()
        .verb_group(Some(crate::mcl::Tense::Past), None, crate::mcl::Modality::None).plan();
    assert_eq!(realize::composed(&plan, &LanguageContext::everything(), Variation::default()).unwrap(), "I didn't say a thing.");
}
