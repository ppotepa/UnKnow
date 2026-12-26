use crate::test_tongue::tongue;
use super::*;

#[test]
fn the_last_pair_and_its_whole_answer_can_be_quoted() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
    let years = f.sim.world().people[f.host.index()].age.to_string();
    let original = "Hi, how old are you and where do you work?";
    let answer = asked(&mut f, original);
    assert!(answer.contains(&years) && answer.contains("work"), "{answer}");
    let question = asked(&mut f, "What did I ask you?");
    assert!(question.contains(original), "{question}");
    assert_eq!(asked(&mut f, "And what did you say?"), tongue().reported_answer(&answer));
}

#[test]
fn explicit_goods_questions_share_stock_and_price_policy_when_embedded() {
    use lingua::mcl::{Context, Manner, Message};
    use lingua::plan::{LanguagePort, Readings, Wording};

    struct Alternate { words: bool }
    impl LanguagePort for Alternate {
        fn read(&self, line: &str, _: &Context) -> Readings {
            let meaning = match line {
                "Bread count, please?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 amount:n3 | n1 En addressee | n2 En D Bread given | n3 En asked",
                "Your loaf rate?" => "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Cost theme:n1 amount:n2 | n1 En D Bread given | n2 En asked",
                _ => return Readings::default(),
            };
            let meaning = Message::parse(meaning).expect("alternate goods question");
            Readings { candidates: vec![lingua::plan::Candidate { source: 0..line.len(), meaning, confidence: 90 }], gaps: Vec::new() }
        }

        fn word(&self, message: &Message, context: &Context, manner: Manner) -> Option<Wording> {
            if !self.words { return None; }
            let settings = LanguageContext::everything();
            let port = crate::test_tongue::tongue().with(lingua::bridge::PortSettings { cx: &settings, var: lingua::voice::Variation::default(), told_days: 0 });
            let mut wording = port.word(message, context, manner)?;
            wording.text = format!("At this counter: {}", wording.text);
            Some(wording)
        }
    }

    let run = |line: &str, alternate: Option<bool>| {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        if let Some(words) = alternate {
            f.life.chat.language = crate::test_tongue::over(Alternate { words });
        }
        let spoken = only(tell_host(&mut f, line));
        assert!(!spoken.delivered_parts.is_empty(), "{}", spoken.utter.text);
        assert!(f.life.take_deed_trace().is_empty());
        assert_eq!(f.life.chat.counters.sales, 0);
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        assert_eq!(spoken.utter.text.starts_with("At this counter: "), alternate == Some(true));
        let offers = f.life.chat.convs[i].open.clone();
        if let [offer] = offers.as_slice() {
            let visitor = f.visitor;
            let before = (coins_of(&mut f, visitor), f.stock_of(visitor, Kind::Loaf));
            let _ = asked(&mut f, "I'll take it.");
            assert_eq!(f.life.chat.counters.sales, 1);
            assert_eq!((coins_of(&mut f, visitor), f.stock_of(visitor, Kind::Loaf)),
                (before.0 - offer.coins, before.1 + u32::from(offer.qty)));
        }
        (spoken.delivered_parts, offers)
    };
    for (direct, embedded, alternate) in [
        ("How many loaves do you have?", "Do you know how many loaves you have?", "Bread count, please?"),
        ("What do you charge for a loaf?", "Do you know how much a loaf costs?", "Your loaf rate?"),
    ] {
        let expected = run(direct, None);
        assert_eq!(expected, run(embedded, None), "{direct}");
        assert_eq!(expected, run(alternate, Some(true)), "{alternate}");
        assert_eq!(expected, run(alternate, Some(false)), "{alternate} fallback");
    }
}

