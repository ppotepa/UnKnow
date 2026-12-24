use super::*;

fn record(cx: &mut LanguageContext, line: &str) -> Analysis {
    let a = Engine.analyze(line, cx);
    let u = a.readings.first().unwrap_or_else(|| panic!("{line}: no reading")).utt.clone();
    note(&mut cx.mentions, &u);
    cx.last = Some(u);
    a
}

#[test]
fn a_spoken_age_cannot_take_a_persons_pronoun() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "Do you know the smith?");
    let name = say::Say::new(Act::Assert, Concept::Be).agent(say::Np::Speaker)
        .thing(say::Np::Name("Jon".into())).plan();
    let ages = [super::speech::age_plan(47, true, Register::Plain),
        super::speech::age_plan(35, false, Register::Plain), name];
    for (i, plan) in ages.into_iter().enumerate() {
        let u = plan.utt;
        note(&mut cx.mentions, &u);
        cx.last = Some(u);
        let expected = if i == 2 {
            Arg::Name("Jon".into())
        } else {
            Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None }
        };
        let a = Engine.analyze("Where is he?", &cx);
        assert!(!a.ambiguous_ref && !a.readings.is_empty(), "{i}: {a:?}");
        assert_eq!(a.readings[0].utt.content.as_ref().unwrap().agent, expected);
    }
}

#[test]
fn trade_person_resolves_he_for_where_and_what_is_he_like() {
    let mut cx = LanguageContext::everything();
    let a0 = record(&mut cx, "Do you know the smith?");
    assert!(a0.unsupported.is_none());
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Person && m.concept == Concept::Smith));

    let a1 = Engine.analyze("Where is he?", &cx);
    assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
    let u1 = &a1.readings[0].utt;
    let c1 = u1.content.as_ref().unwrap();
    assert_eq!(u1.act, Act::AskWh(Wh::Where));
    assert_eq!(c1.pred, Concept::Be);
    assert_eq!(c1.agent, Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None });
    assert_eq!(c1.place, Arg::Asked);

    let a2 = Engine.analyze("What is he like?", &cx);
    assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
    let u2 = &a2.readings[0].utt;
    let c2 = u2.content.as_ref().unwrap();
    assert_eq!(u2.act, Act::Request);
    assert_eq!((c2.pred, &c2.agent, &c2.patient), (Concept::Tell, &Arg::Addressee, &Arg::Speaker));
    assert_eq!(c2.thing, Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None });

    let a3 = Engine.analyze("What is the smith like?", &LanguageContext::everything());
    assert_eq!(
        a3.readings[0].utt.content.as_ref().unwrap().thing,
        Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None }
    );
    // "What do you think of him?" asks what "Do you like him?" asks, of the smith (`what-do-you-think-of` of chart-0.ron)
    let a4 = Engine.analyze("What do you think of him?", &cx);
    let (u4, c4) = (&a4.readings[0].utt, a4.readings[0].utt.content.as_ref().unwrap());
    assert_eq!((u4.act, c4.pred), (Act::AskIf, Concept::Like));
    assert_eq!(c4.patient, Arg::Thing { concept: Concept::Smith, det: Det::The, referent: None });

    record(&mut cx, "Who is the farmer?");
    record(&mut cx, "Hera is the farmer.");
    let a5 = Engine.analyze("Where is she now?", &cx);
    assert!(!a5.ambiguous_ref);
    assert_eq!(a5.readings[0].utt.content.as_ref().unwrap().agent, Arg::Name("Hera".into()));
    let a6 = Engine.analyze("Who is she?", &cx);
    assert!(!a6.ambiguous_ref);
    let c6 = a6.readings[0].utt.content.as_ref().unwrap();
    assert_eq!((c6.pred, &c6.agent, &c6.thing), (Concept::Be, &Arg::Name("Hera".into()), &Arg::Asked));
}

