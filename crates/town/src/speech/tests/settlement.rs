use super::*;

#[path = "partial_path.rs"]
mod partial_path;
#[path = "settlement_flow.rs"]
mod settlement_flow;

#[test]
fn a_promise_is_kept_or_broken_by_what_was_handed_over() {
    for keep in [true, false] {
        let mut f = Fix::new();
        let (host, visitor) = (f.host, f.visitor);
        let (_, s) = f.ask_host("I can bring wood tomorrow.");
        assert_eq!(only(s).plan.utt.act, Act::Thank);
        if keep {
            let world = f.sim.world();
            let l = f.life.living.as_mut().expect("living");
            let wood = l.ledger.import(&mut l.things, Kind::Wood, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
            l.ledger.sell(world, &mut l.things, wood, 2, visitor, host, 0, 0).expect("a gift through the ledger");
        }
        f.later(3);
        let c = f.life.chat().counters();
        assert_eq!((c.promises_kept, c.promises_broken), if keep { (1, 0) } else { (0, 1) });
    }
}

#[test]
fn a_kept_promise_teaches_plus_one_to_the_one_promised_and_a_broken_one_minus_one() {
    let bandit = mind::Learner::Bandit { rate: kernel::Fx(1 << 14) };
    let (h0, kept, b0, by) = promise_run(true, crate::minds::Mode::Net, bandit);
    assert_eq!(kept.updates(), h0.updates() + 1, "credited once, though settled twice");
    assert_ne!(kept.deltas(), h0.deltas());
    assert_eq!(by, b0, "nobody else learns from it");
    let (_, broken, _, _) = promise_run(false, crate::minds::Mode::Net, bandit);
    assert_eq!(broken.updates(), kept.updates());
    assert_ne!(broken.deltas(), kept.deltas(), "the other sign moves the other way");
    // Learner off, and no minds (Rules): nothing moves.
    let (h0, off, _, _) = promise_run(true, crate::minds::Mode::Net, mind::Learner::Off);
    assert_eq!(off.deltas(), h0.deltas());
    let (h0, rules, _, _) = promise_run(true, crate::minds::Mode::Rules, bandit);
    assert_eq!(rules.deltas(), h0.deltas());
}

#[test]
fn a_bound_sale_cannot_change_the_previewed_lot_quantity_or_total() {
    let binding = interpret::Binding::Quote;
    let sale = Some((ThingId(3), 2, 5));
    for (lot, qty, coins) in [(3, 2, 5), (4, 2, 5), (3, 1, 5), (3, 2, 6)] {
        let deed = Deed::Sell { thing: ThingId(lot), qty, coins };
        assert_eq!(binding.permits(&deed, sale), (lot, qty, coins) == (3, 2, 5));
        assert!(!binding.permits(&deed, None));
        assert!(!interpret::Binding::Lender.permits(&deed, sale));
    }
    assert!(!binding.permits(&Deed::TakeMeat, sale));
}

#[test]
fn the_deed_trace_keeps_a_suppressed_sale_and_an_applied_sale() {
    for outcome in [DeedOutcome::Suppressed, DeedOutcome::Applied] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        let before = f.life.chat.counters.sales;
        f.say("I'll take both.", Volume::Say, Some(f.host));
        let pending = f.life.chat.pending.iter_mut().find(|p| p.me == f.host && p.speaker == f.visitor)
            .expect("a sale answer is pending");
        let trigger = pending.because;
        pending.before.information_only = outcome == DeedOutcome::Suppressed;
        f.wait(14);

        let trace = f.life.take_deed_trace();
        assert_eq!(trace.len(), 1, "{trace:?}");
        let record = &trace[0];
        assert_eq!((record.trigger, record.actor, record.addressee, record.outcome),
            (trigger, f.host, f.visitor, outcome));
        assert!(matches!(record.deed, Deed::Sell { qty: 2, coins: 3, .. }));
        assert!(record.understood.is_some());
        assert_eq!(f.life.chat.receipts.get(&(trigger, f.host.0, f.visitor.0)), Some(record));
        assert_eq!(f.life.chat.counters.sales - before, u32::from(outcome == DeedOutcome::Applied));
        assert!(f.life.take_deed_trace().is_empty());
    }
}

#[test]
fn a_replayed_source_cannot_charge_the_buyer_twice() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    f.say("I'll take both.", Volume::Say, Some(f.host));
    let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).unwrap();
    let key = (p.because, p.me.0, p.speaker.0);
    let (thing, qty, coins) = p.before.sale.unwrap();
    let previous = DeedTrace { trigger: p.because, actor: p.me, addressee: p.speaker,
        deed: Deed::Sell { thing, qty, coins }, outcome: DeedOutcome::Applied, why: None, understood: Some(false) };
    let sales = f.life.chat.counters.sales;
    f.life.chat.receipts.insert(key, previous.clone());
    f.wait(14);
    assert_eq!(f.life.chat.counters.sales, sales);
    assert_eq!(f.life.chat.receipts.get(&key), Some(&previous));
}

#[test]
fn a_gift_of_meat_the_game_could_not_move_is_rejected_not_applied() {
    for why in [MeatRefusal::NoPermission, MeatRefusal::NotDone, MeatRefusal::NotPlayer] {
        let mut chat = Chat::default();
        let id = queue_meat(&mut chat, 11);
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued), "queued is not applied");
        let orders = chat.take_meat_orders();
        assert_eq!(orders.iter().map(|o| (o.id, o.giver, o.taker)).collect::<Vec<_>>(), vec![(id, PersonId(7), PersonId(3))]);
        // the giver lost reach (or the operation was not done) before the game ran it
        assert!(chat.settle_meat(id, Err(why)));
        let r = chat.receipt(id).unwrap();
        assert_eq!((r.outcome, r.why), (DeedOutcome::Rejected, Some(why)));
        assert_eq!(chat.counters.sales, 0);
    }
}