#[test]
fn two_projected_questions_cannot_make_a_loan() {
    for (line, loans) in [
        ("Can I borrow your axe?", 1),
        ("Can I borrow your axe and what time is it?", 0),
        ("What time is it and can I borrow your axe?", 0),
        ("Do you know if I can borrow your axe?", 0),
        ("I wonder if I can borrow your axe.", 0),
    ] {
        let mut f = at_the_counter(7);
        f.visitor_beside();
        f.life.set_organic(conversation_on());
        let (who, visitor) = (f.host, f.visitor);
        let l = f.things();
        let id = l.ledger.import(&mut l.things, Kind::Axe, 1, At::Held(who), Owner::Person(who)).unwrap();
        f.soc.minds.adjust(who, visitor, 60, 40, 40);
        let answer = asked(&mut f, line);
        assert!(!answer.is_empty(), "{line}");
        assert_eq!(f.life.chat.counters.loans, loans, "{line}: {answer}");
        let holder = if loans == 1 { visitor } else { who };
        assert_eq!(f.things().things.get(id).unwrap().at, At::Held(holder), "{line}: {answer}");
    }
}

#[test]
fn a_past_loan_question_never_asks_the_visitor_to_borrow() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let loans = f.life.chat.counters.loans;
    let answer = asked(&mut f, "Did you lend me a hammer today?");
    assert!(answer.contains("No,") && !answer.contains('?'), "{answer}");
    assert_eq!(f.life.chat.counters.loans, loans);
    let profile = crate::memory::Profile::plain();
    let when = Chat::memory_when(f.sim.now());
    let record = crate::memory::loan(f.host, f.visitor, true, "Hammer", when, &profile).unwrap();
    f.life.chat.memory.note(f.host, record);
    let yes = asked(&mut f, "Did you lend me the hammer today?");
    assert!(yes.contains("ago") || yes.contains("Yes"), "{yes}");
    let sale = asked(&mut f, "Did I buy the hammer today?");
    assert!(sale.contains("No,"), "{sale}");
    assert_eq!(f.life.chat.counters.loans, loans);
}

#[test]
fn a_repair_confirmation_cannot_settle_an_earlier_price() {
    for answer in ["Yes.", "No.", "Profession?"] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much is bread?").contains("coins"));
        let sales = f.life.chat.counters.sales;
        let check = asked(&mut f, "What is your proffesion?");
        assert!(check.contains("mean my profession?"), "{check}");
        let reply = asked(&mut f, answer);
        assert!(if answer == "No." { reply.contains("Go on") } else { reply.contains("host") }, "{answer} => {reply}");
        assert_eq!(f.life.chat.counters.sales, sales);
    }
}

#[test]
fn a_price_is_not_authority_to_sell_after_the_subject_changes() {
    for line in ["I'll take it.", "Yes.", "I'll give you three coins.", "Would you take two coins?", "OK, deal."] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much is bread?").contains("coins"));
        let sales = f.life.chat.counters.sales;
        let place = asked(&mut f, "Where is the inn?");
        let reply = asked(&mut f, line);
        assert_eq!(f.life.chat.counters.sales, sales, "{place} / {line} => {reply}");
        assert!(!reply.contains("Here you are"), "{reply}");
    }
}

#[test]
fn a_negative_stock_answer_displaces_the_previous_price() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "How much is bread?").contains("coins"));
    let sales = f.life.chat.counters.sales;
    assert!(asked(&mut f, "Do you sell flour?").contains("flour"));
    let no = asked(&mut f, "How much is it?");
    assert!(no.contains("flour") && !no.contains("coin"), "{no}");
    let _ = asked(&mut f, "I'll take it.");
    assert_eq!(f.life.chat.counters.sales, sales);
    let _ = asked(&mut f, "I'll take the bread.");
    assert_eq!(f.life.chat.counters.sales, sales + 1);
}

