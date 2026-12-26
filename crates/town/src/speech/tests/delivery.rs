use super::*;

#[test]
fn a_bare_count_reads_its_number_container_and_good() {
    let read = |line: &str| Chat::bare_quantity(crate::test_tongue::tongue(), line);
    // The line gives a count in a container, or of a good, or no count at all.
    assert_eq!(read("Five bags."), Some((5, Some(Concept::Bag), None)));
    let (qty, unit, named) = read("Five loaves.").expect("a count of a good");
    assert_eq!((qty, unit), (5, None));
    assert!(named.is_some());
    assert_eq!(read("Some flour."), None, "no count is no quantity");
}

#[test]
fn the_daypart_follows_the_clock() {
    use super::{daypart, GameTime};
    use lingua::marks::Daypart;
    let at = |h: u64| GameTime(h * GameTime::HOUR);
    assert_eq!(daypart(at(6)), Daypart::Morning);
    assert_eq!(daypart(at(12)), Daypart::Day);
    assert_eq!(daypart(at(18)), Daypart::Evening);
    assert_eq!(daypart(at(23)), Daypart::Night);
    assert_eq!(daypart(at(2)), Daypart::Night);
}

/// The eight lines on seeds 1 to 3 without a mind, taken before the speak decision existed.
/// The hashes are in golden/town-eight-lines.txt.

#[test]
fn rules_and_no_minds_keep_the_eight_lines() {
    use crate::minds::Mode;
    let mut seen = String::new();
    for seed in 1..=3u64 {
        let (plain, h, _) = eight_lines(seed, None, true);
        seen.push_str(&format!("seed {seed}: {h:#018x}\n"));
        assert!(plain.iter().all(|r| r.is_some()), "{plain:?}");
        let (rules, _, f) = eight_lines(seed, Some(cfg(Mode::Rules, mind::Mask::none())), true);
        assert_eq!(rules, plain, "seed {seed}: Rules mode answers as before");
        assert!(f.life.minds().is_some_and(|m| m.last_speak().is_none()));
        // Compare records what the net would do and changes no answer or delay.
        let (cmp, _, f) = eight_lines(seed, Some(cfg(Mode::Compare, mind::Mask::none())), true);
        assert_eq!(cmp, plain, "seed {seed}: Compare mode changes nothing");
        assert!(f.life.minds().is_some_and(|m| m.last_speak().is_some_and(|n| !n.applied && n.fin == n.rule)));
    }
    golden::check("town-eight-lines", &seen);
}

#[test]
fn the_net_moves_whether_and_how_fast_a_resident_answers() {
    use crate::minds::Mode;
    use mind::{Mask, Module};
    let full = share(Mode::Net, Mask::none());
    let no_exec = share(Mode::Net, Mask::none().off(Module::Executive));
    let no_social = share(Mode::Net, Mask::none().off(Module::Social));
    println!("SHARE net {full:?}; executive off {no_exec:?}; social off {no_social:?}");
    assert!(full.0 > 0, "some decisions differ from the rules: {full:?}");
    assert_eq!(no_exec.0, 0, "with the readout off the net adds nothing: {no_exec:?}");
    assert_ne!(full.0, no_exec.0);
    assert_eq!(share(Mode::Net, Mask::none()), full, "deterministic");
}

#[test]
fn a_follow_up_within_two_minutes_credits_the_answer() {
    use crate::minds::Mode;
    let mut c = cfg(Mode::Net, mind::Mask::none());
    c.learner = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
    let (_, _, f) = eight_lines(1, Some(c), true);
    let host = f.host;
    let st = f.life.minds().and_then(|m| m.state(host)).expect("the host has a mind");
    // Seven of the eight lines were followed by the next within two minutes, each crediting the reply before it.
    assert!(st.credited().len() >= 5, "credited {}", st.credited().len());
}

