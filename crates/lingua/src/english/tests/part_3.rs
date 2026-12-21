#[test]
fn realization_stays_inside_the_vocabulary() {
    let cx = poor();
    let mut tried = 0;
    for p in plans() {
        let r = Engine.realize(&p, &cx);
        for c in &r.used {
            assert!(cx.says.contains(c), "{c:?} used outside the vocabulary in {:?}", r.text);
        }
        for tok in token::tokenize(&r.text) {
            if !matches!(tok.k, token::TK::Word) || lex::is_function(&tok.t) || tok.cap {
                continue;
            }
            let hit = lex::lookup(&tok.t);
            if hit.noun.is_none() && hit.verb.is_none() {
                continue;
            }
            let ok = hit.noun.is_some_and(|h| cx.says.contains(&h.0)) || hit.verb.is_some_and(|h| cx.says.contains(&h.0));
            assert!(ok, "{:?} says {:?}, which it cannot", p.utt.content, tok.t);
        }
        if r.text.is_empty() {
            assert!(p.utt.content.is_some() && !r.lost.is_empty() || p.utt.content.is_none(), "{p:?}");
        }
        tried += 1;
    }
    assert!(tried >= 100);
}

#[test]
fn a_missing_word_is_paraphrased_or_reported() {
    let cx = poor();
    // an axe is said as a tool
    let p = plan(Act::Assert, Some(k(C::Need).ag(S).th(a(C::Axe))));
    let r = Engine.realize(&p, &cx);
    assert_eq!(r.text, "I need a tool.");
    assert!(r.used.contains(&C::Tool) && !r.used.contains(&C::Axe));
    assert!(r.lost.is_empty());
    // a build is said as a make, a make as a do: here neither is known beyond Do
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Build).ag(S).th(b(C::Wood)))), &cx);
    assert_eq!(r.text, "I do wood.");
    // a time that cannot be said is reported, the rest is kept
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Need).ag(S).th(b(C::Bread)).tm(Time::Tomorrow))), &cx);
    assert_eq!(r.text, "I need bread.");
    assert_eq!(r.lost, vec![Role::Time]);
    // a thing with no general word is reported with its quantity and owner
    let c = k(C::Need).ag(S).th(the(C::Day)).qt(2).ow(U);
    let r = Engine.realize(&plan(Act::Assert, Some(c)), &cx);
    assert!(r.lost.contains(&Role::Thing) && r.lost.contains(&Role::Qty) && r.lost.contains(&Role::Owner));
    // coins need the word for coins
    let mut cx2 = poor();
    cx2.says.retain(|c| *c != C::Coin);
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Need).ag(S).co(5))), &cx2);
    assert!(r.lost.contains(&Role::Qty));
    // a verb with no general word cannot be said at all, and everything is reported
    let mut cx3 = poor();
    cx3.says.retain(|c| *c != C::Do);
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Sleep).ag(S).pl(the(C::Inn)))), &cx3);
    assert!(r.text.is_empty());
    assert!(r.lost.contains(&Role::Agent) && r.lost.contains(&Role::Place));
    // certainty is worded with known words, or with plain ones
    let mut p = plan(Act::Assert, None);
    p.certainty = Certainty::DontKnow;
    assert_eq!(Engine.realize(&p, &cx).text, "I don't know.");
    let mut cx4 = poor();
    cx4.says.retain(|c| *c != C::Know);
    assert_eq!(Engine.realize(&p, &cx4).text, "I am not sure.");
}

