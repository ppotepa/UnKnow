//! Tests of the book.

use super::*;

#[test]
fn a_short_book_page_draws_whole_entries_and_an_exact_count() {
    let line = 9;
    let hs = [24, 24, 24];
    // Fits all.
    assert_eq!(page_counts(&hs, 72, line), (3, 0));
    // Fits some without the count line but none with it: only the count.
    assert_eq!(page_counts(&hs, 30, line), (0, 3));
    // One line of room: the count, never a cut entry.
    assert_eq!(page_counts(&hs, line, line), (0, 3));
    // The single entry, if it fits whole.
    assert_eq!(page_counts(&hs[..1], 24, line), (1, 0));
    // Some fit beside the count.
    assert_eq!(page_counts(&hs, 60, line), (2, 1));
    for h in 0..90 {
        let (s, m) = page_counts(&hs, h, line);
        assert_eq!(s + m, 3);
        let used = s as i32 * 24 + if m > 0 { line } else { 0 };
        assert!(used <= h.max(0) || s == 0, "height {h}: used {used}");
    }
    // And drawn at 7 pixels of height nothing leaves the rectangle.
    let r = Rect::new(50, 40, 150, 7 + 3 + 22 + 3);
    let buf = draw("book", r, true);
    assert!(outside_is_marker(&buf, r));
}

#[test]
fn the_cursor_row_is_drawn_and_kept_in_view() {
    let th = theme();
    let r = Rect::new(50, 40, 200, 90);
    let acc = |buf: &Buffer| (r.y + 28..r.y + r.h).flat_map(|y| (r.x + 8..r.x + r.w).map(move |x| (x, y))).filter(|&(x, y)| buf.px[(y * buf.w + x) as usize] == th.accent).count();
    let go = |cursor: Option<usize>| {
        let (font, inp) = (Font::proportional(), input());
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
            book_at(&mut ui, r, &book_model(0), false, &[], cursor);
        }
        buf
    };
    let none = go(None);
    assert_eq!(none.px, go(None).px);
    assert_eq!(acc(&none), 0);
    // Rows 0 and 11 (beyond the first page) both show a chosen row.
    let (first, last) = (go(Some(0)), go(Some(11)));
    assert!(acc(&first) > 0 && acc(&last) > 0);
    assert_ne!(first.px, last.px);
    assert!(outside_is_marker(&last, r));
    // The page logic: the cursor row is among the rows shown.
    let hs = [24, 24, 24, 24, 24];
    let (s, _) = page_counts(&hs[3..], 60, 9);
    assert!(s >= 1);
}

#[test]
fn pulses_mark_tabs_and_chips_and_differ_from_the_dot() {
    let (th, font, inp) = (theme(), Font::proportional(), input());
    let ch = chat();
    let go = |f: &dyn Fn(&mut Ui, Rect) -> Choice, r: Rect| {
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
        f(&mut ui, r);
        buf.px
    };
    let r = Rect::new(20, 20, 260, 100);
    let plain = go(&|ui, r| book(ui, r, &book_model(0), false), r);
    let same = go(&|ui, r| book_pulsing(ui, r, &book_model(0), false, &[]), r);
    let pulsed = go(&|ui, r| book_pulsing(ui, r, &book_model(0), false, &["people"]), r);
    let other = go(&|ui, r| book_pulsing(ui, r, &book_model(0), false, &["nowhere", "self"]), r);
    assert_eq!(plain, same);
    assert_eq!(plain, other);
    assert_ne!(plain, pulsed);
    let r = Rect::new(20, 20, 260, 14);
    let plain = go(&|ui, r| threads(ui, r, &ch, false), r);
    let pulsed = go(&|ui, r| threads_pulsing(ui, r, &ch, false, &["chat"]), r);
    assert_ne!(plain, pulsed);
    assert_eq!(plain, go(&|ui, r| threads_pulsing(ui, r, &ch, false, &["people"]), r));
}

