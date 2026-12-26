use super::*;

#[test]
fn a_resident_quotes_and_sells_the_places_stock_only_while_working_there_inside() {
    use crate::ledger::Account;
    let mut f = Fix::new();
    let (host, inn, visitor) = (f.host, f.inn, f.visitor);
    // The counter's loaves belong to the place itself.
    let loaf = {
        let l = f.things();
        let loaf = l.things.ids().into_iter().find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && l.things.get(i).is_some_and(|t| matches!(t.at, At::On(_))))).unwrap();
        l.things.set_owner(loaf, Owner::Place(inn)).unwrap();
        loaf
    };
    let qty = f.things().things.get(loaf).unwrap().qty;
    let mut stands = resident_stands(&f.sim);
    stands.push(Stand { who: visitor, ..stands[host.index()] });
    let stock = |f: &mut Fix, stands: &[Stand], who: PersonId| {
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: f.life.needs.as_ref(), living: f.life.living.as_ref(), projects: &f.life.projects, stands: stands.to_vec(), quote: None, requests: &[] };
        crate::reply::own_things(&g, who, Kind::Loaf).iter().map(|m| u32::from(m.1)).sum::<u32>()
    };
    // The host works at the inn and stands in it: the stock is quotable.
    let mut here = stands.clone();
    here[host.index()].place = Some(inn);
    assert_eq!(stock(&mut f, &here, host), u32::from(qty));
    // Outdoors, or standing in another room, the same host quotes none of it.
    let mut away = here.clone();
    away[host.index()].place = None;
    assert_eq!(stock(&mut f, &away, host), 0);
    // Someone who works elsewhere, standing in the inn, quotes none of it either.
    let other = (0..f.sim.world().people.len() as u32).map(PersonId).find(|&p| f.sim.world().people[p.index()].work != inn).unwrap();
    let mut guest = here.clone();
    guest[other.index()].place = Some(inn);
    assert_eq!(stock(&mut f, &guest, other), 0);
    // A sale outside refuses and changes nothing; inside it moves the goods and pays the place.
    let world = f.sim.world().clone();
    let coins = f.things().ledger.coins(Account::Person(visitor));
    {
        let l = f.life.living.as_mut().unwrap();
        assert!(!crate::reply::sell_from_place(l, &world, &away, loaf, 1, host, visitor, 2, 0));
        assert_eq!((l.things.get(loaf).unwrap().qty, l.ledger.coins(Account::Place(inn))), (qty, 0));
        assert!(crate::reply::sell_from_place(l, &world, &here, loaf, 1, host, visitor, 2, 0));
        assert_eq!(l.ledger.coins(Account::Place(inn)), 2);
        assert_eq!(l.ledger.coins(Account::Person(visitor)), coins - 2);
        assert_eq!(l.things.get(loaf).unwrap().qty, qty - 1);
        assert!(l.things.held_by(visitor).iter().any(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf && t.owner == Owner::Person(visitor))));
        l.reconcile().unwrap();
    }
}

#[test]
fn two_listeners_with_different_words_understand_one_line_differently() {
    let mut f = Fix::new();
    f.sim.advance(2 * 3600);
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
    let all: Vec<Concept> = Concept::ALL.to_vec();
    let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
    let mut chat = Chat::new();
    chat.set_vocab(a, &all, &all);
    chat.set_vocab(b, &without, &without);
    let mut replies = Vec::new();
    for who in [a, b] {
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
        let u = Utter { id: chat.fresh_id(), speaker: f.visitor, from: me, text: "Can I borrow your axe until tomorrow?".into(), volume: Volume::Say, to: Some(who) };
        let d = chat.say(u, f.sim.now(), &g);
        let mine = d.iter().find(|d| d.listener == who).unwrap();
        assert_eq!(mine.reach, Reach::Responding);
        let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), requests: &[], stands: stands.clone(), minds: None };
        let out = chat.tick(f.sim.now().plus(30), &mut gm);
        replies.push(out.into_iter().next().expect("a reply").0);
    }
    // One reads a loan request and answers about the axe; the other asks what was meant.
    assert_ne!(replies[0].plan.utt.act, Act::Clarify);
    assert_eq!(replies[1].plan.utt.act, Act::Clarify);
}

#[test]
fn a_word_heard_understood_three_times_is_learnt() {
    let mut f = Fix::new();
    let host = f.host;
    let all: Vec<Concept> = Concept::ALL.to_vec();
    let without: Vec<Concept> = all.iter().copied().filter(|c| *c != Concept::Axe).collect();
    f.life.chat.set_vocab(host, &without, &without);
    for _ in 0..3 {
        f.ask_host("Do you have an axe?");
    }
    let v = f.life.chat.vocab.get(&host.0).unwrap();
    assert!(v.knows.contains(&Concept::Axe));
    assert!(!v.says.contains(&Concept::Axe));
    assert_eq!(f.life.chat().counters().learnt, 1);
}