#[test]
fn registers_change_wording_not_meaning() {
    let cx = LanguageContext::everything();
    let c = k(C::Bring).ag(U).th(b(C::Wood)).tm(Time::Tomorrow);
    let mut seen = BTreeSet::new();
    for reg in REGS {
        let mut p = plan(Act::Request, Some(c.clone()));
        p.register = reg;
        let text = Engine.realize(&p, &cx).text;
        let r = Engine.analyze(&text, &cx).readings[0].clone();
        assert_eq!(r.utt.content, Some(c.clone()), "{text}");
        seen.insert(text);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn a_greeting_uses_the_name_of_the_listener() {
    let mut cx = LanguageContext::everything();
    cx.addressee_name = Some("Ada".into());
    let mut p = plan(Act::Greet, None);
    p.register = Register::Warm;
    assert_eq!(Engine.realize(&p, &cx).text, "Hello, Ada!");
    assert_eq!(Engine.analyze("Hello, Ada!", &cx).readings[0].utt.act, Act::Greet);
}

#[test]
fn negated_refusals_that_are_not_supported_give_no_reading() {
    let cx = LanguageContext::everything();
    for text in ["I won't not help.", "I refuse to not help.", "I can't not help you.", "I'm not going to not sell it."] {
        let a = Engine.analyze(text, &cx);
        assert!(a.readings.is_empty() && a.unsupported.is_some(), "{text:?}: {:?}", a);
    }
}

fn refusals() -> Vec<SpeechPlan> {
    let mut out = Vec::new();
    let preds = [C::Lend, C::Sell, C::Give, C::HelpV, C::Build, C::Bring];
    let things = [IT, the(C::Axe), b(C::Bread), b(C::Wood), a(C::Road)];
    let times = [Time::None, Time::Today, Time::Tomorrow, Time::Later];
    for (i, pred) in preds.iter().enumerate() {
        for (j, th) in things.iter().enumerate() {
            for pa in [Arg::None, U] {
                let mut c = k(*pred).ag(S).th(th.clone()).pa(pa.clone()).tm(times[(i + j) % times.len()].clone());
                if pred == &C::HelpV {
                    c.thing = Arg::None;
                    if pa == Arg::None {
                        c.patient = U;
                    }
                }
                if (i + j) % 3 == 0 {
                    c = c.rs(k(C::Need).ag(S).th(b(C::Wood)));
                }
                for reg in [Register::Plain, Register::Curt, Register::Warm, Register::Polite] {
                    out.push(SpeechPlan {
                        utt: Utterance { act: Act::Refuse, content: Some(c.clone()), cue: None },
                        certainty: Certainty::Sure,
                        register: reg,
                        emoji: false,
                    });
                }
            }
        }
    }
    out
}

use crate::testpar::in_parallel;

#[test]
fn refusals_round_trip_with_the_negation_kept() {
    let cx = LanguageContext::everything();
    let all = refusals();
    assert!(all.len() >= 30);
    let said = in_parallel(&all, |p| {
        let r = Engine.realize(p, &cx);
        assert!(r.lost.is_empty(), "{:?} lost {:?}", p.utt, r.lost);
        assert!(r.text.contains("won't") || r.text.contains("will not"), "{:?}", r.text);
        let a = Engine.analyze(&r.text, &cx);
        let got = a.readings.first().unwrap_or_else(|| panic!("{:?}: no reading", r.text));
        assert_eq!(got.utt.act, Act::Refuse, "{:?}", r.text);
        let want = p.utt.content.as_ref().map(normalise);
        assert_eq!(got.utt.content.as_ref().map(normalise), want, "{:?}", r.text);
        assert!(a.unsupported.is_none() && a.unknown.is_empty(), "{:?}", r.text);
        r.text
    });
    let texts: BTreeSet<String> = said.into_iter().collect();
    assert!(texts.len() >= 30, "{} distinct", texts.len());
    let p = plan(Act::Refuse, Some(k(C::Lend).ag(S).th(IT)));
    assert_eq!(say(&p), "I won't lend it.");
    let p = plan(Act::Refuse, Some(k(C::HelpV).ag(S).pa(U).rs(k(C::Need).ag(S).th(b(C::Bread)))));
    assert_eq!(say(&p), "I won't help you because I need bread.");
}

#[test]
fn greetings_and_farewells_follow_the_time_of_day() {
    let mut cx = LanguageContext::everything();
    let said = |cx: &LanguageContext, act: Act, reg: Register| {
        let mut p = plan(act, None);
        p.register = reg;
        Engine.realize(&p, cx).text
    };
    assert_eq!(said(&cx, Act::Greet, Register::Plain), "Hello.");
    assert_eq!(said(&cx, Act::Farewell, Register::Plain), "Goodbye.");
    for (d, greet, bye) in [
        (Daypart::Morning, "Good morning.", "Goodbye."),
        (Daypart::Day, "Good day.", "Goodbye."),
        (Daypart::Evening, "Good evening.", "Goodbye."),
        (Daypart::Night, "Good evening.", "Good night."),
    ] {
        cx.daypart = Some(d);
        assert_eq!(said(&cx, Act::Greet, Register::Plain), greet);
        assert_eq!(said(&cx, Act::Farewell, Register::Plain), bye);
        assert_eq!(said(&cx, Act::Greet, Register::Curt), "Hi.");
        for reg in [Register::Plain, Register::Warm, Register::Curt, Register::Polite] {
            for act in [Act::Greet, Act::Farewell] {
                let text = said(&cx, act, reg);
                let a = Engine.analyze(&text, &LanguageContext::everything());
                let r = a.readings.first().unwrap_or_else(|| panic!("{text:?}: no reading"));
                assert_eq!((r.utt.act, r.utt.content.is_none()), (act, true), "{text:?}");
            }
        }
    }
    cx.daypart = Some(Daypart::Morning);
    let mut p = plan(Act::Greet, None);
    p.register = Register::Warm;
    cx.addressee_name = Some("Ada".into());
    assert_eq!(Engine.realize(&p, &cx).text, "Good morning, Ada!");
}

#[test]
fn the_road_status_is_asked_and_answered() {
    let cx = LanguageContext::everything();
    let q = k(C::Build).pa(Arg::Asked).th(the(C::Road));
    let ask = plan(Act::AskWh(Wh::What), Some(q.clone()));
    assert_eq!(say(&ask), "How goes the road?");
    for text in ["How goes the road?", "Is the road finished?", "What about the road?", "How is the road going?"] {
        let a = Engine.analyze(text, &cx);
        let r = a.readings.first().unwrap_or_else(|| panic!("{text}: no reading"));
        assert!(r.confidence >= 50 && a.missing.is_empty() && a.unknown.is_empty(), "{text}");
        assert_eq!(r.utt.act, Act::AskWh(Wh::What), "{text}");
        assert_eq!(r.utt.content, Some(q.clone()), "{text}");
    }
    let said = |c: Content| say(&plan(Act::Assert, Some(c)));
    assert_eq!(said(q.clone().qt(4).co(6)), "We have laid 4 of 6 tiles.");
    assert_eq!(said(q.clone().qt(6).co(6)), "The road is finished.");
    assert_eq!(said(q.clone().qt(0).co(6)), "We have not started.");
    assert_eq!(said(q.clone().qt(2).co(6).rs(k(C::Have).th(b(C::Axe)))), "Work stopped; nobody has an axe.");
    assert_eq!(said(q.ng()), "I don't know of a road.");
}

#[test]
fn warnings_name_the_danger_and_ask_about_an_unknown_one() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Beware of the grunnel.", &cx);
    let r = &a.readings[0].utt;
    assert_eq!(r.act, Act::Warn);
    assert_eq!(r.content.as_ref().map(|c| c.agent.clone()), Some(Arg::Unknown));
    assert!(matches!(repair(&a, &[]), Some(Repair::UnknownWord(_))));
    let a = Engine.analyze("Watch out!", &cx);
    assert_eq!((a.readings[0].utt.act, a.readings[0].utt.content.is_none()), (Act::Warn, true));
}

#[test]
fn a_report_keeps_its_source_and_a_need_stays_a_statement() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("The smith said the bread is ready.", &cx);
    let r = &a.readings[0];
    assert_eq!(r.certainty, Certainty::Heard);
    let c = r.utt.content.as_ref().unwrap();
    assert!(matches!(c.source, Arg::Thing { concept: Concept::Smith, .. }));
    assert_eq!(c.quality, Some(Quality::Ready));
    let a = Engine.analyze("I need bread.", &cx);
    assert_eq!(a.readings[0].utt.act, Act::Assert);
    assert_eq!(a.readings[0].utt.content.as_ref().map(|c| c.pred), Some(Concept::Need));
}