#[test]
fn a_private_closed_chest_is_not_a_sale_lot_but_the_inns_own_chest_is() {
    let mut f = at_the_counter(1);
    let (me, inn) = (f.host, f.inn);
    let stand = f.host_stand();
    let spot = floor_under(&stand);
    let l = f.things();
    let chest = l.things.spawn(Kind::Chest, spot, 1, Owner::Person(me)).unwrap();
    let loaves = l.things.spawn(Kind::Loaf, At::In(chest), 4, Owner::Person(me)).unwrap();
    let stocked = |f: &Fix| {
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_ref(), projects: &f.life.projects,
            stands: vec![stand], quote: None, requests: &[] };
        reply::in_stock(&g, me, loaves, 2)
    };
    assert!(stocked(&f));
    f.things().things.set_open(chest, false).unwrap();
    assert!(!stocked(&f));
    f.things().things.set_owner(chest, Owner::Place(inn)).unwrap();
    f.things().things.set_owner(loaves, Owner::Place(inn)).unwrap();
    assert!(stocked(&f));
}

#[test]
fn a_quote_cannot_follow_a_lot_to_another_owner_or_spend_a_different_lot() {
    use crate::ledger::Account;
    for line in ["I'll take the bread.", "I'll take both.", "Is that for one loaf?", "Would you take three coins?"] {
        for shrink in [false, true] {
            let mut f = at_the_counter(1);
            f.life.set_organic(crate::features::Organic { episodes: true, ..conversation_on() });
            let (me, buyer) = (f.host, f.visitor);
            assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
            let ci = f.life.chat.conv_of(me, buyer).unwrap();
            let q = f.life.chat.convs[ci].quote.unwrap();
            let sales = f.life.chat.counters.sales;
            let other = PersonId((me.0 + 1) % 16);
            let l = f.things();
            let coins = l.ledger.coins(Account::Person(buyer));
            let replacement = l.ledger.import(&mut l.things, Kind::Loaf, 5, At::Held(me), Owner::Person(me)).unwrap();
            if shrink {
                let n = l.things.get(q.thing).unwrap().qty;
                l.things.consume(q.thing, n - 1).unwrap();
            } else {
                l.things.set_owner(q.thing, Owner::Person(other)).unwrap();
                l.things.move_to(q.thing, At::Held(other)).unwrap();
            }
            let before = *l.things.get(q.thing).unwrap();
            let answer = asked(&mut f, line);
            assert_eq!(f.life.chat.counters.sales, sales, "{line} => {answer}");
            assert!(!answer.contains("Here you are") && !answer.contains("coins"), "{line} => {answer}");
            let l = f.things();
            assert_eq!(l.ledger.coins(Account::Person(buyer)), coins);
            assert_eq!(*l.things.get(q.thing).unwrap(), before);
            assert_eq!(l.things.get(replacement).unwrap().qty, 5);
        }
    }
}

#[test]
fn plural_commitments_are_about_one_delivered_offer_and_transfer_only_once() {
    for line in ["I'll take both.", "I'll take them."] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
        let sales = f.life.chat.counters.sales;
        let bought = asked(&mut f, line);
        assert_eq!(f.life.chat.counters.sales, sales + 1, "{line} => {bought}");
        let recall = asked(&mut f, "Did I buy anything from you?");
        assert!(recall.contains("ago") || recall.contains("loaves"), "{recall}");
        let _ = asked(&mut f, line);
        assert_eq!(f.life.chat.counters.sales, sales + 1);
    }
}

#[test]
fn wrong_quantities_ambiguous_offers_and_withdrawals_never_settle_a_purchase() {
    for (price, extra) in [
        ("How much for one loaf?", ""),
        ("How much for three loaves?", ""),
        ("How much for two loaves?", "No, thanks."),
        ("How much for two loaves?", "What is your name?"),
    ] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let sales = f.life.chat.counters.sales;
        let _ = asked(&mut f, price);
        if !extra.is_empty() { let _ = asked(&mut f, extra); }
        if extra == "No, thanks." {
            let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
            assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
        }
        let said = asked(&mut f, "I'll take both.");
        assert!(said.contains("Which one"), "{price} {extra} => {said}");
        assert_eq!(f.life.chat.counters.sales, sales);
    }
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "How much for two loaves?");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let q = f.life.chat.convs[i].quote.unwrap();
    f.life.chat.convs[i].open.push(Quote { thing: ThingId(q.thing.0 + 1), ..q });
    let sales = f.life.chat.counters.sales;
    assert!(asked(&mut f, "I'll take them.").contains("Which one"));
    assert_eq!(f.life.chat.counters.sales, sales);
}

