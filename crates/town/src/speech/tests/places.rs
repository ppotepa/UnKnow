use crate::test_tongue::tongue;
use super::*;

#[test]
fn a_change_of_destination_keeps_the_new_bearing_and_loses_it_on_topic_change() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Show me the way to the inn.");
    let way = asked(&mut f, "And the well?");
    assert!(way.contains("well"), "{way}");
    let follow = asked(&mut f, "Which way from here?");
    assert_eq!(way, follow);
    let _ = asked(&mut f, "How old are you?");
    let lost = asked(&mut f, "Which way from here?");
    assert!(lost.contains("Which place"), "{lost}");
}

#[test]
fn a_recent_sale_can_be_recalled_by_name_but_another_seller_never_matches() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "How much is a loaf of bread?");
    let _ = asked(&mut f, "I'll take it.");
    assert_eq!(f.life.chat.counters.sales, 1);
    let name = f.sim.world().people[f.host.index()].name.clone();
    let answer = asked(&mut f, &format!("Did I buy any from {name}?"));
    assert!(answer.starts_with("Yes,") && answer.contains("loaf"), "{answer}");
    for seller in ["Unknown Name", "Other Seller"] {
        let answer = asked(&mut f, &format!("Did I buy any from {seller}?"));
        assert!(!answer.starts_with("Yes,") && !answer.contains("loaf"), "{answer}");
    }
    assert_eq!(f.life.chat.counters.sales, 1);
}

#[test]
fn a_recent_direction_can_be_repeated_and_followed_up() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let way = asked(&mut f, "Where is the well?");
    // the question gives the well: a plain speaker says the way alone
    assert!(way.contains("of here"), "{way}");
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let e = f.life.chat.convs[i].exchange.as_ref().unwrap();
    let answer = e.answer.as_ref().expect("a typed answer about a place");
    assert!(answer.validate().is_ok() && answer.spell().contains("place:"), "{}", answer.spell());
    assert_eq!(asked(&mut f, "Say that again."), tongue().reported_answer(&way));
    let next = asked(&mut f, "How far is it?");
    assert!(!next.contains("Which place") && !next.is_empty(), "{next}");
}

#[test]
fn a_repeated_stock_and_price_reports_both_facts_without_making_an_offer() {
    struct ReportLanguage;

    impl lingua::plan::LanguagePort for ReportLanguage {
        fn read(&self, text: &str, _: &lingua::mcl::Context) -> lingua::plan::Readings {
            if text != "Your earlier answer, please?" { return lingua::plan::Readings::default(); }
            let meaning = lingua::mcl::Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Say agent:n1 topic:n2 t:past | n1 En addressee | n2 En asked")
                .expect("alternate question about a previous answer");
            lingua::plan::Readings {
                candidates: vec![lingua::plan::Candidate { source: 0..text.len(), meaning, confidence: 90 }], gaps: Vec::new(),
            }
        }

        fn word(
            &self, message: &lingua::mcl::Message, _: &lingua::mcl::Context, _: lingua::mcl::Manner,
        ) -> Option<lingua::plan::Wording> {
            (message.act == lingua::mcl::Act::Report).then(|| lingua::plan::Wording {
                text: "I already told you the stock and the price.".into(), lost: Vec::new(),
            })
        }
    }

    for (line, alternate) in [("What did you say?", false), ("Say that again.", false), ("And what did you say?", true), ("Your earlier answer, please?", true)] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let first = asked(&mut f, "Do you have bread?");
        assert!(first.contains("loaves") && first.contains("coins"), "{first}");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let e = f.life.chat.convs[i].exchange.as_ref().expect("a compound answer");
        let answer = e.answer.as_ref().expect("both assertions");
        let expected = tongue().said(&tongue().report_plan(answer).unwrap()).0;
        let meaning = answer.spell();
        assert!(meaning.contains("Op And") && meaning.contains("Ev Have") && meaning.contains("Ev Cost"), "{meaning}");
        if line.starts_with("And") {
            assert!(asked(&mut f, "What did I ask you?").contains("bread"));
        }
        f.life.chat.convs[i].open.clear();
        f.life.chat.convs[i].quote = None;
        f.life.set_lab(true);
        if alternate {
            f.life.chat.language = crate::test_tongue::over(ReportLanguage);
        }
        let quoted = only(tell_host(&mut f, line));
        let words = if alternate { "I already told you the stock and the price.".into() }
            else { tongue().reported_answer(&first) };
        assert_eq!(quoted.utter.text, words, "{line}");
        assert_eq!(quoted.delivered_parts, [(0, expected)], "{line}");
        assert!(f.life.take_deed_trace().is_empty());
        let c = &f.life.chat.convs[i];
        let (report, _) = tongue().said(&c.last_said.as_ref().unwrap().1);
        let text = report.spell();
        assert!(report.validate().is_ok() && text.contains("Op Says") && text.contains("Op And")
            && text.contains("Ev Have") && text.contains("Ev Cost"), "{text}");
        assert!(c.open.is_empty() && c.quote.is_none());
        let _ = asked(&mut f, "I'll take it.");
        assert_eq!(f.life.chat.counters.sales, 0);
    }
}

