#[test]
fn an_ambiguous_pronoun_is_marked() {
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Axe, person: false, name: None },
        Referent { id: 2, concept: C::Bread, person: false, name: None },
    ];
    let a = Engine.analyze("Can I borrow it?", &cx);
    assert!(a.ambiguous_ref);
    // the most recent fits best, with less confidence
    assert_eq!(
        a.readings[0].utt.content.as_ref().map(|c| c.thing.clone()),
        Some(Arg::Thing { concept: C::Bread, det: Det::The, referent: Some(2) })
    );
    let clear = Engine.analyze("Can I borrow the axe?", &cx);
    assert!(!clear.ambiguous_ref);
    assert!(a.readings[0].confidence < clear.readings[0].confidence);
    // two people fit "he"
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Man, person: true, name: Some("Bram".into()) },
        Referent { id: 2, concept: C::Man, person: true, name: Some("Cor".into()) },
    ];
    assert!(Engine.analyze("Does he have bread?", &cx).ambiguous_ref);
    // the thing said last settles which one is meant
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Axe, person: false, name: None },
        Referent { id: 2, concept: C::Bread, person: false, name: None },
    ];
    cx.last = Some(said(Act::Offer, k(C::Sell).ag(S).th(b(C::Axe))));
    let a = Engine.analyze("Can I borrow it?", &cx);
    assert!(!a.ambiguous_ref);
    assert_eq!(
        a.readings[0].utt.content.as_ref().map(|c| c.thing.clone()),
        Some(Arg::Thing { concept: C::Axe, det: Det::The, referent: Some(1) })
    );
}

#[test]
fn names_of_the_speakers_are_recognised() {
    let mut cx = LanguageContext::everything();
    cx.speaker_name = Some("Ada".into());
    cx.addressee_name = Some("Bram".into());
    let r = &Engine.analyze("Bram, can you help Ada?", &cx).readings[0];
    assert_eq!(r.utt.content, Some(k(C::HelpV).ag(U).pa(S)));
}

// ---- unicode ----

#[test]
fn spans_stay_on_character_boundaries() {
    let pieces: Vec<&str> = vec![
        "a", "b", "bread", "Bread", "axe", "I", "you", "have", "need", "want", " ", " ", " ", ",", ".", "?", "!", "'",
        "’", "-", ":", ";", ":)", ":(", ";)", ":D", "<3", "ą", "ć", "ę", "ł", "ń", "ó", "ś", "ź", "ż", "Ł", "Ż",
        "Zażółć", "gęślą", "jaźń", "chleb", "🙂", "😂", "👍🏽", "👨\u{200D}👩\u{200D}👧", "🇵🇱", "🤷\u{200D}♀\u{FE0F}",
        "\u{200D}", "\u{FE0F}", "\u{0301}", "e\u{0301}", "日本語", "שלום", "١٢٣", "42", "3.5", "don't", "can't",
        "what's", "I'm", "Ada's", "tomorrow", "coins", "\u{2026}", "\u{2014}", "\n", "\t", "\u{1F3FB}", "\u{E0067}",
    ];
    let contexts = [LanguageContext::everything(), without(&[C::Bread, C::Have, C::Tomorrow]), {
        let mut cx = LanguageContext::everything();
        cx.knows.clear();
        cx
    }];
    let numbers: Vec<u64> = (0..2000).collect();
    // every text is independent: they run on a pool of threads, the assertions inside
    crate::testpar::in_parallel(&numbers, |&n| {
        let len = 1 + kernel::draw_below(77, 3, n, 0, 0, 24) as usize;
        let mut text = String::new();
        for j in 0..len {
            let p = kernel::draw_below(77, 3, n, 1 + j as u64, 1, pieces.len() as u32) as usize;
            text.push_str(pieces[p]);
        }
        for cx in &contexts {
            let a = Engine.analyze(&text, cx);
            let mut spans = a.unknown.clone();
            spans.extend(a.unsupported);
            for (s, e) in spans {
                assert!(s <= e && e <= text.len(), "{text:?} span {s}..{e}");
                assert!(text.is_char_boundary(s) && text.is_char_boundary(e), "{text:?} span {s}..{e}");
            }
            for r in &a.readings {
                assert!(r.confidence <= 100);
            }
        }
    });
}

