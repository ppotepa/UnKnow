use super::*;

#[test]
fn a_witness_and_a_participant_remember_one_occurrence_but_a_teller_does_not_create_another() {
    use crate::memory::{Ev, Kind};
    use lingua::mcl::edit::{self, Val};
    let mut f = Fix::new();
    f.life.chat.organic.memory = true;
    let (actor, recipient, observer, hearer) = (PersonId(0), PersonId(1), PersonId(2), PersonId(3));
    let now = f.sim.now();
    let msg = world::social::deed_message("Attack", actor, &edit::person(recipient.0), &Val::Absent, f.inn, now.day() as u32);
    let mut deed = world::Deed::new(msg.clone(), Pos::new(0, 0));
    deed.event = Some(kernel::EventId(17));
    let onlooker = know::Onlooker { who: observer, steps: 0, senses: 100, busy: false };
    let witnessed = f.soc.minds.witness_held(&deed, &[onlooker], false, 1, now);
    assert_eq!(witnessed.event, deed.event);
    let claim = know::claim::Claim::of(&msg);
    f.soc.minds.tell_held(observer, hearer, &claim, now);
    f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());
    f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());

    let mut identity = None;
    for (person, evidence) in [(actor, Ev::Did), (recipient, Ev::Got), (observer, Ev::Saw)] {
        let records = f.life.chat.memory.of(person);
        let occurrences: Vec<_> = records.into_iter().filter(|r| r.kind == Kind::Deed).collect();
        assert_eq!(occurrences.len(), 1);
        let occurrence = occurrences[0];
        assert_eq!((occurrence.n, occurrence.ev), (1, evidence));
        assert_eq!(*identity.get_or_insert(occurrence.fp), occurrence.fp);
    }
    assert!(f.life.chat.memory.of(hearer).iter().all(|r| r.kind != Kind::Deed));
}

#[test]
fn news_after_a_witnessed_deed_requires_the_residents_evidence() {
    use crate::memory::{Ev, Kind};
    use lingua::mcl::edit::{self, Val};

    for (retain_claim, retain_memory) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let _ = only(tell_host(&mut f, "Hi."));
        let mut others = (0..f.sim.world().people.len() as u32).map(PersonId).filter(|id| *id != f.host);
        let actor = others.next().unwrap();
        let recipient = others.next().unwrap();
        let now = f.sim.now();
        let meaning = world::social::deed_message("Attack", actor, &edit::person(recipient.0), &Val::Absent, f.inn, now.day() as u32);
        let mut deed = world::Deed::new(meaning.clone(), f.host_stand().tile);
        deed.event = Some(kernel::EventId(17));
        let pre_event = (f.soc.minds.clone(), f.life.chat.memory.clone());
        let witness = know::Onlooker { who: f.host, steps: 0, senses: 100, busy: false };
        let witnessed = f.soc.minds.witness_held(&deed, &[witness], false, 1, now);
        assert_eq!(witnessed.event, deed.event);
        f.life.chat.remember_witnesses(&deed, &witnessed, now, f.sim.world());
        assert!(f.life.chat.memory.of(f.host).iter().any(|r| r.kind == Kind::Deed && r.ev == Ev::Saw && r.msg == meaning));

        if !retain_claim {
            f.soc.minds = pre_event.0;
        }
        if !retain_memory {
            f.life.chat.memory = pre_event.1;
        }
        assert_eq!(f.life.chat.memory.of(f.host).iter().any(|r| r.kind == Kind::Deed), retain_memory);
        let answer = only(tell_host(&mut f, "Any news?"));
        let words = &answer.utter.text;
        let actor_name = &f.sim.world().people[actor.index()].name;
        let recipient_name = &f.sim.world().people[recipient.index()].name;
        assert_eq!(words.contains(actor_name) && words.contains(recipient_name), retain_claim, "{words}");
        assert_eq!(answer.delivered_parts.iter().any(|(_, message)| {
            message.nodes.iter().any(|node| matches!(node, lingua::mcl::Node::Ev { concept, .. }
                if lingua::mcl::legend::name_of(*concept) == "Attack"))
        }), retain_claim, "{words}");
        assert!(f.life.take_deed_trace().is_empty());
        if retain_claim && retain_memory {
            let deeds = |f: &Fix| {
                let mut recorded = Vec::new();
                for who in [f.host, actor, recipient, f.visitor] {
                    recorded.extend(f.life.chat.memory.of(who).into_iter().filter(|r| r.kind == Kind::Deed)
                        .map(|r| (who, r.fp, r.n, r.ev)));
                }
                recorded
            };
            let before = deeds(&f);
            let report = only(tell_host(&mut f, "What did you say?"));
            assert!(report.delivered_parts.iter().any(|(_, message)| {
                message.act == lingua::mcl::Act::Report && message.spell().contains("Ev Attack")
            }), "{:?}", report.delivered_parts);
            assert_eq!(deeds(&f), before);
            assert!(f.life.take_deed_trace().is_empty());
        }
    }
}

