use super::*;
use crate::chat::Line;
use crate::hints::Trigger;
use crate::model::Person;
use crate::{Buffer, Input, Painter, Pointer, Theme};

const MARK: u8 = 254;

fn theme() -> Theme {
    Theme::generate(1, &present::palette::PALETTES[0].colors)
}

fn line(speaker: &str, text: &str, source: Source, entry: Option<u32>) -> Line {
    Line { day: 1, minute: 0, speaker: speaker.into(), text: text.into(), source, entry }
}

fn chat() -> Chat {
    let mut c = Chat::new();
    let long = "Good day to you, traveller; the road from the ford is long and the light is going, so you had best find a bed before dark.";
    for i in 0..30 {
        c.push(ThreadId::Person(1), "Malin the keeper of the long road house", line("Malin", &format!("{i}: {long}"), Source::Told, Some(i)));
        c.push(ThreadId::Here, "", line("", "two men talk of grain", Source::Overheard, None));
    }
    c.push(ThreadId::Person(2), "Kan", line("You", "Hello.", Source::Said, None));
    c.push(ThreadId::Board, "", line("", "Wanted: a baker.", Source::Read, None));
    c.open(ThreadId::Person(1));
    c
}

fn status_model() -> Status {
    Status { place: "Dunmere".into(), day: 61, hour: 12, minute: 0, health_word: "winded".into(), health: 40, coins: 40 }
}

fn focus_model() -> Focus {
    Focus {
        title: "a grey-haired stranger in yellow".into(),
        lines: vec!["Keeps Sarner Goods, a shop on the square. You have traded here twice and been told a great deal about the weather.".into()],
        offers: hints::prompt(&["Talk", "Trade"]),
        portrait: Some(Portrait { w: 10, px: (0..220).map(|i| (i % 7) as u8 + 1).collect(), clear: 0 }),
    }
}

fn book_model(tab: usize) -> Book {
    let many = |s: &str| (0..12).map(|i| format!("{s} number {i} with some more words to wrap")).collect::<Vec<_>>();
    Book {
        tab,
        self_lines: many("a thing about you"),
        things: many("loaf"),
        people: (0..9).map(|i| Person { name: format!("Person {i}"), known: "met by the well; seems kind".into() }).collect(),
        requests: many("request"),
        journal: many("entry"),
    }
}

fn composer_model() -> Composer {
    Composer { options: ["Ask", "Tell", "Regard", "Press", "Leave"].iter().map(|s| s.to_string()).collect(), chosen: 2, hint: "Left/Right group   Enter choose   Esc back".into() }
}

fn input() -> Input {
    Input { pointer: Pointer { x: -1, y: -1, ..Default::default() }, nav: Vec::new() }
}

/// Draws one widget by id into a 400x300 buffer of marker pixels, at `r`.
fn draw(id: &str, r: Rect, focused: bool) -> Buffer {
    let (th, font, inp) = (theme(), Font::proportional(), input());
    let mut buf = Buffer::new(400, 300);
    buf.px.fill(MARK);
    let mut hs = Hints::new();
    hs.fire(Trigger::Stranger);
    let ch = chat();
    {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, focused);
        match id {
            "status" => status(&mut ui, r, &status_model()),
            "focus" => focus(&mut ui, r, &focus_model(), focused),
            "book" => {
                let mut c = Choice::None;
                for tab in 0..5 {
                    c = book(&mut ui, r, &book_model(tab), focused);
                }
                c
            }
            "threads" => threads(&mut ui, r, &ch, focused),
            "lines" => lines(&mut ui, r, &ch, focused),
            "composer" => composer(&mut ui, r, &composer_model(), focused),
            "hint" => hint(&mut ui, r, &hs),
            "prompt" => prompt(&mut ui, r, &Prompt { at: (r.x + r.w / 2, r.y + r.h / 2), offers: hints::prompt(&["Talk", "Trade", "Give"]) }),
            "keys" => keys(&mut ui, r, &Context { target: true, can_talk: true, composing: false, window_open: true, hints_on: true }),
            _ => panic!("no widget {id}"),
        };
    }
    buf
}

const IDS: [&str; 9] = ["status", "focus", "book", "threads", "lines", "composer", "hint", "prompt", "keys"];

fn outside_is_marker(buf: &Buffer, r: Rect) -> bool {
    (0..buf.h).all(|y| (0..buf.w).all(|x| r.contains(x, y) || buf.px[(y * buf.w + x) as usize] == MARK))
}

fn inside_changed(buf: &Buffer, r: Rect) -> bool {
    (r.y..r.y + r.h).any(|y| (r.x..r.x + r.w).any(|x| buf.px[(y * buf.w + x) as usize] != MARK))
}

#[test]
fn nothing_is_drawn_outside_the_rectangle() {
    for id in IDS {
        let (sw, sh) = smallest(id).unwrap();
        for (w, h) in [(sw, sh), (sw + 120, sh + 80), (sw - 20, sh - 6)] {
            for focused in [false, true] {
                let r = Rect::new(50, 40, w, h);
                let buf = draw(id, r, focused);
                assert!(outside_is_marker(&buf, r), "{id} at {w}x{h} draws outside");
                assert!(inside_changed(&buf, r) || id == "hint", "{id} at {w}x{h} draws nothing");
            }
        }
    }
    assert!(smallest("nothing").is_none());
}

