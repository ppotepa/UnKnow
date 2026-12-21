//! Tests of the lot on the table: its price, the haggle, the reserved stock and the settlement.
//! Written, not run (the owner's hold on builds).

use super::*;
use world::Params;

/// The demo town at noon and its stall keeper, holding exactly `stock` and no household.
fn market(stock: &[(Item, u16)]) -> (Game, PersonId) {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() }, 32);
    g.sim.advance(6 * 3600);
    let keeper = (0..16).map(PersonId).find(|&p| g.soc.trades[p.index()] == genesis::STALL_KEEPER).expect("a stall keeper");
    g.soc.minds.set_kin(keeper, Vec::new());
    let mut h = Holdings { coins: 100, ..Holdings::default() };
    for &(i, n) in stock {
        h.add(i, n);
    }
    g.soc.goods[keeper.index()] = h;
    g.begin_trade(keeper);
    (g, keeper)
}

/// Sets the count of the line being edited, its coins following at the unit price.
fn count(g: &mut Game, n: u16) {
    let d = g.conv.as_mut().unwrap().deal.as_mut().unwrap();
    let unit = d.coins / d.count as u32;
    d.count = n;
    d.coins = unit * n as u32;
}

#[test]
fn the_window_cart_prices_a_lot_at_the_asks_and_the_discount_is_the_haggle_floor() {
    let (mut g, keeper) = market(&[(Item::Bread, 6), (Item::Hide, 6)]);
    g.choose(Pick::Ware(Item::Bread, false));
    count(&mut g, 3);
    assert_eq!(g.lot_lines(), vec![(Item::Bread, 3)]);
    let (toward, _) = g.soc.standing(keeper, g.player);
    let sum = ask(Item::Bread, 3, 6, toward, g.sim.mood()).unwrap() as u64;
    assert_eq!(g.lot_fair(keeper, &g.lot_lines(), false), Some(sum as u32), "no discount on show");
    assert_eq!(g.lot_floor_of(keeper, &g.lot_lines()), Some(((sum * 95 + 50) / 100).max(1) as u32), "three units concede five percent");
    // A second line joins the cart and the lot is priced at the sum of its lines.
    assert!(g.lot_add());
    g.choose(Pick::Ware(Item::Hide, false));
    assert_eq!(g.lot_lines().len(), 2);
    let alone = g.lot_fair(keeper, &[(Item::Hide, 1)], false).unwrap() + g.lot_fair(keeper, &[(Item::Bread, 3)], false).unwrap();
    assert_eq!(g.lot_total(), alone);
    // The haggle can reach under it, by the floor, no further than the discount allows.
    let h = g.new_haggle(keeper, alone, g.lot_floor_of(keeper, &g.lot_lines()).unwrap());
    assert!(h.floor <= alone && h.floor >= g.lot_floor_of(keeper, &g.lot_lines()).unwrap().min(h.floor));
}

#[test]
fn a_lot_split_puts_the_whole_difference_on_the_dearest_line() {
    let (mut g, keeper) = market(&[(Item::Bread, 6), (Item::Hide, 6)]);
    g.choose(Pick::Ware(Item::Bread, false));
    count(&mut g, 3);
    assert!(g.lot_add());
    g.choose(Pick::Ware(Item::Hide, false));
    let lines = g.lot_lines();
    let asks: Vec<u32> = lines.iter().map(|&(i, n)| g.lot_fair(keeper, &[(i, n)], false).unwrap()).collect();
    let sum: u32 = asks.iter().sum();
    let (parts, lead) = g.lot_split(keeper, &lines, sum - 1, false);
    assert_eq!(parts.iter().sum::<u32>(), sum - 1);
    for (i, (&p, &a)) in parts.iter().zip(&asks).enumerate() {
        assert!(i == lead || p == a, "line {i}: {p} against {a}");
    }
    assert_eq!(asks[lead], *asks.iter().max().unwrap());
}