#[test]
fn theft_report_keeps_its_source_across_two_hearers() {
    let mut f = at_the_counter(1);
    let (other, name) = met_pair(&mut f);
    let (visitor, host) = (f.visitor, f.host);
    let mark = f.life.living().unwrap().ledger.entries().len();
    let text = format!("I stole the bread from {name} yesterday.");
    say_from(&mut f, visitor, &text, Volume::Say, Some(host));
    let held = f.soc.minds.all_held(host);
    let first = held.iter().find(|h| h.teller == Some(visitor) && h.claim.message().spell().contains("Ev Steal "))
        .unwrap_or_else(|| panic!("{text} {:?}", f.life.chat().kept_of(host)));
    assert_eq!(first.evidence, world::Evidence::Told);
    let now = f.sim.now();
    f.soc.minds.tell_held(host, other, &first.claim, now);
    let heard = f.soc.minds.all_held(other);
    let second = heard.iter().find(|h| h.teller == Some(host) && h.claim == first.claim).expect("same allegation");
    assert_eq!(second.evidence, world::Evidence::Hearsay);
    assert_eq!(second.via, Some(visitor));
    assert_eq!(f.life.living().unwrap().ledger.entries().len(), mark);
    eprintln!("{text} -> {} via {:?}", second.claim.message().spell(), second.via);
}

#[test]
fn a_told_deed_enters_memory() {
    let mut f = at_the_counter(1);
    let (_, name) = met_pair(&mut f);
    let (visitor, host) = (f.visitor, f.host);
    let text = format!("I gave {name} the bread yesterday.");
    say_from(&mut f, visitor, &text, Volume::Say, Some(host));
    assert!(matches!(f.life.chat().kept_of(host), Some(Kept::Stored(_))), "{:?}", f.life.chat().kept_of(host));
    let told = f.soc.minds.all_held(host).into_iter().any(|h| h.teller == Some(visitor) && h.evidence == world::Evidence::Told);
    assert!(told, "the telling is held by the host");
}

#[test]
fn a_resident_line_enters_nothing() {
    let mut f = at_the_counter(1);
    let (other, name) = met_pair(&mut f);
    let host = f.host;
    // A resident says the same words to the host: their telling is not taken in from the line (the
    // telling itself enters through `Life::tell`).
    let text = format!("I gave {name} the bread yesterday.");
    say_from(&mut f, host, &text, Volume::Say, Some(other));
    assert_eq!(f.life.chat().kept_of(other), None);
    assert_eq!(f.life.chat().kept_of(host), None);
}

#[test]
fn an_ignored_line_enters_nothing() {
    let mut f = at_the_counter(1);
    let (_, name) = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    feud(&mut f, 3);
    // Said to nobody, so the host did not attend to it: a hostile host who does not attend ignores it.
    let text = format!("I gave {name} the bread yesterday.");
    let out = say_from(&mut f, visitor, &text, Volume::Say, None);
    let reach = out.iter().find(|d| d.listener == host).map(|d| d.reach);
    assert_ne!(reach, Some(Reach::Attentive), "the host does not attend to it: {reach:?}");
    assert_eq!(f.life.chat().kept_of(host), None);
    assert!(!f.soc.minds.all_held(host).iter().any(|h| h.teller == Some(visitor)));
}

