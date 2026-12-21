//! Tests of the slots, the amount row and the cards. Layout and hit-tests only: nothing here reads a picture.

use super::*;
use crate::IconId;

/// An input with the pointer at (x, y), the button just let go.
fn click_at(x: i32, y: i32) -> Input {
    Input { pointer: Pointer { x, y, released: true, ..Default::default() }, nav: Vec::new() }
}

/// Runs a drawing call on a 400x300 buffer of marker pixels with the given input; returns the buffer and the result.
fn run<R>(inp: &Input, f: impl FnOnce(&mut Ui) -> R) -> (Buffer, R) {
    let (th, font) = (theme(), Font::proportional());
    let mut buf = Buffer::new(400, 300);
    buf.px.fill(MARK);
    let out = {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, inp, Rect::new(0, 0, 400, 300), false);
        f(&mut ui)
    };
    (buf, out)
}

fn inside(outer: Rect, r: Rect) -> bool {
    r.w == 0 || r.h == 0 || (r.x >= outer.x && r.y >= outer.y && r.x + r.w <= outer.x + outer.w && r.y + r.h <= outer.y + outer.h)
}

fn centre(r: Rect) -> (i32, i32) {
    (r.x + r.w / 2, r.y + r.h / 2)
}

fn bread(n: u16, chosen: bool, dim: bool) -> Slot {
    Slot { icon: IconId::Item(7), count: n, chosen, dim }
}

fn offer(text: &str) -> OfferCardModel {
    OfferCardModel {
        title: "Wanted: a hand at the forge".into(),
        who: "Harl the smith of the lower road".into(),
        role: "smith".into(),
        place: "the forge by the ford".into(),
        when: "before noon".into(),
        text: text.into(),
        reward: 12,
        wants: vec![(IconId::Item(0), 2), (IconId::Item(7), 1)],
        status_word: "open".into(),
        new: true,
        posted: true,
        actions: vec!["Read".into(), "Accept".into(), "Decline".into()],
    }
}

const LONG: &str = "The forge wants a strong back for the winter; the work is hot and the hours are long, but the bread is good and the coin is paid at dusk each day without argument.";

#[test]
fn an_item_slot_hit_matches_its_rect() {
    let r = Rect::new(50, 40, 24, 24);
    for (x, y, on) in [(50, 40, true), (73, 63, true), (60, 50, true), (49, 50, false), (74, 50, false), (60, 39, false), (60, 64, false)] {
        let (_, hit) = run(&click_at(x, y), |ui| item_slot(ui, r, &bread(3, false, false)));
        assert_eq!((hit.hovered, hit.clicked), (on, on), "pointer at ({x}, {y})");
        assert_eq!(hit.rect, r);
    }
    let (_, hit) = run(&Input { pointer: Pointer { x: 60, y: 50, ..Default::default() }, nav: Vec::new() }, |ui| item_slot(ui, r, &bread(3, false, false)));
    assert!(hit.hovered && !hit.clicked, "a pointer resting on the slot hovers, it does not click");
}

#[test]
fn a_chosen_slot_draws_an_outline() {
    let th = theme();
    let r = Rect::new(50, 40, 24, 24);
    let at = |buf: &Buffer, x: i32, y: i32| buf.px[(y * buf.w + x) as usize];
    let off = input();
    let (plain, _) = run(&off, |ui| item_slot(ui, r, &bread(3, false, false)));
    let (chosen, _) = run(&off, |ui| item_slot(ui, r, &bread(3, true, false)));
    for (x, y) in [(r.x, r.y), (r.x + r.w - 1, r.y + r.h - 1), (r.x + 1, r.y + 8), (r.x + r.w - 2, r.y + 8)] {
        assert_eq!(at(&chosen, x, y), th.accent, "chosen outline at ({x}, {y})");
        assert_ne!(at(&plain, x, y), th.accent, "no outline when not chosen at ({x}, {y})");
    }
    assert!(outside_is_marker(&chosen, r) && outside_is_marker(&plain, r));
    let (dim, _) = run(&off, |ui| item_slot(ui, r, &bread(0, false, true)));
    assert_ne!(dim.px, plain.px, "an empty slot looks different");
    assert!(outside_is_marker(&dim, r));
}

