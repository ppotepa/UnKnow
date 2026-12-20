//! Tests of deals: exchanges of goods and coins, and what each side may refuse.

use super::*;

/// Edda keeps two coats; the buyer holds 50 coins.
pub(super) fn shop() -> Society {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Coat, 2);
    soc.goods[YOU.index()].coins = 50;
    soc.trades[EDDA.index()] = "tailor".to_string();
    soc
}

/// The buyer offers `coins` for one coat; Edda decides with the given outcome.
pub(super) fn buy(soc: &mut Society, coins: u32, outcome: Outcome) -> Vec<Done> {
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Coat, count: 1, coins };
    let offer = mv(Act::Offer, Tone::Plain, None);
    let mut t = calm(3);
    let moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: Some(deal) };
    let s = soc.situation(EDDA, offer.clone(), read(&offer, false, 0), Weight { power: 0, resistance: 0 }, outcome, &moment);
    let ops = Rules.decide(&s);
    apply(&ops, &s, &mut soc.book(&mut t), NOW)
}

#[test]
fn a_purchase_moves_the_coins_and_the_item_the_same_way_twice() {
    let price = ask(Item::Coat, 1, 2, Relation::STRANGER, Tension::ZERO).unwrap();
    let run_once = || {
        let mut soc = shop();
        let done = buy(&mut soc, price, Outcome::Holds);
        (soc.hash(), ops_of(&done), soc.goods[YOU.index()], soc.goods[EDDA.index()])
    };
    let (hash, ops, mine, hers) = run_once();
    assert!(ops.contains(&Op::Give { from: EDDA, to: YOU, item: Item::Coat, n: 1 }), "{ops:?}");
    assert_eq!((mine.count(Item::Coat), mine.coins), (1, 50 - price));
    assert_eq!((hers.count(Item::Coat), hers.coins), (1, price));
    assert_eq!(run_once().0, hash);
}

/// Runs a bargain through the public talk entry point.
pub(super) fn exchange_deal(soc: &mut Society, deal: Deal) -> Exchange {
    let mut t = calm(soc.people.len());
    let mut moment = Moment { now: NOW, seed: 7, mood: Tension::ZERO, place: PlaceId(0), tension: &mut t, near: &[], deal: Some(deal) };
    soc.exchange(&mut Rules, &mut Talk::new(), mv(Act::Offer, Tone::Plain, None), &mut moment).unwrap()
}

#[test]
fn public_exchange_rejects_a_buyer_who_cannot_pay() {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Bread, 1);
    let before_seller = soc.goods[EDDA.index()];
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(soc.goods[EDDA.index()], before_seller);
    assert_eq!(soc.goods[YOU.index()], Holdings::default());
    assert!(ex.done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
}

#[test]
fn public_exchange_rejects_missing_stock_without_transfer() {
    let mut soc = society(3);
    soc.goods[YOU.index()].coins = 50;
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[EDDA.index()].coins, 0);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 0);
}

#[test]
fn public_exchange_rejects_an_invalid_or_full_destination() {
    let mut full = society(3);
    full.goods[EDDA.index()].add(Item::Bread, 1);
    full.goods[YOU.index()].coins = 50;
    full.goods[YOU.index()].counts[Item::Bread as usize] = u16::MAX;
    let before = full.goods.clone();
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut full, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(full.goods, before);

    let mut invalid = society(3);
    invalid.goods[EDDA.index()].add(Item::Bread, 1);
    invalid.goods[YOU.index()].coins = 50;
    let before = invalid.goods.clone();
    let deal = Deal { seller: EDDA, buyer: PersonId(99), item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut invalid, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Refuse));
    assert_eq!(invalid.goods, before);
}

#[test]
fn public_exchange_moves_goods_and_money_once() {
    let mut soc = society(3);
    soc.goods[EDDA.index()].add(Item::Bread, 2);
    soc.goods[YOU.index()].coins = 50;
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let ex = exchange_deal(&mut soc, deal);
    assert_eq!(ex.reply().map(|r| r.0), Some(Act::Accept));
    assert_eq!((soc.goods[EDDA.index()].count(Item::Bread), soc.goods[EDDA.index()].coins), (1, 20));
    assert_eq!((soc.goods[YOU.index()].count(Item::Bread), soc.goods[YOU.index()].coins), (1, 30));
}