#[test]
fn a_blurred_line_enters_nothing() {
    let mut f = at_the_counter(1);
    let (_, name) = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    let text = format!("I gave {name} the bread yesterday.");
    // Further and further off, until the host hears the line with words lost: that line is not kept.
    let mut blurred = false;
    for d in 1..=12 {
        let at = f.host_stand().tile;
        f.place_visitor(Some(f.inn), Some(Pos::new(at.x + d, at.y)));
        let out = say_from(&mut f, visitor, &text, Volume::Say, Some(host));
        let heard = out.iter().find(|x| x.listener == host).map(|x| x.heard.clone()).unwrap_or_default();
        if !heard.is_empty() && heard != text {
            blurred = true;
            assert_eq!(f.life.chat().kept_of(host), None, "a blurred line is not kept: {heard:?}");
            break;
        }
    }
    assert!(blurred, "some distance blurs the line");
}

#[test]
fn kept_of_says_why() {
    let mut f = at_the_counter(1);
    let _ = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    // A name the host has not met is refused, and the refusal is what `kept_of` says.
    say_from(&mut f, visitor, "I gave Mira the bread yesterday.", Volume::Say, Some(host));
    assert_eq!(f.life.chat().kept_of(host), Some(Kept::Refused(crate::hear::Why::Name)));
}

#[test]
fn a_sale_is_a_trade_record_did_for_the_seller_and_got_for_the_buyer() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let before = f.life.living().unwrap().ledger.coins(crate::ledger::Account::Person(f.visitor));
    buy_bread(&mut f);
    let paid = before - f.life.living().unwrap().ledger.coins(crate::ledger::Account::Person(f.visitor));
    assert!(paid > 0, "the bread was sold");
    let mem = f.life.chat().memory();
    let sale = |who| mem.of(who).into_iter().find(|m| m.kind == crate::memory::Kind::Trade).cloned();
    let (seller, buyer) = (sale(f.host).expect("the host keeps the sale"), sale(f.visitor).expect("the buyer keeps the sale"));
    assert_eq!((seller.ev, buyer.ev), (crate::memory::Ev::Did, crate::memory::Ev::Got));
    for m in [&seller, &buyer] {
        let text = m.msg.spell();
        assert!(text.contains("Ev Sell") && text.contains("D Bread x") && text.contains(&format!("Nu {paid}c")), "{text}");
        assert!(text.contains(&format!("En P{}", f.host.0)) && text.contains(&format!("En P{}", f.visitor.0)), "{text}");
    }
    assert_eq!(seller.msg, buyer.msg);
    assert_eq!(seller.strength, crate::memory::Profile::of(&f.sim.world().people[f.host.index()]).gain[crate::memory::Kind::Trade as usize]);
    // The talk and the lines heard are kept too.
    assert!(mem.of(f.host).iter().any(|m| m.kind == crate::memory::Kind::Talk && m.n >= 3));
    assert!(mem.of(f.host).iter().any(|m| m.kind == crate::memory::Kind::Move && m.ev == crate::memory::Ev::Heard));
}

#[test]
fn with_the_switch_off_a_sale_leaves_no_record_and_the_hash_has_no_memory_in_it() {
    // `rules_and_no_minds_keep_the_eight_lines` pins the hash of the chat with every switch off.
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
    buy_bread(&mut f);
    assert!(f.life.chat().memory().people().is_empty());
    let mut h = Hash64::new();
    f.life.chat().hash_into(&mut h);
    let mut g = at_the_counter(1);
    g.life.set_organic(memory_on());
    buy_bread(&mut g);
    assert!(!g.life.chat().memory().people().is_empty());
    let mut h2 = Hash64::new();
    g.life.chat().hash_into(&mut h2);
    assert_ne!(h.finish(), h2.finish(), "the records are in the hash when the switch is on");
}