#[test]
fn a_recall_check_is_not_the_event_it_asks_about() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    for line in ["Did i ask about bread?", "Did I ask you about bread?", "Did I ask about bread today?"] {
        assert_eq!(asked(&mut f, line), "No, I don't think so.", "{line}");
    }
    assert!(f.life.chat.memory.of(f.host).iter().all(|m| m.kind != crate::memory::Kind::Move));
    let stock = asked(&mut f, "Do you have wood?");
    let yes = asked(&mut f, "Did I ask about wood?");
    assert!(yes.contains("moment ago"), "{stock} / {yes}");
    let own = asked(&mut f, "And what did you say?");
    assert!(own.starts_with("I said,") && (own.contains("wood") || own.contains("timber")), "{stock} / {own}");
    assert_eq!(asked(&mut f, "Did I ask about wood yesterday?"), "No, I don't think so.");
    assert_eq!(asked(&mut f, "Did I ask about bread?"), "No, I don't think so.");
}

#[test]
fn a_topic_fragment_inherits_a_recent_memory_question_including_its_day() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Do you have wood?");
    let _ = asked(&mut f, "Did I ask about bread yesterday?");
    let answer = heard_as(&mut f, "And wood?", "Did I ask you about wood yesterday?");
    assert_eq!(answer, "No, I don't think so.");
    let today = asked(&mut f, "Did I ask about wood today?");
    assert!(today.contains("moment ago"), "{today}");
    let other = heard_as(&mut f, "What about bread?", "Did I ask you about bread today?");
    assert_eq!(other, "No, I don't think so.");
    let _ = asked(&mut f, "Do you have bread?");
    let stock = heard_as(&mut f, "And wood?", "Do you have wood?");
    assert!(!stock.contains("moment ago"), "{stock}");
}

#[test]
fn a_superseded_turn_cannot_change_the_delivered_question() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Did I ask about bread yesterday?");
    f.say("And iron?", Volume::Say, Some(f.host));
    assert!(f.life.chat.pending.iter().any(|p| p.me == f.host));
    let answer = heard_as(&mut f, "And wood?", "Did I ask you about wood yesterday?");
    assert_eq!(answer, "No, I don't think so.");
    assert!(f.life.chat.memory.of(f.host).iter().all(|m| m.kind != crate::memory::Kind::Move));
}

#[test]
fn a_different_recipient_or_an_unresolved_time_cannot_supply_a_local_question() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    for line in ["Did I ask the smith about bread?", "Did I ask Wina about bread and wood?",
        "Did I ask Wina about bread at 9?", "Did I ask about bread before yesterday?",
        "Did I ask you about bread before yesterday?", "Did I ask you about bread earlier?"] {
        assert_eq!(asked(&mut f, line), "I don't remember that.", "{line}");
    }
    // Questions about what was asked leave no record of their own, so none is read out.
    assert_eq!(asked(&mut f, "What did I last ask you?"), "You have not asked me anything yet.");
    assert_eq!(asked(&mut f, "Did I ask you about bread?"), "No, I don't think so.");
    f.life.set_organic(grammar_on());
    assert_eq!(asked(&mut f, "Did I ask about wood?"), "I don't remember that.");
}

