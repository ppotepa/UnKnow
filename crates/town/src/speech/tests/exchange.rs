use super::*;

#[test]
fn a_native_resident_knows_every_concept_and_the_old_one_lacks_the_rare_words() {
    let f = Fix::new();
    let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
    let n = f.sim.bodies().len() as u32;
    let (mut old, mut native) = (Chat::new(), Chat::new());
    let mut on = crate::features::Organic::default();
    on.native_vocab = true;
    native.set_organic(on);
    let (mut lacking, mut said_less) = (0, 0);
    let every = { let mut v = Concept::every(); v.sort(); v.dedup(); v.len() };
    for i in 0..n {
        let who = PersonId(i);
        let (ok, os) = old.words(who, &g);
        let (nk, ns) = native.words(who, &g);
        assert_eq!((nk.len(), ns.len()), (every, every), "native: every concept, known and said");
        lacking += usize::from(ok.len() < nk.len());
        said_less += usize::from(os.len() < ns.len());
    }
    assert!(lacking > 0 && said_less > 0, "with the switch off the old rare words are lacking for someone");
}

#[test]
fn variants_spread_only_through_understood_speech_in_town() {
    let mut f = Fix::new();
    let (mut chat, [a, _, far], me, stands) = variant_chat(&mut f);
    let v = (0..4).map(gv).find(|c| chat.variants().weight(a, *c) == 0 && chat.variants().weight(far, *c) == 0).expect("a variant neither holds");
    let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
    chat.set_next_line_var(LineVar { greeting: Some(v), item: None });
    let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Hello".into(), volume: Volume::Say, to: Some(a) };
    let d = chat.say(u, f.sim.now(), &g);
    assert_eq!(d.iter().find(|d| d.listener == far).unwrap().reach, Reach::OutOfRange);
    assert!(chat.variants().weight(a, v) > 0, "the one who understood took it up");
    assert_eq!(chat.variants().weight(far, v), 0, "the one out of earshot keeps its own");
    // A line nobody understood teaches nothing: the same words with a gap in them.
    let w = chat.variants().weight(a, gv(0)) + chat.variants().weight(a, gv(1)) + chat.variants().weight(a, gv(2)) + chat.variants().weight(a, gv(3));
    chat.set_next_line_var(LineVar { greeting: Some(v), item: None });
    let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Xyzzy plugh qwerty".into(), volume: Volume::Say, to: Some(a) };
    chat.say(u, f.sim.now().plus(5), &g);
    let w2 = chat.variants().weight(a, gv(0)) + chat.variants().weight(a, gv(1)) + chat.variants().weight(a, gv(2)) + chat.variants().weight(a, gv(3));
    assert_eq!(w, w2);
}

#[test]
fn successful_greetings_reinforce() {
    let run = |answer: bool| {
        let mut f = Fix::new();
        let (mut chat, [a, b, _], _, stands) = variant_chat(&mut f);
        let va = (0..4).map(gv).max_by_key(|c| chat.variants().weight(a, *c)).unwrap();
        let vb = (0..4).map(gv).max_by_key(|c| chat.variants().weight(b, *c)).unwrap();
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
        let from = |w: PersonId| *stands.iter().find(|s| s.who == w).unwrap();
        let before = chat.variants().weight(a, va);
        let now = f.sim.now();
        chat.set_next_line_var(LineVar { greeting: Some(va), item: None });
        let u = Utter { id: chat.fresh_id(), speaker: a, from: from(a), text: "Hello".into(), volume: Volume::Say, to: Some(b) };
        chat.say(u, now, &g);
        if answer {
            chat.set_next_line_var(LineVar { greeting: Some(vb), item: None });
            let u = Utter { id: chat.fresh_id(), speaker: b, from: from(b), text: "Hello".into(), volume: Volume::Say, to: Some(a) };
            chat.say(u, now.plus(5), &g);
        }
        // Time passes past the wait; any later line settles what was not returned.
        chat.set_next_line_var(LineVar::default());
        let u = Utter { id: chat.fresh_id(), speaker: b, from: from(b), text: "Nice day.".into(), volume: Volume::Say, to: None };
        chat.say(u, now.plus(400), &g);
        (before, chat.variants().weight(a, va))
    };
    let (b0, kept) = run(true);
    let (b1, lost) = run(false);
    assert_eq!(b0, b1);
    assert!(kept > b0, "a returned greeting strengthens its form: {b0} -> {kept}");
    assert!(lost < b1, "an unanswered one weakens it: {b1} -> {lost}");
}