#[test]
fn a_visitor_in_the_hosts_place_is_one_sight_record_and_walking_out_and_back_is_two_arrivals() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let sights = |f: &Fix| -> Vec<crate::memory::Mem> {
        f.life.chat().memory().of(f.host).into_iter().filter(|m| m.kind == crate::memory::Kind::Sight && m.msg.spell().contains(&format!("n2 En P{}", f.visitor.0)) ).cloned().collect()
    };
    f.wait(300);
    let first = sights(&f);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].first < first[0].last, "{:?}", first[0]);
    assert_eq!((first[0].n, first[0].ev), (1, crate::memory::Ev::Saw));
    assert!(first[0].msg.spell().contains(&format!("En L{}", f.inn.0)));
    f.place_visitor(None, Some(Pos::new(200, 200)));
    f.wait(180);
    assert_eq!(sights(&f)[0].n, 1);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: f.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    f.wait(180);
    let again = sights(&f);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].n, 2, "{:?}", again[0]);
    assert!(again[0].last > first[0].last);
}

#[test]
fn a_greeting_does_not_replace_the_question_or_its_answer_in_memory() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    // A reserved host only discloses an age to a familiar visitor.
    f.soc.minds.adjust(f.host, f.visitor, 30, 0, 0);
    let years = f.sim.world().people[f.host.index()].age.to_string();
    let age = asked(&mut f, "Hi, could you tell me how old you are?");
    assert!(age.contains(&years), "{age}");
    let recalled = asked(&mut f, "What did I ask you?");
    assert!(recalled.contains("how old I am") && !recalled.contains("a year"), "{recalled}");
    let reported = asked(&mut f, "And what did you say?");
    assert!(reported.contains(&years), "{reported}");
}

#[test]
fn a_question_asked_is_remembered_and_what_was_asked_is_named() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let _ = tell_host(&mut f, "Do you have any apples?");
    let said = asked(&mut f, "Did I ask you about apples?");
    assert!(said.starts_with("Yes, a moment ago."), "{said}");
    let what = asked(&mut f, "What did I ask you?");
    assert!(what.contains("apples") && what.contains("asked"), "{what}");
    // Never asked about bread: no false memory.
    let none = asked(&mut f, "Did I ask you about bread?");
    assert_eq!(none, "No, I don't think so.", "{none}");
}

#[test]
fn a_resident_who_saw_the_visitor_says_so_and_one_who_never_did_says_no() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    f.wait(240);
    let said = asked(&mut f, "Did you see me today?");
    assert!(said.starts_with("Yes, "), "{said}");
    // The visitor stood far away, out of sight, and has only now come up to the host.
    let mut g = Fix::seeded(1);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.life.set_organic(memory_on());
    g.place_visitor(None, Some(Pos::new(200, 200)));
    g.wait(240);
    let at = g.host_stand();
    g.life.set_visitors(vec![Stand { who: g.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    let said = asked(&mut g, "Did you see me this morning?");
    assert_eq!(said, "No, I don't think so.", "{said}");
}

#[test]
fn a_sale_is_remembered_by_the_seller_and_one_not_made_is_not() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    buy_bread(&mut f);
    let said = asked(&mut f, "Did you sell me bread?");
    assert!(said.starts_with("Yes, ") && said.contains("sold you") && said.contains("bread") || said.starts_with("Yes, ") && said.contains("loaf") || said.starts_with("Yes, ") && said.contains("loaves"), "{said}");
    let none = asked(&mut f, "Did you sell me an axe?");
    assert_eq!(none, "No, I don't think so.", "{none}");
}

#[test]
fn a_first_talk_has_no_earlier_meeting_and_the_next_day_it_is_yesterdays() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let first = asked(&mut f, "Have we met before?");
    assert_eq!(first, "No, I don't think so.", "{first}");
    let _ = tell_host(&mut f, "Hello.");
    f.sim.advance(86_400);
    let _ = f.wait(1);
    let _ = tell_host(&mut f, "Hello.");
    let next = asked(&mut f, "Have we met before?");
    assert!(next.starts_with("Yes, yesterday"), "{next}");
}