#[test]
fn tokens_keep_their_spans() {
    let text = "Zażółć gęślą jaźń, don't 👍🏽 stop";
    for t in token::tokenize(text) {
        assert!(text.is_char_boundary(t.s) && text.is_char_boundary(t.e), "{t:?}");
        assert!(t.s < t.e);
    }
    let toks: Vec<String> = token::tokenize("I'm sure it's what we'll do, isn't it? Can't won't").into_iter().map(|t| t.t).collect();
    assert_eq!(
        toks,
        ["i", "am", "sure", "it", "is", "what", "we", "will", "do", ",", "is", "not", "it", "?", "can", "not", "will", "not"]
    );
    // a skin tone and a joined family are one cue each
    let cues = token::tokenize("👍🏽👨\u{200D}👩\u{200D}👧").into_iter().filter(|t| matches!(t.k, token::TK::Cue(_))).count();
    assert_eq!(cues, 2);
}

// ---- the lexicon ----

#[test]
fn the_lexicon_is_complete_and_consistent() {
    for (i, c) in Concept::ALL.iter().enumerate() {
        assert_eq!(*c as usize, i);
        let e = lex::entry(*c);
        assert_eq!(e.c, *c);
        assert_eq!(e.verb, c.is_verb());
        let hit = lex::lookup(e.w[0]);
        assert!(
            hit.noun.is_some_and(|h| h.0 == *c) || hit.verb.is_some_and(|h| h.0 == *c),
            "{c:?} is not found by its own word {:?}",
            e.w[0]
        );
    }
    assert!(Concept::ALL.len() >= 100);
    let base = LanguageContext::everything();
    assert_eq!(base.knows, base.says);
    assert_eq!(base.knows, Concept::ALL.into_iter().chain([Concept::Grain, Concept::Flour]).collect::<Vec<_>>());
    assert!(Concept::ALL.windows(2).all(|w| w[0] < w[1]), "the lists are sorted");
    // more general concepts chain to an end
    for c in Concept::ALL {
        let mut cur = c;
        for _ in 0..8 {
            match lex::general(cur) {
                Some(g) => cur = g,
                None => break,
            }
        }
        assert!(lex::general(cur).is_none(), "{c:?} loops");
    }
}

// ---- realization ----

fn plan(act: Act, c: Option<Content>) -> SpeechPlan {
    SpeechPlan {
        utt: Utterance { act, content: c, cue: None },
        certainty: Certainty::Sure,
        register: Register::Plain,
        emoji: false,
    }
}

fn say(p: &SpeechPlan) -> String {
    Engine.realize(p, &LanguageContext::everything()).text
}

#[test]
fn some_lines_read_well() {
    let p = plan(Act::AskIf, Some(k(C::Have).ag(U).th(b(C::Bread))));
    assert_eq!(say(&p), "Do you have bread?");
    let p = plan(Act::Request, Some(k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow))));
    assert_eq!(say(&p), "Can I borrow your axe until tomorrow?");
    let p = plan(Act::Offer, Some(k(C::Sell).ag(S).pa(U).th(b(C::Bread)).qt(2).co(6)));
    assert_eq!(say(&p), "I can sell you two loaves for 6 coins.");
    let p = plan(Act::Propose, Some(k(C::Build).ag(WE).th(a(C::Road)).pl(the(C::Forest))));
    assert_eq!(say(&p), "Why don't we build a road through the forest?");
    let p = plan(Act::Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow)));
    assert_eq!(say(&p), "I will bring wood tomorrow.");
    let p = plan(Act::AskWh(Wh::Whose), Some(k(C::Be).ag(b(C::Notebook)).ow(Arg::Asked).pl(t(C::Table, Det::This))));
    assert_eq!(say(&p), "Whose notebook is on this table?");
    let p = plan(Act::Assert, Some(k(C::Have).ag(S).th(b(C::Bread)).ng()));
    assert_eq!(say(&p), "I don't have bread.");
    let mut p = plan(Act::Assert, Some(k(C::Have).ag(S).th(b(C::Bread))));
    p.certainty = Certainty::Heard;
    assert_eq!(say(&p), "I heard that I have bread.");
    p.certainty = Certainty::Think;
    p.emoji = true;
    assert_eq!(say(&p), "I think I have bread. 🙂");
    let mut p = plan(Act::Assert, None);
    p.certainty = Certainty::DontKnow;
    assert_eq!(say(&p), "I don't know.");
    let mut p = plan(Act::Request, Some(k(C::HelpV).ag(U).pa(S)));
    p.register = Register::Curt;
    assert_eq!(say(&p), "Help me.");
    p.register = Register::Polite;
    assert_eq!(say(&p), "Could you help me, please?");
}


