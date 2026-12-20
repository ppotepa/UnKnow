//! Tests of the status, focus, composer, overlay and the side at every width.

use super::*;

#[test]
fn the_part_of_the_day_is_told_where_the_place_has_room_and_left_out_before_the_place_is_cut() {
    let font = Font::proportional();
    assert_eq!(parts_fitting(&font, &status_model(), 400).1, "12:00 midday");
    let longest = Status { place: "Marlow-on-Wold".into(), day: 999, hour: 23, minute: 59, part: "early morning".into(), health_word: "winded".into(), health: 100, coins: 999 };
    let (w, _) = smallest("status").unwrap();
    assert_eq!(parts_fitting(&font, &longest, w).1, "23:59");
    assert_eq!(parts_fitting(&font, &longest, 400).1, "23:59 early morning");
}

#[test]
fn status_smallest_is_honest() {
    let font = Font::proportional();
    let (w, h) = smallest("status").unwrap();
    // The longest each field of the model is allowed to be.
    let m = Status { place: "Marlow-on-Wold".into(), day: 999, hour: 23, minute: 59, part: "early morning".into(), health_word: "winded".into(), health: 100, coins: 999 };
    let (_, l2) = status_widths(&font, &m);
    let (d, tm, c) = parts_fitting(&font, &m, w);
    let l1 = line_one(&font, &m, &d, &tm);
    assert!(l1 <= w && l2 <= w, "needs {l1} and {l2} of {w}");
    // Line one: the place as drawn, whole, and the rest after it, inside the width.
    let tail = 14 + font.measure(&d, 1) + 14 + font.measure(&tm, 1) + 6;
    let room = (w - 6 - tail - m.place.chars().count() as i32).max(0);
    let place = fit(&font, &m.place, room);
    assert_eq!(place, m.place, "the place was shortened");
    assert!(6 + bold_w(&font, &place) + tail <= w);
    // Line two: bar, word and coins, the word whole.
    let cw = font.measure(&c, 1);
    let cx = w - 6 - cw;
    let wx = 6 + font.measure("health", 1) + 8 + 54 + 6;
    let word = fit(&font, &m.health_word, (cx - 14 - wx).max(0));
    assert_eq!(word, m.health_word, "the health word was shortened");
    assert!(wx + font.measure(&word, 1) + 14 <= cx && cx + cw <= w);
    // Both lines are inside the height.
    assert!(3 + font.line <= 13 && 13 + 8.max(font.line - 1) <= h);
    // The widget cuts a long place with a mark rather than overrun.
    let cut = fit(&font, "A very long name of a town", 50);
    assert!(font.measure(&cut, 1) <= 50 && cut.ends_with(".."));
}

#[test]
fn a_word_that_fits_a_full_line_is_not_cut_on_the_short_first_line() {
    let font = Font::proportional();
    let word = "extraordinarily";
    let ww = font.measure(word, 1);
    let (w1, w2) = (ww - 10, ww + 10);
    let ls = wrap2(&font, word, w1, w2);
    assert_eq!(ls, vec![String::new(), word.to_string()]);
    // Only a word wider than a full line is cut.
    let ls = wrap2(&font, word, w1 - 20, ww - 5);
    assert!(ls.len() >= 2 && ls.iter().all(|l| font.measure(l, 1) <= ww - 5 || l.chars().count() == 1));
    assert_eq!(ls.concat(), word);
}

#[test]
fn keys_from_wraps_between_pairs_and_marks_what_was_dropped() {
    let font = Font::proportional();
    let pairs: Vec<(&str, &str)> = vec![("WASD", "walk"), ("E", "act"), ("T", "talk"), ("Esc", "close"), ("Tab", "switch"), ("H", "hints off")];
    let (th, inp) = (theme(), input());
    let draw_keys = |w: i32, h: i32| {
        let mut buf = Buffer::new(400, 300);
        buf.px.fill(MARK);
        let r = Rect::new(50, 40, w, h);
        {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, false);
            keys_from(&mut ui, r, &pairs);
        }
        (buf, r)
    };
    // No pair is cut inside, at any width.
    for w in [100, 160, 300] {
        let rows = key_rows(&font, &pairs, w);
        let n: usize = rows.iter().map(|r| r.len()).sum();
        assert_eq!(n, pairs.len());
        for row in &rows {
            for (x, i, d) in row {
                assert_eq!(d.as_str(), pairs[*i].1, "{w}");
                assert!(*x + font.measure(pairs[*i].0, 1) + 8 + 4 + font.measure(d, 1) <= w.max(*x + 1) || row.len() == 1);
            }
        }
    }
    // Tall enough: all pairs, no mark; too short: fewer pairs and a mark.
    let (rows, kept, dropped) = key_layout(&font, &pairs, 100, 10);
    assert!(kept == pairs.len() && !dropped && rows.len() >= 2);
    let (rows, kept, dropped) = key_layout(&font, &pairs, 100, 1);
    assert!(dropped && kept < pairs.len() && rows.len() == 1);
    let last = rows[0].last().unwrap();
    let end = last.0 + font.measure(pairs[last.1].0, 1) + 8 + 4 + font.measure(&last.2, 1);
    assert!(end + font.measure("..", 1) <= 100 - 4);
    let (buf, r) = draw_keys(100, 16);
    assert!(outside_is_marker(&buf, r) && inside_changed(&buf, r));
}