#[test]
fn when_and_where_the_host_saw_the_visitor_are_said_from_the_sight_and_a_record_with_no_place_gives_only_the_time() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    f.wait(240);
    assert_eq!(asked(&mut f, "When did you see me?"), "A moment ago.");
    assert_eq!(asked(&mut f, "Where did you see me?"), "At the Ember Plow, a moment ago.");
    assert_eq!(asked(&mut f, "Have you seen me before?"), "Yes, a moment ago.");
    // A sight outdoors holds no place: the time alone is said.
    let mut g = Fix::seeded(1);
    g.life.set_speech_mode(SpeechMode::Organic);
    g.life.set_organic(memory_on());
    g.place_visitor(None, Some(Pos::new(200, 200)));
    g.wait(240);
    let now = g.sim.now();
    let p = host_profile(&g);
    let sight = crate::memory::sight(g.host, g.visitor, None, 1, true, when(now.day() as u32, (now.second_of_day() / 60) as u16 - 90), &p).unwrap();
    g.life.chat.memory_mut().note(g.host, sight);
    let at = g.host_stand();
    g.life.set_visitors(vec![Stand { who: g.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    assert_eq!(asked(&mut g, "Where did you see me?"), "This morning.");
    // Never seen: no false memory, and the time is not made up.
    let mut h = Fix::seeded(1);
    h.life.set_speech_mode(SpeechMode::Organic);
    h.life.set_organic(memory_on());
    h.place_visitor(None, Some(Pos::new(200, 200)));
    h.wait(240);
    let at = h.host_stand();
    h.life.set_visitors(vec![Stand { who: h.visitor, place: at.place, tile: Pos::new(at.tile.x + 2, at.tile.y) }], 0);
    assert_eq!(asked(&mut h, "Where did you see me?"), "I don't remember.");
    assert_eq!(asked(&mut h, "Have you seen me before?"), "No, I don't think so.");
}

#[test]
fn the_last_talk_the_visit_of_yesterday_and_how_often_the_visitor_comes_are_said_from_the_records_of_days() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    let (day, place) = next_day(&mut f);
    let p = host_profile(&f);
    let mem = f.life.chat.memory_mut();
    mem.note(f.host, crate::memory::talk(f.host, f.visitor, None, when(day - 1, 600), &p).unwrap());
    for d in 1..=2 {
        mem.note(f.host, crate::memory::sight(f.host, f.visitor, place, 1, true, when(day - d, 600), &p).unwrap());
    }
    f.wait(240);
    assert_eq!(asked(&mut f, "When did we last talk?"), "Yesterday morning.");
    assert_eq!(asked(&mut f, "Was I here yesterday?"), "Yes, yesterday morning.");
    assert_eq!(asked(&mut f, "Was I here today?"), "Yes, a moment ago.");
    assert_eq!(asked(&mut f, "How often do I come here?"), "You come here now and then.");
    assert_eq!(asked(&mut f, "Do I come here often?"), "Now and then.");
    assert_eq!(asked(&mut f, "I was here yesterday."), "Yes, I remember.");
    assert_eq!(asked(&mut f, "We talked yesterday."), "Yes, I remember.");
    // A day with no sight at the place: no.
    let mut g = at_the_counter(1);
    g.life.set_organic(memory_on());
    let _ = next_day(&mut g);
    g.wait(240);
    assert_eq!(asked(&mut g, "Was I here yesterday?"), "No, I don't think so.");
    assert_eq!(asked(&mut g, "I was here yesterday."), "No, I don't think so.");
    assert_eq!(asked(&mut g, "We talked yesterday."), "No, I don't think so.");
    assert_eq!(asked(&mut g, "When did we last talk?"), "I don't remember.");
    assert_eq!(asked(&mut g, "How often do I come here?"), "You come here once before, I think.".replace("You come here once before", "Once before"));
    // Six days before and today: every day.
    let mut h = at_the_counter(1);
    h.life.set_organic(memory_on());
    let (day, place) = next_day(&mut h);
    let p = host_profile(&h);
    for d in 1..=7 {
        h.life.chat.memory_mut().note(h.host, crate::memory::sight(h.host, h.visitor, place, 1, true, when(day - d.min(day), 600), &p).unwrap());
    }
    h.wait(240);
    assert_eq!(asked(&mut h, "How often do I come here?"), "You come here every day.");
}

#[test]
fn who_was_seen_and_where_a_named_person_was_are_said_from_the_sights_and_a_person_never_seen_is_a_no() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    f.wait(240);
    assert_eq!(asked(&mut f, "Who did you see today?"), "Lemon Marler, a moment ago.");
    assert_eq!(asked(&mut f, "Did you see Lemon today?"), "Yes, a moment ago.");
    assert_eq!(asked(&mut f, "Where was Lemon this morning?"), "At the Ember Plow, a moment ago.");
    assert_eq!(asked(&mut f, "Who was at the inn this morning?"), "Lemon Marler, a moment ago.");
    assert_eq!(asked(&mut f, "Who was at the market this morning?"), "Nobody that I remember.");
    let never = f.sim.world().people.iter().map(|p| p.name.split(' ').next().unwrap().to_string()).find(|n| {
        let held = f.life.chat().memory().of(f.host);
        f.sim.world().people.iter().filter(|p| p.name.starts_with(n.as_str())).count() == 1
            && f.sim.world().people.iter().filter(|p| p.id != f.host && p.name.starts_with(n.as_str())).all(|p| !held.iter().any(|m| m.kind == crate::memory::Kind::Sight && m.msg.spell().contains(&format!("n2 En P{}", p.id.0))))
            && f.sim.world().people.iter().any(|p| p.id != f.host && p.name.starts_with(n.as_str()))
    });
    let never = never.expect("a person the host never saw");
    assert_eq!(asked(&mut f, &format!("Did you see {never} today?")), "No, I don't think so.");
    assert_eq!(asked(&mut f, &format!("Where was {never} this morning?")), "I don't remember.");
    // A day on, with nothing seen yesterday: nobody is named.
    let mut g = at_the_counter(1);
    g.life.set_organic(memory_on());
    let _ = next_day(&mut g);
    assert_eq!(asked(&mut g, "Who did you see yesterday?"), "Nobody that I remember.");
}

