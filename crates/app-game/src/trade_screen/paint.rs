//! Painting the trade window: the slots tinted by kind and ringed by price, the detail strip, the steppers, the
//! speech and the buttons. The same call draws and hit-tests (`paint` answers a `Hit`), so a click cannot miss what is drawn.

use super::{layout, total_tone, trade_view, Button, Phase, Slot, ID};
use crate::game::Game;
use pane::widgets::{self, fit, AmountTone};
use pane::{ButtonStyle, Desk, Font, FrameSurface, IconId, Input, Painter, Pointer, Rect, Role, Theme};
use present::palette as pal;
use town::item_words::ItemWords;
use world::items::{Item, Kind};

/// The tint laid over a slot for the kind of its item: a palette index that does not move with the theme.
pub(super) fn kind_tint(item: Item) -> u8 {
    match item.kind() {
        Kind::Weapon => pal::ROOF,
        Kind::Armour => pal::WATER_ALT,
        Kind::Potion => pal::LEAF_ALT,
        Kind::Food => pal::CROP,
        Kind::Goods => pal::DIRT,
    }
}

/// How dear an item is, 0 to 3, from its price in coins before anyone haggles (`Item::base`): there is no rarity
/// field in the data, so the price stands for it.
pub(super) fn price_tier(item: Item) -> u8 {
    match item.base() {
        0..=9 => 0,
        10..=24 => 1,
        25..=49 => 2,
        _ => 3,
    }
}

/// The buttons that put the bargain forward are drawn in the accent when they can be pressed.
fn primary(b: Button) -> bool {
    matches!(b, Button::Confirm | Button::Negotiate)
}

/// What the tooltip over a slot says: the name and price, then what the item is and does.
fn slot_tip(s: &Slot) -> String {
    let head = match s.price {
        Some(p) => format!("{}, {p} coins", s.item.name()),
        None => format!("{}, not for trade", s.item.name()),
    };
    match s.item.blurb() {
        Some(b) => format!("{head}. {b}. {}", s.item.stat_line()),
        None => format!("{head}. {}", s.item.stat_line()),
    }
}

/// What the pointer met while the window was drawn.
#[derive(Default, Debug, PartialEq, Eq)]
pub(super) struct Hit {
    pub(super) close: bool,
    pub(super) button: Option<Button>,
    pub(super) slot: Option<(Item, bool)>,
    /// -1 or +1 for the count's minus and plus.
    pub(super) qty: i32,
    /// -1 or +1 for the offer's minus and plus.
    pub(super) unit: i32,
}

/// A small square button of a stepper; when it is off, only the mark is drawn. True when pressed.
fn pad(ui: &mut pane::Ui, r: Rect, label: &str, on: bool) -> bool {
    if on {
        return ui.button(r, label);
    }
    let t = *ui.theme;
    ui.well(r);
    let w = ui.font.measure_as(label, Role::Body);
    ui.font.draw_as(ui.p, r.x + (r.w - w) / 2, r.y + (r.h - 8) / 2, label, t.faint, Role::Body);
    false
}

/// A number centred in a sunken box.
fn value_box(ui: &mut pane::Ui, r: Rect, text: &str, on: bool) {
    let t = *ui.theme;
    ui.well(r);
    let w = ui.font.measure_as(text, Role::Body);
    ui.font.draw_as(ui.p, r.x + (r.w - w) / 2, r.y + (r.h - 8) / 2, text, if on { t.ink } else { t.faint }, Role::Body);
}