#[test]
fn an_offer_card_wraps_long_text_inside_its_rect() {
    let font = Font::proportional();
    for (w, h) in [(180, 120), (150, 110), (120, 90), (90, 60), (60, 40)] {
        let r = Rect::new(20, 20, w, h);
        let m = offer(LONG);
        let lay = offer_card_layout(&font, r, &m);
        assert!(lay.text.len() <= 2, "{w}x{h}: {} text lines", lay.text.len());
        for line in &lay.text {
            assert!(font.measure_as(line, Role::Body) <= r.w - 8, "{w}x{h}: a line of {} px", font.measure_as(line, Role::Body));
        }
        let mut parts = vec![lay.portrait, lay.who, lay.role, lay.status, lay.text_rect, lay.body];
        parts.extend(lay.title);
        parts.extend(lay.meta.as_ref().map(|m| m.0));
        parts.extend(lay.wants.iter().map(|w| w.0));
        parts.extend(lay.reward);
        parts.extend(lay.actions.iter().map(|a| a.0));
        for p in parts {
            assert!(inside(r, p), "{w}x{h}: {p:?} leaves {r:?}");
        }
        let (buf, _) = run(&input(), |ui| offer_card(ui, r, &m, &mut |_, _| {}));
        assert!(outside_is_marker(&buf, r), "{w}x{h} draws outside");
    }
    let wide = offer_card_layout(&font, Rect::new(20, 20, 180, 120), &offer(LONG));
    assert_eq!(wide.text.len(), 2);
    assert!(wide.text[1].ends_with(".."), "a text of more than two lines ends in the mark: {:?}", wide.text);
    assert_eq!(offer_card_layout(&font, Rect::new(20, 20, 180, 120), &offer("Short.")).text, vec!["Short.".to_string()]);
}

#[test]
fn an_offer_card_with_no_reward_shows_no_coin() {
    let font = Font::proportional();
    let r = Rect::new(20, 20, 180, 120);
    let mut m = offer("Short.");
    m.reward = 0;
    assert_eq!(offer_card_layout(&font, r, &m).reward, None);
    m.reward = 12;
    let with = offer_card_layout(&font, r, &m);
    let coin = with.reward.expect("a reward of 12 shows its coin");
    assert!(inside(r, coin) && coin.x + coin.w == r.x + r.w - 4, "the coin sits at the right edge: {coin:?}");
    // No reward and nothing asked: no row at all.
    m.reward = 0;
    m.wants.clear();
    let bare = offer_card_layout(&font, r, &m);
    assert!(bare.reward.is_none() && bare.wants.is_empty());
}

#[test]
fn offer_card_actions_hit_in_order() {
    let font = Font::proportional();
    let r = Rect::new(20, 20, 200, 120);
    let m = offer("Short.");
    let lay = offer_card_layout(&font, r, &m);
    assert_eq!(lay.actions.len(), 3);
    for pair in lay.actions.windows(2) {
        assert!(pair[0].0.x + pair[0].0.w <= pair[1].0.x, "buttons do not overlap and run left to right");
    }
    for (i, (b, label)) in lay.actions.iter().enumerate() {
        assert_eq!(label, &m.actions[i]);
        let (x, y) = centre(*b);
        let (_, hit) = run(&click_at(x, y), |ui| offer_card(ui, r, &m, &mut |_, _| {}));
        assert_eq!(hit, OfferHit { action: Some(i), find_author: false, details: false }, "button {i}");
    }
    let (x, y) = centre(lay.portrait);
    let (_, hit) = run(&click_at(x, y), |ui| offer_card(ui, r, &m, &mut |_, _| {}));
    assert_eq!(hit, OfferHit { action: None, find_author: true, details: false });
    let (x, y) = centre(lay.body);
    let (_, hit) = run(&click_at(x, y), |ui| offer_card(ui, r, &m, &mut |_, _| {}));
    assert_eq!(hit, OfferHit { action: None, find_author: false, details: true });
    let (_, hit) = run(&click_at(r.x + r.w + 5, r.y), |ui| offer_card(ui, r, &m, &mut |_, _| {}));
    assert_eq!(hit, OfferHit::default());
    // Too many buttons for the width: all still there, in order, inside the card.
    let mut crowded = offer("Short.");
    crowded.actions = ["Read", "Accept", "Decline", "Track", "Find author"].iter().map(|s| s.to_string()).collect();
    let narrow = Rect::new(20, 20, 150, 120);
    let lay = offer_card_layout(&font, narrow, &crowded);
    assert_eq!(lay.actions.len(), 5);
    assert!(lay.actions.iter().all(|a| inside(narrow, a.0)));
}

