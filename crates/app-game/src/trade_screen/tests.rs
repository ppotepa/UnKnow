//! Tests of the trade window: what it makes the open window, what a click does to the talk, and where its parts stand.
//! Written against the view and the layout, with no picture read.

use super::*;
use crate::screen::Screen;
use crate::windows::{self, Win};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// A session at the store with the trade open at its wares (the keys the windows' own tests use).
fn trading() -> Game {
    let mut g = crate::session_old(&crate::parse_options(&args(&["--at", "store"])), false);
    crate::feed(&mut g, "Z,Down,Z");
    g
}

fn within(outer: Rect, r: Rect) -> bool {
    r.x >= outer.x && r.y >= outer.y && r.x + r.w <= outer.x + outer.w && r.y + r.h <= outer.y + outer.h
}

fn centre(r: Rect) -> (i32, i32) {
    (r.x + r.w / 2, r.y + r.h / 2)
}

/// The slot of the keeper's goods with at least `n` of it, by its place in the grid.
fn theirs_with(g: &Game, n: u16) -> usize {
    trade_view(g).expect("a trade").theirs.iter().position(|s| s.count >= n).expect("a ware in stock")
}

/// Clicks the keeper's slot `i`.
fn click_theirs(g: &mut Game, i: usize) {
    let v = trade_view(g).expect("a trade");
    let lay = layout(g.screen.world, &v, &Font::proportional());
    let (x, y) = centre(lay.theirs[i]);
    click(g, x, y);
}

#[test]
fn opening_a_trade_makes_the_trade_window_the_open_window() {
    let g = trading();
    assert_eq!(windows::kind(&g), Some(Win::Trade));
    let v = trade_view(&g).expect("the trade has a view");
    assert!(!v.theirs.is_empty(), "the keeper has wares to show");
    assert_eq!(v.phase, Phase::Pick);
    assert_eq!(g.conv.as_ref().map(|c| c.who), Some(v.keeper));
    // Nothing is open, so there is no view: no talk, no trade window.
    let idle = crate::session_old(&crate::parse_options(&args(&["--at", "store"])), false);
    assert!(trade_view(&idle).is_none());
}

#[test]
fn a_slot_click_chooses_that_item_and_sets_the_deal() {
    let mut g = trading();
    let before = trade_view(&g).unwrap();
    click_theirs(&mut g, 0);
    let c = g.conv.as_ref().expect("the talk goes on");
    assert_eq!(c.stage, Stage::Bid, "a ware chosen is a bargain on the table, as Pick::Ware makes it");
    let deal = c.deal.expect("the click set the deal");
    assert_eq!((deal.item, deal.count, deal.buyer), (before.theirs[0].item, 1, g.player));
    let v = trade_view(&g).unwrap();
    assert!(v.theirs[0].chosen && v.theirs.iter().filter(|s| s.chosen).count() == 1);
    assert_eq!(v.chosen, Some((before.theirs[0].item, false)));
    assert_eq!((v.cart_buy.clone(), v.cart_sell.len()), (vec![(deal.item, 1)], 0));
    // A click on another slot switches the item without going back through the menu.
    if v.theirs.len() > 1 {
        click_theirs(&mut g, 1);
        assert_eq!(g.conv.as_ref().unwrap().deal.unwrap().item, v.theirs[1].item);
    }
}

#[test]
fn quantity_never_exceeds_the_keepers_stock() {
    let mut g = trading();
    let i = theirs_with(&g, 2);
    click_theirs(&mut g, i);
    let stock = trade_view(&g).unwrap().theirs[i].count;
    for _ in 0..(stock + 10) {
        apply(&mut g, Hit { qty: 1, ..Hit::default() });
    }
    assert_eq!(g.conv.as_ref().unwrap().deal.unwrap().count, stock, "the count stops at the stock");
    for _ in 0..(stock + 10) {
        apply(&mut g, Hit { qty: -1, ..Hit::default() });
    }
    assert_eq!(g.conv.as_ref().unwrap().deal.unwrap().count, 1, "and never goes below one");
}