#[test]
fn speech_into_empty_space_gets_no_answer_and_whisper_is_private() {
    let mut f = Fix::new();
    f.sim.advance(2 * 3600);
    // Nobody is addressed and nobody is engaged: nothing answers.
    f.visitor_out(Pos::new(0, 0));
    let d = f.say("Hello, is anyone here?", Volume::Call, None);
    assert!(d.iter().all(|d| d.reach != Reach::Responding));
    assert!(f.wait(30).is_empty());
    // Outdoors, by hand: two near, a third far.
    let awake: Vec<PersonId> = (0..f.sim.bodies().len() as u32)
        .map(PersonId)
        .filter(|p| f.sim.bodies()[p.index()].activity != world::Activity::Sleep)
        .collect();
    let (a, b) = (awake[0], awake[1]);
    let mut stands: Vec<Stand> = (0..f.sim.bodies().len() as u32)
        .map(|i| Stand::outdoors(PersonId(i), Pos::new(80 + i as i32 * 20, 80)))
        .collect();
    stands[a.index()] = Stand::outdoors(a, Pos::new(11, 10));
    stands[b.index()] = Stand::outdoors(b, Pos::new(12, 10));
    let me = Stand::outdoors(f.visitor, Pos::new(10, 10));
    stands.push(me);
    let g = Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living(), projects: f.life.projects(), stands, quote: None, requests: &[] };
    let mut chat = Chat::new();
    let line = |chat: &mut Chat, v| Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Good morning".into(), volume: v, to: Some(a) };
    let u = line(&mut chat, Volume::Say);
    let say = chat.say(u, f.sim.now(), &g);
    let reach = |d: &[Delivery], who| d.iter().find(|d| d.listener == who).unwrap().reach;
    assert_eq!(reach(&say, a), Reach::Responding);
    assert!(matches!(reach(&say, b), Reach::Understood | Reach::Heard));
    let u = line(&mut chat, Volume::Whisper);
    let whisper = chat.say(u, f.sim.now(), &g);
    assert_ne!(reach(&whisper, a), Reach::OutOfRange);
    assert_eq!(reach(&whisper, b), Reach::OutOfRange);
    assert!(whisper.iter().find(|d| d.listener == b).unwrap().heard.is_empty());
}