#[test]
fn organic_hash_covers_floor_repertoire_variants() {
    let mut f = Fix::new();
    f.life.set_speech_mode(SpeechMode::Organic);
    f.say("Hello", Volume::Say, None);
    let h0 = f.life.hash();
    assert_eq!(h0, f.life.hash(), "stable");
    // The repertoire.
    f.life.chat.repertoires.entry(3).or_default().ask(1, 5, 0);
    let h1 = f.life.hash();
    assert_ne!(h0, h1, "repertoire");
    // The variants.
    f.life.chat.variants.expose(PersonId(2), gv(1), true);
    let h2 = f.life.hash();
    assert_ne!(h1, h2, "variants");
    // The floor.
    let at = |i: u32, x: i32| Stand::outdoors(PersonId(i), Pos::new(x, 0));
    let yard = [at(0, 0), at(1, 1), at(2, 2)];
    f.life.chat.floor_mut().note_turn(9, &yard[0], None, &[PersonId(1), PersonId(2)], &Sight { built: &[], stands: &yard, player: None }, 2, f.sim.now());
    assert_ne!(h2, f.life.hash(), "floor");
    // Old mode hashes none of it.
    let mut old = Fix::new();
    old.say("Hello", Volume::Say, None);
    let o0 = old.life.hash();
    old.life.chat.variants.expose(PersonId(2), gv(1), true);
    old.life.chat.repertoires.entry(3).or_default().ask(1, 5, 0);
    assert_eq!(o0, old.life.hash());
}

#[test]
fn s1_the_seven_trade_lines_at_the_counter_are_answered_by_the_keeper() {
    // In a row, as in the baseline.
    let mut f = at_the_counter(1);
    for l in TRADE_SEVEN {
        let said = open_say(&mut f, l);
        assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == f.host), "{l:?}: {said:?}");
    }
    // Each of the questions and requests alone, with nobody addressed and nobody engaged: the keeper still answers.
    for l in [TRADE_SEVEN[0], TRADE_SEVEN[1], TRADE_SEVEN[3], TRADE_SEVEN[4], "Can I buy some bread?", "How much for two loaves?"] {
        let mut f = at_the_counter(1);
        let said = open_say(&mut f, l);
        assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == f.host), "{l:?} alone: {said:?}");
    }
}