#[test]
fn a_challenge_tracks_the_previous_claim_without_assuming_deceit() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "Did you lie to me?").starts_with("Which part"));
    let _ = asked(&mut f, "Do you have wood?");
    assert!(asked(&mut f, "Did you lie to me?").starts_with("No."));
    assert_eq!(asked(&mut f, "Why do you lie?"), "I wasn't trying to mislead you.");
    assert!(asked(&mut f, "Every single one.").starts_with("All of it?"));
    assert!(asked(&mut f, "I mean that...").starts_with("Go on."));
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    f.life.chat.convs[i].claim.as_mut().unwrap().lied = true;
    assert_eq!(asked(&mut f, "Were you lying?"), "I'd rather not discuss that.");
    let _ = asked(&mut f, "Every single one.");
    let _ = asked(&mut f, "I mean that...");
    assert_eq!(asked(&mut f, "Why do you lie?"), "I'd rather not discuss that.");
}

#[test]
fn a_daily_question_delivers_two_grounded_destinations() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let world = f.sim.world();
    let places: Vec<_> = world.places.iter()
        .filter(|p| matches!(p.kind, world::PlaceKind::Square | world::PlaceKind::Well))
        .map(|p| (p.id, p.name.clone()))
        .collect();
    assert_eq!(places.len(), 2);
    let profile = crate::memory::Profile::plain();
    for (place, _) in &places {
        f.life.chat.memory.note_arrival(f.host, *place, f.sim.now(), &profile);
    }
    let said = asked(&mut f, "What did you do today?");
    for (_, place) in &places {
        assert!(said.contains(place), "{place}: {said}");
    }
    assert_eq!(said.matches("I went ").count(), 2, "{said}");
}

#[test]
fn where_binds_an_addressed_work_destination_and_spends_it() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Hi.");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let world = f.sim.world();
    let host = &world.people[f.host.index()];
    let work = host.work;
    let work_time = host.routine.iter().find(|slot| slot.activity == world::Activity::Work && slot.place == work)
        .expect("an ordinary work period");
    let plan = crate::answers::own::going_to_work(Register::Plain);
    let (meaning, _) = tongue().said(&plan);
    let topic = interpret::LocationTopic::delivered(&meaning, host, GameTime(u64::from(work_time.minute) * 60));
    assert_eq!(topic, Some(interpret::LocationTopic::OwnWork(work)), "{}", meaning.spell());
    let expected = world.place(work).name.clone();
    f.life.chat.convs[i].note_location(f.host, f.visitor, topic);
    assert!(asked(&mut f, "Where?").contains(&expected), "{expected}");
    assert!(f.life.chat.convs[i].location_topic(f.host, f.visitor).is_none());
}

#[test]
fn a_bystanders_location_topic_cannot_answer_for_the_addressee() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Hi.");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let host = &f.sim.world().people[f.host.index()];
    let workplace = f.sim.world().place(host.work).name.clone();
    let bystander = f.sim.world().people.iter().find(|person| person.id != f.host).unwrap();
    f.life.chat.convs[i].note_location(bystander.id, f.visitor, Some(interpret::LocationTopic::OwnWork(bystander.work)));
    assert!(f.life.chat.convs[i].location_topic(f.host, f.visitor).is_none());
    assert!(!asked(&mut f, "Where?").contains(&workplace));
}

#[test]
fn a_referral_requires_the_trade_of_the_delivered_suggestion() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let suggestion = Say::new(Act::Request, Concept::Ask).agent(Np::Addressee).patient(Np::The(Concept::Smith)).command().plan();
    let anchor = interpret::Anchor::delivered(interpret::Anchor::None, reply::Dialogue::Ordinary, &suggestion, false, None);
    let _ = asked(&mut f, "Hi.");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    f.life.chat.convs[i].anchor = anchor;
    assert_eq!(asked(&mut f, "Why?"), "I thought the smith might know.");
    f.life.chat.convs[i].anchor = anchor;
    assert_eq!(asked(&mut f, "Why the smith?"), "I thought the smith might know.");
    f.life.chat.convs[i].anchor = anchor;
    assert_eq!(asked(&mut f, "Why clerk?"), "What do you mean about the clerk?");
    assert_eq!(asked(&mut f, "Why smith?"), "What do you mean about the smith?");
}