#[test]
fn a_gift_of_meat_the_game_moved_is_applied_once() {
    let mut chat = Chat::default();
    let id = queue_meat(&mut chat, 12);
    assert_eq!(chat.take_meat_orders().len(), 1);
    assert!(chat.take_meat_orders().is_empty(), "drained once");
    assert!(chat.settle_meat(id, Ok(())));
    assert_eq!(chat.receipt(id).map(|r| (r.outcome, r.why)), Some((DeedOutcome::Applied, None)));
    // a second report of the same operation (a re-delivery) cannot settle it again, or turn it over
    assert!(!chat.settle_meat(id, Ok(())));
    assert!(!chat.settle_meat(id, Err(MeatRefusal::NotDone)));
    assert_eq!(chat.receipt(id).map(|r| (r.outcome, r.why)), Some((DeedOutcome::Applied, None)));
    // an operation that was never queued is not settled
    assert!(!chat.settle_meat((99, 3, 7), Ok(())));
    // the receipt stays after the order was spent, so a second delivery of the line is refused at `Vacant`
    assert!(chat.receipts.contains_key(&id));
}

#[test]
fn terms_of_a_request_that_were_not_written_are_rejected_not_applied() {
    for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
        let mut chat = Chat::default();
        let id = queue_terms(&mut chat, 21, deed);
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued), "queued is not applied");
        let orders = chat.take_taken_up();
        assert_eq!(orders.iter().map(|o| (o.0, o.1, o.2)).collect::<Vec<_>>(), vec![(id, PersonId(7), PersonId(3))]);
        assert!(chat.take_taken_up().is_empty(), "drained once");
        // the request was closed, or the asked one no longer backs it: nothing was written
        assert!(chat.settle_terms(id, false));
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Rejected));
    }
}

#[test]
fn terms_of_a_request_that_were_written_are_applied_once() {
    for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
        let mut chat = Chat::default();
        let id = queue_terms(&mut chat, 22, deed);
        assert!(chat.settle_terms(id, true));
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Applied));
        // a second report cannot settle it again or turn it over
        assert!(!chat.settle_terms(id, true));
        assert!(!chat.settle_terms(id, false));
        assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Applied));
        // an operation never queued, and a deed that is not terms, are not settled
        assert!(!chat.settle_terms((99, 3, 7), true));
    }
    let mut chat = Chat::default();
    let id = queue_meat(&mut chat, 23);
    assert!(!chat.settle_terms(id, true));
    assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued));
}

#[test]
fn a_rejected_gift_of_meat_is_owned_up_to_and_an_applied_one_is_not() {
    use crate::turns::{Kind, Undone};
    let mut chat = Chat::default();
    let id = queue_meat(&mut chat, 31);
    assert!(owed(&chat, 3, 7).is_empty(), "nothing is said while the order is only queued");
    chat.take_meat_orders();
    assert!(chat.settle_meat(id, Err(MeatRefusal::NotDone)));
    let said = owed(&chat, 3, 7);
    assert_eq!(said.len(), 1, "{said:?}");
    assert_eq!(said[0].0, Kind::Undone(Undone::Meat));
    assert!(said[0].1.contains("meat") && !said[0].1.contains("Thank"), "{:?}", said[0].1);
    // a second report of the same operation does not make the resident say it twice
    assert!(!chat.settle_meat(id, Err(MeatRefusal::NotDone)));
    assert_eq!(owed(&chat, 3, 7).len(), 1);
    let mut chat = Chat::default();
    let id = queue_meat(&mut chat, 32);
    assert!(chat.settle_meat(id, Ok(())));
    assert!(owed(&chat, 3, 7).is_empty(), "a gift that was moved needs no apology");
}

#[test]
fn terms_that_were_not_written_are_owned_up_to_and_written_ones_are_not() {
    use crate::turns::{Kind, Undone};
    for deed in [Deed::TakeUp { id: 4, ask: 10, answer: crate::report::Answer::Agree, reward: 10 }, Deed::Accept { id: 4 }] {
        let mut chat = Chat::default();
        let id = queue_terms(&mut chat, 41, deed.clone());
        assert!(chat.settle_terms(id, false));
        let said = owed(&chat, 3, 7);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].0, Kind::Undone(Undone::Terms));
        assert!(said[0].1.contains("did not work"), "{:?}", said[0].1);
        assert!(!chat.settle_terms(id, false));
        assert_eq!(owed(&chat, 3, 7).len(), 1);
        let mut chat = Chat::default();
        let id = queue_terms(&mut chat, 42, deed);
        assert!(chat.settle_terms(id, true));
        assert!(owed(&chat, 3, 7).is_empty());
    }
}

#[test]
fn a_deed_that_is_not_a_gift_of_meat_is_not_settled_as_one() {
    let mut chat = Chat::default();
    let id = (5, 3, 7);
    chat.receipts.insert(id, DeedTrace { trigger: 5, actor: PersonId(3), addressee: PersonId(7),
        deed: Deed::Leave, outcome: DeedOutcome::Queued, why: None, understood: None });
    assert!(!chat.settle_meat(id, Ok(())));
    assert_eq!(chat.receipt(id).map(|r| r.outcome), Some(DeedOutcome::Queued));
}