#[test]
fn total_is_count_times_offer() {
    let mut g = trading();
    let i = theirs_with(&g, 2);
    click_theirs(&mut g, i);
    let one = trade_view(&g).unwrap();
    assert_eq!(one.total, one.offer * one.count as u32);
    apply(&mut g, Hit { qty: 1, ..Hit::default() });
    let two = trade_view(&g).unwrap();
    assert_eq!((two.count, two.offer), (2, one.offer));
    assert_eq!(two.total, 2 * one.offer);
    apply(&mut g, Hit { unit: 1, ..Hit::default() });
    let dearer = trade_view(&g).unwrap();
    assert_eq!((dearer.offer, dearer.total), (one.offer + 1, 2 * (one.offer + 1)));
    for _ in 0..(one.offer + 5) {
        apply(&mut g, Hit { unit: -1, ..Hit::default() });
    }
    assert_eq!(trade_view(&g).unwrap().offer, 1, "an offer is never below one coin");
}

#[test]
fn too_dear_turns_the_total_to_the_warning_ink() {
    let mut g = trading();
    click_theirs(&mut g, 0);
    let v = trade_view(&g).unwrap();
    for _ in 0..(v.purse + 50) {
        apply(&mut g, Hit { unit: 1, ..Hit::default() });
    }
    let dear = trade_view(&g).unwrap();
    assert!(dear.total > dear.purse && !dear.can_pay, "{} coins asked of a purse of {}", dear.total, dear.purse);
    assert_eq!(total_tone(&dear), AmountTone::Warning);
    assert_eq!(total_tone(&TradeView { can_pay: true, ..dear.clone() }), AmountTone::Plain);
    // The buy button is off while the player cannot pay; negotiating is still allowed.
    let lay = layout(g.screen.world, &dear, &Font::proportional());
    let on = |b: Button| lay.buttons.iter().find(|x| x.1 == b).map(|x| x.3);
    assert_eq!((on(Button::Confirm), on(Button::Negotiate), on(Button::Close)), (Some(false), Some(true), Some(true)));
}

#[test]
fn esc_closes_and_returns_the_keys_to_the_world() {
    let mut g = trading();
    assert_eq!(g.focus.holder(), crate::focus::Holder::World, "a window takes the keys while the world's letters stay its own");
    for _ in 0..6 {
        g.key(Key::Cancel, true);
        g.key(Key::Cancel, false);
        if g.conv.is_none() {
            break;
        }
    }
    assert!(g.conv.is_none(), "Esc leaves the trade");
    assert_eq!(windows::kind(&g), None);
    assert!(trade_view(&g).is_none());
    assert_eq!(g.focus.holder(), crate::focus::Holder::World);
}

#[test]
fn window_layout_fits_the_smallest_frame() {
    let font = Font::proportional();
    let mut g = trading();
    for (w, h) in [(640, 480), (960, 540), (1280, 720), (1920, 1080)] {
        g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
        // Both stages: the wares, and a bargain with its buttons.
        for bargain in [false, true] {
            if bargain {
                click_theirs(&mut g, 0);
            }
            let v = trade_view(&g).unwrap();
            let world = g.screen.world;
            let lay = layout(world, &v, &font);
            assert!(within(world, lay.win), "{w}x{h}: {:?} in {world:?}", lay.win);
            let mut parts = vec![lay.header, lay.for_sale, lay.your_things, lay.detail, lay.total, lay.speech];
            parts.extend(lay.theirs.iter().chain(&lay.mine));
            for s in [lay.qty, lay.offer] {
                parts.extend([s.label, s.minus, s.value, s.plus]);
            }
            parts.extend(lay.buttons.iter().map(|b| b.0));
            for p in parts {
                assert!(within(lay.win, p) && within(lay.area, p), "{w}x{h}: {p:?} leaves the window {:?}", lay.win);
            }
            // Slots and buttons do not overlap one another.
            let cells: Vec<Rect> = lay.theirs.iter().chain(&lay.mine).copied().collect();
            for (a, ra) in cells.iter().enumerate() {
                for rb in &cells[a + 1..] {
                    assert!(ra.intersect(*rb).w == 0 || ra.intersect(*rb).h == 0, "{w}x{h}: slots {ra:?} and {rb:?} meet");
                }
            }
            for pair in lay.buttons.windows(2) {
                assert!(pair[0].0.x + pair[0].0.w <= pair[1].0.x, "{w}x{h}: buttons meet");
            }
        }
    }
    // Drawn at the smallest frame, nothing lands outside the world.
    let (w, h) = (640, 480);
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    const SENTINEL: u8 = 250;
    let mut frame = platform::Frame::new(w as usize, h as usize);
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(SENTINEL);
    draw(&mut frame, &g);
    let world = g.screen.world;
    let outside = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|&(x, y)| !world.contains(x, y));
    assert!(outside.into_iter().all(|(x, y)| frame.pixels[(y * w + x) as usize] == SENTINEL), "the window draws outside the world");
    assert!(frame.pixels.iter().any(|&p| p != SENTINEL), "and it draws something");
}