#[test]
fn what_was_bought_who_bought_when_how_much_was_paid_and_what_is_owed_are_said_from_the_sale() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    f.wait(240);
    buy_bread(&mut f);
    f.wait(120);
    assert_eq!(asked(&mut f, "Who bought bread today?"), "You, a moment ago.");
    assert_eq!(asked(&mut f, "What did I buy from you?"), "You bought one loaf for 2 coins.");
    assert_eq!(asked(&mut f, "When did I buy bread?"), "A moment ago.");
    assert_eq!(asked(&mut f, "How much did I pay?"), "2 coins.");
    assert_eq!(asked(&mut f, "Did I pay you?"), "Yes, a moment ago. You paid me 2 coins.");
    assert_eq!(asked(&mut f, "Do I owe you anything?"), "No, you don't owe me anything.");
    // No sale: nothing bought, nothing paid, nobody named.
    let mut g = at_the_counter(1);
    g.life.set_organic(memory_on());
    assert_eq!(asked(&mut g, "Who bought bread today?"), "Nobody that I remember.");
    assert_eq!(asked(&mut g, "What did I buy from you?"), "I don't remember.");
    assert_eq!(asked(&mut g, "How much did I pay?"), "I don't remember.");
    assert_eq!(asked(&mut g, "Did I pay you?"), "No, I don't think so.");
    assert_eq!(asked(&mut g, "When did I buy bread?"), "I don't remember.");
    assert_eq!(asked(&mut g, "Do I owe you anything?"), "No, you don't owe me anything.");
}

#[test]
fn a_statement_about_a_shared_past_is_confirmed_only_by_a_record_and_a_stated_detail_it_misses_is_a_no() {
    let mut f = at_the_counter(1);
    f.life.set_organic(memory_on());
    f.wait(240);
    buy_bread(&mut f);
    assert_eq!(asked(&mut f, "You sold me bread today."), "Yes, I remember.");
    assert_eq!(asked(&mut f, "I bought one loaf from you."), "Yes, I remember.");
    assert_eq!(asked(&mut f, "I bought two loaves from you."), "No, I don't think so.");
    assert_eq!(asked(&mut f, "You sold me an axe today."), "No, I don't think so.");
    assert_eq!(asked(&mut f, "You sold me bread yesterday."), "No, I don't think so.");
    assert_eq!(asked(&mut f, "We talked today."), "Yes, I remember.");
    // The host was not seen by the visitor in its own memory: it cannot confirm that.
    assert_eq!(asked(&mut f, "I saw you at the well this morning."), "Did I? I don't remember that.");
    // A sale that did not happen.
    let mut g = at_the_counter(1);
    g.life.set_organic(memory_on());
    assert_eq!(asked(&mut g, "You sold me bread today."), "No, I don't think so.");
    assert_eq!(asked(&mut g, "I bought two loaves from you."), "No, I don't think so.");
}