#[test]
fn the_price_of_bread_a_resident_does_not_hold_is_not_unknown() {
    let mut f = Fix::new();
    // The host holds bread: the price is given.
    let (_, s) = f.ask_host("How much is the bread?");
    assert_eq!(only(s).utter.text, "The bread costs 2 coins.");
    // A thing the host does not hold, named by the language: "I don't have ...", not "I don't know."
    let (_, s) = f.ask_host("How much is the axe?");
    let s = only(s);
    assert_eq!(s.utter.text, "I don't have axes.");
}

#[test]
fn can_i_have_bread_is_the_price_not_a_refusal() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let (_, s) = f.ask_host("Can I have some bread?");
    let s = only(s);
    assert_ne!(s.plan.utt.act, Act::Refuse);
    assert!(s.utter.text.contains("bread"), "{}", s.utter.text);
}

#[test]
fn the_name_told_is_told_back() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let (_, s) = f.ask_host("My name is Ada.");
    let _ = only(s);
    let (_, s) = f.ask_host("What is my name?");
    let said = only(s).utter.text;
    assert!(said.contains("Ada"), "{said}");
    let mut g = Fix::new();
    g.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let (_, s) = g.ask_host("What is my name?");
    assert_eq!(only(s).utter.text, "I don't know your name.");
}

#[test]
fn the_trade_told_is_told_back() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let (_, s) = f.ask_host("I am a cook.");
    let _ = only(s);
    let (_, s) = f.ask_host("What do I do for a living?");
    let said = only(s).utter.text;
    assert!(said.contains("cook"), "{said}");
}

#[test]
fn only_a_short_purse_can_explain_a_loan_refusal() {
    use crate::ledger::Account;
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    let host = f.host;
    let held = f.things().ledger.coins(Account::Person(host));
    assert!(held >= 10);
    for requested in [10, held, held + 1] {
        let (_, s) = f.ask_host(&format!("Lend me {requested} coins."));
        let s = only(s);
        assert_eq!(s.plan.utt.act, Act::Refuse);
        let reason = s.plan.utt.content.as_ref().unwrap().reason.as_deref();
        assert_eq!(reason.and_then(|c| c.coins), (held < requested).then_some(held));
        assert_eq!(s.utter.text.contains("because"), held < requested, "{}", s.utter.text);
        assert_eq!(f.things().ledger.coins(Account::Person(host)), held);
    }
}

#[test]
fn taking_the_cheaper_one_with_nothing_to_compare_asks_which() {
    let mut f = Fix::new();
    f.life.set_speech_mode(crate::organic::SpeechMode::Organic);
    f.ask_host("How much is the axe?");
    let (_, s) = f.ask_host("I will take the cheaper one.");
    let s = only(s);
    assert_eq!(s.plan.utt.act, Act::Clarify);
    assert_eq!(s.utter.text, "Which one do you mean?");
}

#[test]
fn flour_is_not_the_inns_grain_and_cannot_price_or_sell_it() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    let stock = grain_of(&mut f, host);
    assert!(stock > 0);
    let (_, s) = f.ask_host("Do you have flour?");
    let have = only(s);
    let c = have.plan.utt.content.as_ref().unwrap();
    assert_eq!((c.pred, c.neg), (Concept::Have, true));
    assert!(matches!(c.thing, Arg::Thing { concept: Concept::Flour, .. }));
    let (_, s) = f.ask_host("How much is it?");
    assert!(cost_of(&only(s)).is_none());
    f.ask_host("I'll take it.");
    assert_eq!(grain_of(&mut f, host), stock);
    assert_eq!(grain_of(&mut f, visitor), 0);
    assert_eq!(f.life.chat.counters().sales, 0);
}

#[test]
fn t22_grain_how_much_end_to_end() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    assert_eq!(quoted(&mut f), reply::GRAIN_UNIT);
    let before = grain_of(&mut f, host);
    let (_, s) = f.ask_host("I'll take it");
    let sale = only(s);
    assert_eq!(sale.plan.utt.act, Act::Accept);
    assert_eq!(grain_of(&mut f, visitor), 1);
    assert_eq!(grain_of(&mut f, host), before - 1);
    assert_eq!((coins_of(&mut f, visitor), coins_of(&mut f, host)), (v0 - 3, h0 + 3));
    f.things().reconcile().unwrap();
}