#[test]
fn place_focus_resolves_is_it_far_and_who_works_there() {
    let mut cx = LanguageContext::everything();
    let a0 = record(&mut cx, "Where is the inn?");
    assert!(a0.unsupported.is_none());
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Place && m.concept == Concept::Inn));

    let a1 = Engine.analyze("Is it far?", &cx);
    assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
    let u1 = &a1.readings[0].utt;
    let c1 = u1.content.as_ref().unwrap();
    assert_eq!((u1.act, c1.pred, c1.quality), (Act::AskIf, Concept::Be, Some(Quality::Far)));
    assert_eq!(c1.agent, Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None });

    let a_far = Engine.analyze("How far is it?", &cx);
    assert_eq!(
        a_far.readings[0].utt.content.as_ref().unwrap().place,
        Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None }
    );

    let a2 = Engine.analyze("Who works there?", &cx);
    assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
    let u2 = &a2.readings[0].utt;
    let c2 = u2.content.as_ref().unwrap();
    assert_eq!((u2.act, c2.pred, &c2.agent), (Act::AskWh(Wh::Who), Concept::WorkV, &Arg::Asked));
    assert_eq!(c2.place, Arg::Thing { concept: Concept::Inn, det: Det::The, referent: None });
}

/// Two things of different lines are not equally near: the later one is meant. A line that names neither changes nothing.
#[test]
fn the_thing_of_the_later_line_is_meant() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "I need bread.");
    record(&mut cx, "Do you have a knife?");
    record(&mut cx, "Thank you.");
    let a = Engine.analyze("Where is it?", &cx);
    assert!(!a.ambiguous_ref, "{a:?}");
    assert!(matches!(a.readings[0].utt.content.as_ref().unwrap().agent, Arg::Thing { concept: Concept::Knife, .. }), "{a:?}");
}

/// The name of a place and its kind are one place, when the name is that of a place that stands by.
#[test]
fn a_place_said_by_name_and_by_kind_is_one_place() {
    let mut cx = LanguageContext::everything();
    cx.referents = vec![Referent { id: 2, concept: Concept::Inn, person: false, name: Some("The Ember Plow".into()) }];
    let mut named = Content::new(Concept::WorkV);
    named.agent = Arg::Name("Hera".into());
    named.place = Arg::Name("The Ember Plow".into());
    record(&mut cx, "Where is the inn?");
    note(&mut cx.mentions, &Utterance { act: Act::Assert, content: Some(named), cue: None });
    for line in ["Is it far?", "What can I do there?"] {
        assert!(!Engine.analyze(line, &cx).ambiguous_ref, "{line}");
    }
}

/// "It" of liking and of being hard, after a trade, is the work of it; a remark that two things fit stays about what was said.
#[test]
fn work_and_remarks_are_no_things_to_ask_about() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "I am a farmer.");
    let a = Engine.analyze("Do you like it?", &cx);
    let c = a.readings[0].utt.content.as_ref().unwrap();
    assert!([&c.patient, &c.thing].iter().any(|x| matches!(x, Arg::Thing { concept: Concept::Job, .. })), "{a:?}");

    let mut cx = LanguageContext::everything();
    record(&mut cx, "Can I buy bread or meat?");
    let a = Engine.analyze("That is wrong.", &cx);
    assert!(!a.ambiguous_ref && repair(&a, &[]).is_none(), "{a:?}");
}