#[test]
fn the_eight_lines_at_the_inn_get_grounded_answers() {
    let mut f = Fix::new();
    let host = f.host;
    let name = f.sim.world().people[host.index()].name.to_lowercase();

    // 1. A greeting is greeted back.
    let (d, s) = f.ask_host("Hello \u{1F642}");
    assert_eq!(d.iter().find(|d| d.listener == host).unwrap().reach, Reach::Responding);
    assert_eq!(only(s).plan.utt.act, Act::Greet);
    assert_eq!(f.life.chat().engaged(f.visitor), Some(host));

    // 2. A name is told, or deflected; nothing else.
    let (_, s) = f.ask_host("What's your name?");
    let s = only(s);
    match s.plan.utt.act {
        Act::Assert => assert!(s.utter.text.to_lowercase().contains(first_word(&name)), "{}", s.utter.text),
        act => assert_eq!(act, Act::Refuse),
    }

    // 3. Whose notebook: only an owner or their household says.
    let book = {
        let l = f.things();
        l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Notebook)).expect("a notebook")
    };
    let stranger = (0..f.sim.world().people.len() as u32)
        .map(PersonId)
        .find(|&p| p != host && f.sim.world().people[p.index()].home != f.sim.world().people[host.index()].home)
        .unwrap();
    f.things().things.set_owner(book, Owner::Person(stranger)).unwrap();
    let other = f.sim.world().people[stranger.index()].name.to_lowercase();
    let (_, s) = f.ask_host("Whose notebook is on this table?");
    let s = only(s);
    assert_eq!(s.plan.certainty, Certainty::DontKnow, "{}", s.utter.text);
    assert!(!s.utter.text.to_lowercase().contains(first_word(&other)));
    f.things().things.set_owner(book, Owner::Person(host)).unwrap();
    let (_, s) = f.ask_host("Whose notebook is on this table?");
    let s = only(s);
    assert_eq!(s.plan.certainty, Certainty::Sure);
    assert_eq!(content(&s).agent, Arg::Speaker);

    // 4. Stock and price; the price is what the keeper asks for the real stock.
    let stock = f.stock_of(host, Kind::Loaf);
    assert!(stock > 0, "the host sells bread");
    let (_, s) = f.ask_host("Do you have bread?");
    let s = only(s);
    assert!(!content(&s).neg);
    assert_eq!(content(&s).qty, Some(stock));
    let said = s.utter.text.to_lowercase();
    assert!(!said.contains("just so you know") && !said.starts_with("well,"), "{said}");
    // Two particular things were spoken of (the notebook and the bread): "it" asks which (O01.07), so the bread is named.
    let (_, s) = f.ask_host("How much is the bread?");
    let s = only(s);
    let want = overmind::ask(
        world::items::Item::Bread,
        1,
        stock as u16,
        f.soc.minds.relation(host, f.visitor),
        f.sim.tension(host),
    )
    .unwrap();
    assert_eq!(content(&s).coins, Some(want));
    // Taking it moves goods and coins together.
    let vis = f.visitor;
    let before = f.things().ledger.coins(crate::ledger::Account::Person(vis));
    let (_, s) = f.ask_host("I'll take the bread");
    assert_eq!(only(s).plan.utt.act, Act::Accept);
    let (visitor, host_id) = (f.visitor, f.host);
    let l = f.things();
    assert_eq!(l.ledger.coins(crate::ledger::Account::Person(visitor)), before - want);
    assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)));
    assert!(l.things.check().is_ok());
    // The loaf that changed hands is the buyer's own, and the sale is in the ledger.
    let loaf = l.things.held_by(visitor).into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
    assert_eq!(l.things.get(loaf).unwrap().owner, Owner::Person(visitor));
    assert!(l.ledger.entries().iter().any(|e| matches!(e, crate::ledger::Entry::Moved { id, to: Owner::Person(t), .. } if *id == loaf && *t == visitor)));
    let _ = host_id;

    // 5. A loan: a stranger is refused, a trusted friend is lent the axe.
    let axe = {
        let l = f.things();
        let axe = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Axe)).expect("an axe");
        l.things.move_to(axe, At::Held(host)).unwrap();
        l.things.set_owner(axe, Owner::Person(host)).unwrap();
        axe
    };
    f.visitor_beside();
    let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
    assert_eq!(only(s).plan.utt.act, Act::Refuse);
    assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(host));
    f.soc.minds.adjust(host, f.visitor, 60, 40, 40);
    let (_, s) = f.ask_host("Can I borrow your axe until tomorrow?");
    assert_eq!(only(s).plan.utt.act, Act::Accept);
    let vis = f.visitor;
    assert_eq!(f.things().things.get(axe).unwrap().at, At::Held(vis));
    assert_eq!(f.life.chat().counters().loans, 1);

    // 6. A road: agreement is a pledge to a real project; otherwise a reason.
    let (_, s) = f.ask_host("Why don't we build a road through the forest?");
    let s = only(s);
    if s.plan.utt.act == Act::Accept {
        assert!(!f.life.chat().supports().is_empty());
    } else {
        assert!(f.life.chat().supports().is_empty());
        assert_eq!(s.plan.utt.act, Act::Assert, "an opinion, not an offer: {}", s.utter.text);
        let said = s.utter.text.to_lowercase();
        assert!(said.contains("because") && !said.contains("shall i"), "an opinion with its reason: {said}");
    }

    // 7. A promise is accepted and remembered with its day.
    let (_, s) = f.ask_host("I can bring wood tomorrow.");
    assert_eq!(only(s).plan.utt.act, Act::Thank);
    assert_eq!(f.life.chat().counters().promises, 1);

    // 8. A farewell is answered and the talk is over at once.
    let to = Some(f.host);
    f.say("Goodbye.", Volume::Say, to);
    assert_eq!(f.life.chat().engaged(f.visitor), None);
    assert_eq!(f.life.chat().engaged(f.host), None);
    assert_eq!(only(f.wait(12)).plan.utt.act, Act::Farewell);
}