#[test]
fn the_same_input_gives_the_same_picture() {
    for id in IDS {
        let r = Rect::new(30, 20, 260, 180);
        assert_eq!(draw(id, r, true).px, draw(id, r, true).px, "{id}");
    }
}

#[test]
fn status_smallest_is_honest() {
    let font = Font::proportional();
    let (w, h) = smallest("status").unwrap();
    // The longest each field of the model is allowed to be.
    let m = Status { place: "Marlow-on-Wold".into(), day: 999, hour: 23, minute: 59, health_word: "winded".into(), health: 100, coins: 999 };
    let (l1, l2) = status_widths(&font, &m);
    assert!(l1 <= w && l2 <= w, "needs {l1} and {l2} of {w}");
    // Line one: the place as drawn, whole, and the rest after it, inside the width.
    let (d, tm, c) = status_parts(&m);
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
fn overheard_lines_show_their_speaker_when_known() {
    let font = Font::proportional();
    let known = ent(&font, &line("Kan to Alta", "the grain is late", Source::Overheard, None), 400);
    assert_eq!(known.prefix, "Kan to Alta:");
    assert!(known.pw > 0 && known.faint);
    let unseen = ent(&font, &line("", "the grain is late", Source::Overheard, None), 200);
    assert!(unseen.prefix.is_empty() && unseen.pw == 0);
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
    let (h_small, need) = (smallest("composer").unwrap().1, 1 + 3 + 17 * composer_rows(&font, &m.options, smallest("composer").unwrap().0 - 10).len() as i32);
    assert!(need <= h_small, "smallest composer needs {need} of {h_small}");
}

#[test]
fn a_speaker_takes_half_the_width_before_it_is_shortened() {
    let font = Font::proportional();
    let e = ent(&font, &line("Malin Marler", "Good day to you.", Source::Told, None), 246);
    assert_eq!(e.prefix, "Malin Marler:");
    // When the speaker and the first word do not fit together, the text hangs below.
    let tw = 246 - 18;
    let long = "extraordinarilyextraordinarily";
    let e = ent(&font, &line("Malin Marler", long, Source::Told, None), 246);
    assert!(font.measure(long, 1) <= tw && font.measure(long, 1) > tw - e.pw);
    assert_eq!(e.ls[0], "");
    assert_eq!(e.ls[1], long);
}

#[test]
fn at_a_narrow_side_every_tab_keeps_a_readable_label() {
    let font = Font::proportional();
    let r = Rect::new(0, 0, 256, 100);
    let tabs = Rect::new(r.x + 4, r.y + 3, r.w - 8 - 1, 18);
    let labels = book_tab_labels(&font, tabs.w);
    assert!(labels.iter().all(|l| l.chars().count() >= 3), "{labels:?}");
    let rects = tab_rects(&font, tabs, &labels, 0);
    let total: i32 = rects.iter().map(|(t, _)| t.w + 2).sum::<i32>() - 2;
    assert!(total <= tabs.w && rects.iter().all(|(t, whole)| *whole && t.x >= tabs.x && t.x + t.w <= tabs.x + tabs.w));
    assert_eq!(book_tab_labels(&font, 400), BOOK_TABS);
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
fn the_widget_with_the_keys_has_one_clear_mark() {
    let th = theme();
    for id in ["focus", "book", "threads", "lines", "composer"] {
        let r = Rect::new(50, 40, 200, if id == "threads" { 16 } else { 80 });
        let (on, off) = (draw(id, r, true), draw(id, r, false));
        let at = |b: &Buffer, x: i32, y: i32| b.px[(y * b.w + x) as usize];
        for (x, y) in [(r.x, r.y + r.h / 2), (r.x + 2, r.y + r.h - 2), (r.x + r.w / 2, r.y), (r.x + r.w / 2, r.y + 1)] {
            assert_eq!(at(&on, x, y), th.accent, "{id} at {x},{y}");
            assert_ne!(at(&off, x, y), th.accent, "{id} unfocused at {x},{y}");
        }
    }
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
            assert_eq!(side(&mut ui, &placed, &m, keys), Choice::None);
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
fn choices_come_back() {
    let (th, font) = (theme(), Font::proportional());
    let mut buf = Buffer::new(300, 200);
    let r = Rect::new(10, 10, 200, 40);
    let ch = chat();
    let mut inp = input();
    inp.nav = vec![Nav::Right];
    let mut p = Painter::new(&mut buf);
    // Keys reach a focused widget and not an unfocused one.
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    assert_eq!(composer(&mut ui, r, &composer_model(), true), Choice::Option(3));
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    assert_eq!(composer(&mut ui, r, &composer_model(), false), Choice::None);
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    assert_eq!(book(&mut ui, Rect::new(10, 60, 200, 100), &book_model(0), true), Choice::Tab(1));
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    assert_eq!(threads(&mut ui, r, &ch, true), Choice::Thread(ThreadId::Person(2)));
}