#[test]
fn leaving_before_the_quote_is_delivered_cannot_authorize_a_purchase() {
    for leaves in [false, true] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        f.life.set_lab(true);
        let (host, buyer) = (f.host, f.visitor);
        let stand = f.visitor_stand();
        let coins = coins_of(&mut f, buyer);
        let stock = f.stock_of(buyer, Kind::Loaf);

        f.say("How much for two loaves?", Volume::Say, Some(host));
        assert!(f.life.chat.pending.iter().any(|p| p.me == host && p.speaker == buyer));
        if leaves {
            let far = Stand::outdoors(stand.who, stand.tile());
            f.life.set_visitors(vec![far], 0);
        }
        let replies = f.wait(14);
        let received_price = replies.iter().any(|line| line.utter.to == Some(buyer) && !line.delivered_parts.is_empty() && cost_of(line) == Some(3));
        assert_eq!(received_price, !leaves, "{replies:?}");
        let has_offer = f.life.chat.conv_of(host, buyer).is_some_and(|id| !f.life.chat.convs[id].open.is_empty());
        assert_eq!(has_offer, !leaves);
        let remembered = f.life.chat.conv_of(host, buyer).and_then(|id| f.life.chat.convs[id].last_said.as_ref());
        assert_eq!(remembered.is_some(), !leaves, "an unheard reply cannot become the last shared answer");

        f.life.set_visitors(vec![stand], 0);
        let _ = asked(&mut f, "I'll take it.");
        let purchased = u32::from(!leaves);
        assert_eq!(f.life.chat.counters.sales, purchased);
        assert_eq!(f.stock_of(buyer, Kind::Loaf), stock + 2 * purchased);
        assert_eq!(coins_of(&mut f, buyer), coins - 3 * purchased);
        assert_eq!(f.life.take_deed_trace().iter()
            .filter(|op| matches!(op.deed, Deed::Sell { .. }) && op.outcome == DeedOutcome::Applied).count(),
            purchased as usize);
    }
}

#[test]
fn accepting_a_price_after_the_conversation_expires_moves_nothing() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let (host, buyer) = (f.host, f.visitor);
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    let i = f.life.chat.conv_of(host, buyer).unwrap();
    let price = f.life.chat.convs[i].quote.expect("an open price");
    let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
    let lot = *f.things().things.get(price.thing).unwrap();

    // Advance the clock before saying the next line, which runs normal expiry.
    f.sim.advance(STALE as u32 + 1);
    let at = f.host_stand();
    f.life.set_visitors(vec![Stand { who: buyer, ..at }], 0);
    let _ = asked(&mut f, "I'll take it.");
    assert_eq!((coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (coins, loaves));
    assert_eq!(*f.things().things.get(price.thing).unwrap(), lot);
    assert_eq!(f.life.chat.counters.sales, 0);
    assert!(!f.life.take_deed_trace().iter().any(|op| {
        op.outcome == DeedOutcome::Applied && matches!(op.deed, Deed::Sell { .. })
    }));
}

#[test]
fn a_combined_stock_reply_says_both_prices() {
    for (item, kind, price) in [("bread", Kind::Loaf, 2), ("grain", Kind::Grain, 3)] {
        let mut f = at_the_counter(1);
        f.life.set_organic(conversation_on());
        let words = asked(&mut f, "Do you have bread and do you have grain?");
        assert!(words.contains("bread costs 2 coins"), "{words}");
        assert!(words.contains("grain costs 3 coins"), "{words}");
        let i = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        assert_eq!(f.life.chat.convs[i].open.len(), 2);
        let _ = asked(&mut f, "I'll take it.");
        assert_eq!(f.life.chat.counters.sales, 0);
        let buyer = f.visitor;
        let (before, coins) = (f.stock_of(buyer, kind), coins_of(&mut f, buyer));
        let _ = asked(&mut f, &format!("I'll take the {item}."));
        assert_eq!(f.life.chat.counters.sales, 1);
        assert_eq!(f.stock_of(buyer, kind), before + 1);
        assert_eq!(coins_of(&mut f, buyer), coins - price);
    }
}

#[cfg(test)]
#[test]
fn sale_needs_current_stock_funds_and_consent() {
    for stock in [false, true] {
        for funds in [None, Some(false), Some(true)] {
            for consent in [false, true] {
                assert_eq!(sale_contract(stock, funds, consent), stock && funds == Some(true) && consent);
            }
        }
    }
}

/// What the memory of `who` holds of how a promise ended: the records `memory::outcome` writes, by verb.
fn outcomes(f: &Fix, who: PersonId) -> Vec<crate::memory::Mem> {
    f.life.chat.memory.of(who).into_iter().filter(|m| m.kind == crate::memory::Kind::Deed
        && matches!(m.msg.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. })
            if ["Give", "BreakPromise"].contains(&lingua::mcl::legend::name_of(*concept)))).cloned().collect()
}