#[test]
fn farewell_requires_addressed_intent() {
    // The old reader and the organic one must agree at engagement and again
    // when the reply is delivered. Keep the identity and terms of the debt.
    for organic in [false, true] {
        let mut f = Fix::new();
        if organic {
            f.life.set_speech_mode(SpeechMode::Organic);
            f.life.set_organic(conversation_on());
        }
        let (host, visitor) = (f.host, f.visitor);
        let debts = |f: &Fix| f.life.chat().between(host, visitor, f.sim.now(), f.life.living());
        let _ = tell_host(&mut f, "Hello.");
        let _ = tell_host(&mut f, "I can bring wood tomorrow.");
        let promise = debts(&f);
        assert_eq!(promise.len(), 1);
        let id = |f: &Fix| f.life.chat().conv_of(host, visitor).map(|i| f.life.chat().convs[i].id).unwrap();
        let initial = id(&f);
        f.life.set_lab(true);
        for (line, to) in [
            ("He said, \"Goodbye.\"", Some(host)), ("He said goodbye.", Some(host)),
            ("\"Goodbye.\"", Some(host)), ("Who said goodbye?", Some(host)),
            ("Goodbye?", Some(host)), ("Goodbye. I need", Some(host)),
            ("Goodbye. Flargs", Some(host)), ("Goodbye.", None),
            ("How much is the bread?", Some(host)), ("No thanks.", Some(host)),
        ] {
            f.say(line, Volume::Say, to);
            assert_eq!(f.life.chat().engaged(visitor), Some(host), "{line} at intake, organic={organic}");
            let _ = f.wait(12);
            assert_eq!(f.life.chat().engaged(visitor), Some(host), "{line} at delivery, organic={organic}");
            assert_eq!(id(&f), initial, "{line}");
            let trace = f.life.take_deed_trace();
            for record in trace.iter().filter(|d| matches!(d.deed, Deed::Leave | Deed::Sell { .. })) {
                assert_eq!(record.outcome, DeedOutcome::Suppressed, "{line}, organic={organic}: {trace:?}");
            }
        }
        assert_eq!(debts(&f), promise);
        f.say("Goodbye.", Volume::Say, Some(host));
        assert_eq!(f.life.chat().engaged(visitor), None);
        assert_eq!(only(f.wait(12)).plan.utt.act, Act::Farewell);
        let trace = f.life.take_deed_trace();
        assert!(matches!(trace.as_slice(), [DeedTrace { deed: Deed::Leave, outcome: DeedOutcome::Applied, .. }]),
            "Goodbye, organic={organic}: {trace:?}");
        assert_eq!(debts(&f), promise);
        let _ = tell_host(&mut f, "Hello.");
        assert_eq!(f.life.chat().engaged(visitor), Some(host));
        assert_ne!(id(&f), initial);
        assert_eq!(debts(&f), promise);
    }
}

#[test]
fn farewell_waits_for_a_clear_turn_beside_a_trade_or_repair() {
    for line in ["I'll take it. Goodbye.", "Goodbye. I'll take it.", "Goodbye. How much is bread?", "Goodbye. I need"] {
        let mut f = Fix::new();
        f.life.set_speech_mode(SpeechMode::Organic);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let (host, visitor) = (f.host, f.visitor);
        let purse = crate::ledger::Account::Person(visitor);
        let _ = tell_host(&mut f, "Do you have bread?");
        let quote = only(tell_host(&mut f, "How much is the bread?"));
        assert!(content(&quote).coins.is_some());
        let coins = f.things().ledger.coins(purse);
        let _ = f.life.take_deed_trace();
        let _ = tell_host(&mut f, line);
        assert_eq!(f.life.chat().engaged(visitor), Some(host), "{line}");
        let trace = f.life.take_deed_trace();
        for record in trace.iter().filter(|d| matches!(d.deed, Deed::Leave | Deed::Sell { .. })) {
            assert_eq!(record.outcome, DeedOutcome::Suppressed, "{line}: {trace:?}");
        }
        let _ = tell_host(&mut f, "Goodbye.");
        assert_eq!(f.life.chat().engaged(visitor), None, "{line}");
        assert_eq!(f.things().ledger.coins(purse), coins, "{line}");
    }
}

#[test]
fn a_question_that_parses_is_answered_and_only_nonsense_is_not_understood() {
    let mut f = Fix::new();
    let (_, s) = f.ask_host("How goes the road?");
    let s = only(s);
    assert_ne!(s.plan.utt.act, Act::Clarify, "{}", s.utter.text);
    assert_eq!(s.utter.text, "I don't know of any road.");
    let (_, s) = f.ask_host("Qzx blorf wibble?");
    assert_eq!(only(s).plan.utt.act, Act::Clarify);
}