#[test]
fn s2_an_open_question_goes_to_the_last_partner_when_near_else_to_the_nearest_facing_listener() {
    let (mut tried, mut partnered) = (0, 0);
    for seed in 1..=16u64 {
        let Some((mut f, ..)) = open_pair(seed) else { continue };
        let at = f.visitor_stand();
        // Everyone who hears the line, awake, and whether they face the speaker.
        let about = resident_stands(&f.sim);
        let sight = Sight::of(f.sim.world(), &about);
        let hearers: Vec<(PersonId, i32, bool)> = about
            .iter()
            .filter(|s| sight.together(&at, s, 5) && !reply::asleep(&Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] }, s.who))
            .map(|s| (s.who, gap(&at, s), faces_toward(f.sim.bodies()[s.who.index()].facing, s, &at)))
            .collect();
        let nearest = hearers.iter().filter(|h| h.2).map(|h| h.1).min();
        let Some(nearest) = nearest else { continue };
        let expect: Vec<PersonId> = hearers.iter().filter(|h| h.2 && h.1 == nearest).map(|h| h.0).collect();
        if hearers.iter().any(|h| f.sim.world().people[h.0.index()].work == at.place.unwrap_or(kernel::PlaceId(u32::MAX))) {
            continue;
        }
        tried += 1;
        // No partner yet: the nearest who faces the speaker answers.
        let said = open_say(&mut f, "Where is the inn?");
        assert!(said.iter().all(|s| expect.contains(&s.utter.speaker)), "seed {seed}: {said:?} not by {expect:?}");
        // A fresh scene: the speaker talks with one who is not the nearest facing, takes leave, and asks the open question.
        let Some((mut f, a, b)) = open_pair(seed) else { continue };
        let other = if expect.contains(&a) { b } else { a };
        if gap(&at, &resident_stands(&f.sim)[other.index()]) > 4 || expect.contains(&other) {
            continue;
        }
        f.say("Good day.", Volume::Say, Some(other));
        f.wait(14);
        f.say("Goodbye.", Volume::Say, Some(other));
        f.wait(14);
        let said = open_say(&mut f, "Where is the inn?");
        assert!(!said.is_empty() && said.iter().all(|s| s.utter.speaker == other), "seed {seed}: the last partner answers: {said:?}");
        partnered += 1;
    }
    assert!(tried > 0, "no seed gave residents with one facing the visitor");
    assert!(partnered > 0, "no seed gave a last partner who is not the nearest facing");
}

#[test]
fn s3_a_reply_is_pending_between_a_question_and_its_answer() {
    let mut f = at_the_counter(1);
    assert!(!f.life.chat().reply_pending(f.visitor));
    f.say("How much is a loaf of bread?", Volume::Say, None);
    assert!(f.life.chat().reply_pending(f.visitor), "the keeper has a reply due");
    assert!(!f.life.chat().reply_pending(f.host));
    let said: Vec<Spoken> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(f.visitor)).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(!f.life.chat().reply_pending(f.visitor), "and none after it");
}

#[test]
fn s4_how_are_you_is_answered_from_need_or_mood_and_thanks_and_apology_rightly() {
    let mut f = at_the_counter(1);
    let how = only(open_say(&mut f, "How are you?"));
    let k = content(&how);
    let named = matches!(k.pred, Concept::Want | Concept::Need) || k.quality.is_some();
    assert!(named && how.plan.utt.act == Act::Assert, "{how:?}");
    let thanks = only(tell_host(&mut f, "Thanks!"));
    assert_eq!(thanks.plan.utt.act, Act::Exclaim, "{thanks:?}");
    assert!(thanks.utter.text.to_lowercase().contains("welcome") || thanks.utter.text.contains("pleasure") || thanks.utter.text.contains("problem"), "{thanks:?}");
    let sorry = only(tell_host(&mut f, "Sorry about that."));
    assert_eq!(sorry.plan.utt.act, Act::Exclaim, "{sorry:?}");
}

#[test]
fn s5_a_statement_of_need_gets_a_reaction_with_a_next_step() {
    let mut f = at_the_counter(1);
    let work = only(tell_host(&mut f, "I need work."));
    // the next step is the reaction: the bare "I see." does not lead it
    assert!(!work.utter.text.starts_with("I see"), "{work:?}");
    assert!(work.utter.text.contains("needs help") || work.utter.text.contains("ask "), "{work:?}");
    let mut f = at_the_counter(1);
    let food = only(tell_host(&mut f, "I need bread."));
    assert!(food.utter.text.contains("inn") && food.utter.text.contains("coins"), "{food:?}");
    // A statement that was understood is never met with silence.
    let mut f = at_the_counter(1);
    let said = only(tell_host(&mut f, "I am a baker."));
    // The trade is a fact of the visitor's own, answered by its reaction ("We don't have bakers.", decision 307), not by "I see.".
    assert_ne!(said.plan.utt.act, Act::Accept, "a reaction, not the acceptance of a request: {said:?}");
}

