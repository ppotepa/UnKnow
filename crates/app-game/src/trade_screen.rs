//! The trade window: the keeper's goods and the player's in two grids of slots, the chosen item, how many and
//! for how much, and the keeper's last line. It draws the state of the open talk and changes none of its own: a
//! click sets the talk's bargain (`Conversation::deal`) and calls the same menu picks (`Pick::Ware`, `Pick::Bid`)
//! that the keys and the typed line use, so the window, the menu and the typed word share one state.
//!
//! The view (`TradeView`) is built from the game each frame with no logic of its own; the layout (`layout`) is
//! pure, so a test can read where every control stands and the same rectangles draw and hit-test.

use crate::converse::{Conversation, Stage};
use crate::converse::Pick;
use crate::game::Game;
use kernel::PersonId;
use pane::widgets::{self, AmountTone};
use pane::{Font, Painter, Pointer, Rect, Role, Theme};
use platform::Key;
use world::items::Item;

mod paint;
pub(crate) use paint::draw;
use paint::{paint, Hit};

/// The window's id on its desk.
const ID: u32 = 1;
/// Pixels kept between the window and the edge of the world.
const MARGIN: i32 = 8;
/// The side of a slot, and the distance from one slot to the next.
const CELL: i32 = 26;
const PITCH: i32 = 28;
/// The most rows of slots a grid shows.
const ROWS_MAX: usize = 4;
/// The width the window would like.
const WANTED_W: i32 = 460;

/// What the talk's stage lets the window do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    /// The wares are shown and nothing is chosen yet: a click chooses.
    Pick,
    /// A bargain is on the table: its count and offer can change, and it can be put to the keeper.
    Bid,
    /// The talk asks something else (a tone, the end): the menu's rows are the buttons.
    Words,
}

/// One slot of a grid: an item, how many, what the keeper asks or pays for one (`None`: they will not deal), and
/// whether it is the chosen one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Slot {
    pub item: Item,
    pub count: u16,
    pub price: Option<u32>,
    pub chosen: bool,
}

/// What the trade window draws; built from the game each frame, no logic of its own.
#[derive(Clone, PartialEq, Eq, Debug)]
#[allow(dead_code)] // the whole of the contract is kept; the window reads what it draws
pub(crate) struct TradeView {
    pub keeper: PersonId,
    pub keeper_name: String,
    pub keeper_role: String,
    /// The player's purse.
    pub purse: u32,
    /// The keeper's purse is shown only when the player has a way to know it; today never.
    pub keeper_purse_known: bool,
    pub theirs: Vec<Slot>,
    pub mine: Vec<Slot>,
    pub cart_buy: Vec<(Item, u16)>,
    pub cart_sell: Vec<(Item, u16)>,
    /// Coins for the whole bargain: the count times the offer.
    pub total: u32,
    /// Coins offered for one.
    pub offer: u32,
    /// The player holds the coins the bargain needs (always true for a sale).
    pub can_pay: bool,
    /// The keeper's last line.
    pub reply: String,
    /// The last thing that changed hands (wave 2).
    pub last: Option<String>,
    pub phase: Phase,
    /// The chosen item, and whether the player sells it.
    pub chosen: Option<(Item, bool)>,
    /// How many of the chosen item the bargain is for.
    pub count: u16,
    /// The labels of the talk's menu rows, in the `Words` phase.
    pub words: Vec<String>,
    /// The player's goods ticked as part payment, and what the keeper would pay for them in all.
    pub swap: Vec<(Item, u16)>,
    pub swap_value: u32,
    /// A click on the player's things ticks them for the swap.
    pub barter: bool,
    /// The line being edited can be set aside in the cart for another ware.
    pub can_add: bool,
    /// What the keeper asks now for the whole lot (the haggle's ask, or the fair price).
    pub ask: Option<u32>,
}

/// The chosen item: the bargain's while one is on the table, else the menu row the cursor stands on.
fn chosen_of(g: &Game, c: &Conversation) -> Option<(Item, bool)> {
    if matches!(c.stage, Stage::Bid | Stage::Tone | Stage::Over) {
        if let Some(d) = c.deal {
            return Some((d.item, d.seller == g.player));
        }
    }
    match &g.menu().get(c.cursor)?.pick {
        Pick::Ware(item, selling) => Some((*item, *selling)),
        _ => None,
    }
}