#[test]
fn a_report_of_the_last_price_cannot_reopen_it() {
    for line in ["Say that again.", "What did you say?"] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let price = asked(&mut f, "How much is the bread?");
        assert!(price.contains("coins"));
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        f.life.chat.convs[i].open.clear();
        f.life.chat.convs[i].quote = None;
        let words = asked(&mut f, line);
        assert_eq!(words, tongue().reported_answer(&price), "{line}");
        let plan = &f.life.chat.convs[i].last_said.as_ref().unwrap().1;
        let msg = tongue().said(plan).0;
        assert!(msg.validate().is_ok() && msg.spell().contains("Op Says"), "{}", msg.spell());
        assert!(f.life.chat.convs[i].open.is_empty() && f.life.chat.convs[i].quote.is_none());
        assert_eq!(f.life.chat.counters.sales, 0);
    }
}

#[test]
fn a_measured_bid_and_a_future_delivery_leave_no_record_of_payment() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "Do you buy wheat?").contains("wheat"));
    let price = asked(&mut f, "How much would you pay for it?");
    let lot = asked(&mut f, "Would you buy two measures for three coins?");
    assert!(lot.contains("wheat") && price != lot, "{price} | {lot}");
    let later = asked(&mut f, "I can bring them tomorrow.");
    assert!(later.contains("wheat") || later.contains("goods"), "{later}");
    let memory = asked(&mut f, "Did you buy any from me today?");
    assert!(memory.contains("No,"), "{memory}");
    assert_eq!(f.life.chat.counters.sales, 0);
    assert_eq!(f.life.chat.counters.promises, 0);
}

#[test]
fn a_worded_answer_is_remembered_across_different_requests() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { episodes: true, ..conversation_on() });
    let first = asked(&mut f, "How can I earn money?");
    let second = asked(&mut f, "Any work?");
    let third = asked(&mut f, "I need a job.");
    assert!(first.contains("job"), "{first}");
    // the wording of a lead-in is picked by the seed and the talks held: any of its wordings is the lead-in
    assert!(["As I said", "As I told you", "I told you already"].iter().any(|w| second.contains(w)), "{first} | {second} | {third}");
    assert!(["Like I said", "As you heard"].iter().any(|w| third.contains(w)), "{first} | {second} | {third}");
    let new = asked(&mut f, "Are you hiring?");
    assert!(new.contains("for you") && !new.contains("I said"), "{new}");
}

#[test]
fn a_conditional_delivery_keeps_both_events_and_spends_nothing() {
    for line in ["If I bought it, would you deliver it?", "If I bought flour, would you deliver it?"] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let answer = asked(&mut f, line);
        let report = f.life.chat.take_lab().into_iter().find(|r| r.listener == f.host).unwrap();
        let message = tongue().heard(&report.analysis.readings[0]).0.spell();
        assert!(message.contains("AskIf") && message.contains("If.unlikely")
            && message.contains("Ev Buy") && message.contains("Ev Bring"), "{message}");
        assert!(f.life.take_deed_trace().is_empty(), "{answer}");
    }
}

