//! A correction said inside one line, through real talk at the counter (card B03E, O08.06): the corrected amount is what is
//! quoted and sold, once; a correction that cannot be placed (it aims at another kind of thing, or the amount it would replace is
//! not the only one) keeps the clause that is understood and moves nothing, and the host asks.
//!
//! The gate is typed: `lingua::english::composition::repair` leaves the disputed part as the analysis's `unsupported` span, and no
//! deed binds to a reading with one (`interpret::binding`, `purchase_inquiry`); `interpret_one` and `select_turn` pass that
//! analysis on as the base reading and read no other meaning into the line's comma.

use super::*;
use crate::ledger::Account;

/// A fixture at the counter, in conversation, with the visitor's purse and loaves known.
fn counter() -> Fix {
    let mut f = at_the_counter(1);
    f.life.set_organic(conversation_on());
    f
}

fn asks(s: &Spoken) -> bool {
    matches!(s.plan.utt.act, Act::Clarify | Act::AskIf | Act::AskWh(_))
}

#[test]
fn a_corrected_amount_is_quoted_as_the_corrected_one_and_sold_once() {
    let (mut said, mut whole) = (counter(), counter());
    let plain = asked(&mut whole, "How much for three loaves?");
    assert!(plain.contains("coins"), "the quote for three: {plain}");
    // the host answers "two, sorry, three" exactly as it answers "three"
    let corrected = asked(&mut said, "How much for two loaves, sorry, three?");
    assert_eq!(corrected, plain);
    let (sales, visitor) = (said.life.chat.counters.sales, said.visitor);
    assert_eq!(said.stock_of(visitor, Kind::Loaf), 0);
    let bought = asked(&mut said, "I'll take them.");
    assert_eq!(said.life.chat.counters.sales, sales + 1, "{bought}");
    assert_eq!(said.stock_of(visitor, Kind::Loaf), 3, "three loaves changed hands, not two and not five");
    // said again, it sells nothing more
    let _ = asked(&mut said, "I'll take them.");
    assert_eq!(said.life.chat.counters.sales, sales + 1);
    assert_eq!(said.stock_of(visitor, Kind::Loaf), 3);
}

#[test]
fn a_correction_aimed_at_another_kind_of_thing_sells_nothing_and_asks() {
    let mut f = counter();
    assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
    let (sales, visitor) = (f.life.chat.counters.sales, f.visitor);
    let coins = f.things().ledger.coins(Account::Person(visitor));
    // "Mira" is a person: it cannot take the place of the loaves or of their number
    let spoken = tell_host(&mut f, "I'll take two loaves, sorry, Mira.");
    assert!(!spoken.is_empty(), "the host answers");
    assert!(spoken.iter().all(|s| s.plan.utt.act != Act::Accept), "{:?}", spoken.iter().map(|s| &s.utter.text).collect::<Vec<_>>());
    assert!(spoken.iter().any(asks), "the host asks: {:?}", spoken.iter().map(|s| (s.plan.utt.act, &s.utter.text)).collect::<Vec<_>>());
    assert_eq!(f.life.chat.counters.sales, sales);
    assert_eq!(f.stock_of(visitor, Kind::Loaf), 0);
    assert_eq!(f.things().ledger.coins(Account::Person(visitor)), coins);
}

#[test]
fn a_correction_that_could_replace_either_amount_sells_nothing_and_asks() {
    let mut f = counter();
    assert!(asked(&mut f, "How much for two loaves?").contains("coins"));
    let (sales, visitor) = (f.life.chat.counters.sales, f.visitor);
    let coins = f.things().ledger.coins(Account::Person(visitor));
    // two numbers come before the correction: nobody chose which of them "four" replaces
    let spoken = tell_host(&mut f, "I'll take two loaves for three coins, sorry, four.");
    assert!(!spoken.is_empty(), "the host answers");
    assert!(spoken.iter().all(|s| s.plan.utt.act != Act::Accept));
    assert!(spoken.iter().any(asks), "{:?}", spoken.iter().map(|s| (s.plan.utt.act, &s.utter.text)).collect::<Vec<_>>());
    assert_eq!(f.life.chat.counters.sales, sales);
    assert_eq!(f.stock_of(visitor, Kind::Loaf), 0);
    assert_eq!(f.things().ledger.coins(Account::Person(visitor)), coins);
}