/// The view of the open trade, from the game as it stands; `None` when the trade window is not the open one.
pub(crate) fn trade_view(g: &Game) -> Option<TradeView> {
    if crate::windows::state(g) != Some(crate::windows::Win::Trade) {
        return None;
    }
    let c = g.conv.as_ref()?;
    let keeper = c.who;
    let world = g.sim.world();
    let chosen = chosen_of(g, c);
    let slot = |item: Item, count: u16, selling: bool| Slot { item, count, price: g.price_of(keeper, item, selling), chosen: chosen == Some((item, selling)) };
    let theirs: Vec<Slot> = town::commerce::public_offer(&g.soc, &g.sim, keeper, g.player).into_iter().map(|l| slot(l.item, l.shown, false)).collect();
    let mine: Vec<Slot> = g.inventory().into_iter().map(|(item, n)| slot(item, n, true)).collect();
    let purse = g.life.coins(&g.soc, g.player);
    let phase = match c.stage {
        Stage::Wares => Phase::Pick,
        Stage::Bid => Phase::Bid,
        _ => Phase::Words,
    };
    let deal = if phase == Phase::Pick { None } else { c.deal };
    let count = deal.map_or(0, |d| d.count);
    let selling = g.lot_selling();
    let lines = g.lot_lines();
    let total = if lines.is_empty() { 0 } else { g.lot_total() };
    let (cart_buy, cart_sell) = if selling { (Vec::new(), lines.clone()) } else { (lines.clone(), Vec::new()) };
    let buying = !cart_buy.is_empty();
    let swap = if selling { Vec::new() } else { c.cart.swap.clone() };
    let swap_value = g.swap_value(keeper, &swap);
    let ask = if lines.is_empty() { None } else { c.haggle.map(|h| h.ask).or_else(|| g.lot_fair(keeper, &lines, selling)) };
    let can_add = phase == Phase::Bid && deal.is_some() && (lines.len() < overmind::LOT_LINES);
    let words = if phase == Phase::Words { g.menu().into_iter().map(|r| r.label).collect() } else { Vec::new() };
    Some(TradeView {
        keeper,
        keeper_name: g.known.face_label(world, keeper),
        keeper_role: g.known.get(keeper).and_then(|a| a.trade.as_ref()).map(|(_, word)| word.clone()).unwrap_or_default(),
        purse,
        keeper_purse_known: false,
        theirs,
        mine,
        cart_buy,
        cart_sell,
        total,
        offer: deal.map_or(0, |d| if d.count > 0 { d.coins / d.count as u32 } else { 0 }),
        can_pay: !buying || total.saturating_sub(swap_value) <= purse,
        reply: c.line.clone(),
        last: g.last_trade_line(keeper),
        phase,
        chosen,
        count,
        words,
        swap,
        swap_value,
        barter: c.cart.barter,
        can_add,
        ask,
    })
}

/// The ink of the total: the warning one when the player cannot pay it.
pub(crate) fn total_tone(v: &TradeView) -> AmountTone {
    if v.can_pay {
        AmountTone::Plain
    } else {
        AmountTone::Warning
    }
}

/// A button of the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Button {
    /// Put the offer to the keeper as a haggle (the talk asks for a tone next).
    Negotiate,
    /// Put the offer to the keeper as it stands.
    Confirm,
    /// Set the line being edited aside in the cart, to pick another ware for the same lot.
    Add,
    /// Tick the player's things as part payment, or stop.
    Barter,
    /// Leave the trade.
    Close,
    /// The row of the talk's menu, by its index.
    Menu(usize),
}

/// A label with a minus and a plus round a value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Stepper {
    pub label: Rect,
    pub minus: Rect,
    pub value: Rect,
    pub plus: Rect,
}

/// Where everything of the window stands.
#[derive(Clone, Debug)]
#[allow(dead_code)] // the tests read the content rectangle too
pub(crate) struct Layout {
    pub win: Rect,
    /// The content: the window less its frame and title bar.
    pub area: Rect,
    pub header: Rect,
    pub for_sale: Rect,
    pub your_things: Rect,
    pub theirs: Vec<Rect>,
    pub mine: Vec<Rect>,
    pub detail: Rect,
    pub qty: Stepper,
    pub offer: Stepper,
    pub total: Rect,
    pub speech: Rect,
    /// The buttons: where, which, the label, and whether it can be pressed now.
    pub buttons: Vec<(Rect, Button, String, bool)>,
}

/// True when the cart holds no line yet.
fn cart_empty(v: &TradeView) -> bool {
    v.cart_buy.is_empty() && v.cart_sell.is_empty()
}

/// The buttons the stage of the talk calls for.
fn button_set(v: &TradeView) -> Vec<(Button, String, bool)> {
    match v.phase {
        Phase::Pick | Phase::Bid => {
            let cart = !v.cart_buy.is_empty() || !v.cart_sell.is_empty();
            let on = (v.phase == Phase::Bid && v.chosen.is_some()) || cart;
            let sells = !v.cart_sell.is_empty() || (cart_empty(v) && matches!(v.chosen, Some((_, true))));
            vec![
                (Button::Negotiate, "Negotiate".to_string(), on),
                (Button::Confirm, if sells { "Sell" } else { "Buy" }.to_string(), on && v.can_pay),
                (Button::Add, "Add".to_string(), v.can_add),
                (Button::Barter, if v.barter { "Barter: on" } else { "Barter" }.to_string(), on && !sells),
                (Button::Close, "Close".to_string(), true),
            ]
        }
        Phase::Words => {
            let mut set: Vec<(Button, String, bool)> = v.words.iter().enumerate().filter(|(_, w)| w.to_lowercase() != "close").map(|(i, w)| (Button::Menu(i), w.clone(), true)).collect();
            set.push((Button::Close, "Close".to_string(), true));
            set
        }
    }
}