#[test]
fn s6_a_name_given_is_kept_and_used_in_the_next_greeting() {
    let mut f = at_the_counter(1);
    let first = only(tell_host(&mut f, "My name is Ada."));
    assert_eq!(first.plan.utt.act, Act::Greet);
    assert_eq!(f.life.chat().given_name(f.host, f.visitor), Some("Ada"));
    f.wait(60);
    let (host, visitor) = (f.host, f.visitor);
    f.soc.minds.adjust(host, visitor, 0, 60, 0);
    let next = only(tell_host(&mut f, "Good morning."));
    assert_eq!(next.plan.utt.act, Act::Greet);
    assert!(next.utter.text.contains("Ada"), "{next:?}");
    // Per villager: nobody else was told.
    let other = PersonId((f.host.0 + 1) % f.sim.world().people.len() as u32);
    assert_eq!(f.life.chat().given_name(other, f.visitor), None);
}

#[test]
fn s7_an_unreadable_line_after_the_quota_gets_a_short_line_not_silence() {
    let mut f = at_the_counter(1);
    let mut lines = Vec::new();
    for _ in 0..4 {
        let said = only(tell_host(&mut f, "zork blat quux."));
        lines.push(said.utter.text);
        f.wait(40);
    }
    assert!(SHORT_LINES.contains(&lines[1].as_str()) && SHORT_LINES.contains(&lines[3].as_str()), "{lines:?}");
    assert!(lines.iter().all(|l| l.len() < 30), "{lines:?}");
    // The draw is keyed by the seed and the line: the same run gives the same lines.
    let mut again = at_the_counter(1);
    let mut second = Vec::new();
    for _ in 0..4 {
        second.push(only(tell_host(&mut again, "zork blat quux.")).utter.text);
        again.wait(40);
    }
    assert_eq!(lines, second);
}

#[test]
fn s8_a_greeting_and_two_questions_get_three_parts_in_one_reply() {
    let mut f = at_the_counter(1);
    let said = only(tell_host(&mut f, "Hello. How much is bread? Where is the inn?"));
    let marks = said.utter.text.matches(['.', '?', '!']).count();
    assert_eq!(marks, 3, "{said:?}");
    assert!(said.utter.text.contains("coins") && said.utter.text.contains("The inn is The "), "{said:?}");
}

#[test]
fn hostility_lowers_willingness_and_liking_raises_it() {
    let mut calm = at_the_counter(1);
    calm.life.set_affect(true, &mut calm.soc);
    let rest = willing_of(&calm);
    let mut hostile = at_the_counter(1);
    hostile.life.set_affect(true, &mut hostile.soc);
    feud(&mut hostile, 3);
    let mut liked = at_the_counter(1);
    liked.life.set_affect(true, &mut liked.soc);
    friendship(&mut liked, 3);
    let (low, high) = (willing_of(&hostile), willing_of(&liked));
    println!("willing: rest {rest} hostile {low} liked {high}");
    let view = hostile.soc.relation_view(hostile.host, hostile.visitor).unwrap();
    assert!(view.hostility > Unit::from_percent(40) && view.fear > Unit::ZERO && view.shared == 6, "{view:?}");
    assert!(low + 10 <= rest, "hostility lowers willingness: {low} against {rest}");
    assert!(high >= rest + 5, "liking raises it: {high} against {rest}");
    // With the affect model off nothing moves.
    let off = at_the_counter(1);
    assert_eq!(willing_of(&off), 60);
    // The weights alone, apart from the town's feelings.
    let r = overmind::affect::Relation::stranger();
    assert_eq!(reply::relation_shift(&r), 0);
    assert!(reply::relation_shift(&overmind::affect::Relation { hostility: Unit::ONE, ..r }) < -30);
    assert!(reply::relation_shift(&overmind::affect::Relation { fear: Unit::ONE, ..r }) < -20);
    assert!(reply::relation_shift(&overmind::affect::Relation { dependency: Unit::ONE, shared: 40, ..r }) > 20);
}