#[test]
fn the_one_promised_keeps_how_it_ended_once_and_a_bystander_keeps_nothing() {
    use crate::memory::{Cue, Ev};
    // The thing handed over: wood (timely), grain (the wrong item) or nothing (absent). Late delivery is not run here.
    for (name, handed, verb, ev) in [("timely", Some(Kind::Wood), "Give", Ev::Got), ("wrong item", Some(Kind::Grain), "BreakPromise", Ev::Saw),
        ("absent", None, "BreakPromise", Ev::Saw)] {
        let mut f = at_the_counter(1);
        f.life.set_organic(crate::features::Organic { listening: true, ..memory_on() });
        let (host, visitor) = (f.host, f.visitor);
        let bystander = PersonId((host.0 + 1) % 16);
        let _ = asked(&mut f, "I can bring wood tomorrow.");
        assert_eq!(f.life.chat.counters().promises, 1, "{name}");
        assert!(outcomes(&f, host).is_empty(), "{name}: nothing is kept while the promise is open");
        if let Some(kind) = handed {
            let world = f.sim.world();
            let l = f.life.living.as_mut().expect("living");
            let id = l.ledger.import(&mut l.things, kind, 2, At::Held(visitor), Owner::Person(visitor)).unwrap();
            l.ledger.sell(world, &mut l.things, id, 2, visitor, host, 0, 0).unwrap();
        }
        f.later(3);
        let c = f.life.chat().counters();
        assert_eq!((c.promises_kept, c.promises_broken), if verb == "Give" { (1, 0) } else { (0, 1) }, "{name}");
        let kept = outcomes(&f, host);
        assert_eq!(kept.len(), 1, "{name}: {kept:?}");
        assert_eq!((kept[0].ev, kept[0].n), (ev, 1), "{name}");
        assert!(matches!(kept[0].msg.nodes.first(), Some(lingua::mcl::Node::Ev { concept, .. }) if lingua::mcl::legend::name_of(*concept) == verb));
        // `amounts` reads a described thing without a count as one (that is how a sale's single loaf is summed), so the
        // test asks the message itself: no thing carries a count, and no coins are named.
        assert!(kept[0].msg.nodes.iter().all(|n| !matches!(n, lingua::mcl::Node::En(lingua::mcl::Ent::Desc { count: Some(_), .. }))), "{name}: no quantity is inferred");
        assert_eq!(crate::memory::amounts(&kept[0].msg).1, 0, "{name}: no coins are inferred");
        // The next days: the one promised can recall it, the bystander cannot, and the list is empty.
        let next = when(f.sim.now().day() as u32 + 4, 0);
        let cue = Cue { verb: Some(if verb == "Give" { "Give" } else { "BreakPromise" }), other: Some(visitor), ..Cue::default() };
        let profile = host_profile(&f);
        assert!(f.life.chat.memory.recall(host, &cue, next, &profile).found >= 1, "{name}");
        assert_eq!(f.life.chat.memory.recall(bystander, &cue, next, &profile).found, 0, "{name}");
        assert!(outcomes(&f, bystander).is_empty() && f.life.chat.promised.is_empty(), "{name}");
        // A second settlement tick leaves the memory and the counters as they were: no second record, no second count.
        f.later(4);
        let c2 = f.life.chat().counters();
        assert_eq!((c2.promises_kept, c2.promises_broken), (c.promises_kept, c.promises_broken), "{name}");
        assert_eq!(outcomes(&f, host), kept, "{name}");
    }
}