#[test]
fn a_long_title_wraps_to_a_second_line_before_it_is_cut() {
    let font = Font::proportional();
    let title = "a slight balding stranger in yellow";
    let (w, _) = smallest("focus").unwrap();
    // The text width of the focus card at the smallest size and at a narrow side.
    let tw_small = w - 4 - 44 - 8 - 4;
    let tw_narrow = 150;
    let two = title_lines(&font, title, tw_narrow);
    assert_eq!(two.len(), 2, "{two:?}");
    assert_eq!(two.join(" "), title);
    assert!(two.iter().all(|l| bold_w(&font, l) <= tw_narrow));
    // Only if two lines are not enough is it shortened, and then it says so.
    let cut = title_lines(&font, title, 60);
    assert!(cut.len() == 2 && cut[1].ends_with("..") && cut.iter().all(|l| bold_w(&font, l) <= 60));
    // The smallest focus has height for two title lines, a line of text and the actions.
    let (_, h) = smallest("focus").unwrap();
    let rows = offer_rows(&font, &focus_model().offers, tw_small).iter().map(|o| o.2 + 1).max().unwrap();
    assert!(5 + 2 * font.line + 1 + font.line + rows * 13 + 4 + 3 <= h);
    // A short title stays on one line.
    assert_eq!(title_lines(&font, "Malin", 100), vec!["Malin".to_string()]);
}

#[test]
fn every_option_of_the_composer_is_shown_whole() {
    let font = Font::proportional();
    let m = composer_model();
    for rw in [256, 96] {
        let rows = composer_rows(&font, &m.options, rw - 4 - 6);
        let all: Vec<usize> = rows.iter().flatten().map(|c| c.0).collect();
        assert_eq!(all, vec![0, 1, 2, 3, 4], "at {rw}");
        for row in &rows {
            let used: i32 = row.iter().map(|c| c.2 + 3).sum::<i32>() - 3;
            assert!(used <= rw - 4 - 6, "row of {used} at {rw}");
            for (i, label, w) in row {
                assert_eq!(label, &m.options[*i], "an option was cut at {rw}");
                assert_eq!(*w, bold_w(&font, label) + 12);
            }
        }
        if rw == 256 {
            assert_eq!(rows.len(), 2);
        }
    }
    // Drawn at 256 wide it stays inside its rectangle and the last option is drawn.
    let r = Rect::new(50, 40, 256, 60);
    let buf = draw("composer", r, true);
    assert!(outside_is_marker(&buf, r));
    let (h_small, need) = (smallest("composer").unwrap().1, 1 + 3 + CHIP_ROW * composer_rows(&font, &m.options, smallest("composer").unwrap().0 - 10).len() as i32);
    assert!(need <= h_small, "smallest composer needs {need} of {h_small}");
}

#[test]
fn focus_smallest_is_honest() {
    let font = Font::proportional();
    let (w, h) = smallest("focus").unwrap();
    let m = focus_model();
    let tw = w - 4 - 44 - 8 - 4;
    let rows = offer_rows(&font, &m.offers, tw);
    for (i, x, _, label) in &rows {
        let iw = key_cap_w(&font, m.offers[*i].0) + 3 + font.measure(label, 1);
        assert!(x + iw <= tw, "offer {i} needs {iw} at {x} of {tw}");
        assert_eq!(label, &m.offers[*i].1, "an offer was cut");
    }
    let nrows = rows.iter().map(|o| o.2 + 1).max().unwrap();
    // Title, one line of what is known, and the actions.
    assert!(5 + font.line + 1 + font.line + nrows * 13 + 4 + 3 <= h);
    // The longest title the card takes is whole, on at most two lines, at this width.
    let t = title_lines(&font, "Old Marta the baker", tw);
    assert!(t.len() <= 2 && t.iter().all(|l| !l.ends_with("..") && bold_w(&font, l) <= tw), "{t:?}");
    assert_eq!(t.join(" "), "Old Marta the baker");
}