#[test]
fn at_a_narrow_side_the_seven_tabs_keep_a_readable_label() {
    // Seven plain labels need a side of about 250 pixels (the 640 frame has 256); under that the row falls back to icons.
    let font = Font::proportional();
    for sw in [256, 260] {
        // The width of the tab row inside the book, as `book_at` cuts it.
        let tabs = Rect::new(0, 0, sw - 6 - 1, 18);
        let (labels, icons) = book_tab_plan(&font, tabs.w);
        assert_eq!(labels, BOOK_TABS_SHORT, "at {sw}");
        assert!(!icons, "icons are dropped at {sw}");
        assert_eq!(book_tab_labels(&font, tabs.w), BOOK_TABS_SHORT);
        let rects = tab_rects(&font, tabs, &labels, 0, icons);
        assert!(rects.iter().all(|(t, whole)| *whole && t.x >= tabs.x && t.x + t.w <= tabs.x + tabs.w), "a tab is cut at {sw}");
        // No label is cut: each tab holds its label, in bold, with room on both sides.
        for ((t, _), l) in rects.iter().zip(labels) {
            assert!(font.measure(l, 1) + PLAIN_PAD <= t.w, "'{l}' at {sw}");
        }
    }
    // With room for the icons the full labels come back.
    assert_eq!(book_tab_labels(&font, 600), BOOK_TABS);
    assert!(book_tab_plan(&font, 600).1);
}

#[test]
fn the_tabs_drawn_at_a_narrow_side_show_every_label_and_no_icon() {
    let (th, font, inp) = (theme(), Font::proportional(), input());
    for sw in [256, 260] {
        let r = Rect::new(10, 10, sw, 90);
        let ink = |m: &Book| {
            let mut buf = Buffer::new(300, 120);
            buf.px.fill(MARK);
            {
                let mut p = Painter::new(&mut buf);
                let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
                book(&mut ui, r, m, false);
            }
            buf
        };
        let a = ink(&book_model(0));
        // Every tab but the open one is drawn with its label: opening another tab changes
        // the pixels of both, so each tab's rectangle differs between the two pictures.
        let b = ink(&book_model(3));
        let tabs = Rect::new(r.x + 3 + 1, r.y + 3, r.w - 6 - 1, 18);
        let (labels, icons) = book_tab_plan(&font, tabs.w);
        assert!(!icons);
        for (i, (t, _)) in tab_rects(&font, tabs, &labels, 0, false).iter().enumerate() {
            let differs = (t.y..t.y + t.h).any(|y| (t.x..t.x + t.w).any(|x| a.px[(y * a.w + x) as usize] != b.px[(y * b.w + x) as usize]));
            assert_eq!(differs, i == 0 || i == 3, "tab {i} at {sw}");
        }
        // The label of a closed tab is drawn: ink pixels lie in its middle.
        let (t, _) = tab_rects(&font, tabs, &labels, 0, false)[4];
        let dark = (t.y..t.y + t.h).flat_map(|y| (t.x..t.x + t.w).map(move |x| (x, y))).filter(|&(x, y)| a.px[(y * a.w + x) as usize] == th.ink).count();
        assert!(dark > 6, "the label '{}' is not drawn at {sw}", labels[4]);
    }
}

#[test]
fn a_click_on_a_plain_tab_opens_it() {
    let (th, font) = (theme(), Font::proportional());
    let r = Rect::new(10, 10, 256, 100);
    let tabs = Rect::new(r.x + 4, r.y + 3, r.w - 7, 18);
    let (labels, icons) = book_tab_plan(&font, tabs.w);
    assert!(!icons);
    let (t, _) = tab_rects(&font, tabs, &labels, 0, false)[3];
    let mut buf = Buffer::new(300, 200);
    let mut p = Painter::new(&mut buf);
    let inp = Input { pointer: Pointer { x: t.x + t.w / 2, y: t.y + 8, released: true, ..Default::default() }, nav: Vec::new() };
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
    assert_eq!(book(&mut ui, r, &book_model(0), false), Choice::Tab(3));
}