#[test]
fn only_the_final_valid_acceptance_of_the_current_terms_transfers_once() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let buyer = f.visitor;
    let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
    // A price for one loaf: accepting "both" is not accepting these terms.
    assert!(asked(&mut f, "How much for one loaf?").contains("coins"));
    let wrong = asked(&mut f, "I'll take both.");
    assert!(wrong.contains("Which one"), "{wrong}");
    assert_eq!((f.life.chat.counters.sales, coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (0, coins, loaves));
    // The price is revised to two loaves for three coins: those are the terms now standing, and only they can be accepted.
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    assert_eq!(f.life.chat.counters.sales, 0, "a quote is not a sale");
    let said = asked(&mut f, "I'll take both.");
    assert!(!said.contains("Which one"), "{said}");
    assert_eq!((f.life.chat.counters.sales, coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (1, coins - 3, loaves + 2));
    // The same acceptance said again has nothing left to accept.
    let _ = asked(&mut f, "I'll take both.");
    assert_eq!((f.life.chat.counters.sales, coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (1, coins - 3, loaves + 2));
    let applied = f.life.take_deed_trace().iter().filter(|t| matches!(t.deed, Deed::Sell { .. }) && t.outcome == DeedOutcome::Applied).count();
    assert_eq!(applied, 1, "one sale in the trace");
}

#[test]
fn a_third_person_cannot_accept_the_price_quoted_to_another() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let (host, buyer) = (f.host, f.visitor);
    let other = PersonId(buyer.0 + 1);
    let at = f.host_stand();
    let near = |who| Stand { who, ..at };
    f.life.set_visitors(vec![near(buyer), near(other)], 0);
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
    // Another person at the counter says the acceptance: it is not theirs to make.
    let id = f.life.chat.fresh_id();
    let u = Utter { id, speaker: other, from: near(other), text: "I'll take both.".to_string(), volume: Volume::Say, to: Some(host) };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.say(u, &mut cx);
    f.wait(14);
    assert_eq!(f.life.chat.counters.sales, 0);
    assert_eq!((coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (coins, loaves));
    assert!(!f.life.take_deed_trace().iter().any(|t| matches!(t.deed, Deed::Sell { .. }) && t.outcome == DeedOutcome::Applied));
    // The price quoted to the buyer still stands for the buyer.
    let _ = asked(&mut f, "I'll take both.");
    assert_eq!((f.life.chat.counters.sales, coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (1, coins - 3, loaves + 2));
}

#[test]
fn a_yes_that_answers_a_repair_question_does_not_close_the_open_sale() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    let buyer = f.visitor;
    assert!(asked(&mut f, "How much is bread?").contains("coins"));
    let check = asked(&mut f, "What is your proffesion?");
    assert!(check.contains("mean my profession?"), "{check}");
    let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
    let _ = asked(&mut f, "Yes, that's what I meant.");
    assert_eq!(f.life.chat.counters.sales, 0);
    assert_eq!((coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (coins, loaves));
    assert!(!f.life.take_deed_trace().iter().any(|t| matches!(t.deed, Deed::Sell { .. }) && t.outcome == DeedOutcome::Applied));
    // The price is still open: an explicit acceptance of it sells, once.
    let _ = asked(&mut f, "I'll take it.");
    assert_eq!(f.life.chat.counters.sales, 1);
}

#[test]
fn a_remembered_sale_does_not_certify_the_stock_that_is_left() {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    let (host, buyer) = (f.host, f.visitor);
    assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
    let _ = asked(&mut f, "I'll take both.");
    assert_eq!(f.life.chat.counters.sales, 1);
    let remembered = f.life.chat.memory.of(host).into_iter().filter(|m| m.kind == crate::memory::Kind::Trade).count();
    assert!(remembered >= 1, "the sale is in the host's memory");
    // The shelves are emptied: what the host says of stock comes from what is there, not from the trade it remembers.
    let l = f.things();
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        if t.kind == Kind::Loaf && t.owner != Owner::Person(buyer) && t.at != At::Held(buyer) {
            l.things.consume(id, t.qty).unwrap();
        }
    }
    let said = asked(&mut f, "How much is bread?");
    assert!(!said.contains("coins"), "no price is quoted for bread that is not there: {said}");
    assert!(f.life.chat.memory.of(host).into_iter().filter(|m| m.kind == crate::memory::Kind::Trade).count() >= remembered, "the memory of the sale stays");
}

/// What `me` answers to "Who told you?" about `claim`, from one who asks while the resident is as wary as `suspicion`: the
/// decision the answer path takes and the plan it gives.
fn who_told_by(f: &Fix, me: PersonId, claim: &know::claim::Claim, suspicion: i32) -> (crate::answers::sources::Telling, lingua::speech_plan::SpeechPlan) {
    let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: Vec::new(), quote: None, requests: &[] };
    let tr = crate::reply::Trade { suspicion, ..crate::reply::Trade::OLD };
    let now = f.sim.now();
    let ask = crate::answers::families::Ask { me, asker: f.visitor, now, heard: now, reg: lingua::marks::Register::Plain, g: &g, memory: None, debts: &[], tr: &tr, chain: None, episodes: None, tongue: crate::test_tongue::tongue() };
    let decision = crate::answers::sources::telling(&ask, claim);
    (decision, crate::answers::sources::who_says(&ask, claim).expect("an answer to who told").plan)
}

/// Six residents: the one who saw, the one who was told, a rival, one who holds nothing, and the doer and the one done to.
fn six(f: &Fix) -> [PersonId; 6] {
    let ids: Vec<PersonId> = f.sim.world().people.iter().map(|q| q.id).filter(|&p| p != f.host).take(6).collect();
    <[PersonId; 6]>::try_from(ids).expect("six residents besides the host")
}

fn a_deed(f: &Fix, doer: PersonId, victim: PersonId) -> know::claim::Claim {
    use lingua::mcl::edit::{self, Val};
    let day = f.sim.now().day() as u32;
    know::claim::Claim::of(&world::social::deed_message("Attack", doer, &edit::person(victim.0), &Val::Absent, f.inn, day))
}

#[test]
fn the_same_question_to_a_witness_an_uninformed_person_and_one_who_withholds_gets_three_decisions() {
    use crate::answers::sources::Telling;
    use crate::reply::Disposition;
    let mut f = Fix::new();
    let [witness, told, _, uninformed, doer, victim] = six(&f);
    let (claim, now) = (a_deed(&f, doer, victim), f.sim.now());
    f.soc.minds.track_tellings(true);
    for (x, y) in [(witness, told), (told, witness)] {
        f.soc.minds.adjust(x, y, 60, 0, 0);
    }
    f.soc.minds.learn_held(witness, know::Held::own(claim.clone(), world::Evidence::Witnessed, kernel::Unit::from_percent(95), now));
    f.soc.minds.tell_held(witness, told, &claim, now);

    let (saw, saw_plan) = who_told_by(&f, witness, &claim, 0);
    let (none, none_plan) = who_told_by(&f, uninformed, &claim, 0);
    let (kept, kept_plan) = who_told_by(&f, told, &claim, 70);
    assert_eq!((saw, none, kept), (Telling::Saw, Telling::Uninformed, Telling::Withheld));
    assert_eq!(
        [saw_plan.clone(), none_plan, kept_plan].map(|plan| Disposition::of_plan(&plan)),
        [Disposition::Answered, Disposition::Unknown, Disposition::Refused],
        "a witness answers, one who holds nothing does not know, one who holds it and keeps it back refuses"
    );
    assert_eq!(saw_plan.utt.content.as_ref().map(|c| c.pred), Some(lingua::concepts::Concept::See), "its own sight is said as seen");

    // The same resident, asked by one it is not wary of, tells it as a report and not as its own sight.
    let (told_so, report) = who_told_by(&f, told, &claim, 0);
    assert_eq!(told_so, Telling::Told);
    let said = report.utt.content.as_ref().expect("a clause");
    assert_eq!((said.pred, said.neg), (lingua::concepts::Concept::Tell, false));
    assert_ne!(said.agent, lingua::say::Arg::Speaker, "the teller is not the speaker");
}

#[test]
fn two_conflicting_reports_are_told_as_two_reports_with_the_resident_apart_and_never_as_sight() {
    use crate::answers::sources::Telling;
    use crate::reply::Disposition;
    let mut f = Fix::new();
    let [witness, listener, rival, _, doer, victim] = six(&f);
    let (claim, now) = (a_deed(&f, doer, victim), f.sim.now());
    f.soc.minds.track_tellings(true);
    for &x in &[witness, listener, rival] {
        for &y in &[witness, listener, rival] {
            if x != y {
                f.soc.minds.adjust(x, y, 60, 0, 0);
            }
        }
    }
    f.soc.minds.learn_held(witness, know::Held::own(claim.clone(), world::Evidence::Witnessed, kernel::Unit::from_percent(95), now));
    f.soc.minds.tell_held(witness, listener, &claim, now);
    f.soc.minds.tell_held(rival, listener, &claim.not(), now);

    let (telling, plan) = who_told_by(&f, listener, &claim, 0);
    assert_eq!(telling, Telling::Told);
    assert_eq!(Disposition::of_plan(&plan), Disposition::Answered);
    let said = plan.utt.content.as_ref().expect("a clause");
    let link = said.link.as_ref().expect("two reports joined");
    assert_eq!((said.pred, said.neg), (lingua::concepts::Concept::Tell, false), "the first says it");
    assert_eq!((link.others.len(), link.others[0].pred, link.others[0].neg), (1, lingua::concepts::Concept::Tell, true), "the second denies it");
    assert!(crate::reply::Turn::of(vec![plan], 0, None, 0).parts.iter().all(|part| crate::reply::breach(part, Some(world::Evidence::Told)).is_none()));
}

fn count_counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { orders: true, turns: true, ..conversation_on() });
    f.life.set_lab(true);
    f
}