#[test]
fn composer_smallest_is_honest() {
    let font = Font::proportional();
    let (w, h) = smallest("composer").unwrap();
    let m = composer_model();
    for chosen in 0..m.options.len() {
        let (s, e) = composer_window(&font, &m.options, chosen, w - 4 - 6);
        assert!(s <= chosen && chosen < e, "chosen {chosen} not in {s}..{e}");
        let used: i32 = m.options[s..e].iter().map(|o| bold_w(&font, o) + 12 + 3).sum::<i32>() + if s > 0 { 8 } else { 0 };
        assert!(used <= w - 4 - 6, "window {s}..{e} needs {used}");
    }
    let hint = fit(&font, &m.hint, w - 4 - 8);
    assert!(font.measure(&hint, 1) <= w - 4 - 8);
    assert!(1 + 20 + font.line <= h);
    // The chosen option's label is whole at this width, wherever it sits in the row.
    for o in &m.options {
        assert_eq!(&fit(&font, o, (w - 4 - 6 - 8 - 12 - 8).max(0)), o);
    }
    // The whole row of options shows at a generous width.
    assert_eq!(composer_window(&font, &m.options, 2, 300), (0, 5));
}

#[test]
fn side_leaves_the_world_alone() {
    let root = layout::parse(layout::DEFAULT).unwrap();
    let (th, font, inp) = (theme(), Font::proportional(), input());
    let ch = chat();
    let (st, fo, bk, co) = (status_model(), focus_model(), book_model(1), composer_model());
    for (w, h) in [(960, 540), (640, 480)] {
        let frame = Rect::new(0, 0, w, h);
        let placed = layout::solve(&root, frame, 2);
        let world = layout::find(&placed, "world").unwrap().rect;
        let side_r = layout::find(&placed, "side").unwrap().rect;
        let mut buf = Buffer::new(w, h);
        buf.px.fill(MARK);
        for keys in ["book", "composer", "threads", "lines"] {
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, frame, true);
            let m = Side { status: &st, focus: &fo, book: &bk, chat: &ch, composer: &co };
            assert_eq!(side(&mut ui, &placed, &m, keys, &mut 0), Choice::None);
        }
        assert!(outside_is_marker(&buf, side_r), "side draws outside itself at {w}x{h}");
        assert!((world.y..world.y + world.h).all(|y| (world.x..world.x + world.w).all(|x| buf.px[(y * w + x) as usize] == MARK)));
        assert!(inside_changed(&buf, side_r));
        let small = layout::too_small(&placed, &smallest_all());
        if (w, h) == (960, 540) {
            // The composer needs two rows; `layout::DEFAULT` gives it four lines for that.
            assert!(small.is_empty(), "too small at 960x540: {small:?}");
        }
    }
}

#[test]
fn wrapping_and_fitting_never_overrun() {
    let font = Font::proportional();
    for w in [20, 37, 80, 150] {
        for l in wrap2(&font, "an extraordinarily-long-compound-word and then some ordinary words", w, w) {
            assert!(font.measure(&l, 1) <= w, "'{l}' is wider than {w}");
        }
    }
    assert_eq!(fit(&font, "short", 100), "short");
}

#[test]
fn at_every_side_width_nothing_is_drawn_outside_a_widgets_rectangle() {
    for sw in SIDE_WIDTHS {
        for fh in FRAME_HEIGHTS {
            let (frame, placed) = frame_for(sw, fh);
            for id in IDS {
                let r = rect_of(&placed, id);
                for focused in [false, true] {
                    for tab in 0..5 {
                        let buf = draw_placed(id, frame, &placed, focused, tab, 2);
                        assert!(outside_is_marker(&buf, r), "{id} draws outside its rectangle at side {sw}, height {fh}");
                        assert!(inside_changed(&buf, r) || id == "hint", "{id} draws nothing at side {sw}, height {fh}");
                    }
                }
            }
        }
    }
}

#[test]
fn at_every_side_width_the_same_input_gives_the_same_picture() {
    for sw in SIDE_WIDTHS {
        for fh in FRAME_HEIGHTS {
            let (frame, placed) = frame_for(sw, fh);
            for id in IDS {
                let a = draw_placed(id, frame, &placed, true, 2, 1);
                let b = draw_placed(id, frame, &placed, true, 2, 1);
                assert_eq!(a.px, b.px, "{id} at side {sw}, height {fh}");
            }
        }
    }
}