#[test]
fn the_amount_sits_at_the_right_edge_and_a_warning_changes_its_ink() {
    let r = Rect::new(30, 30, 120, 10);
    let (plain, money) = run(&input(), |ui| currency_row(ui, r, "Total", 12, AmountTone::Plain));
    assert_eq!(money.x + money.w, r.x + r.w);
    assert!(inside(r, money));
    let (warn, _) = run(&input(), |ui| currency_row(ui, r, "Total", 12, AmountTone::Warning));
    assert!(outside_is_marker(&warn, r));
    assert!(warn.px.contains(&WARN_INK) && !plain.px.contains(&WARN_INK) || theme().ink == WARN_INK);
}

#[test]
fn person_card_lists_unknown_as_unknown() {
    let font = Font::proportional();
    let mut m = PersonCardModel { name: "Kan".into(), role: "smith".into(), ..Default::default() };
    let text = |m: &PersonCardModel| person_card_lines(&font, 400, m).into_iter().map(|l| l.text).collect::<Vec<_>>();
    let lines = text(&m);
    for want in ["Usually at: unknown", "Hours: unknown", "Last met: unknown", "nothing yet"] {
        assert!(lines.iter().any(|l| l == want), "{want:?} missing from {lines:?}");
    }
    m.usually_at = Some("the forge".into());
    m.knows = vec![("pays fairly".into(), "told by Mara".into())];
    let lines = text(&m);
    assert!(lines.iter().any(|l| l == "Usually at: the forge"));
    assert!(lines.iter().any(|l| l.contains("pays fairly (told by Mara)")), "{lines:?}");
    assert!(!lines.iter().any(|l| l == "nothing yet"));
    // Drawn in a small rectangle: whole lines only, the rest counted, nothing outside.
    for h in [30, 60, 120] {
        let r = Rect::new(20, 20, 140, h);
        let (buf, hidden) = run(&input(), |ui| person_card(ui, r, &m));
        assert!(outside_is_marker(&buf, r), "height {h}");
        assert_eq!(hidden > 0, h < 120, "height {h} hides {hidden}");
    }
}

#[test]
fn a_tint_and_a_tier_change_the_slot_and_a_dim_slot_takes_neither() {
    let r = Rect::new(10, 10, 26, 26);
    let paint = |tint: Option<u8>, tier: u8, dim: bool| run(&click_at(-1, -1), |ui| item_slot_tinted(ui, r, &bread(1, false, dim), tint, tier)).0.px;
    let plain = paint(None, 0, false);
    assert_eq!(plain, run(&click_at(-1, -1), |ui| item_slot(ui, r, &bread(1, false, false))).0.px, "item_slot is the untinted tier 0 slot");
    assert_ne!(plain, paint(Some(present::palette::ROOF), 0, false), "a tint paints the ground");
    let count = |px: &[u8], c: u8| px.iter().filter(|&&p| p == c).count();
    let ringed = paint(None, 2, false);
    assert!(count(&ringed, TIER_RIMS[1]) >= 4 * 24, "tier 2 rings the slot in its colour");
    let gold = paint(None, 3, false);
    assert!(count(&gold, TIER_RIMS[2]) > count(&ringed, TIER_RIMS[1]), "tier 3 rings it twice");
    assert_eq!(paint(Some(present::palette::ROOF), 3, true), paint(None, 0, true), "a dim slot takes neither tint nor tier");
}