#[test]
fn plural_they_and_that_resolve_price_followup() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "Do you sell axes?");
    let a1 = Engine.analyze("How much are they?", &cx);
    assert!(!a1.ambiguous_ref && a1.unsupported.is_none());
    let u1 = &a1.readings[0].utt;
    let c1 = u1.content.as_ref().unwrap();
    assert_eq!((u1.act, c1.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
    assert_eq!(c1.thing, Arg::Thing { concept: Concept::Axe, det: Det::The, referent: None });

    record(&mut cx, "Do you have a knife?");
    let a2 = Engine.analyze("How much is that?", &cx);
    assert!(!a2.ambiguous_ref && a2.unsupported.is_none());
    let u2 = &a2.readings[0].utt;
    let c2 = u2.content.as_ref().unwrap();
    assert_eq!((u2.act, c2.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
    assert_eq!(c2.thing, Arg::Thing { concept: Concept::Knife, det: Det::The, referent: None });
}

#[test]
fn qud_fragment_and_the_meat_reuses_open_question() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "Do you have bread?");
    let a1 = Engine.analyze("And the meat?", &cx);
    assert!(a1.unsupported.is_none() && a1.unknown.is_empty());
    let u1 = &a1.readings[0].utt;
    let c1 = u1.content.as_ref().unwrap();
    assert_eq!((u1.act, c1.pred), (Act::AskIf, Concept::Have));
    assert!(matches!(c1.thing, Arg::Thing { concept: Concept::Meat, .. }));

    record(&mut cx, "The bread costs 2 coins.");
    let a2 = Engine.analyze("And the meat?", &cx);
    assert!(a2.unsupported.is_none() && a2.unknown.is_empty());
    let u2 = &a2.readings[0].utt;
    let c2 = u2.content.as_ref().unwrap();
    assert_eq!((u2.act, c2.pred), (Act::AskWh(Wh::HowMuch), Concept::Cost));
    assert!(matches!(c2.thing, Arg::Thing { concept: Concept::Meat, .. }));

    let a3 = Engine.analyze("What about the knife?", &cx);
    let u3 = &a3.readings[0].utt;
    assert_eq!(u3.act, Act::AskWh(Wh::HowMuch));
    assert!(matches!(u3.content.as_ref().unwrap().thing, Arg::Thing { concept: Concept::Knife, .. }));

    record(&mut cx, "I don't have meat.");
    let a4 = Engine.analyze("I will take it.", &cx);
    assert!(!a4.ambiguous_ref);
    assert_eq!(
        a4.readings[0].utt.content.as_ref().unwrap().thing,
        Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None }
    );
}

#[test]
fn or_choice_question_parses_and_makes_bare_it_ambiguous() {
    let mut cx = LanguageContext::everything();
    let a1 = record(&mut cx, "Can I buy bread or meat?");
    assert!(a1.unsupported.is_none() && a1.unknown.is_empty());
    assert!(!a1.alternatives.is_empty());
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Thing && m.concept == Concept::Bread));
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Thing && m.concept == Concept::Meat));

    let a2 = Engine.analyze("How much is it?", &cx);
    assert!(a2.ambiguous_ref);
    assert_eq!(repair(&a2, &[]), Some(Repair::AmbiguousReferent));

    let mut cx_p = LanguageContext::everything();
    let ap1 = record(&mut cx_p, "Do you know the smith or the farmer?");
    assert!(ap1.unsupported.is_none() && ap1.unknown.is_empty());
    assert!(super::super::adapt::reading_to_mcl(&a1.readings[0]).0.validate().is_ok());
    assert!(super::super::adapt::reading_to_mcl(&ap1.readings[0]).0.validate().is_ok());
    let ap2 = Engine.analyze("Where is he?", &cx_p);
    // two persons fit "he": the pronoun stays open, and the town asks who is meant
    assert!(!ap2.ambiguous_ref);
    assert_eq!(repair(&ap2, &[]), None);
}

/// Two things were spoken of, oldest first, and the listener's last line was "Which item do you mean?" (a `Clarify` over an
/// asked thing, as `Dialogue::WhichItem` says it).
fn which_one_context(things: &[(Concept, u32)]) -> LanguageContext {
    let mut cx = LanguageContext::everything();
    for &(concept, id) in things {
        let mut m = mention(Kind::Thing, concept);
        m.id = Some(id);
        cx.mentions.insert(0, m);
    }
    cx.last = Some(say::Say::new(Act::Clarify, Concept::Be).thing(say::Np::Asked).plan().utt);
    cx
}