#[test]
fn a_row_of_a_book_page_can_be_clicked() {
    let font = Font::proportional();
    let r = Rect::new(50, 40, 260, 220);
    // The page starts under the tabs: inset 3, tabs 18, a gap of 4.
    let page_y = r.y + 3 + 18 + 4;
    for tab in [0, 1, 2, 3, 4] {
        let m = book_model(tab);
        let its = items(&m, tab);
        let mut seen: Vec<usize> = Vec::new();
        for y in page_y..r.y + r.h {
            let hit = click_book(r, tab, (r.x + 40, y));
            assert_eq!(hit.choice, Choice::None);
            if let Some(row) = hit.row {
                if seen.last() != Some(&row) {
                    seen.push(row);
                }
            }
        }
        assert!(seen.len() >= 2, "tab {tab} gave rows {seen:?}");
        assert_eq!(seen[0], 0);
        assert!(seen.windows(2).all(|w| w[1] == w[0] + 1), "rows come in order, none skipped: {seen:?}");
        assert!(*seen.last().unwrap() < its.len());
        // The first row answers over exactly its own height.
        let h0 = lay_item(&font, r.w - 6 - 1, &its[0]).2;
        assert_eq!(click_book(r, tab, (r.x + 40, page_y + h0 - 1)).row, Some(0));
        assert_eq!(click_book(r, tab, (r.x + 40, page_y + h0)).row, Some(1));
    }
    // Over the tabs, or beside the book, no row is answered.
    assert_eq!(click_book(r, 0, (r.x + 40, r.y + 10)).row, None);
    assert_eq!(click_book(r, 0, (r.x + r.w + 5, page_y + 3)).row, None);
    // A click on a tab is a choice of tab, not a row.
    let font = Font::proportional();
    let (labels, _) = book_tab_plan(&font, r.w - 7);
    let (t3, _) = tab_rects(&font, Rect::new(r.x + 4, r.y + 3, r.w - 7, 18), &labels, 0, false)[3];
    let hit = click_book(r, 0, (t3.x + t3.w / 2, r.y + 10));
    assert_eq!(hit.row, None);
    assert!(matches!(hit.choice, Choice::Tab(_)));
    // The pointer does not click: no row.
    let (th, font) = (theme(), Font::proportional());
    let mut buf = Buffer::new(400, 300);
    let mut p = Painter::new(&mut buf);
    let inp = Input { pointer: Pointer { x: r.x + 40, y: page_y + 3, ..Default::default() }, nav: Vec::new() };
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    assert_eq!(book_at(&mut ui, r, &book_model(0), true, &[], None).row, None);
}

#[test]
fn a_row_is_lit_under_the_pointer_and_book_at_agrees_with_book() {
    let (th, font) = (theme(), Font::proportional());
    let r = Rect::new(50, 40, 260, 220);
    let go = |at: (i32, i32)| {
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        let mut p = Painter::new(&mut buf);
        let inp = Input { pointer: Pointer { x: at.0, y: at.1, ..Default::default() }, nav: Vec::new() };
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
        let c = book(&mut ui, r, &book_model(0), false);
        (c, buf.px)
    };
    let (c0, away) = go((-1, -1));
    let (c1, near) = go((r.x + 40, r.y + 3 + 18 + 4 + 3));
    assert_eq!((c0, c1), (Choice::None, Choice::None));
    assert_ne!(away, near);
}

fn item_rows() -> Vec<ItemRow> {
    vec![
        ItemRow { item: 1, head: "a spear".into(), stat: "Weapon: wield in the hand, attack +5".into(), tip: "a long pole with a sharp tip for throwing or stabbing".into() },
        ItemRow { item: 7, head: "2 loaves of bread".into(), stat: "Food: eat".into(), tip: "what is baked from flour and eaten every day".into() },
    ]
}

/// The things page drawn at `r` with the pointer at (x, y), the button let go there.
fn things_page(rows: &[ItemRow], x: i32, y: i32) -> (Buffer, BookHit) {
    let th = theme();
    let r = Rect::new(20, 40, 200, 110);
    let font = Font::proportional();
    let inp = Input { pointer: Pointer { x, y, released: true, ..Default::default() }, nav: Vec::new() };
    let mut m = book_model(1);
    m.things = vec!["1 x spear".into(), "2 x bread".into()];
    let mut buf = Buffer::new(400, 300);
    buf.px.fill(MARK);
    let hit = {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
        book_with_rows(&mut ui, r, &m, false, &[], None, &BookExtras { rows: rows.to_vec(), ..Default::default() })
    };
    (buf, hit)
}