#[test]
fn menu_and_window_give_the_same_deal() {
    // The menu's pick and the window's click are the same state, and so are the sale that follows.
    let (mut a, mut b) = (trading(), trading());
    let item = trade_view(&a).unwrap().theirs[0].item;
    a.choose(Pick::Ware(item, false));
    click_theirs(&mut b, 0);
    assert_eq!(a.conv.as_ref().unwrap().deal, b.conv.as_ref().unwrap().deal);
    let total = a.lot_total();
    a.choose(Pick::Bid(total, false));
    apply(&mut b, Hit { button: Some(Button::Confirm), ..Hit::default() });
    assert_eq!(a.hash(), b.hash(), "the same purchase leaves the same game");
}

#[test]
fn add_sets_a_line_aside_and_the_lot_shows_both() {
    let mut g = trading();
    click_theirs(&mut g, 0);
    let first = trade_view(&g).unwrap().chosen.unwrap().0;
    apply(&mut g, Hit { button: Some(Button::Add), ..Hit::default() });
    let v = trade_view(&g).unwrap();
    assert_eq!((v.phase, v.cart_buy.clone()), (Phase::Pick, vec![(first, 1)]));
    // The cart alone can be put to the keeper: Buy and Negotiate are on.
    let lay = layout(g.screen.world, &v, &Font::proportional());
    let on = |b: Button| lay.buttons.iter().find(|x| x.1 == b).map(|x| x.3);
    assert_eq!(on(Button::Negotiate), Some(true));
}

#[test]
fn the_window_is_wider_and_the_grids_hold_four_rows() {
    let g = trading();
    let v = trade_view(&g).unwrap();
    // A roomy world: the wanted width, and a grid of four rows when there are goods for them.
    let big = Rect::new(0, 0, 900, 600);
    let lay = layout(big, &v, &Font::proportional());
    assert_eq!(lay.win.w, 460);
    assert!(lay.theirs.iter().all(|r| r.w == 26 && r.h == 26), "the slots are 26 px");
    let mut many = v.clone();
    many.theirs = (0..40).map(|i| Slot { item: Item::ALL[i % 10], count: 1, price: Some(1), chosen: false }).collect();
    let lay = layout(big, &many, &Font::proportional());
    let rows = lay.theirs.iter().map(|r| r.y).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(rows, 4, "ROWS_MAX is four");
    assert!(lay.theirs.iter().all(|r| within(lay.area, *r)), "every slot is inside the window");
    // A short world takes the rows off rather than letting the grid out of the window.
    let low = layout(Rect::new(0, 0, 900, 230), &many, &Font::proportional());
    assert!(low.theirs.iter().all(|r| within(low.win, *r)));
}

#[test]
fn a_slot_is_tinted_by_its_kind_and_tiered_by_its_price() {
    use super::paint::{kind_tint, price_tier};
    // Every kind has its own tint; items of one kind share it.
    for a in Item::ALL {
        for b in Item::ALL {
            assert_eq!(a.kind() == b.kind(), kind_tint(a) == kind_tint(b), "{a:?} {b:?}");
        }
    }
    // The tier never falls as the price rises, and the data reaches more than one tier.
    let mut by_price = Item::ALL.to_vec();
    by_price.sort_by_key(|i| i.base());
    assert!(by_price.windows(2).all(|w| price_tier(w[0]) <= price_tier(w[1])));
    assert!(price_tier(by_price[0]) < price_tier(by_price[9]));
    assert!(Item::ALL.iter().all(|&i| price_tier(i) <= 3));
}