/// 5L5: the reader's records of what was spoken of, through a conversation that is live.
#[test]
fn the_cheaper_one_is_the_bread_not_the_newest_quote() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    assert_eq!(cost_of(&only(f.ask_host("How much is the bread?").1)), Some(2));
    f.ask_host("Do you have grain?");
    // the price of one measure, as "How much is it?" gets after the same answer (`quoted`), not of all that is held
    assert_eq!(cost_of(&only(f.ask_host("How much?").1)), Some(reply::GRAIN_UNIT));
    let sale = only(f.ask_host("I'll take the cheaper one.").1);
    assert_eq!(sale.plan.utt.act, Act::Accept);
    let sold = sale.plan.utt.content.as_ref().map(|c| c.thing.clone());
    assert!(matches!(sold, Some(Arg::Thing { concept: Concept::Bread, .. })), "the bread is sold: {sold:?}");
    assert_eq!(coins_of(&mut f, visitor), v0 - 2);
    let _ = (host, h0);
    f.things().reconcile().unwrap();
}

#[test]
fn t32_two_offers_yes_asks_which_no_transfer() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    quoted(&mut f);
    let (_, s) = f.ask_host("How much is the bread?");
    assert!(cost_of(&only(s)).is_some());
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    let (_, s) = f.ask_host("Yes");
    let ask = only(s);
    assert_eq!(ask.plan.utt.act, Act::Clarify);
    assert_eq!(ask.plan.utt.content.as_ref().map(|c| c.thing.clone()), Some(Arg::Asked));
    assert_eq!(ask.utter.text, "Which one do you mean?");
    assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
    // Both offers are still open: nothing was dropped by the question.
    assert_eq!(f.life.chat().convs[0].open.len(), 2);
}

#[test]
fn t33_counter_offer_below_floor_moves_nothing() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    assert_eq!(quoted(&mut f), 3);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    let (_, s) = f.ask_host("How about 1 coin?");
    let r = only(s);
    // met halfway, never under the floor of two: a new price, not a sale
    assert_eq!(cost_of(&r), Some(2));
    assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0, v0, 0));
}

#[test]
fn too_much_lowers_by_a_bounded_step_then_holds() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    assert_eq!(quoted(&mut f), 3);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    let (_, s) = f.ask_host("That is too expensive");
    assert_eq!(cost_of(&only(s)), Some(2));
    let (_, s) = f.ask_host("Too much");
    assert_eq!(cost_of(&only(s)), Some(2), "at the floor the seller holds");
    assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor)), (h0, v0));
    // the lowered price stands when the buyer takes it
    let (_, s) = f.ask_host("OK, deal");
    assert_eq!(only(s).plan.utt.act, Act::Accept);
    assert_eq!((coins_of(&mut f, host), coins_of(&mut f, visitor), grain_of(&mut f, visitor)), (h0 + 2, v0 - 2, 1));
}

#[test]
fn counter_offer_accepted_moves_both_atomically() {
    let mut f = grain_fix();
    let (host, visitor) = (f.host, f.visitor);
    assert_eq!(quoted(&mut f), 3);
    let (h0, v0) = (coins_of(&mut f, host), coins_of(&mut f, visitor));
    let (_, s) = f.ask_host("How about 2 coins?");
    assert_eq!(only(s).plan.utt.act, Act::Accept);
    assert_eq!(coins_of(&mut f, visitor), v0 - 2);
    let _ = (host, h0);
    assert_eq!(grain_of(&mut f, visitor), 1);
    f.things().reconcile().unwrap();
    // a buyer without the coins gets no grain and loses none
    let mut g = grain_fix();
    let v = g.visitor;
    let (have, inn) = (coins_of(&mut g, v), g.inn);
    g.things().ledger.pay(crate::ledger::Account::Person(v), crate::ledger::Account::Place(inn), have, 0).unwrap();
    quoted(&mut g);
    let (_, s) = g.ask_host("How about 3 coins?");
    assert_ne!(only(s).plan.utt.act, Act::Accept);
    assert_eq!((coins_of(&mut g, v), grain_of(&mut g, v)), (0, 0));
}

#[test]
fn quantity_answer_is_admitted_belief() {
    use crate::admit::stock_key;
    use know::state::Stability;
    let mut f = grain_fix();
    let host = f.host;
    // no belief: "I don't know"
    let (_, s) = f.ask_host("How much wheat do you have?");
    assert_eq!(only(s).plan.certainty, Certainty::DontKnow);
    // a stale belief of four is said as four, though six lie there
    let now = f.sim.now();
    let old = GameTime(now.0.saturating_sub(3 * GameTime::DAY));
    f.soc.minds.observe_state(host, stock_key(Kind::Grain, host.0), 4, old, old, Stability::Mutable);
    let (_, s) = f.ask_host("How much wheat do you have?");
    let said = only(s);
    let c = said.plan.utt.content.as_ref().expect("a claim");
    assert_eq!((said.plan.utt.act, c.pred, c.qty, c.neg), (Act::Assert, Concept::Have, Some(4), false));
    assert_eq!(said.plan.certainty, Certainty::Sure);
}