#[test]
fn will_sell_to_you_is_an_offer_and_yes_will_buy_an_acceptance() {
    let cx = LanguageContext::everything();
    assert_eq!(Engine.analyze("I will sell you bread for four coins.", &cx).readings[0].utt.act, Act::Offer);
    assert_eq!(Engine.analyze("I will bring you bread.", &cx).readings[0].utt.act, Act::Promise);
    assert_eq!(Engine.analyze("Yes, I will buy it.", &cx).readings[0].utt.act, Act::Accept);
}

#[test]
fn quantity_words_are_read_on_the_thing() {
    let cx = LanguageContext::everything();
    for (text, want) in [
        ("I'll take two loaves.", 2),
        ("I'll take 3 loaves.", 3),
        ("I'll take a couple of loaves.", 2),
        ("I'll take a few loaves.", 3),
        ("I'll take another loaf.", 1),
        ("I'll take twelve loaves.", 12),
    ] {
        let a = Engine.analyze(text, &cx);
        assert!(a.unknown.is_empty() && a.missing.is_empty(), "{text}: {a:?}");
        assert!(!a.readings.is_empty(), "{text}: {a:?}");
        let r = &a.readings[0].utt;
        assert_eq!(r.act, Act::Promise, "{text}");
        assert_eq!(r.content.as_ref().and_then(|c| c.qty), Some(want), "{text}");
    }
}