#[test]
fn a_pending_reply_is_cancelled_when_the_asker_walks_away() {
    let mut f = Fix::new();
    let to = Some(f.host);
    let d = f.say("Do you have bread?", Volume::Say, to);
    assert_eq!(d.iter().find(|d| d.listener == f.host).unwrap().reach, Reach::Responding);
    // Out of the door before the answer is due.
    f.visitor_out(Pos::new(0, 0));
    assert!(f.wait(15).is_empty());
    assert_eq!(f.life.chat().counters().cancelled, 1);
    assert_eq!(f.life.chat().counters().replies, 0);
}

#[test]
fn a_newer_line_replaces_the_reply_not_yet_spoken() {
    let mut f = Fix::new();
    let to = Some(f.host);
    f.say("Do you have bread?", Volume::Say, to);
    f.say("Hello", Volume::Say, to);
    let s = only(f.wait(12));
    assert_eq!(s.plan.utt.act, Act::Greet);
}

#[test]
fn an_unaddressed_greeting_or_second_person_question_is_noticed_a_statement_is_not() {
    let mut f = Fix::new();
    let d = f.say("It is a fine day.", Volume::Say, None);
    assert!(d.iter().all(|d| d.reach != Reach::Responding));
    let d = f.say("Hello \u{1F642}", Volume::Say, None);
    assert_eq!(d.iter().filter(|d| d.reach == Reach::Responding).count(), 1);
    assert_eq!(only(f.wait(12)).plan.utt.act, Act::Greet);
    assert_eq!(f.life.chat().engaged(f.visitor), Some(f.host));
}

#[test]
fn the_same_script_gives_the_same_hash_and_silence_changes_nothing() {
    let run = || {
        let mut f = Fix::new();
        f.ask_host("Hello");
        f.ask_host("Do you have bread?");
        f.ask_host("How much is it?");
        f.ask_host("Goodbye.");
        f.life.hash()
    };
    assert_eq!(run(), run());
    let quiet = Fix::new();
    assert!(!quiet.life.chat().used());
    let mut loud = Fix::new();
    loud.ask_host("Hello");
    assert_ne!(quiet.life.hash(), loud.life.hash());
}

#[test]
fn t08_hello_into_empty_space_one_emission_no_delivery() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.visitor_out(Pos::new(-900, -900));
    let d = f.say("Hello", Volume::Call, None);
    assert_eq!(f.life.chat().emissions().len(), 1);
    assert!(f.life.chat().heard_log().is_empty());
    assert!(d.iter().all(|d| d.reach == Reach::OutOfRange && d.heard.is_empty()));
    assert!(!f.life.chat().waiting(), "no forced reply");
    // The residents have their own reasons to speak now; none of them answers the call.
    let visitor = f.visitor;
    assert!(f.wait(30).iter().all(|s| s.utter.to != Some(visitor)));
}

#[test]
fn t09_near_and_far_listener() {
    let (mut f, [near, far, beyond]) = organic_yard();
    f.say(LONG, Volume::Say, None);
    let n = heard_by(&f, near);
    let m = heard_by(&f, far);
    assert_eq!(n.len(), 1);
    assert_eq!(n[0].perceived_surface, LONG, "a near listener hears all of it");
    assert_eq!(m.len(), 1);
    assert!(m[0].clarity < n[0].clarity);
    assert!(m[0].perceived_surface.contains("..."), "the far one misses words: {}", m[0].perceived_surface);
    assert!(heard_by(&f, beyond).is_empty(), "past the reach nothing arrives");
    // the same again in a second run gives the same
    let (mut g, _) = organic_yard();
    g.say(LONG, Volume::Say, None);
    assert_eq!(f.life.chat().heard_log(), g.life.chat().heard_log());
    assert_eq!(f.life.chat().emissions(), g.life.chat().emissions());
}

#[test]
fn t10_whisper_overheard_only_within_reach() {
    let (mut f, [near, far, _]) = organic_yard();
    f.say("meet me at the old mill tonight", Volume::Whisper, None);
    assert_eq!(heard_by(&f, near).len(), 1, "two tiles is within a whisper");
    assert!(heard_by(&f, far).is_empty(), "five tiles is not");
    assert_eq!(f.life.chat().emissions().len(), 1);
}

