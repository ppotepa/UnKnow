use super::*;
use crate::journal::Journal;
use world::things::At;
use world::{Params, Pos};

fn living(seed: u64) -> Town {
    let mut t = Town::new(&Params { seed, ..Params::default() }, Journal::off(), None);
    t.enable_living();
    t
}

/// A town with the player in it and what a step needs: person 0 holds bread and a draught.
fn staged() -> (Town, Player) {
    let mut t = living(1);
    t.soc.goods[0].add(Item::Bread, 2);
    t.soc.goods[0].coins = t.soc.goods[0].coins.max(10);
    let p = Player::open(&mut t);
    (t, p)
}

fn mine(t: &Town, p: &Player, i: Item) -> u16 {
    t.soc.goods[p.who.index()].count(i)
}

fn coins_of(t: &Town, who: PersonId) -> u32 {
    t.life.living().map_or(0, |l| l.ledger.coins(Account::Person(who)))
}

#[test]
fn take_makes_what_it_says_and_the_flow_counts_it() {
    let (mut t, mut p) = staged();
    let (meat, hide) = (mine(&t, &p, Item::Meat), mine(&t, &p, Item::Hide));
    p.step(&mut t, Step::Take, 0);
    assert_eq!((mine(&t, &p, Item::Meat), mine(&t, &p, Item::Hide)), (meat + 2, hide + 1));
    assert_eq!((t.soc.flow.made[Item::Meat as usize], t.soc.flow.made[Item::Hide as usize]), (2, 1));
}

#[test]
fn buy_moves_one_item_and_the_coins_through_one_pay() {
    let (mut t, mut p) = staged();
    let (r, entries) = (PersonId(0), t.life.living().unwrap().ledger.entries().len());
    let (bread, rbread, mine_c, r_c) = (mine(&t, &p, Item::Bread), t.soc.goods[0].count(Item::Bread), coins_of(&t, p.who), coins_of(&t, r));
    p.step(&mut t, Step::Buy, 0);
    assert_eq!(mine(&t, &p, Item::Bread), bread + 1);
    assert_eq!(t.soc.goods[0].count(Item::Bread), rbread - 1);
    assert_eq!((coins_of(&t, p.who), coins_of(&t, r)), (mine_c - PRICE, r_c + PRICE));
    let new = &t.life.living().unwrap().ledger.entries()[entries..];
    assert!(new.iter().any(|e| matches!(e, Entry::Pay { coins, .. } if *coins == PRICE)), "{new:?}");
    assert!(!new.iter().any(|e| matches!(e, Entry::Mint { .. } | Entry::Sink { .. })), "a payment is one Pay, not a mint and a sink: {new:?}");
}

#[test]
fn give_moves_one_meat_to_the_receiver() {
    let (mut t, mut p) = staged();
    t.soc.goods[p.who.index()].add(Item::Meat, 1);
    let r = t.soc.goods[0].count(Item::Meat);
    p.step(&mut t, Step::Give, 0);
    assert_eq!((mine(&t, &p, Item::Meat), t.soc.goods[0].count(Item::Meat)), (0, r + 1));
}

#[test]
fn store_moves_one_meat_to_the_common_store() {
    let (mut t, mut p) = staged();
    t.soc.goods[p.who.index()].add(Item::Meat, 2);
    let c = t.soc.common.count(Item::Meat);
    p.step(&mut t, Step::Store, 0);
    assert_eq!((mine(&t, &p, Item::Meat), t.soc.common.count(Item::Meat)), (1, c + 1));
}

#[test]
fn use_and_eat_take_one_and_the_flow_counts_it() {
    let (mut t, mut p) = staged();
    let (d, b) = (mine(&t, &p, Item::Draught), mine(&t, &p, Item::Bread));
    p.step(&mut t, Step::Use, 0);
    p.step(&mut t, Step::Eat, 0);
    assert_eq!((mine(&t, &p, Item::Draught), mine(&t, &p, Item::Bread)), (d - 1, b - 1));
    assert_eq!((t.soc.flow.used[Item::Draught as usize], t.soc.flow.used[Item::Bread as usize]), (1, 1));
}

#[test]
fn sell_moves_one_hide_out_and_the_coins_in() {
    let (mut t, mut p) = staged();
    let (h, rh, c) = (mine(&t, &p, Item::Hide), t.soc.goods[0].count(Item::Hide), coins_of(&t, p.who));
    p.step(&mut t, Step::Sell, 0);
    assert_eq!((mine(&t, &p, Item::Hide), t.soc.goods[0].count(Item::Hide), coins_of(&t, p.who)), (h - 1, rh + 1, c + PRICE));
}