#[test]
fn a_quality_fragment_answers_which_one_for_the_pair_at_hand() {
    // Two apples differ by one attribute; the fragment carries the attribute as a typed filler of the one open slot.
    let cx = which_one_context(&[(Concept::Apple, 1), (Concept::Apple, 2)]);
    let mut seen = Vec::new();
    for (line, quality) in [("The red one.", Quality::Red), ("The old one.", Quality::Old), ("red one", Quality::Red)] {
        let a = Engine.analyze(line, &cx);
        assert!(!a.ambiguous_ref && a.unknown.is_empty() && a.unsupported.is_none(), "{line}: {a:?}");
        let [r] = a.sentences.as_slice() else { panic!("{line}: one sentence expected: {a:?}") };
        let c = r.utt.content.as_ref().expect("a filler has content");
        assert_eq!(r.utt.act, Act::Assert, "{line}");
        assert_eq!((c.pred, &c.agent, c.quality), (Concept::Be, &Arg::None, Some(quality)), "{line}");
        assert_eq!(c.thing, Arg::Thing { concept: Concept::Apple, det: Det::The, referent: None }, "{line}");
        seen.push(c.quality);
    }
    assert!(seen[0] != seen[1], "two answers that differ by one attribute read differently");
}

#[test]
fn a_fragment_with_no_pending_which_one_or_no_pair_is_no_filler() {
    let pair = [(Concept::Apple, 1), (Concept::Apple, 2)];
    // the pair is there, but the last line is not the listener's "which one": a stale or overheard slot is not bound
    let mut stale = which_one_context(&pair);
    stale.last = Some(say::Say::bare(Act::Greet).plan().utt);
    assert!(resolve("The red one.", &stale).is_none());
    stale.last = None;
    assert!(resolve("The red one.", &stale).is_none());
    // the question is the last line, but one thing only was spoken of: there is no pair to pick from
    assert!(resolve("The red one.", &which_one_context(&pair[..1])).is_none());
    assert!(resolve("The red one.", &which_one_context(&[])).is_none());
}

#[test]
fn a_new_statement_or_question_supersedes_the_pending_filler() {
    let cx = which_one_context(&[(Concept::Apple, 1), (Concept::Apple, 2)]);
    // there is a pending question and a pair, so the fragment alone does fill it ...
    assert!(resolve("The red one.", &cx).is_some());
    // ... but a line that says more, or asks, or has a word that is no quality, is read as it stands
    for line in ["I want the red one.", "The red one is cheap.", "The red one?", "The red one, please.", "The zorbish one."] {
        assert!(resolve(line, &cx).is_none(), "{line}");
    }
}

#[test]
fn a_quality_over_things_of_two_kinds_stays_disputed() {
    let cx = which_one_context(&[(Concept::Apple, 1), (Concept::Bread, 2)]);
    let a = Engine.analyze("The red one.", &cx);
    assert!(a.ambiguous_ref, "{a:?}");
    assert_eq!(repair(&a, &[]), Some(Repair::AmbiguousReferent));
    assert!(a.readings[0].confidence < 70);
}

/// The pair at hand with the quality each mention carries, by id.
fn told_apart(things: &[(Concept, u32, Option<Quality>)]) -> LanguageContext {
    let pair: Vec<(Concept, u32)> = things.iter().map(|&(c, id, _)| (c, id)).collect();
    let mut cx = which_one_context(&pair);
    for m in cx.mentions.iter_mut() {
        m.quality = things.iter().find(|t| Some(t.1) == m.id).and_then(|t| t.2);
    }
    assert_eq!(cx.mentions.len(), things.len(), "every thing of the pair is a mention");
    cx
}

fn the_asked_thing(a: &Analysis) -> (Arg, Option<Quality>) {
    let c = a.readings[0].utt.content.as_ref().expect("a filler has content");
    (c.thing.clone(), c.quality)
}