/// A stepper whose label is `label_w` wide, with its left edge at (x, y).
fn stepper(x: i32, y: i32, label_w: i32) -> Stepper {
    Stepper {
        label: Rect::new(x, y, label_w, 13),
        minus: Rect::new(x + label_w, y, 13, 13),
        value: Rect::new(x + label_w + 14, y, 30, 13),
        plus: Rect::new(x + label_w + 45, y, 13, 13),
    }
}

/// The window's layout in a world rectangle, for a view. Pure.
pub(crate) fn layout(world: Rect, v: &TradeView, font: &Font) -> Layout {
    let w = WANTED_W.min(world.w - 2 * MARGIN).max(0);
    let half = ((w - 10 - 6) / 2).max(0);
    let cols = (((half + 2) / PITCH).max(1)) as usize;
    let rows_of = |n: usize| n.div_ceil(cols).clamp(1, ROWS_MAX);
    let speech_h = 2 * font.line + 6;
    let heights_of = |rows: usize| [11, 2, 10, rows as i32 * PITCH, 2, 24, 2, 13, 11, 2, speech_h, 3, 14];
    // As many rows as the world is tall enough for, down to one.
    let mut rows = rows_of(v.theirs.len()).max(rows_of(v.mine.len()));
    while rows > 1 && widgets::window_height_of(&heights_of(rows)) > world.h - 2 * MARGIN {
        rows -= 1;
    }
    let grid_h = rows as i32 * PITCH;
    let h = widgets::window_height_of(&heights_of(rows)).min(world.h - 2 * MARGIN).max(0);
    let win = world.centred(w, h, MARGIN);
    let area = Rect::new(win.x + 5, win.y + 5 + pane::TITLE, (win.w - 10).max(0), (win.h - 10 - pane::TITLE).max(0));
    let mut y = area.y;
    let mut take = |h: i32| {
        let r = Rect::new(area.x, y, area.w, h);
        y += h;
        r
    };
    let header = take(11);
    take(2);
    let labels = take(10);
    let grid = take(grid_h);
    take(2);
    let detail = take(24);
    take(2);
    let controls = take(13);
    let total = take(11);
    take(2);
    let speech = take(speech_h);
    take(3);
    let bar = take(14);
    let right_x = area.x + half + 6;
    let cells = |x0: i32, n: usize| -> Vec<Rect> {
        (0..n.min(cols * rows)).map(|i| Rect::new(x0 + (i % cols) as i32 * PITCH, grid.y + (i / cols) as i32 * PITCH, CELL, CELL)).collect()
    };
    let qty_w = font.measure_as("Qty", Role::Body) + 6;
    let offer_w = font.measure_as("Your offer", Role::Body) + 6;
    let set = button_set(v);
    let n = set.len().max(1) as i32;
    let bw = ((area.w - 4 * (n - 1)) / n).max(0);
    let buttons = set.into_iter().enumerate().map(|(i, (b, label, on))| (Rect::new(area.x + i as i32 * (bw + 4), bar.y, bw, bar.h), b, label, on)).collect();
    Layout {
        win,
        area,
        header,
        for_sale: Rect::new(area.x, labels.y, half, labels.h),
        your_things: Rect::new(right_x, labels.y, half, labels.h),
        theirs: cells(area.x, v.theirs.len()),
        mine: cells(right_x, v.mine.len()),
        detail,
        qty: stepper(area.x, controls.y, qty_w),
        offer: stepper(right_x, controls.y, offer_w),
        total,
        speech,
        buttons,
    }
}

/// Leaves the trade: Esc as often as the talk needs to end (a step back each, then the leave-taking, then the close).
fn close(g: &mut Game) {
    for _ in 0..6 {
        if g.conv.is_none() {
            break;
        }
        g.press(Key::Cancel);
    }
}

/// The most of `item` the chosen bargain can be for: what the keeper puts on show when the player buys, the
/// player's own when they sell.
fn most(g: &Game, keeper: PersonId, item: Item, selling: bool) -> u16 {
    if selling {
        g.soc.goods[g.player.index()].count(item)
    } else {
        g.shown_of(keeper, item)
    }
}