#[test]
fn at_every_side_width_no_text_line_is_wider_than_its_rectangle() {
    let font = Font::proportional();
    for sw in SIDE_WIDTHS {
        for fh in FRAME_HEIGHTS {
            let (_, placed) = frame_for(sw, fh);
            let at = format!("side {sw}, height {fh}");
            // Status: both lines whole, with the sample town.
            let r = rect_of(&placed, "status");
            let (d, tm, _) = parts_fitting(&font, &status_model(), r.w);
            let l1 = line_one(&font, &status_model(), &d, &tm);
            let (_, l2) = status_widths(&font, &status_model());
            let bar = status_bar_width(&font, &status_model(), r.w);
            let l2 = l2 - (BAR_W - bar);
            assert!(l1 <= r.w && l2 <= r.w, "status needs {l1} and {l2} of {} at {at}", r.w);
            // Focus: the title, the known lines and the actions, at the text width of the card.
            let r = rect_of(&placed, "focus");
            let tw = (r.w - 4 - 44 - 8 - 4).max(8);
            let m = focus_model();
            for l in title_lines(&font, &m.title, tw) {
                assert!(bold_w(&font, &l) <= tw, "title line '{l}' at {at}");
            }
            for l in &m.lines {
                for w in wrap2(&font, l, tw, tw) {
                    assert!(font.measure(&w, 1) <= tw, "focus line '{w}' at {at}");
                }
            }
            for (i, x, _, label) in offer_rows(&font, &m.offers, tw) {
                assert!(x + key_cap_w(&font, m.offers[i].0) + 3 + font.measure(&label, 1) <= tw, "offer {i} at {at}");
            }
            // The book: the tabs whole, every entry's lines inside the page.
            let r = rect_of(&placed, "book");
            let tabs_w = r.w - 6 - 1;
            let (labels, icons) = book_tab_plan(&font, tabs_w);
            let rects = tab_rects(&font, Rect::new(0, 0, tabs_w, 18), &labels, 0, icons);
            assert!(rects.iter().all(|(t, whole)| *whole && t.x >= 0 && t.x + t.w <= tabs_w), "a tab is cut at {at}");
            let page_w = r.w - 6 - 1;
            for tab in 0..5 {
                for it in items(&book_model(tab), tab) {
                    let (h, b, _) = lay_item(&font, page_w, &it);
                    let w = page_w - 4 - if it.icon { 14 } else { 0 };
                    assert!(h.iter().all(|l| bold_w(&font, l) <= w), "book head {h:?} at {at}");
                    assert!(b.iter().all(|l| font.measure(l, 1) <= w), "book body {b:?} at {at}");
                }
            }
            // The lines of the chat.
            let r = rect_of(&placed, "lines");
            let inner_w = r.w - 4 - 6;
            let tw = inner_w - 18;
            for l in &chat().opened().lines {
                let e = ent(&font, l, inner_w);
                assert!(e.ls.iter().skip(1).all(|t| font.measure(t, 1) <= tw), "chat line at {at}");
                assert!(e.pw + font.measure(&e.ls[0], 1) <= tw, "first chat line at {at}");
            }
            // The composer: every row of chips inside the width, every label whole.
            let r = rect_of(&placed, "composer");
            let m = composer_model();
            for row in composer_rows(&font, &m.options, r.w - 4 - 6) {
                let used: i32 = row.iter().map(|c| c.2 + 3).sum::<i32>() - 3;
                assert!(used <= r.w - 4 - 6, "composer row of {used} at {at}");
                assert!(row.iter().all(|(i, label, _)| label == &m.options[*i]), "an option is cut at {at}");
            }
            // The hint card of the world.
            let r = rect_of(&placed, "hint");
            let cw = (r.w * 55 / 100).clamp(60, 190).min((r.w - 16).max(0));
            let mut hs = Hints::new();
            hs.fire(Trigger::Stranger);
            for l in wrap2(&font, hs.card().unwrap().text, cw - 16, cw - 16) {
                assert!(font.measure(&l, 1) <= cw - 16, "hint line at {at}");
            }
        }
    }
}

#[test]
fn at_every_side_width_every_composer_option_is_visible() {
    let font = Font::proportional();
    let th = theme();
    let m = composer_model();
    for sw in SIDE_WIDTHS {
        for fh in FRAME_HEIGHTS {
            let (frame, placed) = frame_for(sw, fh);
            let r = rect_of(&placed, "composer");
            let rows = composer_rows(&font, &m.options, r.w - 4 - 6);
            // The rows and the line of help beneath them are inside the rectangle.
            assert!(1 + 3 + rows.len() as i32 * CHIP_ROW + font.line <= r.h, "no room for {} rows and the help at side {sw}, height {fh}", rows.len());
            for chosen in 0..m.options.len() {
                let buf = draw_placed("composer", frame, &placed, false, 0, chosen);
                let accent = (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).filter(|&(x, y)| buf.px[(y * buf.w + x) as usize] == th.accent).count();
                assert!(accent > 40, "option {chosen} is not drawn at side {sw}, height {fh} ({accent} pixels)");
            }
        }
    }
}