#[test]
fn a_hostile_person_refuses_a_request() {
    let ask = "Can you bring me some wheat?";
    let mut calm = at_the_counter(1);
    calm.life.set_affect(true, &mut calm.soc);
    let said = only(tell_host(&mut calm, ask));
    println!("calm: {said:?}");
    assert_ne!(said.plan.utt.act, Act::Refuse, "{said:?}");
    let mut f = at_the_counter(1);
    f.life.set_affect(true, &mut f.soc);
    feud(&mut f, 3);
    let said = only(tell_host(&mut f, ask));
    println!("hostile: {said:?}");
    assert_eq!(said.plan.utt.act, Act::Refuse, "{said:?}");
    assert_eq!(said.plan.register, Register::Curt, "{said:?}");
    assert!(f.life.chat().counters().refusals >= 1);
}

#[test]
fn a_resentful_person_answers_curtly() {
    let ask = "What is your name?";
    let mut calm = at_the_counter(1);
    calm.life.set_affect(true, &mut calm.soc);
    friendship(&mut calm, 2);
    let said = only(tell_host(&mut calm, ask));
    println!("friend: {said:?}");
    assert_ne!(said.plan.register, Register::Curt, "{said:?}");
    let mut f = at_the_counter(1);
    f.life.set_affect(true, &mut f.soc);
    let (host, visitor) = (f.host, f.visitor);
    let mut t = f.sim.tension(host);
    for _ in 0..4 {
        t = f.soc.feel_social(host, overmind::affect::Social::BrokenPromise, Some(visitor), Unit::from_percent(90), t);
    }
    f.sim.set_tension(host, t);
    cool_down(&mut f);
    let view = f.soc.relation_view(host, visitor).unwrap();
    assert!(view.resentment > Unit::from_percent(60), "{view:?}");
    let said = only(tell_host(&mut f, ask));
    println!("resentful: {said:?}");
    assert_eq!(said.plan.register, Register::Curt, "{said:?}");
    assert!(said.utter.text.len() <= 24 || said.utter.text.len() < only(tell_host(&mut at_the_counter(1), ask)).utter.text.len() + 10);
    // A high-arousal anger answers shortly too, with no grudge held.
    let mut h = at_the_counter(1);
    h.life.set_affect(true, &mut h.soc);
    let mut fe = overmind::affect::Feelings::rest(&h.soc.people[h.host.index()].temperament);
    fe.set(overmind::affect::Channel::Anger, Unit::from_percent(80));
    h.soc.set_feelings(h.host, fe);
    // The hour's recovery is not due yet: the anger is still there when the host answers.
    h.life.feel_next = h.sim.now().plus(GameTime::DAY);
    {
        let g = Ground { sim: &h.sim, soc: &h.soc, needs: None, living: None, projects: h.life.projects(), stands: resident_stands(&h.sim), quote: None, requests: &[] };
        assert_eq!(reply::stance(h.host, h.visitor, &g, 0), (false, true), "anger 80 is heated");
    }
    let said = only(tell_host(&mut h, ask));
    assert_eq!(said.plan.register, Register::Curt, "{said:?}");
}