#[test]
fn equip_puts_a_weapon_in_hand_and_the_second_use_puts_it_down() {
    let (mut t, mut p) = staged();
    let held = mine(&t, &p, Item::Knife);
    p.step(&mut t, Step::Equip, 0);
    assert_eq!(t.soc.goods[p.who.index()].wielded, Some(Item::Knife));
    p.step(&mut t, Step::Equip, 0);
    assert_eq!(t.soc.goods[p.who.index()].wielded, None);
    assert_eq!(mine(&t, &p, Item::Knife), held, "equipping moves nothing");
}

#[test]
fn the_things_of_a_day_move_exactly_what_they_say() {
    let (mut t, mut p) = staged();
    let total = |t: &Town| KINDS.iter().map(|k| t.life.living().unwrap().things.total(*k)).sum::<u32>();
    let before = total(&t);
    let c = coins_of(&t, p.who);
    let line = p.step(&mut t, Step::BuyThing, 0);
    assert!(line.contains("Ok(())"), "{line}");
    let held: u32 = t.life.living().unwrap().things.held_by(p.who).iter().map(|id| u32::from(t.life.living().unwrap().things.get(*id).unwrap().qty)).sum();
    assert!((1..=2).contains(&held), "bought {held}");
    assert_eq!(coins_of(&t, p.who), c - held * THING_PRICE);
    assert_eq!(total(&t), before, "a purchase moves a thing, it makes none");
    p.step(&mut t, Step::EatThing, 0);
    assert_eq!(total(&t), before - 1, "one thing eaten");
    let kept = t.life.living().unwrap().things.held_by(p.who);
    if kept.is_empty() {
        return;
    }
    p.step(&mut t, Step::DropThing, 0);
    assert!(t.life.living().unwrap().things.held_by(p.who).is_empty(), "dropped");
    p.step(&mut t, Step::TakeThing, 0);
    assert_eq!(t.life.living().unwrap().things.held_by(p.who), kept, "taken back");
    p.step(&mut t, Step::GiveThing, 0);
    assert!(t.life.living().unwrap().things.held_by(p.who).is_empty());
    assert!(t.life.living().unwrap().things.held_by(PersonId(0)).contains(&kept[0]));
    assert_eq!(total(&t), before - 1);
}

#[test]
fn a_made_up_item_a_made_up_thing_and_a_made_up_coin_are_each_found() {
    let (mut t, mut p) = staged();
    t.soc.goods[1].add(Item::Meat, 3);
    t.soc.goods[1].coins += 5;
    let id = t.life.living_mut().unwrap().things.spawn(Thing::Loaf, At::Tile(Pos::new(1, 1)), 2, Owner::Nobody).unwrap();
    let _ = id;
    p.close_day(&t);
    let kinds: Vec<&str> = p.imbalances.iter().map(|i| i.kind.as_str()).collect();
    assert!(kinds.contains(&format!("item {}", Item::Meat.name()).as_str()), "{kinds:?}");
    assert!(kinds.contains(&"thing loaf"), "{kinds:?}");
    assert!(kinds.contains(&"coins in holdings against ledger accounts"), "{kinds:?}");
    assert!(p.imbalances.iter().all(|i| i.day == p.prev.day), "each names its day");
}

fn balance(seed: u64, days: u32) {
    let mut t = living(seed);
    let p = run_days(&mut t, days, false);
    assert!(p.imbalances.is_empty(), "seed {seed}: {}", p.imbalances.iter().map(Imbalance::line).collect::<Vec<_>>().join("\n"));
    assert_eq!(p.days.len(), days as usize);
    // The script did something every day: the log holds every step of every day.
    assert_eq!(p.log.len(), days as usize * Step::ALL.len());
}

#[test]
fn the_totals_balance_over_5_days_on_5_seeds() {
    for seed in 1..=5 {
        balance(seed, 5);
    }
}

#[test]
fn the_totals_balance_over_30_days_on_5_seeds() {
    for seed in 1..=5 {
        balance(seed, 30);
    }
}

/// Packet 8G1: lost or duplicated items over the seed suite's fifty seeds, 5 days each. The
/// same runs also bound "slower runs": a generous wall-clock budget (60 s, debug build) that
/// only a gross slowdown breaks; the measured time is printed with the test's output.
#[test]
fn the_totals_balance_over_5_days_on_seeds_1_to_50() {
    let began = std::time::Instant::now();
    for seed in 1..=50 {
        balance(seed, 5);
    }
    let took = began.elapsed();
    println!("50 seeds, 5 days each: {} ms", took.as_millis());
    assert!(took < std::time::Duration::from_secs(60), "50 seeds of 5 days took {} ms", took.as_millis());
}

#[test]
fn the_same_seed_gives_the_same_run() {
    let (mut a, mut b) = (living(2), living(2));
    run_days(&mut a, 3, false);
    run_days(&mut b, 3, false);
    assert_eq!(a.hash(), b.hash());
}