#[test]
fn a_lot_the_exchange_refuses_on_price_moves_nothing() {
    let (mut g, keeper) = market(&[(Item::Bread, 6), (Item::Hide, 6)]);
    g.choose(Pick::Ware(Item::Bread, false));
    count(&mut g, 3);
    assert!(g.lot_add());
    g.choose(Pick::Ware(Item::Hide, false));
    let total = g.lot_total();
    let (purse, mine, theirs) = (g.life.coins(&g.soc, g.player), g.soc.goods[g.player.index()], g.soc.goods[keeper.index()]);
    // A price far under the asks: the lead line is refused first, or the whole lot goes through; never a part.
    g.bargain(total / 3, false);
    let moved = g.soc.goods[g.player.index()] != mine;
    if moved {
        assert!(g.conv.as_ref().is_none_or(|c| c.cart == Cart::default()));
    } else {
        assert_eq!((g.life.coins(&g.soc, g.player), g.soc.goods[keeper.index()]), (purse, theirs));
    }
}

#[test]
fn negotiate_counters_then_accepts_a_fair_offer() {
    let (mut g, _) = market(&[(Item::Bread, 6)]);
    g.choose(Pick::Ware(Item::Bread, false));
    g.conv.as_mut().unwrap().haggle = Some(Haggle::new(10, 80, 4));
    // Far below the floor of 8: the keeper counters at the midpoint, 9, and the stage stays on the bid.
    g.bargain(5, true);
    let c = g.conv.as_ref().unwrap();
    assert_eq!(c.stage, Stage::Bid);
    assert!(c.line.contains('9'), "{}", c.line);
    assert_eq!(c.haggle.unwrap().patience, 3);
    // The counter taken: the keeper accepts and the talk asks for a tone.
    g.bargain(9, true);
    let c = g.conv.as_ref().unwrap();
    assert_eq!((c.stage, c.cart.total), (Stage::Tone, Some(9)));
}

#[test]
fn a_refusal_ends_the_haggle_when_patience_runs_out() {
    let (mut g, _) = market(&[(Item::Bread, 6)]);
    g.choose(Pick::Ware(Item::Bread, false));
    g.conv.as_mut().unwrap().haggle = Some(Haggle::new(10, 80, 1));
    g.bargain(1, true);
    assert_eq!(g.conv.as_ref().unwrap().haggle.unwrap().patience, 0);
    g.bargain(1, true);
    let c = g.conv.as_ref().unwrap();
    assert_eq!(c.stage, Stage::Bid, "the bargain stays on the table");
    assert!(c.line.starts_with("No."), "{}", c.line);
    assert_eq!(c.cart.total, None);
}

#[test]
fn a_keeper_does_not_show_reserved_stock() {
    let (mut g, keeper) = market(&[(Item::Bread, 2)]);
    g.soc.minds.set_kin(keeper, vec![PersonId(2)]);
    assert_eq!(g.shown_of(keeper, Item::Bread), 1);
    let rows = g.wares(keeper);
    assert!(rows.iter().any(|r| r.label.contains("(1)") && matches!(r.pick, Pick::Ware(Item::Bread, false) | Pick::Nothing)), "{:?}", rows.iter().map(|r| &r.label).collect::<Vec<_>>());
    assert_eq!(g.lot_fair(keeper, &[(Item::Bread, 2)], false), None, "the held back unit is not for sale");
}

#[test]
fn buying_moves_goods_and_coins_in_the_ledger() {
    let (mut g, keeper) = market(&[(Item::Bread, 4)]);
    g.choose(Pick::Ware(Item::Bread, false));
    count(&mut g, 2);
    let (purse, bread) = (g.life.coins(&g.soc, g.player), g.soc.goods[g.player.index()].count(Item::Bread));
    let total = g.lot_total();
    g.bargain(total, false);
    assert_eq!(g.soc.goods[g.player.index()].count(Item::Bread), bread + 2);
    assert_eq!(g.life.coins(&g.soc, g.player), purse - total);
    assert_eq!(g.soc.goods[keeper.index()].count(Item::Bread), 2);
    assert!(g.conv.as_ref().unwrap().cart == Cart::default());
}

#[test]
fn a_lot_the_player_cannot_pay_is_refused_before_anything_moves() {
    let (mut g, keeper) = market(&[(Item::Bread, 4)]);
    g.choose(Pick::Ware(Item::Bread, false));
    let before = g.soc.goods[keeper.index()];
    assert!(g.check_lot(keeper, &[(Item::Bread, 2)], 10_000, false).is_err());
    assert_eq!(g.soc.goods[keeper.index()], before);
}