#[test]
fn an_unwilling_listener_answers_a_statement_curtly() {
    // A resident who is not at their own workplace, so unwillingness is not overridden by the counter;
    // the first of them who hears and answers the statement. The seeds are tried in turn: which resident is
    // away from work depends on the world's generation.
    let mut tried = 0;
    for (seed, k) in (1..=8u64).flat_map(|seed| (0..16u32).map(move |k| (seed, k))) {
        let mut f = at_the_counter(seed);
        f.life.set_affect(true, &mut f.soc);
        let (visitor, me) = (f.visitor, PersonId(k));
        let stands = resident_stands(&f.sim);
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
        let away = me != f.host && stands[me.index()].place.is_some_and(|pl| pl != f.sim.world().people[me.index()].work) && !reply::asleep(&g, me);
        if !away {
            continue;
        }
        let at = stands[me.index()];
        f.life.set_visitors(vec![Stand { who: visitor, ..at }], 0);
        let mut fe = overmind::affect::Feelings::rest(&f.soc.people[me.index()].temperament);
        fe.set(overmind::affect::Channel::Sadness, Unit::ONE);
        fe.set(overmind::affect::Channel::Shame, Unit::ONE);
        f.soc.set_feelings(me, fe);
        f.life.feel_next = f.sim.now().plus(GameTime::DAY);
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: resident_stands(&f.sim), quote: None, requests: &[] };
        let w = reply::willing_toward(me, visitor, &g);
        assert!((10..25).contains(&w), "unwilling, but not so low as to ignore: {w}");
        let d = f.say("I am a baker.", Volume::Say, Some(me));
        if !d.iter().any(|d| d.listener == me && d.reach == Reach::Responding) {
            continue;
        }
        tried += 1;
        let said: Vec<Spoken> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect();
        let said = only(said);
        println!("{said:?}");
        assert_eq!(said.plan.utt.act, Act::Exclaim, "an acknowledgement, not the acceptance of a request: {said:?}");
        assert_eq!(said.plan.register, Register::Curt, "{said:?}");
        break;
    }
    assert_eq!(tried, 1, "somebody away from their work heard the statement");
}

#[test]
fn every_sentence_of_three_gets_its_part() {
    let mut f = at_the_counter(1);
    let said = only(tell_host(&mut f, "I need work. I need work. Hello."));
    println!("{said:?}");
    let marks = said.utter.text.matches(['.', '?', '!']).count();
    // The two sentences that say the same are answered once; the greeting after them is answered too.
    assert!(marks >= 2, "each sentence answered, none twice: {said:?}");
    let greeted = ["Hello", "Hey", "Hi", "Good day", "Good morning", "Welcome", "Greetings"].iter().any(|g| said.utter.text.contains(g));
    assert!(greeted, "the last sentence, Hello, is answered: {said:?}");
    assert_eq!(crate::reply::PLAN_CAP, crate::reply::PARTS);
}

#[test]
fn a_name_said_in_the_open_is_kept_by_every_hearer() {
    let mut f = at_the_counter(1);
    let d = f.say("My name is Ada.", Volume::Say, None);
    f.wait(14);
    let understood: Vec<PersonId> = d.iter().filter(|d| matches!(d.reach, Reach::Understood | Reach::Attentive | Reach::Responding)).map(|d| d.listener).collect();
    let keeps: Vec<PersonId> = (0..f.sim.world().people.len() as u32).map(PersonId).filter(|&p| f.life.chat().given_name(p, f.visitor) == Some("Ada")).collect();
    assert!(understood.len() >= 2 && understood.contains(&f.host), "the host and a bystander understood it: {understood:?}");
    assert_eq!(keeps, understood, "everyone who understood it keeps the name, and nobody else");
}

#[test]
fn a_closing_farewell_uses_the_name() {
    let mut f = at_the_counter(1);
    only(tell_host(&mut f, "My name is Ada."));
    f.wait(60);
    let (host, visitor) = (f.host, f.visitor);
    f.soc.minds.adjust(host, visitor, 0, 60, 0);
    let said = only(tell_host(&mut f, "Thank you. Goodbye."));
    println!("{said:?}");
    assert!(said.utter.text.contains("Ada"), "{said:?}");
    assert!(said.utter.text.trim_end().ends_with('.') || said.utter.text.trim_end().ends_with('!'), "{said:?}");
}

// --- 3S7d: a reply is worded from its answer ---