// ---- 1L1 to 1L3 and 2L11: repair, social lines, sentences against choices, casual forms ----

fn first(text: &str) -> Option<Utterance> {
    Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next().map(|r| r.utt)
}

fn say_text(act: Act, c: Option<Content>) -> String {
    let p = SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    Engine.realize(&p, &LanguageContext::everything()).text
}

/// 1L1: no question that asks for a repair repeats a word the line does not contain.
#[test]
fn repair_questions_repeat_only_whole_words_of_the_line() {
    let cx = LanguageContext::everything();
    let mut asked = 0;
    for line in super::b2c1::DEV {
        let a = Engine.analyze(line.text, &cx);
        let Some(r) = repair(&a, &[]) else { continue };
        let q = repair_question(&r, line.text);
        if let Some(w) = q.strip_prefix("What is a ").or_else(|| q.strip_prefix("What is an ")) {
            let w = w.trim_end_matches('?');
            let words: Vec<String> = line.text.split(|c: char| !c.is_alphanumeric() && c != '\'').map(str::to_lowercase).collect();
            assert!(words.iter().any(|x| x == w), "{:?} asks about {w:?}", line.text);
            asked += 1;
        } else {
            let word_of_line = q.strip_prefix("What do you mean, ").and_then(|w| w.strip_suffix('?')).is_some_and(|w| line.text.to_lowercase().contains(w));
            assert!(word_of_line || matches!(q.as_str(), "What do you mean?" | "Which one do you mean?"), "{:?}: {q}", line.text);
        }
    }
    let _ = asked;
    // the old nonsense
    for line in ["what's up", "You look busy.", "Hi! What do you have to eat today, and how much is a loaf of bread? I am very hungry after the road"] {
        let a = Engine.analyze(line, &cx);
        if let Some(r) = repair(&a, &[]) {
            let q = repair_question(&r, line);
            assert!(!q.contains(" up?") && !q.contains("busy") && !q.contains("hungry after"), "{line}: {q}");
        }
    }
    // two unknown words together are never one phrase; a short or adjective-like word is not asked about
    assert_eq!(repair_question(&Repair::UnknownWord((0, 12)), "hungry after"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((0, 2)), "up"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((0, 5)), "busy"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((12, 25)), "Do you have zorbleberries?"), "What is a zorbleberry?");
}