/// Draws the window with `pane` and answers where the pointer is on it: the same call draws and hit-tests, so a
/// click can never miss what is drawn.
pub(super) fn paint(p: &mut Painter, g: &Game, theme: &Theme, pointer: Pointer) -> Hit {
    let font = Font::proportional();
    let Some(v) = trade_view(g) else { return Hit::default() };
    let world = g.screen.world;
    let lay = layout(world, &v, &font);
    let input = Input { pointer, nav: Vec::new() };
    let mut desk = Desk::default();
    desk.open_in(ID, lay.win, world);
    desk.begin(&input, world);
    let title = format!("Trade with {}", v.keeper_name);
    let (tips, hit) = {
        let (mut ui, close) = desk.ui(ID, p, theme, &font, &input, &title);
        let t = *theme;
        let mut hit = Hit { close, ..Hit::default() };
        let bargain = v.phase == Phase::Bid && v.chosen.is_some();

        // The header: the keeper, what they are, and the player's purse.
        let half = lay.header.w / 2;
        let name = fit(&font, &v.keeper_name, (half - 8).max(0));
        let end = font.draw_as(ui.p, lay.header.x, lay.header.y, &name, t.ink, Role::Heading);
        let role = fit(&font, &v.keeper_role, (lay.header.x + half - end - 6).max(0));
        font.draw_as(ui.p, end + 6, lay.header.y + 1, &role, t.faint, Role::Body);
        widgets::currency_row(&mut ui, Rect::new(lay.header.x + half, lay.header.y, lay.header.w - half, 10), "Your purse", v.purse, AmountTone::Plain);

        // The two grids.
        font.draw_as(ui.p, lay.for_sale.x, lay.for_sale.y, "For sale", t.faint, Role::Body);
        font.draw_as(ui.p, lay.your_things.x, lay.your_things.y, "Your things", t.faint, Role::Body);
        for (selling, slots, cells) in [(false, &v.theirs, &lay.theirs), (true, &v.mine, &lay.mine)] {
            for (s, r) in slots.iter().zip(cells) {
                let ticked = selling && v.swap.iter().any(|w| w.0 == s.item);
                let cell = widgets::Slot { icon: IconId::Item(s.item as u8), count: s.count, chosen: s.chosen || ticked, dim: s.price.is_none() || s.count == 0 };
                let sh = widgets::item_slot_tinted(&mut ui, *r, &cell, Some(kind_tint(s.item)), price_tier(s.item));
                if sh.clicked {
                    hit.slot = Some((s.item, selling));
                }
                if sh.hovered {
                    ui.tooltip(&slot_tip(s));
                }
            }
        }

        // The strip for the chosen item.
        let d = lay.detail;
        match v.chosen {
            Some((item, selling)) => {
                let list = if selling { &v.mine } else { &v.theirs };
                let slot = list.iter().find(|s| s.item == item);
                pane::draw(ui.p, IconId::Item(item as u8), d.x + 2, d.y + 2, 12, 1, t.ink, t.accent);
                font.draw_as(ui.p, d.x + 20, d.y + 2, item.name(), t.ink, Role::Heading);
                let price = slot.and_then(|s| s.price);
                match price {
                    Some(p) => {
                        pane::draw_money(ui.p, &font, d.x + 20, d.y + 13, p, t.ink);
                    }
                    None => {
                        font.draw_as(ui.p, d.x + 20, d.y + 13, "will not deal", t.faint, Role::Body);
                    }
                }
                let held = format!("{} {}", if selling { "you have" } else { "in stock" }, slot.map_or(0, |s| s.count));
                let hw = font.measure_as(&held, Role::Body);
                font.draw_as(ui.p, d.x + d.w - hw - 2, d.y + 13, &held, t.faint, Role::Body);
                // What it is for and what it does, between the price and the stock.
                let stats = fit(&font, &item.stat_line(), (d.w - 20 - hw - 60).max(0));
                font.draw_as(ui.p, d.x + 64, d.y + 13, &stats, t.faint, Role::Body);
            }
            None => {
                font.draw_as(ui.p, d.x + 2, d.y + 8, "Choose something to buy or sell.", t.faint, Role::Body);
            }
        }

        // The lot, when it has more than one line, and what is given in part payment.
        if v.cart_buy.len() + v.cart_sell.len() > 1 || !v.swap.is_empty() {
            let lines: Vec<String> = v.cart_buy.iter().chain(&v.cart_sell).map(|(i, n)| format!("{} {n}", i.name())).collect();
            let mut text = format!("Lot: {}", lines.join(", "));
            if !v.swap.is_empty() {
                let give: Vec<String> = v.swap.iter().map(|(i, n)| format!("{} {n}", i.name())).collect();
                text.push_str(&format!(" | give: {}", give.join(", ")));
            }
            let text = fit(&font, &text, d.w / 2);
            let w = font.measure_as(&text, Role::Body);
            font.draw_as(ui.p, d.x + d.w - w - 2, d.y + 2, &text, t.faint, Role::Body);
        }

        // How many, and for how much each.
        for (st, name, value, minus_on, plus_on) in [
            (lay.qty, "Qty", v.count.to_string(), bargain && v.count > 1, bargain),
            (lay.offer, "Your offer", v.offer.to_string(), bargain && v.offer > 1, bargain),
        ] {
            font.draw_as(ui.p, st.label.x, st.label.y + 3, name, if bargain { t.ink } else { t.faint }, Role::Body);
            let step = if name == "Qty" { &mut hit.qty } else { &mut hit.unit };
            if pad(&mut ui, st.minus, "-", minus_on) {
                *step -= 1;
            }
            value_box(&mut ui, st.value, &value, bargain);
            if pad(&mut ui, st.plus, "+", plus_on) {
                *step += 1;
            }
        }

        // The total, in the warning ink when it is more than the purse.
        let lot = v.cart_buy.len() + v.cart_sell.len() > 1;
        let label = if lot {
            "Lot total".to_string()
        } else if v.count > 1 {
            format!("Total  {} x {}", v.count, v.offer)
        } else {
            "Total".to_string()
        };
        let label = if v.swap_value > 0 { format!("{label}, less {} in goods", v.swap_value) } else { label };
        widgets::currency_row(&mut ui, lay.total, &label, v.total.saturating_sub(v.swap_value), total_tone(&v));

        // The keeper's last line.
        ui.well(lay.speech);
        let inner = lay.speech.inset(3);
        let mut lines = font.wrap_as(&v.reply, inner.w, Role::Body);
        if lines.len() > 2 {
            lines.truncate(2);
            let second = format!("{} ..", lines[1]);
            lines[1] = fit(&font, &second, inner.w);
        }
        for (i, line) in lines.iter().enumerate() {
            font.draw_as(ui.p, inner.x, inner.y + i as i32 * font.line, line, t.ink, Role::Body);
        }

        // The buttons.
        for (r, b, label, on) in &lay.buttons {
            if *on {
                let style = if primary(*b) { ButtonStyle::Primary } else { ButtonStyle::Plain };
                if ui.button_styled(*r, label, style) {
                    hit.button = Some(*b);
                }
            } else {
                ui.well(*r);
                let w = font.measure_as(label, Role::Body);
                font.draw_as(ui.p, r.x + (r.w - w) / 2, r.y + (r.h - 8) / 2, label, t.faint, Role::Body);
            }
        }
        (std::mem::take(&mut ui.tips), hit)
    };
    pane::draw_tips(p, theme, &font, &tips);
    hit
}

/// Draws the open trade window over the world, after the world and before the side.
pub(crate) fn draw(frame: &mut platform::Frame, g: &Game) {
    let colors: [platform::Rgb; 64] = std::array::from_fn(|i| frame.palette[i]);
    let theme = Theme::generate(g.sim.world().params.seed, &colors);
    let pointer = if g.pointer.shown { Pointer { x: g.pointer.x, y: g.pointer.y, ..Default::default() } } else { Pointer { x: -1000, y: -1000, ..Default::default() } };
    let mut surface = FrameSurface::new(frame);
    let mut p = Painter::new(&mut surface);
    p.set_clip(g.screen.world);
    paint(&mut p, g, &theme, pointer);
}