#[test]
fn t11_a_speaker_indoors_is_not_heard_outside() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let tile = f.host_stand().tile();
    f.visitor_beside();
    let outside = PersonId(f.visitor.0 + 1);
    let mut v = f.life.chat().visitors().to_vec();
    v.push(Stand::outdoors(outside, tile));
    f.life.set_visitors(v, 0);
    f.say("Is anyone there?", Volume::Call, None);
    assert!(heard_by(&f, outside).is_empty(), "no door state yet: another place is walled off");
    assert!(!heard_by(&f, f.host).is_empty(), "the room hears");
}

#[test]
fn t12_partial_hearing_goes_to_the_listener_as_a_gap() {
    let (mut f, [_, far, _]) = organic_yard();
    f.say(LONG, Volume::Say, None);
    let h = heard_by(&f, far);
    let said: Vec<&str> = LONG.split_whitespace().collect();
    let got: Vec<&str> = h[0].perceived_surface.split_whitespace().collect();
    assert_eq!(said.len(), got.len());
    assert!(said.iter().zip(&got).all(|(s, g)| s == g || *g == "..."));
    let d = f.life.chat().recent().last().expect("seen").deliveries.iter().find(|d| d.listener == far).expect("delivery").clone();
    assert_eq!(d.heard, h[0].perceived_surface, "the delivery is the perceived surface");
}

#[test]
fn one_emission_per_id_and_old_mode_emits_nothing() {
    let (mut f, _) = organic_yard();
    for text in ["Hello", "Is it a fine day?", "Good day."] {
        f.say(text, Volume::Say, None);
    }
    let ids: Vec<u64> = f.life.chat().emissions().iter().map(|e| e.id.0).collect();
    assert_eq!(ids.len(), 3);
    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, ids, "ids are unique and in emission order");
    let mut old = Fix::new();
    old.say("Hello", Volume::Say, None);
    assert!(old.life.chat().emissions().is_empty() && old.life.chat().heard_log().is_empty());
}

#[test]
fn a_keeper_at_the_counter_answers_a_greeting_alone() {
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    // A second resident beside the keeper, idle, does not join in.
    let said = answers(&mut f, "Hello");
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].utter.speaker, f.host);
    assert_eq!(said[0].plan.utt.act, Act::Greet);
}

#[test]
fn in_a_crowd_at_most_two_answer_a_greeting_and_the_same_seed_gives_the_same_lines() {
    let run = |seed: u64| {
        let mut f = Fix::seeded(seed);
        f.life.set_speech_mode(SpeechMode::Organic);
        let crowd = crowd_at(&mut f, 4, false);
        let said = answers(&mut f, "Good day");
        (crowd.len(), said.iter().map(|s| (s.utter.speaker, s.utter.text.clone())).collect::<Vec<_>>())
    };
    let mut most = 0;
    for seed in 1..=8 {
        let (n, a) = run(seed);
        assert!(n >= 4);
        assert!(a.len() <= 2, "seed {seed}: {a:?}");
        assert_eq!(run(seed).1, a, "seed {seed}: the same seed, the same lines");
        most = most.max(a.len());
    }
    assert!(most >= 1, "in no crowd did anyone answer");
}

#[test]
fn far_people_stay_silent_to_a_greeting() {
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    f.visitor_elsewhere();
    f.say("Hello", Volume::Say, None);
    assert!(f.wait(30).iter().all(|s| s.utter.to != Some(f.visitor)));
}