#[test]
fn the_same_stock_belief_cannot_sell_a_lot_that_left_the_inn() {
    use crate::admit::stock_key;
    use know::state::Stability;

    let mut previous_reading = None;
    for available in [true, false] {
        let mut f = grain_fix();
        let (host, buyer) = (f.host, f.visitor);
        f.life.chat.set_lab(true);
        let now = f.sim.now();
        let old = GameTime(now.0.saturating_sub(3 * GameTime::DAY));
        f.soc.minds.observe_state(host, stock_key(Kind::Grain, host.0), 4, old, old, Stability::Mutable);
        let reading = only(f.ask_host("How much wheat do you have?").1);
        let claim = reading.plan.utt.content.as_ref().expect("a stock claim");
        assert_eq!((claim.pred, claim.qty, claim.neg), (Concept::Have, Some(4), false));
        assert!(!reading.delivered_parts.is_empty());
        if let Some(expected) = &previous_reading {
            assert_eq!(&reading.delivered_parts, expected);
        }
        previous_reading = Some(reading.delivered_parts);

        assert_eq!(cost_of(&only(f.ask_host("How much is it?").1)), Some(reply::GRAIN_UNIT));
        let conversation = f.life.chat.conv_of(host, buyer).unwrap();
        let quote = f.life.chat.convs[conversation].quote.expect("an open price");
        if !available {
            let other = PersonId((host.0 + 1) % 16);
            assert_ne!(other, buyer);
            let items = &mut f.things().things;
            items.set_owner(quote.thing, Owner::Person(other)).unwrap();
            items.move_to(quote.thing, At::Held(other)).unwrap();
        }
        let (seller_coins, buyer_coins) = (coins_of(&mut f, host), coins_of(&mut f, buyer));
        let sales = f.life.chat.counters().sales;
        f.ask_host("I'll take it.");
        let operations = f.life.take_deed_trace();
        let applied: Vec<_> = operations.iter().filter(|op| {
            op.outcome == DeedOutcome::Applied && matches!(op.deed, Deed::Sell { .. })
        }).collect();
        let sold = u32::from(available);
        assert_eq!(applied.len(), sold as usize);
        assert_eq!(f.life.chat.counters().sales, sales + sold);
        assert_eq!(grain_of(&mut f, buyer), sold);
        assert_eq!(coins_of(&mut f, host), seller_coins + sold * reply::GRAIN_UNIT);
        assert_eq!(coins_of(&mut f, buyer), buyer_coins - sold * reply::GRAIN_UNIT);
        f.things().reconcile().unwrap();
    }
}

#[test]
fn answer_owed_to_another_survives_a_new_line() {
    // L4: b asks a; before a answers, a greets b. The greeting supersedes b's reply to a, not
    // the answer a owes b.
    let f = Fix::new();
    let (a, b) = (PersonId(0), PersonId(1));
    let stands = vec![
        Stand::outdoors(a, Pos::new(11, 10)),
        Stand::outdoors(b, Pos::new(12, 10)),
    ];
    let all: Vec<Concept> = Concept::ALL.to_vec();
    let run = |mode: SpeechMode| {
        let mut chat = Chat::new();
        chat.set_mode(mode);
        chat.set_vocab(a, &all, &all);
        chat.set_vocab(b, &all, &all);
        let g = Ground { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), stands: stands.clone(), quote: None, requests: &[] };
        let qid = chat.fresh_id();
        let ask = Utter { id: qid, speaker: b, from: stands[1], text: "Do you have bread?".into(), volume: Volume::Say, to: Some(a) };
        chat.say(ask, f.sim.now(), &g);
        assert!(chat.pending.iter().any(|p| p.me == a && p.speaker == b), "a owes b an answer");
        let hello = Utter { id: chat.fresh_id(), speaker: a, from: stands[0], text: "Hello".into(), volume: Volume::Say, to: Some(b) };
        chat.say(hello, f.sim.now(), &g);
        let kept = chat.pending.iter().any(|p| p.me == a && p.speaker == b && p.because == qid);
        let mut gm = GroundMut { sim: &f.sim, soc: &f.soc, needs: None, living: None, projects: f.life.projects(), requests: &[], stands: stands.clone(), minds: None };
        let out = chat.tick(f.sim.now().plus(30), &mut gm);
        (kept, out.iter().any(|(s, _)| s.utter.speaker == a && s.because == qid))
    };
    assert_eq!(run(SpeechMode::Organic), (true, true), "the answer is still owed, and given");
    // The old mode is as it was: the newer line of the conversation takes the waiting reply.
    assert_eq!(run(SpeechMode::Old), (false, false));
}