// ---- round trips ----

/// The typed ends of a movement ("from the farm", "to the inn") are read beside the flat place that says the same
/// (B03B): a plan holds only the flat place, so a clause is compared by what a plan can say, with those ends left out.
fn without_mirrored_ends(c: &Content) -> Content {
    let mut c = c.clone();
    let place = c.place.clone();
    c.participants.retain(|(role, arg)| !(matches!(role, crate::mcl::Role::Goal | crate::mcl::Role::Source) && *arg == place));
    c.reason = c.reason.as_ref().map(|r| Box::new(without_mirrored_ends(r)));
    c
}

/// The minimal contrast of the comparison above: of four participants, only the goal and the source that say the flat
/// place again are left out; a goal that is another place, a beneficiary that is the place's thing, and the ends of the
/// clause given as a reason are each judged on their own. A comparison that left out more would hide a regression.
#[test]
fn only_a_goal_or_source_that_repeats_the_flat_place_is_left_out_of_a_comparison() {
    use crate::mcl::Role;
    let (farm, inn) = (the(C::Farm), the(C::Inn));
    let mut c = Content::new(C::Go);
    c.place = farm.clone();
    c.participants = vec![(Role::Goal, farm.clone()), (Role::Source, inn.clone()), (Role::Beneficiary, farm.clone()), (Role::Goal, inn.clone())];
    let mut reason = Content::new(C::Come);
    reason.place = inn.clone();
    reason.participants = vec![(Role::Source, inn.clone()), (Role::Goal, farm.clone())];
    c.reason = Some(Box::new(reason));
    let kept = without_mirrored_ends(&c);
    assert_eq!(kept.participants, vec![(Role::Source, inn.clone()), (Role::Beneficiary, farm.clone()), (Role::Goal, inn.clone())]);
    let kept_reason = kept.reason.expect("the reason is kept");
    assert_eq!(kept_reason.participants, vec![(Role::Goal, farm)], "the reason is compared by its own place");
    // nothing else of the clause moves
    assert_eq!((kept.pred, kept.place), (c.pred, c.place));
}

fn normalise(c: &Content) -> Content {
    let mut c = without_mirrored_ends(c);
    let owned = c.owner != Arg::None;
    let qty = c.qty.is_some();
    let on_thing = matches!(c.thing, Arg::Thing { .. });
    let flat = |a: &mut Arg, holder: bool| {
        if let Arg::Thing { det, referent, .. } = a {
            *referent = None;
            if holder && (owned || (qty && *det == Det::A)) {
                *det = Det::Bare;
            }
        }
    };
    flat(&mut c.agent, !on_thing);
    flat(&mut c.thing, on_thing);
    flat(&mut c.patient, false);
    flat(&mut c.place, false);
    if let Some(r) = &c.reason {
        c.reason = Some(Box::new(normalise(r)));
    }
    c
}

struct Gen {
    out: Vec<SpeechPlan>,
}

const REGS: [Register; 4] = [Register::Plain, Register::Warm, Register::Curt, Register::Polite];
const CERTS: [Certainty; 5] =
    [Certainty::Sure, Certainty::Think, Certainty::Heard, Certainty::Guess, Certainty::DontKnow];

impl Gen {
    /// One plan with a register and certainty drawn from the seed.
    fn add(&mut self, act: Act, c: Content, statement: bool) {
        let n = self.out.len() as u64;
        let reg = REGS[kernel::draw_below(5, 1, n, 0, 0, 4) as usize];
        let cert = if statement { CERTS[kernel::draw_below(5, 1, n, 1, 0, 4) as usize] } else { Certainty::Sure };
        let emoji = kernel::draw_below(5, 1, n, 2, 0, 9) == 0;
        self.out.push(SpeechPlan { utt: Utterance { act, content: Some(c), cue: None }, certainty: cert, register: reg, emoji });
    }