#[test]
fn a_quality_said_of_a_thing_stays_with_its_mention_and_tells_two_of_one_kind_apart() {
    let mut mentions = Vec::new();
    for (id, quality) in [(1, Quality::Red), (2, Quality::Old)] {
        let u = say::Say::new(Act::Assert, Concept::Be).thing(say::Np::Det(Concept::Apple, Det::The, Some(id))).quality(quality).plan().utt;
        note(&mut mentions, &u);
    }
    let apples: Vec<(Option<u32>, Option<Quality>)> = mentions.iter().filter(|m| m.kind == Kind::Thing && m.concept == Concept::Apple).map(|m| (m.id, m.quality)).collect();
    assert_eq!(apples, vec![(Some(2), Some(Quality::Old)), (Some(1), Some(Quality::Red))], "{mentions:?}");
    // the same two with no ids are still two, since their qualities differ
    let mut bare = Vec::new();
    for quality in [Quality::Red, Quality::Old] {
        let u = say::Say::new(Act::Assert, Concept::Be).thing(say::Np::The(Concept::Apple)).quality(quality).plan().utt;
        note(&mut bare, &u);
    }
    assert_eq!(bare.iter().filter(|m| m.concept == Concept::Apple).count(), 2, "{bare:?}");
}

#[test]
fn the_red_one_picks_the_mentioned_thing_that_is_red() {
    let cx = told_apart(&[(Concept::Apple, 1, Some(Quality::Red)), (Concept::Apple, 2, Some(Quality::Old))]);
    for (line, quality, id) in [("The red one.", Quality::Red, 1), ("The old one.", Quality::Old, 2)] {
        let a = Engine.analyze(line, &cx);
        assert!(!a.ambiguous_ref && a.unsupported.is_none(), "{line}: {a:?}");
        assert_eq!(the_asked_thing(&a), (Arg::Thing { concept: Concept::Apple, det: Det::The, referent: Some(id) }, Some(quality)), "{line}");
        assert!(a.readings[0].confidence >= 80, "{line}");
    }
}

#[test]
fn two_things_that_are_both_red_are_a_tie_and_the_repair_asks_again() {
    let cx = told_apart(&[(Concept::Apple, 1, Some(Quality::Red)), (Concept::Apple, 2, Some(Quality::Red))]);
    let a = Engine.analyze("The red one.", &cx);
    assert!(a.ambiguous_ref, "{a:?}");
    assert_eq!(repair(&a, &[]), Some(Repair::AmbiguousReferent));
    assert!(a.readings[0].confidence < 70);
    assert_eq!(the_asked_thing(&a).0, Arg::Thing { concept: Concept::Apple, det: Det::The, referent: None });
}

#[test]
fn a_quality_only_one_thing_is_known_to_have_is_no_pick_while_the_other_is_unknown() {
    // the other apple is not known to be not red: the filler names the concept only, as when no quality was told
    let cx = told_apart(&[(Concept::Apple, 1, Some(Quality::Red)), (Concept::Apple, 2, None)]);
    let a = Engine.analyze("The red one.", &cx);
    assert!(!a.ambiguous_ref, "{a:?}");
    assert_eq!(the_asked_thing(&a).0, Arg::Thing { concept: Concept::Apple, det: Det::The, referent: None });
    // a quality that none of them has picks nothing either
    let cx = told_apart(&[(Concept::Apple, 1, Some(Quality::Red)), (Concept::Apple, 2, Some(Quality::Old))]);
    let a = Engine.analyze("The new one.", &cx);
    assert_eq!(the_asked_thing(&a), (Arg::Thing { concept: Concept::Apple, det: Det::The, referent: None }, Some(Quality::New)));
}

#[test]
fn a_pronoun_is_bound_in_the_message_too() {
    let mut cx = LanguageContext::everything();
    record(&mut cx, "I heard there's a boar around here.");
    let message = |line: &str| {
        let a = Engine.analyze(line, &cx);
        let held = a.readings[0].utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.as_ref());
        held.unwrap_or_else(|| panic!("{line}: no message")).spell()
    };
    assert!(message("Where did it attack?").contains("D Boar"), "{}", message("Where did it attack?"));
    assert!(!message("Where is its lair?").contains("Dragon"), "{}", message("Where is its lair?"));
}