/// The keeper owns the counter's loaves. The grain helper counts the inn's coins instead.
fn count_balances(f: &mut Fix) -> (u32, u32, u32, u32, u32) {
    use crate::ledger::Account;
    let (visitor, host) = (f.visitor, f.host);
    let seller = f.things().ledger.coins(Account::Person(host));
    (f.life.chat.counters.sales, coins_of(f, visitor), seller, f.stock_of(visitor, Kind::Loaf), f.stock_of(host, Kind::Loaf))
}

#[test]
fn acknowledge_requires_coverage() {
    // The amount is not a purchase, whether or not it happens to match the standing offer.
    for (price, amount, assent) in [
        ("How much for two loaves?", "Two.", "Yes."),
        ("How much for one loaf?", "Two, please.", "I'll take two."),
        ("How much for two loaves?", "2.", "Two loaves, please."),
    ] {
        let mut f = count_counter();
        assert!(asked(&mut f, price).contains("coins"));
        let before = count_balances(&mut f);
        let (sales, buyer, seller, owned, shelf) = before;
        f.say(amount, Volume::Say, Some(f.host));
        let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).expect("a reply");
        assert!(p.before.information_only && p.before.binding.is_none(), "{amount}");
        assert!(matches!(p.dialogue, reply::Dialogue::Requote { requested: 2, .. }), "{:?}", p.dialogue);
        assert!(f.wait(14).iter().any(|s| cost_of(s) == Some(3)), "{price} / {amount}");
        assert_eq!(count_balances(&mut f), before);
        assert!(!f.life.take_deed_trace().iter().any(|t| matches!(t.deed, Deed::Sell { .. })));
        let index = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let offers = &f.life.chat.convs[index].open;
        assert!(matches!(offers.as_slice(), [q] if q.qty == 2 && q.coins == 3), "{offers:?}");
        let _ = asked(&mut f, assent);
        let paid = (sales + 1, buyer - 3, seller + 3, owned + 2, shelf - 2);
        assert_eq!(count_balances(&mut f), paid, "{assent}");
        let _ = asked(&mut f, "Yes.");
        assert_eq!(count_balances(&mut f), paid, "a second yes cannot pay again");
        assert_eq!(f.life.take_deed_trace().iter().filter(|t| matches!(t.deed, Deed::Sell { qty: 2, coins: 3, .. })
            && t.outcome == DeedOutcome::Applied).count(), 1);
    }
}

#[test]
fn acknowledge_requires_coverage_of_one_current_offer() {
    for case in ["changed", "empty", "another buyer", "conflict", "expired", "zero"] {
        let mut f = count_counter();
        assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
        let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let quote = f.life.chat.convs[ci].quote.unwrap();
        if case == "conflict" {
            f.life.chat.convs[ci].open.insert(0, Quote { qty: 1, ..quote });
        }
        if case == "expired" {
            f.sim.advance(STALE as u32 + 1);
            let at = f.host_stand();
            f.life.set_visitors(vec![Stand { who: f.visitor, ..at }], 0);
        }
        f.say(if case == "zero" { "0." } else { "Two." }, Volume::Say, Some(f.host));
        // Change the offer between hearing and the reply, when terms have to be checked again.
        if case == "empty" {
            let things = &mut f.things().things;
            let qty = things.get(quote.thing).unwrap().qty;
            things.consume(quote.thing, qty).unwrap();
        } else if matches!(case, "changed" | "another buyer") {
            let revised = if case == "changed" { Quote { coins: quote.coins + 1, ..quote } }
                else { Quote { asker: PersonId(f.visitor.0 + 1), ..quote } };
            f.life.chat.convs[ci].quote = Some(revised);
            f.life.chat.convs[ci].open = vec![revised];
        }
        let before = count_balances(&mut f);
        let visitor = f.visitor;
        let reply: Vec<_> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect();
        assert!(reply.iter().all(|s| s.plan.utt.act != Act::Accept && cost_of(s).is_none()), "{case}");
        if case != "zero" {
            assert!(reply.iter().any(|s| s.plan.utt.act == Act::Clarify), "{case}: {:?}", texts(reply));
        }
        assert_eq!(count_balances(&mut f), before, "{case}");
        assert!(!f.life.take_deed_trace().iter().any(|t| matches!(t.deed, Deed::Sell { .. })), "{case}");
    }
}