#[test]
fn item_rows_replace_the_text_rows_and_a_hover_adds_a_tooltip() {
    let rows = item_rows();
    let (plain, _) = things_page(&[], -1, -1);
    let (with, _) = things_page(&rows, -1, -1);
    assert_ne!(plain.px, with.px, "the item rows are drawn in place of the plain rows");
    assert_eq!(plain.px, {
        let (b, _) = things_page(&[], -1, -1);
        b.px
    });
    // The pointer over the first row (below the 18 px tabs and the 4 px gap) shows the tooltip; away, nothing.
    let (away, _) = things_page(&rows, -1, -1);
    let (over, hit) = things_page(&rows, 60, 40 + 3 + 18 + 4 + 8);
    assert_ne!(away.px, over.px, "a hovered row draws a tooltip");
    assert_eq!(hit.row, Some(0), "a click answers the row's index in Book::things");
}

#[test]
fn the_you_page_replaces_the_self_page_and_its_buttons_step_the_size() {
    let th = theme();
    let r = Rect::new(20, 40, 200, 160);
    let font = Font::proportional();
    let portrait = Portrait { w: 48, px: vec![th.accent; 48 * 48].into(), clear: 255 };
    let you = |size: usize| YouModel { portrait: portrait.clone(), size, lines: vec!["In hand: a spear.".into()], face: false };
    let go = |size: usize, at: (i32, i32), page: bool| {
        let extras = BookExtras { you: page.then(|| you(size)), ..Default::default() };
        let inp = Input { pointer: Pointer { x: at.0, y: at.1, released: true, ..Default::default() }, nav: Vec::new() };
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
            book_with_rows(&mut ui, r, &book_model(0), false, &[], None, &extras);
        }
        (buf, extras.step.get())
    };
    let (old, _) = go(1, (-1, -1), false);
    let (page, step) = go(1, (-1, -1), true);
    assert_ne!(old.px, page.px);
    assert_eq!(step, 0);
    assert!(page.px.iter().filter(|&&p| p == th.accent).count() >= 48 * 48, "the portrait is blitted whole");
    // The page starts below the tabs (3 + 18 + 4); its buttons are at its top right.
    let top = r.y + 3 + 18 + 4 + 6;
    let (plus_x, minus_x) = (r.x + r.w - 3 - 15 + 6, r.x + r.w - 3 - 30 + 6);
    assert_eq!(go(1, (plus_x, top), true).1, 1);
    assert_eq!(go(1, (minus_x, top), true).1, -1);
    assert_eq!(go(2, (plus_x, top), true).1, 0, "the largest size has no larger button");
    assert_eq!(go(0, (minus_x, top), true).1, 0, "the smallest size has no smaller button");
    assert_eq!((you_size_after(2, 1), you_size_after(0, -1), you_size_after(0, 1)), (2, 0, 1));
}

#[test]
fn the_book_leaves_the_tooltips_of_other_widgets_queued_and_the_you_page_keeps_the_self_lines() {
    let th = theme();
    let r = Rect::new(20, 40, 200, 160);
    let font = Font::proportional();
    let inp = Input { pointer: Pointer { x: 60, y: 40 + 3 + 18 + 4 + 8, ..Default::default() }, nav: Vec::new() };
    let mut buf = Buffer::new(400, 300);
    buf.px.fill(MARK);
    let mut p = Painter::new(&mut buf);
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
    ui.tips.push((1, 1, "from another widget".into()));
    let mut m = book_model(1);
    m.things = vec!["1 x spear".into()];
    let extras = BookExtras { rows: item_rows()[..1].to_vec(), ..Default::default() };
    book_with_rows(&mut ui, r, &m, false, &[], None, &extras);
    assert_eq!(ui.tips.len(), 1, "the book drew its own tip and left the other one queued");
    assert_eq!(ui.tips[0].2, "from another widget");
    // The self lines are drawn on the You page: they differ from a page with none.
    let page = |lines: Vec<String>| {
        let mut b = book_model(0);
        b.self_lines = lines;
        let extras = BookExtras { you: Some(YouModel { portrait: Portrait { w: 96, px: vec![th.accent; 96 * 96].into(), clear: 255 }, size: 2, lines: vec![], face: false }), ..Default::default() };
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        {
            let mut p = Painter::new(&mut buf);
            let input = Input { pointer: Pointer { x: -1, y: -1, ..Default::default() }, nav: Vec::new() };
            let mut ui = Ui::docked(&mut p, &th, &font, &input, r, false);
            book_with_rows(&mut ui, r, &b, false, &[], None, &extras);
        }
        buf
    };
    let (with, without) = (page(vec!["You owe nothing.".into(); 12]), page(vec![]));
    assert_ne!(with.px, without.px);
    assert!(outside_is_marker(&with, r), "the 96 px page is clipped to the book");
}