#[test]
fn a_negative_kin_answer_cannot_supply_a_group_to_a_residence_question() {
    let negative = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Child)).no().plan();
    let anchor = interpret::Anchor::delivered(interpret::Anchor::None,
        reply::Dialogue::Kin(lingua::asked::Kin::Children, Concept::Child),
        &negative, false, None);
    assert_eq!(anchor, interpret::Anchor::AbsentKin(Concept::Child));
}

#[test]
fn a_correction_can_interrupt_a_claim_once_without_refreshing_it_forever() {
    let claim = interpret::Claim { proposition: None, by: PersonId(1), to: PersonId(2), question: Some(41), lied: true, reminded: false, interrupted: false };
    let interrupt = reply::Dialogue::Referral { trade: Concept::Clerk, matched: false };
    let once = claim.clone().after(interrupt, None, false).unwrap();
    assert!(once.interrupted && once.lied);
    assert_eq!(once.clone().after(interrupt, None, false), None);
    assert!(!once.shared(PersonId(2), PersonId(1)));
    assert_eq!(claim.clone().after(reply::Dialogue::Ordinary, Some(99), false), None);
    assert_eq!(claim.clone().after(reply::Dialogue::Ordinary, None, false), None);
    let recalled = claim.after(reply::Dialogue::Ordinary, Some(41), false).unwrap();
    assert!(recalled.clone().after(interrupt, None, false).unwrap().lied);
    assert_eq!(recalled.after(reply::Dialogue::Ordinary, Some(41), false), None);
}

#[test]
fn a_parent_told_of_is_asked_about_and_a_house_pointed_at_is_asked_which() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let father = asked(&mut f, "My father was a hunter.");
    assert!(father.ends_with('?'), "{father}");
    let house = asked(&mut f, "Who lives in that house?");
    assert!(house.ends_with('?'), "{house}");
}

#[test]
fn a_reason_given_with_a_need_changes_no_answer() {
    let mut plain = at_the_counter(1);
    plain.life.set_organic(conversation_on());
    let mut reasoned = at_the_counter(1);
    reasoned.life.set_organic(conversation_on());
    assert_eq!(asked(&mut reasoned, "I need a rope because I am hungry."), asked(&mut plain, "I need a rope."));
}

#[test]
fn a_name_two_known_residents_bear_is_asked_about_and_one_known_is_meant() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let g = crate::speech::Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_ref(), projects: &f.life.projects, stands: Vec::new(), quote: None, requests: &[] };
    let known: Vec<_> = g.sim.world().people.iter().filter(|p| p.id != f.host && g.soc.minds.relation(f.host, p.id).familiarity > 0).collect();
    let single = known.iter().find(|p| {
        let first = p.name.split_whitespace().next().unwrap_or("");
        known.iter().filter(|o| o.name.split_whitespace().next() == Some(first)).count() == 1
    }).expect("a name the host knows one bearer of");
    let first = single.name.split_whitespace().next().unwrap_or("");
    assert!(crate::answers::which::ask(&g, f.host, first, lingua::marks::Register::Plain).is_none());
}

#[test]
fn a_price_refused_after_it_was_said_is_answered_with_a_price() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "How much is bread?");
    let answer = asked(&mut f, "I would buy it if it was cheaper.");
    assert!(!answer.starts_with("Which one"), "{answer}");
}

#[test]
fn a_better_weapon_a_swap_and_a_greeting_are_answered_from_what_they_are() {
    let mut f = at_the_counter(1);
    // the answers built from the question's own message are given with every switch of the game on (`basis` among them)
    f.life.set_organic(crate::features::Organic::all());
    let better = asked(&mut f, "Which is better, the spear or the knife?");
    assert!(better.to_lowercase().contains("spear"), "{better}");
    let deal = asked(&mut f, "If I bring you wood, will you give me bread?");
    assert!(deal.contains("coin"), "{deal}");
    asked(&mut f, "Hello.");
    let meant = asked(&mut f, "What do you mean by that?");
    assert!(!meant.starts_with("Hello"), "{meant}");
}