#[test]
fn asking_whether_a_sum_would_do_never_pays_it() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "Can I give you two coins?").contains("Which one"));
    let _ = asked(&mut f, "How much for two loaves?");
    let low = asked(&mut f, "May I pay one coin?");
    assert!(low.contains("No") && low.contains("2 coins"), "{low}");
    let yes = asked(&mut f, "Can I give you two coins?");
    assert!(yes.contains("Yes") && yes.contains("2 coins"), "{yes}");
    assert_eq!(f.life.chat.counters.sales, 0);
    let _ = asked(&mut f, "I'll take them.");
    assert_eq!(f.life.chat.counters.sales, 1);
    assert!(asked(&mut f, "How much did I pay?").contains("2 coins"));
}

#[test]
fn a_lot_check_keeps_but_cannot_issue_or_change_the_quote() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let quotes = f.life.chat.convs[i].open.clone();
    assert_eq!(quotes.len(), 1);
    for (line, start) in [("Is that for one loaf?", "No"), ("Is that for two loaves?", "Yes")] {
        let reply = asked(&mut f, line);
        assert!(reply.contains(start), "{reply}");
        assert_eq!(f.life.chat.convs[i].open, quotes);
        assert_eq!(f.life.chat.counters.sales, 0);
    }
    let _ = asked(&mut f, "I'll take them.");
    assert_eq!(f.life.chat.counters.sales, 1);
    assert!(f.life.chat.convs[i].open.is_empty());
    let _ = asked(&mut f, "Is that for two loaves?");
    let _ = asked(&mut f, "I'll take them.");
    assert_eq!(f.life.chat.counters.sales, 1);
}

#[test]
fn ownership_and_hours_retain_the_requested_asset() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let mill = asked(&mut f, "Are you the owner of the mill?");
    assert!(mill.contains("owns the mill"), "{mill}");
    let inn = asked(&mut f, "Who is the owner of this inn?");
    assert!(inn.contains("own The Ember Plow"), "{inn}");
    let own = asked(&mut f, "What time does it open?");
    assert!(own.contains("opens at 10:00"), "{own}");
    let other = asked(&mut f, "What about the forge?");
    assert!(other.contains("Forge") && other.contains("open"), "{other}");
    let other = asked(&mut f, "Is it open at night?");
    assert!(other.contains("Forge") && other.contains("shut"), "{other}");
}

#[test]
fn opening_hours_keep_a_specific_address_and_do_not_confuse_it_with_the_shift() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let _ = asked(&mut f, "Where do you work?");
    let answer = asked(&mut f, "What time does it open?");
    assert!(answer.contains("opens at 10:00"), "{answer}");
    let _ = asked(&mut f, "Where is the inn?");
    let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let interpret::Anchor::Place { id: Some(id), destination, query } = f.life.chat.convs[ci].anchor
        else { panic!("no specific place in the direction") };
    assert_eq!(id, f.inn.0);
    // A second inn of the same kind is not the one the speaker works at.
    f.life.chat.convs[ci].anchor = interpret::Anchor::Place { destination, query, id: Some(id + 1) };
    let elsewhere = asked(&mut f, "Is it open?");
    assert!(elsewhere.contains("don't know") && elsewhere.contains("inn"), "{elsewhere}");
}

#[test]
fn opening_hours_need_the_place_being_discussed() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "Is it open?").contains("Which place"));
    let _ = asked(&mut f, "Where is the shop?");
    let other = asked(&mut f, "Is it open?");
    let shop = &f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).unwrap().name;
    assert!(other.contains(shop) && (other.contains("open") || other.contains("closed")), "{other}");
    let _ = asked(&mut f, "Where is the inn?");
    let here = asked(&mut f, "Is it open at night?");
    assert!(here.contains("night") && here.contains("23:00"), "{here}");
}