/// 1L2: each social line has a reading, and the realizer words a fitting answer that reads back.
#[test]
fn social_lines_are_read_and_answered() {
    use Act::*;
    for (line, act) in [
        ("Thanks!", Thank),
        ("Thank you very much.", Thank),
        ("I really appreciate it.", Thank),
        ("Sorry.", Apologize),
        ("I'm sorry about that.", Apologize),
        ("Please forgive me.", Apologize),
        ("How are you?", AskWh(Wh::What)),
        ("How are you doing today?", AskWh(Wh::What)),
        ("How's it going?", AskWh(Wh::What)),
        ("hows it going mate", AskWh(Wh::What)),
        ("Hello there, how are you doing today?", AskWh(Wh::What)),
        ("And you?", AskWh(Wh::What)),
        ("Nice to meet you.", Greet),
        ("Pleased to meet you, I'm Tom.", Greet),
        ("Yes.", Accept),
        ("Right.", Accept),
        ("Of course.", Accept),
        ("Really?", AskIf),
        ("Are you sure?", AskIf),
        ("Say that again.", Clarify),
        ("Sorry, I didn't catch that.", Clarify),
        ("Never mind.", Exclaim),
        ("You're welcome.", Exclaim),
        ("No problem.", Exclaim),
    ] {
        let u = first(line).unwrap_or_else(|| panic!("{line}: no reading"));
        assert_eq!(u.act, act, "{line}: {u:?}");
    }
    // a compliment is a statement of quality
    let u = first("This bread is good.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Good)));
    let u = first("You're right.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Right)));
    // "I'm fine, thanks." is about oneself, not a thanks
    let u = first("I'm fine, thanks.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Fine)));
    // the answers: worded, and read back as what they were meant to be
    let welcome = say_text(Exclaim, Some(super::analyze::welcome()));
    assert_eq!(welcome, "You are welcome.");
    assert_eq!(first(&welcome).unwrap().act, Exclaim);
    let fine = say_text(Exclaim, Some(super::analyze::reassurance()));
    assert_eq!(fine, "No harm done.");
    assert_eq!(first(&fine).unwrap().content.map(|c| c.quality), Some(Some(Quality::Fine)));
    // the acknowledgements of a statement, read back as what they were meant to be
    for (c, text) in [(super::analyze::pity(), "I am sorry to hear that."), (super::analyze::gladness(), "I am glad."), (super::analyze::understanding(), "I see.")] {
        let said = say_text(Exclaim, Some(c.clone()));
        assert_eq!(said, text);
        let u = first(&said).unwrap();
        assert_eq!((u.act, u.content), (Exclaim, Some(c)), "{said}");
    }
    for c in [super::analyze::wellbeing(), super::analyze::going()] {
        let q = say_text(AskWh(Wh::What), Some(c.clone()));
        assert!(q == "How are you?" || q == "How is it going?", "{q}");
        // "How is it going?" is read as "How are you?" (`wellbeing` of `paraphrase/intents-1.ron`): the older reading
        // of it as a question about "it" went on to the answer "Which one do you mean?"
        let want = if c == super::analyze::going() { super::analyze::wellbeing() } else { c };
        assert_eq!(first(&q).unwrap().content, Some(want));
    }
    assert_eq!(say_text(Greet, Some(super::analyze::meeting())), "Nice to meet you.");
    assert_eq!(first("Nice to meet you.").unwrap().content, Some(super::analyze::meeting()));
    assert_eq!(say_text(AskIf, Some(super::analyze::sure_question())), "Are you sure?");
    // a mood for "how are you"
    let mut mood = Content::new(Concept::Be);
    mood.agent = Arg::Speaker;
    mood.quality = Some(Quality::Well);
    assert_eq!(say_text(Assert, Some(mood)), "I am well.");
    let mut tired = Content::new(Concept::Be);
    tired.agent = Arg::Speaker;
    tired.quality = Some(Quality::Bad);
    assert_eq!(say_text(Assert, Some(tired)), "I am bad.");
}

/// 1L3: a line of several sentences is a sequence; an ambiguous sentence is a choice.
#[test]
fn several_sentences_are_told_from_an_ambiguous_one() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Hello! How much is a loaf of bread? Do you have eggs?", &cx);
    let acts: Vec<Act> = a.sentences.iter().map(|r| r.utt.act).collect();
    assert_eq!(acts, vec![Act::Greet, Act::AskWh(Wh::HowMuch), Act::AskIf]);
    assert!(a.alternatives.is_empty());
    // `readings` keeps its meaning: best first, the social sentence after the substantive ones
    assert_eq!(a.readings[0].utt.act, Act::AskWh(Wh::HowMuch));
    assert_eq!(a.readings.len(), 3);

    let a = Engine.analyze("Could you pass the salt?", &cx);
    assert_eq!(a.sentences.len(), 1);
    assert_eq!(a.alternatives.len(), 1);
    assert_eq!(a.sentences[0].utt.act, Act::Request);
    assert_eq!(a.alternatives[0].utt.act, Act::AskIf);
    assert_eq!(a.readings.len(), 2, "the choice is also in readings, as before");

    // the composer joins up to three plans in order
    let plan = |act, c| SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    let mut price = Content::new(Concept::Cost);
    price.thing = a_thing(Concept::Bread);
    price.coins = Some(2);
    let plans = [plan(Act::Greet, None), plan(Act::Assert, Some(price)), plan(Act::Thank, None), plan(Act::Farewell, None)];
    let r = Engine.realize_many(&plans, &cx, Variation::default());
    assert_eq!(r.text, "Hello. The bread costs 2 coins. Thank you.");
    assert_eq!(Engine.realize_many(&plans[..1], &cx, Variation::default()).text, Engine.realize(&plans[0], &cx).text);
    assert_eq!(Engine.realize_many(&[], &cx, Variation::default()).text, "");
}

fn a_thing(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::The, referent: None }
}

/// 2L11: casual spellings read as the full forms.
#[test]
fn casual_forms_read_as_their_full_forms() {
    let same = |casual: &str, full: &str| {
        let (c, f) = (first(casual), first(full));
        assert!(f.is_some(), "{full}: no reading");
        assert_eq!(c, f, "{casual:?} against {full:?}");
    };
    same("i dont have bread", "I don't have bread.");
    same("whats your name", "What's your name?");
    same("hows the road going", "How is the road going?");
    same("i cant sell it", "I can't sell it.");
    same("im hungry", "I am hungry.");
    same("i wanna buy bread", "I want to buy bread.");
    same("im gonna sell bread tomorrow", "I am going to sell bread tomorrow.");
    same("do you have bread", "Do you have bread?");
    same("where is the inn", "Where is the inn?");
    same("how much is bread", "How much is bread?");
    // "'s" is "is", "has" or a possessive by what follows
    same("The baker's here.", "The baker is here.");
    let words = |t: &str| super::token::tokenize(t).into_iter().map(|k| k.t).collect::<Vec<_>>().join(" ");
    assert_eq!(words("She's been to the inn."), "she has been to the inn .");
    assert_eq!(words("It's good."), "it is good .");
    assert_eq!(words("Ada's axe"), "ada 's axe");
    assert_eq!(words("I'd been there"), "i had been there");
    assert_eq!(words("I'd like it"), "i would like it");
    let u = first("Ada's axe is here.").unwrap();
    assert_eq!(u.content.as_ref().map(|c| c.owner.clone()), Some(Arg::Name("Ada".into())));
    // names and "I" in lower case
    assert!(first("my name is pawel").is_some());
}

#[test]
fn a_known_compound_is_not_split() {
    // "notice board" is one unit of the lexicon (5L3c): no word is known by class alone, and the board is
    // the notice board, where "board" alone stays a plank.
    let a = Engine.analyze("What is on the notice board?", &LanguageContext::everything());
    assert!(a.class_only.is_empty(), "{a:?}");
    let c = a.readings[0].utt.content.as_ref().unwrap();
    assert_eq!(c.quality, None);
    assert!(matches!(c.place, Arg::Thing { concept: Concept::NoticeBoard, .. }), "{c:?}");
    let p = Engine.analyze("Where is the board?", &LanguageContext::everything());
    assert!(format!("{:?}", p.readings[0].utt.content).contains("Plank"), "{p:?}");
    // a word known only by class is marked
    let b = Engine.analyze("I linger.", &LanguageContext::everything());
    assert_eq!(b.class_only.len(), 1);
}

#[test]
fn where_is_your_axe_is_said_and_read() {
    use Act::*;
    let mut k = Content::new(Concept::Be);
    k.agent = Arg::Thing { concept: Concept::Axe, det: Det::Your, referent: None };
    k.owner = Arg::Addressee;
    k.place = Arg::Asked;
    let said = say_text(AskWh(Wh::Where), Some(k.clone()));
    assert_eq!(said, "Where is your axe?");
    let u = first(&said).unwrap();
    assert_eq!((u.act, u.content), (AskWh(Wh::Where), Some(k)));
}

// ---- stock gaps: a line that says a stock is out is read as the negated Have it means (read.rs, `stock_line`) ----

/// The line reads as the model line does: the same act and the same content.
fn reads_as(line: &str, model: &str) {
    let want = best(model).map(|r| r.utt);
    assert!(want.is_some(), "{model:?} has no reading");
    assert_eq!(best(line).map(|r| r.utt), want, "{line:?} reads as {model:?}");
}

#[test]
fn existential_no_reads_as_we_have_no() {
    // The plain reader already gives some of these lines a reading of its own (`Be`, negated); the typed line goes through
    // `stock_line` in the town's reader, so the line that says it in full is what is pinned here.
    for line in ["There is no bread.", "There's no bread.", "There isn't any bread.", "There are no bread."] {
        assert_eq!(super::read::stock_line(line).as_deref(), Some("We have no bread."), "{line}");
    }
}

#[test]
fn existential_no_with_a_place_reads_as_we_have_no() {
    for line in ["There is no bread here.", "There is no bread anywhere."] {
        reads_as(line, "We have no bread.");
    }
}

#[test]
fn existential_no_with_a_named_place_is_a_told_lack_there_and_not_the_speakers_own_stock() {
    // the chart tells it whole (`read::reading::told_lack`): no holder, the place kept ("in the town")
    let u = best("There is no bread in the town.").expect("a reading").utt;
    let k = u.content.expect("a content");
    assert_eq!(u.act, Act::Assert);
    assert_eq!((k.pred, k.neg), (Concept::Have, true));
    assert_eq!(k.agent, Arg::Unknown, "no one is told to have no bread");
    assert!(matches!(k.thing, Arg::Thing { concept: Concept::Bread, .. }), "{:?}", k.thing);
    assert!(matches!(k.place, Arg::Thing { concept: Concept::Town, .. }), "{:?}", k.place);
}

#[test]
fn out_of_reads_as_a_negated_have() {
    for line in ["We are out of bread.", "We're out of bread.", "We have run out of bread."] {
        reads_as(line, "We have no bread.");
    }
    reads_as("I am out of bread.", "I have no bread.");
}

#[test]
fn the_town_is_out_of_reads_as_the_town_has_no() {
    reads_as("The town is out of bread.", "The town has no bread.");
}

#[test]
fn ran_out_reads_as_a_past_negated_have() {
    // Unverified here: the reading of "We didn't have bread." is what the rewrite leans on (see the report).
    reads_as("We ran out of bread.", "We didn't have bread.");
}

#[test]
fn positive_existential_and_other_lines_are_no_stock_gap() {
    use super::read::stock_line;
    assert_eq!(stock_line("There is a bread."), None);
    assert_eq!(stock_line("There is bread."), None);
    assert_eq!(stock_line("There is no problem with the bridge."), None);
    assert_eq!(stock_line("We have no bread."), None);
    assert_eq!(stock_line("We are out of bread and ale."), None);
    assert_eq!(stock_line("There is no bread in the town."), Some("We have no bread.".to_string()));
}

/// Each row of the table that reads other than it is written differs for one named cause: the typed ends of a movement
/// ("to the farm", "from the inn") that the reader keeps beside the flat place. `Content`'s debug text leaves the
/// participants out, so such a row prints the same as the one written, and this test says why it is not equal.
#[test]
fn a_row_of_the_table_that_reads_beside_what_is_written_differs_only_by_the_typed_ends_of_a_movement() {
    let rows = table();
    let (mut by_ends, mut other) = (Vec::new(), Vec::new());
    for (text, act, content) in &rows {
        let (Some(reading), Some(want)) = (best(text), content) else { continue };
        let Some(got) = reading.utt.content.as_ref().filter(|g| *g != want) else { continue };
        let mirrored = got.participants.iter().any(|(role, arg)| matches!(role, crate::mcl::Role::Goal | crate::mcl::Role::Source) && *arg == got.place);
        if reading.utt.act == *act && mirrored && without_mirrored_ends(got) == *want {
            by_ends.push(*text);
        } else {
            other.push(*text);
        }
    }
    assert!(other.is_empty(), "rows that differ for another cause: {other:?}");
    assert!(!by_ends.is_empty(), "no row has typed ends: the classification looked at nothing");
}