#[test]
fn acknowledge_requires_coverage_of_the_goods_and_stops_asking() {
    let mut f = count_counter();
    let before = count_balances(&mut f);
    let _ = asked(&mut f, "Hello.");
    let statement = asked(&mut f, "I was at the inn yesterday.");
    assert!(statement.contains("I see."), "{statement}");
    for line in ["Two.", "Two, please."] {
        let question = asked(&mut f, line);
        assert!(question.contains("Which one"), "{line} => {question}");
    }
    let end = asked(&mut f, "Two.");
    assert!(!end.contains('?') && end.to_lowercase().contains("news"), "{end}");
    assert_eq!(count_balances(&mut f), before);
    let mut f = count_counter();
    let (me, buyer) = (f.host, f.visitor);
    f.life.chat.turns.asked_quantity(me, buyer, f.sim.now(), 1, "How many loaves?", Some(Concept::Bread), (20, 40));
    let before = count_balances(&mut f);
    let price = asked(&mut f, "Two, please.");
    assert!(price.contains("3 coins"), "{price}");
    assert!(f.life.chat.turns.bound().iter().any(|q| q.topic == Some(Concept::Bread) && q.qty == 2 && q.unit.is_none()));
    assert_eq!(count_balances(&mut f), before);
    let mut f = count_counter();
    let (me, buyer) = (f.host, f.visitor);
    f.life.chat.turns.asked_quantity(me, buyer, f.sim.now(), 1, "How many bags of flour?", Some(Concept::Flour), (20, 40));
    let before = count_balances(&mut f);
    let _ = asked(&mut f, "Two bags.");
    assert!(f.life.chat.turns.bound().iter().any(|q| q.topic == Some(Concept::Flour) && q.qty == 2 && q.unit == Some(Concept::Bag)));
    assert_eq!(count_balances(&mut f), before);
}

#[test]
fn acknowledge_requires_coverage_for_the_addressed_buyer() {
    let mut f = count_counter();
    let (me, buyer) = (f.host, f.visitor);
    let other = PersonId(buyer.0 + 1);
    let at = f.host_stand();
    let near = |who| Stand { who, ..at };
    f.life.set_visitors(vec![near(buyer), near(other)], 0);
    assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
    let ci = f.life.chat.conv_of(me, buyer).unwrap();
    let original = f.life.chat.convs[ci].open.clone();
    let before = count_balances(&mut f);
    let id = f.life.chat.fresh_id();
    let u = Utter { id, speaker: other, from: near(other), text: "Two.".to_string(), volume: Volume::Say, to: Some(me) };
    let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
    f.life.say(u, &mut cx);
    let answers = f.wait(14);
    assert!(answers.iter().any(|s| s.utter.to == Some(other) && s.plan.utt.act == Act::Clarify));
    assert_eq!(f.life.chat.convs[ci].open, original);
    assert_eq!(count_balances(&mut f), before);
}