#[test]
fn with_the_memory_off_the_questions_and_statements_of_the_past_are_answered_as_before() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
    f.wait(240);
    buy_bread(&mut f);
    for line in ["Where did you see me?", "Who did you see today?", "Who bought bread today?", "What did I buy from you?", "How much did I pay?", "Do I owe you anything?", "How often do I come here?"] {
        let said = asked(&mut f, line);
        assert!(!said.contains("a moment ago") && !said.contains("You bought") && !said.contains("don't owe me") && !said.contains("Nobody that I remember") && !said.starts_with("You come here"), "{line}: {said}");
    }
    for line in ["You sold me bread today.", "We talked today."] {
        let said = asked(&mut f, line);
        assert!(said != "Yes, I remember." && said != "No, I don't think so.", "{line}: {said}");
    }
    assert!(f.life.chat().memory().people().is_empty());
}

#[test]
fn with_the_memory_off_a_question_about_the_past_is_answered_as_before() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { memory: false, ..memory_on() });
    let _ = tell_host(&mut f, "Do you have any apples?");
    let said = asked(&mut f, "Did I ask you about apples?");
    assert!(!said.starts_with("Yes, a moment ago") && !said.contains("don't think so"), "{said}");
}

#[test]
fn a_claim_the_host_kept_is_still_held_after_a_delay_and_an_outsider_who_was_not_told_holds_nothing_of_it() {
    let mut f = at_the_counter(1);
    let (other, name) = met_pair(&mut f);
    let (host, visitor) = (f.host, f.visitor);
    let text = format!("I gave {name} the bread yesterday.");
    say_from(&mut f, visitor, &text, Volume::Say, Some(host));
    assert!(matches!(f.life.chat().kept_of(host), Some(Kept::Stored(_))), "{:?}", f.life.chat().kept_of(host));
    let told_by_visitor = |f: &Fix, who: PersonId| f.soc.minds.all_held(who).into_iter().filter(|h| h.teller == Some(visitor) && h.evidence == world::Evidence::Told).count();
    assert!(told_by_visitor(&f, host) >= 1, "the one addressed holds the telling");
    assert_eq!(told_by_visitor(&f, other), 0, "the one named, who was not there, holds nothing of it");
    // A delay later the host still holds it, and the outsider has been told nothing in the meantime.
    f.wait(240);
    assert!(told_by_visitor(&f, host) >= 1, "the telling is held after a delay");
    assert_eq!(told_by_visitor(&f, other), 0);
    assert_eq!(f.life.chat().kept_of(other), None);
}

#[test]
fn how_a_promise_ended_is_kept_by_the_one_promised_alone_and_not_by_the_promiser_or_an_absent_third() {
    use crate::memory::Kind as MemKind;
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
    let (host, visitor) = (f.host, f.visitor);
    let bystander = PersonId((host.0 + 1) % 16);
    let _ = asked(&mut f, "I can bring wood tomorrow.");
    assert_eq!(f.life.chat.counters().promises, 1);
    // Nothing is handed over, so the promise is broken when its day has passed.
    f.later(3);
    assert_eq!(f.life.chat().counters().promises_broken, 1);
    let broke = lingua::mcl::legend::concept("BreakPromise").expect("BreakPromise is in the legend");
    let ended = |f: &Fix, who: PersonId| {
        let is_break = |m: &&crate::memory::Mem| m.kind == MemKind::Deed && matches!(m.msg.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if *concept == broke);
        f.life.chat.memory.of(who).into_iter().filter(is_break).count()
    };
    assert_eq!(ended(&f, host), 1, "the one promised keeps how it ended");
    assert_eq!(ended(&f, visitor), 0, "the one who promised is not given the outcome");
    assert_eq!(ended(&f, bystander), 0, "nor is a person who was not there");
}