#[test]
fn a_named_meeting_requires_a_talk_with_that_person_on_the_requested_day() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let (day, place) = next_day(&mut f);
    let person = f.sim.world().people.iter().find(|p| p.trade == "keeper").unwrap();
    let (id, name) = (person.id, person.name.clone());
    let profile = host_profile(&f);
    let yesterday = when(day - 1, 600);
    let memory = f.life.chat.memory_mut();
    memory.note(f.host, crate::memory::talk(f.host, f.visitor, Some(crate::memory::Topic::Person(id)), yesterday, &profile).unwrap());
    memory.note(f.host, crate::memory::sight(f.host, id, place, 1, true, yesterday, &profile).unwrap());
    let question = format!("Did you meet {name} yesterday?");
    let unknown = asked(&mut f, &question);
    assert!(unknown.contains("don't remember"), "{unknown}");
    f.life.chat.memory_mut().note(f.host, crate::memory::talk(f.host, id, None, yesterday, &profile).unwrap());
    let met = asked(&mut f, &question);
    assert!(met.contains("yesterday"), "{met}");
    let other_day = asked(&mut f, &format!("Did you meet {name} today?"));
    assert!(other_day.contains("don't remember"), "{other_day}");
    let who = asked(&mut f, "Did you meet Wina Brantham yesterday?");
    assert!(who.contains("don't remember"), "{who}");
}

#[test]
fn a_named_site_supplies_its_own_schedule_and_cannot_default_to_the_speakers_work() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let site = f.sim.world().places.iter().find(|p| p.kind == PlaceKind::Store).unwrap();
    let shop = site.name.clone();
    let (open, _) = crate::public_hours(f.sim.world(), &f.soc, site.id).unwrap();
    let when = asked(&mut f, &format!("What time does {shop} open?"));
    assert!(when.contains(&format!("{shop} opens at {open}:00")), "{when}");
    let now = asked(&mut f, "Is it open?");
    assert!(now.contains(&shop), "{now}");
    let not_here = asked(&mut f, "What time does Briar Ford Inn open?");
    assert!(not_here.contains("don't know") && !not_here.contains(&shop), "{not_here}");
    let inn = f.sim.world().place(f.inn).name.clone();
    let today = asked(&mut f, &format!("Is {inn} open now?"));
    assert!(today.contains(&inn), "{today}");
}

#[test]
fn a_decline_of_bread_preserves_a_grain_quote_but_cannot_buy_it() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "How much is the grain?").contains("coins"));
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let grain = f.life.chat.convs[i].open.clone();
    assert_eq!(grain.len(), 1);
    let _ = asked(&mut f, "How much is the bread?");
    assert_eq!(f.life.chat.convs[i].open.len(), 2);
    let _ = asked(&mut f, "I won't buy bread today.");
    assert_eq!(f.life.chat.convs[i].open, grain);
    let _ = asked(&mut f, "I'll take it.");
    let _ = asked(&mut f, "I can pay three coins tomorrow.");
    assert_eq!(f.life.chat.counters.sales, 0);
}

#[test]
fn a_trade_invitation_does_not_take_an_outstanding_offer() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "Can I buy some bread?").contains("coins"));
    let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
    let quotes = f.life.chat.convs[i].open.clone();
    assert!(!quotes.is_empty());
    for line in ["Do you want to trade?", "Barter?", "Can we trade?"] {
        let reply = asked(&mut f, line);
        assert!(!reply.is_empty() && !reply.contains("mean") && !reply.contains("Here you are"), "{line} / {reply}");
        assert_eq!(f.life.chat.convs[i].open, quotes);
    }
}

#[test]
fn a_slip_of_the_hand_gets_the_answer_to_the_question_typed_right() {
    // "Wher" is read as "Where" (decision 374): the resident answers where the inn is, and asks nothing about the word.
    // The town's chart reads the typed line itself and may word the place differently ("right here"), so the words are not compared.
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let slip = asked(&mut f, "Wher is the inn?");
    assert!(slip.contains("Ember Plow") && !slip.contains("mean") && !slip.contains("certain") && !slip.contains("Wher"), "{slip}");
    let mut g = at_the_counter(1);
    g.life.set_organic(conversation_on());
    let right = asked(&mut g, "Where is the inn?");
    assert!(right.contains("here") || right.contains("inn"), "{right}");
}