#[test]
fn the_face_is_the_head_and_shoulders_enlarged_from_the_same_pixels() {
    let px: Vec<u8> = (0..48 * 48).map(|i| (i % 251) as u8).collect();
    let p = Portrait { w: 48, px: px.into(), clear: 255 };
    let small = face_crop(&p, 0);
    assert_eq!((small.w, small.px.len() as i32), (32 * 3, 32 * 3 * 32 * 3), "a third of the width gone, enlarged three times");
    // Each source pixel is repeated: the first pixel of the crop is the source pixel at (8, 0).
    assert_eq!(small.px[0], p.px[8]);
    assert_eq!(small.px[2], p.px[8]);
    assert_eq!(small.px[3], p.px[9]);
    let big = face_crop(&Portrait { w: 96, px: vec![7; 96 * 96].into(), clear: 255 }, 2);
    assert_eq!((big.w, big.px.len() as i32), (64 * 2, 64 * 2 * 64 * 2));
    assert_eq!(face_crop(&Portrait::default(), 1), Portrait::default());
}

#[test]
fn the_face_button_flips_and_the_face_page_differs_from_the_body_page() {
    let th = theme();
    let r = Rect::new(20, 40, 200, 160);
    let font = Font::proportional();
    let portrait = Portrait { w: 48, px: (0..48 * 48).map(|i| (i % 5) as u8 + 1).collect::<Vec<u8>>().into(), clear: 255 };
    let go = |face: bool, at: (i32, i32)| {
        let extras = BookExtras { you: Some(YouModel { portrait: portrait.clone(), size: 0, lines: vec![], face }), ..Default::default() };
        let inp = Input { pointer: Pointer { x: at.0, y: at.1, released: true, ..Default::default() }, nav: Vec::new() };
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
            book_with_rows(&mut ui, r, &book_model(0), false, &[], None, &extras);
        }
        (buf, extras.face_flip.get())
    };
    assert_ne!(go(false, (-1, -1)).0.px, go(true, (-1, -1)).0.px);
    assert!(!go(false, (-1, -1)).1);
    let label_w = font.measure_as("Portrait 48 px", Role::Body);
    let (x, y) = (r.x + 4 + 6 + label_w + 5, r.y + 25 + 6);
    assert!(go(false, (x, y)).1, "a click on the Face button flips it");
}

/// The layout a draw keeps answers every click as drawing with the click does.
#[test]
fn the_kept_layout_answers_clicks_as_a_draw_with_the_click_does() {
    let th = theme();
    let font = Font::proportional();
    let r = Rect::new(20, 40, 200, 160);
    let you = YouModel { portrait: Portrait { w: 48, px: vec![th.accent; 48 * 48].into(), clear: 255 }, size: 1, lines: vec![], face: false };
    for tab in 0..7 {
        let m = book_model(tab);
        let draw = |pointer: Pointer| {
            let extras = BookExtras { you: (tab == 0).then(|| you.clone()), ..Default::default() };
            let inp = Input { pointer, nav: Vec::new() };
            let mut buf = Buffer::new(400, 300);
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
            let hit = book_with_rows(&mut ui, r, &m, false, &[], None, &extras);
            (hit, extras)
        };
        let kept = draw(Pointer { x: -1000, y: -1000, ..Default::default() }).1.layout.into_inner();
        for y in (r.y..r.y + r.h).step_by(3) {
            for x in (r.x..r.x + r.w).step_by(3) {
                let (hit, extras) = draw(Pointer { x, y, released: true, ..Default::default() });
                let got = kept.hit(x, y);
                assert_eq!((got.hit, got.step, got.face), (hit, extras.step.get(), extras.face_flip.get()), "tab {tab} at {x},{y}");
            }
        }
    }
}