#[test]
fn quote_total_is_read_only() {
    use lingua::asked::QuoteAsk;
    use lingua::mcl::{legend, Ent, Message, Node, Role};
    // The local counter asks three for two. Use controlled stored totals to check that
    // neither the current asking price nor a rounded unit replaces the quoted total.
    for total in [4, 5, 3] {
        let mut f = count_counter();
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let c = &mut f.life.chat.convs[ci];
        let q = Quote { coins: total, ..c.quote.unwrap() };
        c.quote = Some(q);
        c.open = vec![q];
        c.anchor = interpret::Anchor::Price { stack: q.thing.0, qty: 2, coins: total };
        let (anchor, order) = (c.anchor, c.order);
        f.life.chat.set_keep_said(true);
        let before = count_balances(&mut f);
        let lot = format!("{total} coins for 2");
        let quantity = format!("for 2, at {total} coins in all");
        for (line, scope) in [
            ("How much is that altogether?", QuoteAsk::Total),
            ("What's the total now?", QuoteAsk::Total),
            ("How much each?", QuoteAsk::Unit),
            ("How many is that for?", QuoteAsk::Quantity),
        ] {
            let (words, qty, coins) = match scope {
                QuoteAsk::Unit if total == 4 => ("2 coins each for these 2", 1, 2),
                QuoteAsk::Quantity => (quantity.as_str(), 2, total),
                _ => (lot.as_str(), 2, total),
            };
            f.say(line, Volume::Say, Some(f.host));
            let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).expect(line);
            assert!(p.before.information_only && p.before.binding.is_none() && p.before.sale.is_none(), "{line}");
            assert_eq!(p.dialogue, reply::Dialogue::QuoteDetail { offer: q, scope }, "{line}");
            let (visitor, because) = (f.visitor, p.because);
            let answers: Vec<_> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor) && s.because == because).collect();
            let [reply] = answers.as_slice() else { panic!("{line}: {:?}", texts(answers)) };
            assert!(reply.utter.text.contains(words), "{line}: {}", reply.utter.text);
            assert_eq!(reply.plan.utt.act, Act::Assert);
            let content = reply.plan.utt.content.as_ref().unwrap();
            assert_eq!((content.pred, content.qty, content.coins), (Concept::Cost, Some(qty), Some(coins)));
            assert_eq!(quote_of(&reply.plan, f.host, visitor), None);
            let row = f.life.chat.take_said_rows().iter().filter_map(|r| crate::said_record::SaidRecord::decode(r))
                .find(|r| r.who == f.host && r.to == Some(visitor) && r.text == crate::said_record::text_print(&reply.utter.text)).expect(line);
            let [part] = row.parts.as_slice() else { panic!("{line}: {row:?}") };
            let message = Message::from_bytes(&part.message).unwrap();
            assert!(part.lost.is_empty() && message.validate().is_ok(), "{line}: {part:?}");
            let Node::Ev { concept, roles, .. } = &message.nodes[0] else { panic!("{line}") };
            assert_eq!(legend::name_of(*concept), "Cost");
            let role = |r| roles.iter().find(|(actual, _)| *actual == r).map(|(_, id)| &message.nodes[usize::from(id.0)]);
            assert!(matches!(role(Role::Theme), Some(Node::En(Ent::Desc { concept, count: Some(n), .. }))
                if legend::name_of(*concept) == "Bread" && u32::from(*n) == qty));
            assert_eq!(role(Role::Amount), Some(&Node::Nu { n: coins, coins: true }));
            let c = &f.life.chat.convs[ci];
            assert_eq!(c.last_said.as_ref().unwrap().1.utt, reply.plan.utt);
            let remembered = &c.last_parts.as_ref().unwrap().1;
            if qty == 1 {
                assert!(reply.delivered_parts.is_empty() && remembered.is_empty());
            } else {
                assert!(matches!(reply.delivered_parts.as_slice(), [(_, m)] if m == &message), "{line}");
                assert!(matches!(remembered.as_slice(), [plan] if plan.utt == reply.plan.utt), "{line}");
            }
            assert_eq!(c.quote, Some(q));
            assert_eq!(c.open, [q]);
            assert_eq!((c.anchor, c.order), (anchor, order), "{line}");
            assert_eq!(count_balances(&mut f), before);
            assert!(f.life.take_deed_trace().is_empty(), "{line}");
        }
        // Only the real price is eligible for settlement at this counter.
        if total == 3 {
            let (sales, buyer, seller, owned, shelf) = before;
            let _ = asked(&mut f, "Yes.");
            assert_eq!(count_balances(&mut f), (sales + 1, buyer - total, seller + total, owned + 2, shelf - 2));
            assert_eq!(f.life.take_deed_trace().iter().filter(|t| matches!(t.deed, Deed::Sell { qty: 2, coins: 3, .. })
                && t.outcome == DeedOutcome::Applied).count(), 1);
        }
    }
}

#[test]
fn quote_total_is_read_only_and_rejects_lost_ground() {
    for case in ["expired", "closed", "changed", "different lot", "another buyer", "another seller", "empty", "several", "lost focus", "zero"] {
        let mut f = count_counter();
        assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
        let ci = f.life.chat.conv_of(f.host, f.visitor).unwrap();
        let q = f.life.chat.convs[ci].quote.unwrap();
        match case {
            "expired" => {
                f.sim.advance(STALE as u32 + 1);
                let at = f.host_stand();
                f.life.set_visitors(vec![Stand { who: f.visitor, ..at }], 0);
            }
            "several" => f.life.chat.convs[ci].open.insert(0, Quote { qty: 1, ..q }),
            "zero" => {
                let c = &mut f.life.chat.convs[ci];
                let empty = Quote { qty: 0, ..q };
                c.quote = Some(empty);
                c.open = vec![empty];
                c.anchor = interpret::Anchor::Price { stack: q.thing.0, qty: 0, coins: q.coins };
            }
            _ => {}
        }
        f.say("How much each?", Volume::Say, Some(f.host));
        if !matches!(case, "expired" | "several" | "zero") {
            let p = f.life.chat.pending.iter().find(|p| p.me == f.host && p.speaker == f.visitor).expect(case);
            assert!(matches!(p.dialogue, reply::Dialogue::QuoteDetail { offer, .. } if offer == q), "{case}");
            // Between hearing and delivery the question must lose its licence to use the old price.
            match case {
                "empty" => {
                    let things = &mut f.things().things;
                    let qty = things.get(q.thing).unwrap().qty;
                    things.consume(q.thing, qty).unwrap();
                }
                "closed" => f.life.chat.convs[ci].closed = true,
                "lost focus" => f.life.chat.convs[ci].anchor = interpret::Anchor::News,
                _ => {
                    let revised = match case {
                        "changed" => Quote { coins: q.coins + 1, ..q },
                        "different lot" => Quote { qty: 1, ..q },
                        "another buyer" => Quote { asker: PersonId(f.visitor.0 + 1), ..q },
                        "another seller" => Quote { me: PersonId(f.host.0 + 1), ..q },
                        _ => unreachable!(),
                    };
                    let c = &mut f.life.chat.convs[ci];
                    c.quote = Some(revised);
                    c.open = vec![revised];
                    c.anchor = interpret::Anchor::Price { stack: revised.thing.0, qty: u32::from(revised.qty), coins: revised.coins };
                }
            }
        }
        let before = count_balances(&mut f);
        let visitor = f.visitor;
        let reply: Vec<_> = f.wait(14).into_iter().filter(|s| s.utter.to == Some(visitor)).collect();
        assert!(reply.iter().all(|s| s.plan.utt.act != Act::Accept && cost_of(s).is_none()), "{case}");
        if case != "closed" {
            assert!(reply.iter().any(|s| s.plan.utt.act == Act::Clarify), "{case}: {:?}", texts(reply));
        }
        assert_eq!(count_balances(&mut f), before, "{case}");
        assert!(f.life.take_deed_trace().is_empty(), "{case}");
    }
}