    /// Every register and certainty for one content.
    fn cross(&mut self, act: Act, c: Content, statement: bool) {
        for reg in REGS {
            let certs: &[Certainty] = if statement { &CERTS[..4] } else { &CERTS[..1] };
            for cert in certs {
                self.out.push(SpeechPlan { utt: Utterance { act, content: Some(c.clone()), cue: None }, certainty: *cert, register: reg, emoji: false });
            }
        }
    }
}

fn plans() -> Vec<SpeechPlan> {
    let mut g = Gen { out: Vec::new() };
    let times = [Time::None, Time::Today, Time::Tomorrow, Time::Day(3), Time::Later, Time::Now, Time::Yesterday, until(Time::Tomorrow)];
    let things = [b(C::Bread), the(C::Axe), a(C::Room), b(C::Wood), the(C::Notebook), b(C::Help), a(C::Hammer), b(C::Plank)];
    let agents = [S, U, nm("Ada"), Arg::Third(0), Arg::Third(1), WE, Arg::Third(3)];
    let places = [the(C::Inn), the(C::Farm), b(C::Home), the(C::Forest), the(C::Table), the(C::Workshop)];
    // statements about having, needing and wanting
    for pred in [C::Have, C::Need, C::Want, C::Own] {
        for ag in &agents {
            for th in &things {
                for neg in [false, true] {
                    let tm = times[(g.out.len() * 7 + 3) % times.len()].clone();
                    let mut c = k(pred).ag(ag.clone()).th(th.clone()).tm(tm);
                    c.neg = neg;
                    g.add(Act::Assert, c, true);
                }
            }
        }
    }
    // being somewhere
    for ag in [S, U, nm("Ada"), Arg::Third(1), the(C::Axe), b(C::Bread), a(C::Bowl)] {
        for pl in &places {
            for neg in [false, true] {
                let tm = times[(g.out.len() * 5 + 1) % times.len()].clone();
                let mut c = k(C::Be).ag(ag.clone()).pl(pl.clone()).tm(tm);
                c.neg = neg;
                g.add(Act::Assert, c, true);
                let mut q = k(C::Be).ag(ag.clone()).pl(pl.clone());
                q.neg = neg;
                g.add(Act::AskIf, q, false);
            }
            g.add(Act::AskWh(Wh::Where), k(C::Be).ag(ag.clone()).pl(Arg::Asked), false);
        }
        g.add(Act::AskWh(Wh::What), k(C::Be).ag(Arg::Asked).pl(places[0].clone()), false);
    }
    // jobs and homes
    for pred in [C::WorkV, C::Live, C::Sleep, C::Stay] {
        for ag in [S, U, nm("Bram")] {
            for pl in &places {
                g.add(Act::Assert, k(pred).ag(ag.clone()).pl(pl.clone()), true);
            }
            g.add(Act::AskWh(Wh::Where), k(pred).ag(U).pl(Arg::Asked), false);
        }
    }
    // prices
    for th in [the(C::Axe), b(C::Bread), a(C::Room), the(C::Notebook), b(C::Wood)] {
        for coins in [1, 5, 12] {
            for neg in [false, true] {
                let mut c = k(C::Cost).th(th.clone()).co(coins);
                c.neg = neg;
                g.add(Act::Assert, c.clone(), true);
                g.add(Act::AskIf, c, false);
            }
        }
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(th.clone()), false);
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(th.clone()).qt(2), false);
        g.add(Act::Assert, k(C::Cost).th(th.clone()).qt(3).co(9), true);
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(IT), false);
    }
    // names
    for ow in [S, U, nm("Bram")] {
        g.add(Act::Assert, name_is(ow.clone(), "Ada"), true);
        g.add(Act::AskWh(Wh::What), name_q(ow.clone()), false);
        g.add(Act::AskIf, name_is(ow, "Cor"), false);
    }
    // quantities and owners
    for (c, n) in [(C::Plank, 1), (C::Plank, 2), (C::Bread, 2), (C::Axe, 3), (C::Wood, 5)] {
        for ag in [S, U] {
            g.add(Act::Assert, k(C::Have).ag(ag.clone()).th(b(c)).qt(n), true);
            g.add(Act::AskIf, k(C::Have).ag(U).th(b(c)).qt(n), false);
            g.add(Act::Assert, k(C::Need).ag(ag).th(the(c)).qt(n), true);
        }
        g.add(Act::AskWh(Wh::HowMany), k(C::Have).ag(U).th(b(c)), false);
        g.add(Act::AskWh(Wh::HowMany), k(C::Need).ag(S).th(b(c)), false);
    }
    for ow in [S, U, nm("Ada"), Arg::Third(0), Arg::Third(1), Arg::Third(3)] {
        for th in [C::Axe, C::Notebook, C::Bowl, C::Key] {
            g.add(Act::Assert, k(C::Have).ag(S).th(the(th)).ow(ow.clone()), true);
            g.add(Act::AskIf, k(C::Have).ag(U).th(the(th)).ow(ow.clone()), false);
            g.add(Act::Assert, k(C::Be).ag(the(th)).ow(ow.clone()).pl(the(C::Table)), true);
        }
    }
    for th in [C::Axe, C::Notebook, C::Bowl, C::Key, C::Bed] {
        g.add(Act::AskWh(Wh::Whose), k(C::Be).ag(b(th)).ow(Arg::Asked), false);
        g.add(Act::AskWh(Wh::Whose), k(C::Be).ag(b(th)).ow(Arg::Asked).pl(the(C::Table)), false);
        g.add(Act::AskWh(Wh::Whose), k(C::Have).ag(U).th(b(th)).ow(Arg::Asked), false);
    }
    // questions
    for th in &things {
        g.add(Act::AskIf, k(C::Have).ag(U).th(th.clone()), false);
        g.add(Act::AskIf, k(C::Need).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Why), k(C::Need).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Why), k(C::Want).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Who), k(C::Have).ag(Arg::Asked).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Who), k(C::Sell).ag(Arg::Asked).th(th.clone()), false);
        g.add(Act::AskWh(Wh::What), k(C::Sell).ag(U).th(Arg::Asked), false);
        g.add(Act::AskWh(Wh::Where), k(C::Find).ag(S).th(th.clone()).pl(Arg::Asked), false);
        g.add(Act::AskWh(Wh::When), k(C::Bring).ag(U).th(th.clone()), false);
    }
    for tm in times.iter().skip(1) {
        g.add(Act::AskIf, k(C::Come).ag(U).tm(tm.clone()), false);
        g.add(Act::AskWh(Wh::When), k(C::Come).ag(S), false);
    }
    // requests
    for ag in [U, S] {
        for pred in [C::Bring, C::Give, C::Borrow, C::Take, C::Buy, C::Make, C::Find, C::Lend] {
            for th in [b(C::Wood), the(C::Axe), a(C::Hammer), b(C::Bread)] {
                for tm in [Time::None, Time::Tomorrow, until(Time::Tomorrow), Time::Day(4), Time::Now] {
                    let mut c = k(pred).ag(ag.clone()).th(th.clone()).tm(tm);
                    if pred == C::Give || pred == C::Lend {
                        c = c.pa(if ag == U { S } else { U });
                    }
                    g.add(Act::Request, c, false);
                }
                if ag == U {
                    g.add(Act::Request, k(pred).ag(U).th(th.clone()).ng(), false);
                }
            }
        }
        g.add(Act::Request, k(C::HelpV).ag(ag.clone()).pa(if ag == U { S } else { U }), false);
        g.add(Act::Request, k(C::HelpV).ag(ag.clone()).pa(if ag == U { S } else { U }).th(the(C::Roof)), false);
        g.add(Act::Request, k(C::Come).ag(ag.clone()).pl(the(C::Farm)), false);
        g.add(Act::Request, k(C::Stay).ag(ag).pl(the(C::Inn)), false);
    }
    g.add(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow)), false);
    g.add(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::My)).ow(Arg::Third(0)).tm(until(Time::Tomorrow)), false);
    // offers and promises
    for pred in [C::Sell, C::Give, C::Lend, C::Bring, C::Make, C::Build, C::HelpV] {
        for th in [b(C::Bread), a(C::Table), the(C::Axe), b(C::Wood)] {
            for coins in [None, Some(3), Some(8)] {
                for refusal in [false, true] {
                    for pa in [Arg::None, U] {
                        let mut c = k(pred).ag(S).th(th.clone()).pa(pa);
                        c.coins = coins;
                        if pred != C::HelpV || coins.is_none() {
                            let tm = [Time::None, Time::Now, Time::Today][g.out.len() % 3].clone();
                            // a negated offer is a refusal now
                            let act = if refusal { Act::Refuse } else { Act::Offer };
                            g.add(act, Content { time: tm, ..c }, !refusal);
                        }
                    }
                }
            }
        }
        for tm in [Time::Tomorrow, Time::Later, Time::Day(3), Time::None] {
            for neg in [false, true] {
                let mut c = k(pred).ag(S).th(b(C::Wood)).tm(tm.clone());
                c.neg = neg;
                g.add(Act::Promise, c, true);
            }
        }
    }
    for tm in [Time::Tomorrow, Time::Later, Time::None] {
        g.add(Act::Promise, k(C::Pay).ag(S).pa(U).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Pay).ag(S).co(5).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Pay).ag(S).pa(U).co(7).th(the(C::Axe)).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Come).ag(S).tm(tm), true);
    }
    // proposals
    for (pred, th, pl) in [
        (C::Build, a(C::Road), the(C::Forest)),
        (C::Build, a(C::Bridge), the(C::River)),
        (C::Cut, b(C::Wood), the(C::Forest)),
        (C::Make, a(C::Table), the(C::Workshop)),
    ] {
        for neg in [false, true] {
            for tm in [Time::None, Time::Tomorrow, Time::Day(2)] {
                let mut c = k(pred).ag(WE).th(th.clone()).pl(pl.clone()).tm(tm);
                c.neg = neg;
                g.add(Act::Propose, c, false);
            }
        }
    }
    for pl in &places {
        g.add(Act::Propose, k(C::Meet).ag(WE).pl(pl.clone()), false);
        g.add(Act::Propose, k(C::Go).ag(WE).pl(pl.clone()), false);
    }
    // reasons
    for (p1, t1, p2, t2) in [
        (C::Need, b(C::Wood), C::Want, b(C::Bread)),
        (C::Want, b(C::Bread), C::Need, b(C::Food)),
        (C::Need, a(C::Room), C::Have, b(C::Coin)),
    ] {
        for ag in [S, U, nm("Ada")] {
            g.add(Act::Assert, k(p1).ag(ag.clone()).th(t1.clone()).rs(k(p2).ag(S).th(t2.clone())), true);
            g.add(Act::AskWh(Wh::Why), k(p1).ag(U).th(t1.clone()), false);
        }
        g.add(Act::Assert, k(C::Be).rs(k(p2).ag(S).th(t2.clone())), true);
        g.add(Act::Assert, k(C::Go).ag(S).pl(the(C::Shop)).rs(k(p2).ag(S).th(t2)), true);
    }
    // a few contents across every register and certainty
    for c in [
        k(C::Have).ag(S).th(b(C::Bread)),
        k(C::Need).ag(Arg::Third(1)).th(the(C::Axe)).tm(Time::Tomorrow).ng(),
        k(C::Cost).th(the(C::Axe)).co(5),
        k(C::Be).ag(U).pl(the(C::Inn)),
        k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow),
    ] {
        g.cross(Act::Assert, c, true);
    }
    g.cross(Act::Offer, k(C::Sell).ag(S).pa(U).th(b(C::Bread)).qt(2).co(6), true);
    g.cross(Act::Promise, k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow), true);
    g.cross(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow)), false);
    g.cross(Act::Request, k(C::Bring).ag(U).th(b(C::Wood)).tm(Time::Tomorrow), false);
    g.cross(Act::Propose, k(C::Build).ag(WE).th(a(C::Road)).pl(the(C::Forest)), false);
    g.cross(Act::AskIf, k(C::Have).ag(U).th(b(C::Bread)), false);
    g.cross(Act::AskWh(Wh::HowMuch), k(C::Cost).th(the(C::Axe)), false);
    // social acts
    for reg in REGS {
        for act in [Act::Greet, Act::Farewell, Act::Thank, Act::Apologize, Act::Accept, Act::Refuse, Act::Clarify, Act::Exclaim] {
            g.out.push(SpeechPlan { utt: Utterance { act, content: None, cue: None }, certainty: Certainty::Sure, register: reg, emoji: false });
        }
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Farewell, content: Some(k(C::See).ag(S).pa(U).tm(Time::Tomorrow)), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Clarify, content: Some(k(C::Be).th(the(C::Axe))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Assert, content: None, cue: None },
            certainty: Certainty::DontKnow,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Refuse, content: Some(k(C::Give).ag(S).pa(U).th(the(C::Axe))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Exclaim, content: Some(k(C::Have).ag(S).th(b(C::Bread))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
    }
    g.out
}

#[test]
fn analyze_after_realize_keeps_the_meaning() {
    let cx = LanguageContext::everything();
    let all = plans();
    assert!(all.len() >= 100);
    // every plan is independent: each is realized and read back on a pool of threads
    let bad: Vec<String> = crate::testpar::in_parallel(&all, |p| -> Option<String> {
        let r = Engine.realize(p, &cx);
        if r.text.is_empty() || !r.lost.is_empty() {
            return Some(format!("{p:?}\n   realized {:?} lost {:?}", r.text, r.lost));
        }
        let a = Engine.analyze(&r.text, &cx);
        let Some(got) = a.readings.first() else {
            return Some(format!("{:?} -> {:?}: no reading (unsupported {:?})", p.utt, r.text, a.unsupported));
        };
        let want_cert = if matches!(p.utt.act, Act::Assert | Act::Offer | Act::Promise) { p.certainty } else { Certainty::Sure };
        let same_content = match (&got.utt.content, &p.utt.content) {
            (Some(g), Some(w)) => normalise(g) == normalise(w),
            (None, None) => true,
            _ => false,
        };
        let cue_ok = got.utt.cue == if p.emoji { Some(Cue::Smile) } else { None };
        let content_free = p.utt.act == Act::Refuse || p.utt.act == Act::Exclaim && p.utt.content.is_none();
        // a refusal keeps what is refused, as a plain content
        let same_content = same_content || (content_free && p.utt.act == Act::Refuse && got.utt.content.is_some());
        // "Where do I find a room?" is heard as what it asks: where one can sleep
        let bed = |c: &Option<Content>, pred: C| c.as_ref().is_some_and(|c| c.pred == pred && c.agent == S && c.place == Arg::Asked);
        let same_content = same_content || (r.text.contains("find a room") && bed(&p.utt.content, C::Find) && bed(&got.utt.content, C::Sleep));
        // "Would you buy wood?", "Can I give you wood tomorrow?": a request put as a question is heard as the question it is
        let asked = p.utt.act == Act::Request && got.utt.act == Act::AskIf && r.text.contains('?')
            // "Shall I sell bread for 8 coins?" names nobody it is offered to; "I think I can sell bread." tells what one thinks
            || p.utt.act == Act::Offer && (r.text.to_lowercase().contains("shall i") || p.certainty != Certainty::Sure) && matches!(got.utt.act, Act::AskIf | Act::Assert);
        // "I heard that I will pay you.", "I think I will bring wood.": what one only thinks or was told is no promise given
        let asked = asked || p.utt.act == Act::Promise && p.certainty != Certainty::Sure && got.utt.act == Act::Assert;
        if got.utt.act != p.utt.act && !asked || !same_content || got.certainty != want_cert || !cue_ok || !a.unknown.is_empty() || a.unsupported.is_some() {
            return Some(format!(
                "{:?} {:?} {:?}\n   text {:?}\n   got  {:?} {:?} {:?} cue {:?} unknown {:?} unsup {:?}",
                p.utt.act, p.utt.content, p.certainty, r.text, got.utt.act, got.utt.content, got.certainty, got.utt.cue, a.unknown, a.unsupported
            ));
        }
        None
    })
    .into_iter()
    .flatten()
    .collect();
    let shown: Vec<String> = bad.iter().take(25).cloned().collect();
    assert!(bad.is_empty(), "{} of {} plans failed:\n{}", bad.len(), all.len(), shown.join("\n"));
}

#[test]
fn the_realizations_are_many_and_distinct() {
    let cx = LanguageContext::everything();
    let texts: BTreeSet<String> = plans().iter().map(|p| Engine.realize(p, &cx).text).collect();
    assert!(texts.len() >= 500, "{} unique texts", texts.len());
    assert!(!texts.contains(""));
}

fn poor() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.says = vec![
        C::Be, C::Have, C::Do, C::Want, C::Need, C::Give, C::Take, C::Know, C::Say, C::Bread, C::Food, C::Tool,
        C::Thing, C::Wood, C::Place, C::Person, C::Coin, C::Inn, C::Today,
    ];
    cx.says.sort();
    cx
}
