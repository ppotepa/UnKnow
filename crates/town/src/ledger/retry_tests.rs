//! Card F172 (R5.1, S4.4): a payment that is refused and asked again. A refused `pay` writes no entry and moves no coin, so a
//! retry that succeeds leaves exactly one `Pay`; `reconcile` explains the coins by the entries after any number of retries,
//! and a receipt names the entry that was written, never an attempt that was refused. Written by reading the source; not
//! compiled or run.

use super::*;
use crate::chain::receipt::Receipt;
use crate::treasury::{COMMON, WHY_STORE, WHY_WAGE};

const STORES: Account = Account::Place(COMMON);
const HAND: Account = Account::Person(PersonId(3));

fn pays(l: &Ledger) -> Vec<(Account, Account, u32, u32)> {
    l.entries().iter().filter_map(|e| match e { Entry::Pay { from, to, coins, why } => Some((*from, *to, *coins, *why)), _ => None }).collect()
}

#[test]
fn a_refused_payment_writes_nothing_and_the_retry_after_funding_writes_one_entry() {
    let mut l = Ledger::new();
    l.mint(STORES, 30, WHY_STORE);
    for _ in 0..3 {
        assert_eq!(l.pay(STORES, HAND, 50, WHY_WAGE), Err(No::Funds));
    }
    assert_eq!((l.entries().len(), l.coins(STORES), l.coins(HAND)), (1, 30, 0), "three refusals changed nothing");
    l.reconcile(&Things::new(), &[]).unwrap();
    l.mint(STORES, 100, WHY_STORE);
    l.pay(STORES, HAND, 50, WHY_WAGE).unwrap();
    assert_eq!(pays(&l), vec![(STORES, HAND, 50, WHY_WAGE)], "one payment, of the whole wage");
    assert_eq!((l.coins(STORES), l.coins(HAND)), (80, 50));
    l.reconcile(&Things::new(), &[]).unwrap();
}

#[test]
fn a_payment_that_would_overflow_the_payee_is_refused_whole() {
    let mut l = Ledger::new();
    l.mint(HAND, u32::MAX - 1, WHY_STORE);
    l.mint(STORES, 10, WHY_STORE);
    assert_eq!(l.pay(STORES, HAND, 5, WHY_WAGE), Err(No::Funds));
    assert_eq!((l.coins(STORES), l.coins(HAND), l.entries().len()), (10, u32::MAX - 1, 2));
    l.reconcile(&Things::new(), &[]).unwrap();
}

#[test]
fn a_receipt_is_backed_by_the_entry_that_was_written_and_by_no_other_position() {
    let mut l = Ledger::new();
    l.mint(STORES, 30, WHY_STORE);
    assert_eq!(l.pay(STORES, HAND, 50, WHY_WAGE), Err(No::Funds));
    l.mint(STORES, 70, WHY_STORE);
    l.pay(STORES, HAND, 50, WHY_WAGE).unwrap();
    let at = l.entries().len() - 1;
    let r = Receipt { task: 1, payee: PersonId(3), coins: 50, day: 4, entry: at };
    assert!(r.backed_by(&l), "the entry of the successful retry");
    assert!(!Receipt { entry: at + 1, ..r }.backed_by(&l), "the refused attempt wrote no entry to name");
    assert!(!Receipt { entry: at - 1, ..r }.backed_by(&l), "the mint is no wage");
    assert!(!Receipt { coins: 49, ..r }.backed_by(&l), "another amount");
    assert!(!Receipt { payee: PersonId(4), ..r }.backed_by(&l), "another payee");
}

#[test]
fn reconcile_names_coins_that_the_entries_do_not_explain() {
    let mut l = Ledger::new();
    l.mint(STORES, 30, WHY_STORE);
    l.pay(STORES, HAND, 20, WHY_WAGE).unwrap();
    l.reconcile(&Things::new(), &[]).unwrap();
    let mut moved = l.clone();
    *moved.coins.entry(HAND).or_default() += 1;
    assert_eq!(moved.reconcile(&Things::new(), &[]), Err("accounts differ from their entries".to_string()), "a coin with no entry");
    let mut overdrawn = l.clone();
    overdrawn.entries.push(Entry::Pay { from: STORES, to: HAND, coins: 500, why: WHY_WAGE });
    assert_eq!(overdrawn.reconcile(&Things::new(), &[]), Err("coins would go negative".to_string()), "a payment the stores could not make");
}

#[test]
fn a_move_of_goods_between_owners_changes_no_coin_and_is_counted_only_between_places() {
    let mut l = Ledger::new();
    l.mint(STORES, 30, WHY_STORE);
    let (a, b) = (Owner::Place(PlaceId(1)), Owner::Place(PlaceId(2)));
    l.record_move(ThingId(0), 4, a, b);
    l.record_move(ThingId(0), 9, Owner::Person(PersonId(3)), b);
    assert_eq!(l.coins(STORES), 30);
    assert_eq!(l.moved_between_places(0, 3), 4, "the person's goods are no place's stock");
    assert_eq!(l.moved_between_places(0, 99), 4, "a range past the end counts what is there");
    assert_eq!(l.moved_between_places(2, 3), 0);
    l.reconcile(&Things::new(), &[]).unwrap();
}