#[test]
fn someone_in_a_group_may_ask_whether_they_are_the_one_looked_for() {
    let mut asked = false;
    for seed in 1..=12u64 {
        let mut f = Fix::seeded(seed);
        f.life.set_speech_mode(SpeechMode::Organic);
        let crowd = crowd_at(&mut f, 3, true);
        // The three nearest form a group among themselves; the visitor stands outside it.
        let stands = resident_stands(&f.sim);
        let mine: Vec<Stand> = crowd.iter().take(3).map(|p| stands[p.index()]).collect();
        let now = f.sim.now();
        let sight = Sight::of(f.sim.world(), &mine);
        let hearers = [mine[1].who, mine[2].who];
        f.life.chat.floor_mut().note_turn(1, &mine[0], Some(mine[1].who), &hearers, &sight, 2, now);
        f.life.chat.floor_mut().note_turn(2, &mine[1], Some(mine[2].who), &[mine[0].who, mine[2].who], &sight, 2, now);
        f.life.set_known_names(Vec::new());
        assert!(f.life.chat.floor.group_of(mine[2].who).is_some());
        for k in 0..6 {
            f.life.set_visitors(vec![Stand { who: f.visitor, ..mine[0] }], 0);
            f.say(&format!("Hello{}", ".".repeat(k)), Volume::Say, None);
            for s in f.wait(30) {
                if s.utter.to == Some(f.visitor) && s.utter.text.to_lowercase().contains("looking for me") {
                    assert_eq!(s.plan.utt.act, Act::Clarify);
                    asked = true;
                }
            }
        }
        if asked {
            break;
        }
    }
    assert!(asked, "no one asked 'Are you looking for me?'");
}

#[test]
fn a_whisper_to_someone_is_heard_by_no_one_else() {
    let (mut f, [near, ..]) = organic_yard();
    let addressee = near;
    // A third body stands beside the speaker.
    let base = f.visitor.0;
    f.life.set_visitors(vec![
        Stand::outdoors(PersonId(base), Pos::new(-900, -900)),
        Stand::outdoors(PersonId(base + 1), Pos::new(-899, -900)),
        Stand::outdoors(PersonId(base + 2), Pos::new(-900, -899)),
    ], 0);
    let d = f.say("psst", Volume::Whisper, Some(PersonId(base + 1)));
    let _ = addressee;
    assert!(d.iter().any(|d| d.listener == PersonId(base + 1) && d.reach != Reach::OutOfRange));
    assert!(d.iter().filter(|d| d.listener != PersonId(base + 1)).all(|d| d.reach == Reach::OutOfRange), "{d:?}");
}

#[test]
fn residents_name_only_the_people_the_player_knows() {
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    f.life.set_known_names(Vec::new());
    for _ in 0..(3 * 60) {
        f.wait(60);
    }
    let people: Vec<String> = f.sim.world().people.iter().flat_map(|p| p.name.split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect();
    for e in f.life.chat().emissions() {
        for w in e.surface.split(|c: char| !c.is_alphabetic()) {
            assert!(!people.iter().any(|n| n == w) || e.speaker == f.visitor, "{:?} names {w}", e.surface);
        }
    }
}

#[test]
fn relative_reference_is_local_after_condolences_without_a_new_resident() {
    use lingua::mcl::{Ent, Node};
    for (line, follow, kind) in [
        ("My father died yesterday.", "I miss him.", Concept::Father),
        ("My sister died yesterday.", "She was kind.", Concept::Sister),
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let people = f.sim.world().people.len();
        let kin = f.sim.world().bio(f.host).map(|bio| bio.kin.clone());
        assert!(!tell_host(&mut f, line).is_empty());
        f.say(follow, Volume::Say, Some(f.host));
        let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).expect("answer");
        assert_eq!(p.dialogue, reply::Dialogue::Ordinary);
        assert!(p.reconstructed, "the inference must not become a heard witness");
        let meaning = interpret::message(&p.heard).unwrap();
        assert!(meaning.nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, of: Some(owner), .. })
            if *concept == kind.mcl() && meaning.nodes[usize::from(owner.0)] == Node::En(Ent::Speaker))), "{meaning:?}");
        assert!(!meaning.nodes.iter().any(|n| matches!(n, Node::En(Ent::Person(_) | Ent::Unknown))));
        f.wait(14);
        assert_eq!(f.sim.world().people.len(), people);
        assert_eq!(f.sim.world().bio(f.host).map(|bio| bio.kin.clone()), kin);
    }
}

#[test]
fn relative_reference_is_local_asks_which_sister_after_two_mentions() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    tell_host(&mut f, "My sister died.");
    tell_host(&mut f, "My sister is ill.");
    f.say("I miss her.", Volume::Say, Some(f.host));
    let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).expect("clarification");
    assert_eq!(p.dialogue, reply::Dialogue::WhichRelative(Concept::Sister));
    assert!(!p.reconstructed);
}
