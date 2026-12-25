//! The order held through a sale (NT8, switch `orders`): the short lines of a correction and of a payment bind to it.
use super::*;
use crate::ledger::Account;
use crate::sale_order::{Order, Stage};

/// The visitor with coins at the keeper's counter, orders on.
fn buyer() -> Fix {
    let mut f = at_the_counter(1);
    let organic = crate::features::Organic { orders: true, ..conversation_on() };
    f.life.set_organic(organic);
    let visitor = f.visitor;
    f.things().ledger.mint(Account::Person(visitor), 40, 0);
    f
}

/// The buyer after "Do you have bread?" and "How much is it?", and the price said.
fn priced() -> (Fix, u32) {
    let mut f = buyer();
    let _ = tell_host(&mut f, "Do you have bread?");
    let price = tell_host(&mut f, "How much is it?").iter().find_map(cost_of).expect("a price");
    (f, price)
}

fn order(f: &Fix) -> Option<Order> {
    f.life.chat.convs.iter().find_map(|c| c.order)
}

#[test]
fn a_measure_of_a_good_is_the_good() {
    // ale and soup are words of the world's files
    let mut f = buyer();
    f.life.set_organic(crate::features::Organic::all());
    f.life.chat.set_lab(true);
    for line in ["A cup of your ale, please.", "A bowl of your soup, please."] {
        let _ = tell_host(&mut f, line);
        let trace = f.life.chat.take_lab().into_iter().find(|r| r.listener == f.host && r.text == line).expect("heard");
        let c = trace.analysis.readings.first().and_then(|r| r.utt.content.as_ref()).expect("read");
        assert!(c.pred == Concept::Have && matches!(c.agent, Arg::Speaker | Arg::None), "{line}: {c:?}");
        assert!(!matches!(c.thing, Arg::Thing { concept: Concept::Cup | Concept::Bowl, .. }), "{line}: {:?}", c.thing);
    }
}

#[test]
fn a_cup_is_not_borrowed_when_ale_is_meant() {
    let mut f = buyer();
    let said = asked(&mut f, "A cup of your ale, please.");
    assert!(!said.contains("lend"), "{said}");
}

#[test]
fn make_it_two_changes_the_count_of_the_open_order() {
    let (mut f, _) = priced();
    assert_eq!(order(&f).map(|o| (o.qty, o.stage)), Some((1, Stage::Quoted)));
    let spoken = tell_host(&mut f, "Make it two.");
    assert!(spoken.iter().any(|s| cost_of(s).is_some()), "the price of two is said: {:?}", texts(spoken));
    assert_eq!(order(&f).map(|o| o.qty), Some(2));
}

#[test]
fn deal_takes_the_open_quote() {
    let (mut f, price) = priced();
    let visitor = f.visitor;
    let (loaves, coins) = (f.stock_of(visitor, Kind::Loaf), coins_of(&mut f, visitor));
    let _ = tell_host(&mut f, "Deal.");
    assert_eq!(f.stock_of(visitor, Kind::Loaf), loaves + 1);
    assert_eq!(coins_of(&mut f, visitor), coins - price);
    assert!(matches!(order(&f).map(|o| o.stage), Some(Stage::Agreed | Stage::Paid)));
}

#[test]
fn here_are_the_coins_pays_the_agreed_sum() {
    let (mut f, price) = priced();
    let visitor = f.visitor;
    let coins = coins_of(&mut f, visitor);
    let _ = tell_host(&mut f, "Deal. Here are the coins.");
    assert_eq!(coins_of(&mut f, visitor), coins - price);
    // the coins offered again after the payment take nothing more
    let _ = tell_host(&mut f, "Here are the coins.");
    assert_eq!(coins_of(&mut f, visitor), coins - price);
    assert_eq!(order(&f).map(|o| o.stage), Some(Stage::Paid));
}

#[test]
fn with_the_switch_off_no_order_is_held() {
    let mut f = buyer();
    let organic = conversation_on();
    f.life.set_organic(organic);
    let _ = tell_host(&mut f, "Do you have bread?");
    let _ = tell_host(&mut f, "How much is it?");
    assert_eq!(order(&f), None);
}

#[test]
fn a_sum_of_coins_is_a_bid_and_no_count() {
    let (mut f, _) = priced();
    let _ = tell_host(&mut f, "I will give you one coin.");
    assert_eq!(order(&f).map(|o| (o.qty, o.stage)), Some((1, Stage::Countered)));
}
