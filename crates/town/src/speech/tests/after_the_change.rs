//! What the talk does when the world or the talk has moved on since the price was said (cards F240 and F243, controls
//! O05.04, O09.07, O09.10, O03.09): an acceptance after the stock is gone moves neither bread nor coins, and a request to
//! hear a reply again or plainer, said after a sale, does no second deed.

use super::*;
use crate::ledger::Account;

fn counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f.life.set_lab(true);
    f
}

/// Every loaf in town taken away, as `inn_stock::inn_with` does.
fn no_loaves(f: &mut Fix) {
    let l = f.things();
    let all: Vec<ThingId> = l.things.ids().into_iter().filter(|&id| l.things.get(id).is_some_and(|t| t.kind == Kind::Loaf && t.qty > 0)).collect();
    assert!(!all.is_empty(), "there was bread to take away");
    for id in all {
        let qty = l.things.get(id).map_or(0, |t| t.qty);
        l.things.consume(id, qty).expect("a loaf taken away");
    }
}

fn sold(f: &mut Fix) -> bool {
    f.life.take_deed_trace().iter().any(|t| matches!(t.deed, Deed::Sell { .. }) && t.outcome == DeedOutcome::Applied)
}

/// The price is said, then the stock changes, then the visitor accepts: with the stock gone nothing is sold and no coin
/// is charged for absent goods; the control, the stock kept, sells the two loaves once.
#[test]
fn an_acceptance_after_the_stock_is_gone_charges_nothing_and_with_the_stock_kept_it_sells_once() {
    for kept in [true, false] {
        let mut f = counter();
        assert!(asked(&mut f, "How much for two loaves?").contains("3 coins"));
        if !kept {
            no_loaves(&mut f);
        }
        let buyer = f.visitor;
        let (coins, loaves, sales) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf), f.life.chat.counters.sales);
        let _ = f.life.take_deed_trace();
        let _ = asked(&mut f, "I'll take both.");
        let made = f.life.chat.counters.sales - sales;
        if kept {
            assert_eq!((made, f.stock_of(buyer, Kind::Loaf), coins_of(&mut f, buyer)), (1, loaves + 2, coins - 3), "stock kept");
            assert!(sold(&mut f));
        } else {
            assert_eq!(made, 0, "stock gone");
            assert_eq!((f.stock_of(buyer, Kind::Loaf), coins_of(&mut f, buyer)), (loaves, coins), "no coin for absent goods");
            assert!(!sold(&mut f));
        }
    }
}

/// "Pardon?" and "I don't follow." say the last reply again or plainer; after a sale they sell nothing more, charge nothing
/// more and add no ledger entry.
#[test]
fn a_request_to_hear_the_sale_again_or_plainer_does_no_second_deed() {
    for repeat in ["Pardon?", "I don't follow."] {
        let mut f = counter();
        assert!(asked(&mut f, "How much for three loaves?").contains("coins"));
        let _ = asked(&mut f, "I'll take them.");
        assert_eq!(f.life.chat.counters.sales, 1, "{repeat}: the sale was made");
        let buyer = f.visitor;
        let (coins, loaves) = (coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf));
        let entries = f.things().ledger.entries().len();
        let inn = f.inn;
        let host_coins = f.things().ledger.coins(Account::Place(inn));
        let _ = f.life.take_deed_trace();
        let _ = asked(&mut f, repeat);
        assert_eq!(f.life.chat.counters.sales, 1, "{repeat}: no second sale");
        assert_eq!((coins_of(&mut f, buyer), f.stock_of(buyer, Kind::Loaf)), (coins, loaves), "{repeat}: nothing moved");
        assert_eq!(f.things().ledger.coins(Account::Place(inn)), host_coins, "{repeat}: the inn was paid nothing more");
        assert_eq!(f.things().ledger.entries().len(), entries, "{repeat}: no ledger entry");
        assert!(!sold(&mut f), "{repeat}: no sale deed");
    }
}