#[test]
fn a_deal_cannot_be_interleaved_with_another_payment_or_duplicated() {
    let deal = Deal { seller: EDDA, buyer: YOU, item: Item::Bread, count: 1, coins: 20 };
    let run = |ops: &[Op]| {
        let mut soc = society(3);
        soc.goods[EDDA.index()].add(Item::Bread, 1);
        soc.goods[YOU.index()].coins = 50;
        let offer = Move { actor: EDDA, target: YOU, act: Act::Offer, tone: Tone::Plain, topic: None };
        let mut tension = calm(3);
        let mut s = facing(&soc, YOU, offer, Outcome::Yields, &mut tension);
        s.deal = Some(deal);
        let done = apply(ops, &s, &mut soc.book(&mut tension), NOW);
        (soc, done)
    };
    let transaction = Op::Give { from: EDDA, to: YOU, item: Item::Bread, n: 1 };
    let payment = Op::Pay { from: YOU, to: EDDA, n: 20 };
    let theft = Op::Pay { from: YOU, to: TOM, n: 50 };
    let accept = Op::Say { act: Act::Accept, tone: Tone::Plain, topic: None };

    let (soc, done) = run(&[transaction.clone(), theft, payment.clone(), accept.clone()]);
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[TOM.index()].coins, 0);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 1);
    assert!(done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
    assert!(done.iter().any(|d| d.op == Op::Say { act: Act::Refuse, tone: Tone::Plain, topic: None }));

    let (soc, done) = run(&[transaction.clone(), transaction, payment, accept]);
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[YOU.index()].count(Item::Bread), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Bread), 1);
    assert!(done.iter().filter(|d| matches!(d.op, Op::Give { .. } | Op::Pay { .. })).all(|d| d.note == Note::Dropped));
}

#[test]
fn ordinary_transfers_to_a_full_destination_leave_both_sides_unchanged() {
    let mut soc = society(3);
    soc.goods[YOU.index()].add(Item::Hide, 1);
    soc.goods[EDDA.index()].add(Item::Hide, u16::MAX);
    soc.goods[YOU.index()].coins = 1;
    soc.goods[EDDA.index()].coins = u32::MAX;
    let before = soc.goods.clone();
    let mut tension = calm(3);
    let mut moment = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let done = soc.alone(YOU, &[
        Op::Give { from: YOU, to: EDDA, item: Item::Hide, n: 1 },
        Op::Pay { from: YOU, to: EDDA, n: 1 },
    ], &mut moment);
    assert!(done.iter().all(|d| d.note == Note::Dropped));
    assert!(soc.goods == before);
}

#[test]
fn ordinary_gifts_still_apply_outside_a_deal() {
    let mut soc = society(3);
    soc.goods[YOU.index()].add(Item::Hide, 1);
    let mut tension = calm(3);
    let mut moment = Moment { now: NOW, seed: 1, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
    let done = soc.alone(YOU, &[Op::Give { from: YOU, to: EDDA, item: Item::Hide, n: 1 }], &mut moment);
    assert_eq!(done[0].note, Note::Done);
    assert_eq!(soc.goods[YOU.index()].count(Item::Hide), 0);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Hide), 1);
}

#[test]
fn a_distrusted_buyer_is_refused() {
    let mut soc = shop();
    soc.minds.adjust(EDDA, YOU, 40, -30, -60);
    let ops = ops_of(&buy(&mut soc, 50, Outcome::Yields));
    assert!(ops.contains(&Op::Say { act: Act::Refuse, tone: Tone::Firm, topic: None }), "{ops:?}");
    assert_eq!(soc.goods[YOU.index()].coins, 50);
    assert_eq!(soc.goods[EDDA.index()].count(Item::Coat), 2);
}

#[test]
fn a_friend_gets_a_price_a_stranger_does_not() {
    let friend = Relation { familiarity: 60, liking: 50, trust: 40 };
    let theirs = ask(Item::Coat, 1, 2, friend, Tension::ZERO).unwrap();
    let mut strange = shop();
    buy(&mut strange, theirs, Outcome::Holds);
    assert_eq!(strange.goods[YOU.index()].count(Item::Coat), 0);
    let mut close = shop();
    close.minds.adjust(EDDA, YOU, 60, 50, 40);
    buy(&mut close, theirs, Outcome::Holds);
    assert_eq!(close.goods[YOU.index()].count(Item::Coat), 1);
    // A good contest moves even a stranger part of the way.
    let mut haggled = shop();
    buy(&mut haggled, theirs, Outcome::Yields);
    assert_eq!(haggled.goods[YOU.index()].count(Item::Coat), 1);
}