/// Chooses a ware as the menu would (`Pick::Ware`), from any stage of the bargain. A second click on the slot that
/// is chosen already adds one to the count.
fn pick_slot(g: &mut Game, item: Item, selling: bool) {
    // Barter on, with a purchase on the table: the player's things are ticked for the swap, not sold.
    if selling && g.conv.as_ref().is_some_and(|c| c.cart.barter) && !g.lot_selling() && !g.lot_lines().is_empty() {
        return g.lot_swap_step(item);
    }
    let player = g.player;
    let Some(c) = g.conv.as_mut() else { return };
    if c.stage == Stage::Bid && c.deal.is_some_and(|d| d.item == item && (d.seller == player) == selling) {
        step_count(g, 1);
        return;
    }
    if c.stage == Stage::Bid {
        c.stage = Stage::Wares;
    }
    if c.stage == Stage::Wares {
        g.choose(Pick::Ware(item, selling));
    }
}

/// Moves the count of the bargain by `by`, between 1 and what the seller has; the offer for one stays.
fn step_count(g: &mut Game, by: i32) {
    let Some((keeper, deal)) = g.conv.as_ref().and_then(|c| c.deal.map(|d| (c.who, d))) else { return };
    let limit = most(g, keeper, deal.item, deal.seller == g.player).max(1);
    let unit = deal.coins / deal.count.max(1) as u32;
    let count = (deal.count as i32 + by).clamp(1, limit as i32) as u16;
    if let Some(d) = g.conv.as_mut().and_then(|c| c.deal.as_mut()) {
        d.count = count;
        d.coins = unit * count as u32;
    }
    if let Some(c) = g.conv.as_mut() {
        c.haggle = None;
    }
}

/// Moves the coins offered for one by `by`, never below one; the total follows.
fn step_unit(g: &mut Game, by: i32) {
    let Some(d) = g.conv.as_mut().and_then(|c| c.deal.as_mut()) else { return };
    let unit = (d.coins / d.count.max(1) as u32) as i32;
    d.coins = (unit + by).max(1) as u32 * d.count as u32;
}

/// Puts the bargain to the keeper at the total it shows: as it is, or as a haggle (the talk then asks for a tone).
fn bid(g: &mut Game, haggle: bool) {
    g.lot_promote();
    if !g.conv.as_ref().is_some_and(|c| c.stage == Stage::Bid && c.deal.is_some()) {
        return;
    }
    let total = g.lot_total();
    g.choose(Pick::Bid(total, haggle));
}

/// What a click did, as the keys and the menu would do it.
fn apply(g: &mut Game, hit: Hit) {
    if hit.close {
        return close(g);
    }
    if let Some(b) = hit.button {
        match b {
            Button::Close => close(g),
            Button::Negotiate => bid(g, true),
            Button::Confirm => bid(g, false),
            Button::Add => {
                if !g.lot_add() {
                    g.say_toast("The lot is full.".to_string());
                }
            }
            Button::Barter => g.lot_barter_toggle(),
            Button::Menu(i) => {
                if let Some(row) = g.menu().into_iter().nth(i) {
                    g.choose(row.pick);
                }
            }
        }
        return;
    }
    if let Some((item, selling)) = hit.slot {
        return pick_slot(g, item, selling);
    }
    if hit.qty != 0 {
        step_count(g, hit.qty);
    }
    if hit.unit != 0 {
        step_unit(g, hit.unit);
    }
}

/// A left click while the trade window is open: what is under the pointer is chosen, stepped or pressed.
pub(crate) fn click(g: &mut Game, x: i32, y: i32) {
    let f = g.screen.frame;
    let mut buffer = pane::Buffer::new(f.w, f.h);
    let hit = {
        let mut p = Painter::new(&mut buffer);
        p.set_clip(g.screen.world);
        let theme = Theme::generate(g.sim.world().params.seed, &[platform::Rgb::default(); 64]);
        paint(&mut p, g, &theme, Pointer { x, y, pressed: true, released: true, ..Default::default() })
    };
    apply(g, hit);
}

/// A key while the trade window is open, before the menu sees it. Left and Right step along the wares as the arrows
/// of the menu do; true when taken. (The plus, minus and bracket keys the window was designed with are not keys of
/// the platform yet, so the count and the offer are stepped by the mouse.)
pub(crate) fn key(g: &mut Game, key: Key) -> bool {
    if !matches!(key, Key::Left | Key::Right) || crate::windows::state(g) != Some(crate::windows::Win::Trade) {
        return false;
    }
    let len = g.menu().len().max(1);
    let Some(c) = g.conv.as_mut().filter(|c| c.stage == Stage::Wares) else { return false };
    c.cursor = if key == Key::Right { (c.cursor + 1) % len } else { (c.cursor + len - 1) % len };
    true
}

#[cfg(test)]
mod tests;