#[test]
fn a_failed_deed_apology_is_a_said() {
    let sorry = lingua::say::Say::bare(Act::Apologize).register(Register::Warm).plan();
    let was = answer::Said::of(sorry.clone(), Some(1));
    let said = apology(&sorry, Some(&was));
    assert!(matches!(said.op, lingua::mcl::Operation::Say { to: Some(1), .. }));
    let (w, via) = said.wording();
    assert_eq!((w, via), (sorry.clone(), answer::Via::Adapter));
    assert!(matches!(apology(&sorry, None).op, lingua::mcl::Operation::Say { to: None, .. }));
}

#[test]
fn repair_text_is_via_text() {
    let mut f = at_the_counter(1);
    let before = f.life.chat().via_counts();
    // The first "Pardon?" is a plan of Clarify, but the words are the port's (`Tongue::clarification`), not the plan's: a line
    // worded by the port counts as a text, as a short line does the second time.
    let first = only(tell_host(&mut f, "zork blat quux."));
    let mid = f.life.chat().via_counts();
    assert_eq!((mid.text, mid.adapter, mid.passed), (before.text + 1, before.adapter, before.passed), "{first:?}");
    let second = only(tell_host(&mut f, "zork blat quux."));
    assert!(SHORT_LINES.contains(&second.utter.text.as_str()));
    let after = f.life.chat().via_counts();
    assert_eq!((after.text, after.adapter, after.passed), (before.text + 2, mid.adapter, mid.passed));
}

#[test]
fn via_counts_equal_the_kinds_pin() {
    // The counts of the chat are those of the same plans read from the outbox as the pin of
    // kinds reads them: `Passed` where the adapter's plan differs, the rest `Adapter` or `Text`.
    let mut f = at_the_counter(1);
    let before = f.life.chat().via_counts();
    let mut spoken = Vec::new();
    for l in TRADE_SEVEN.iter().chain(["Hello", "How much is bread?", "zork blat quux."].iter()) {
        spoken.extend(tell_host(&mut f, l));
    }
    assert!(!spoken.is_empty());
    let passed = spoken.iter().filter(|s| answer::Said::of(s.plan.clone(), None).wording().1 == answer::Via::Passed).count() as u32;
    let after = f.life.chat().via_counts();
    let lines = (after.adapter - before.adapter) + (after.passed - before.passed) + (after.text - before.text);
    assert_eq!(after.passed - before.passed, passed);
    assert!(lines >= spoken.len() as u32);
}

#[test]
fn in_focus_price_followup_says_it_costs_and_keeps_open_quote() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic {
        native_vocab: true,
        focus: true,
        ..Default::default()
    });
    let purse_before = f
        .life
        .living()
        .unwrap()
        .ledger
        .coins(crate::ledger::Account::Person(f.visitor));

    let have_reply = only(tell_host(&mut f, "Do you have bread?"));
    assert!(
        have_reply.utter.text.contains("loaves") || have_reply.utter.text.contains("loaf"),
        "{have_reply:?}"
    );

    let price_reply = only(tell_host(&mut f, "How much is it?"));
    assert_eq!(price_reply.utter.text, "It costs 2 coins.", "{price_reply:?}");

    let buy_reply = only(tell_host(&mut f, "I will take it."));
    assert_eq!(buy_reply.plan.utt.act, Act::Accept, "{buy_reply:?}");
    let purse_after = f
        .life
        .living()
        .unwrap()
        .ledger
        .coins(crate::ledger::Account::Person(f.visitor));
    assert_eq!(purse_after, purse_before - 2, "open quote must settle sale of bread");
}

#[test]
fn dev_profile_without_organic_switches_keeps_engagement_100() {
    let mut f = at_the_counter(1);
    assert_eq!(f.life.organic(), crate::features::Organic::default());
    for line in ["Hello.", "Do you have bread?", "How much is it?", "Where is the well?"] {
        let _ = tell_host(&mut f, line);
        let ci = f.life.chat().conv_of(f.host, f.visitor).expect("open conv");
        for m in &f.life.chat().convs[ci].members {
            assert_eq!(m.engagement, 100, "dev profile must keep engagement 100 on {line:?}");
        }
    }
}
