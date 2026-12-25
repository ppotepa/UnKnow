use super::*;
use crate::game::Target;
use crate::lines::{Source, Thread};
use crate::screen::Screen;
use crate::focus::Holder;
use kernel::PersonId;
use platform::{Key, DEFAULT_H, DEFAULT_W};
use present::canvas::Canvas;
use world::Params;

/// The demo town at noon, with the screen cut by the default table.
fn noon() -> Game {
    let mut g = Game::new(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    g.sim.advance(6 * 3600);
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    g
}

/// The noon town with the living world on (the free line exists) at a frame of `w` by `h`.
fn living_at(w: i32, h: i32) -> Game {
    let mut g = noon();
    g.enable_living();
    g.screen = Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
    g
}

/// The frame's pixels as drawn now.
fn picture(g: &Game) -> Vec<u8> {
    let (w, h) = (g.screen.frame.w as usize, g.screen.frame.h as usize);
    let mut f = platform::Frame::new(w, h);
    present::palette::apply(&present::palette::PALETTES[0], &mut f);
    draw(&mut f, g);
    f.pixels
}

/// Lines for the stream: `n` remarks of a villager, each of one row.
fn fill(g: &mut Game, n: usize) {
    for i in 0..n {
        g.note_line(Thread::Here, Source::Heard, Some(PersonId(1)), format!("Remark {i}."), None);
    }
}

#[test]
fn typing_unfolds_the_chat_as_high_as_its_lines_and_at_most_a_third_of_the_frame() {
    let font = Font::proportional();
    for (w, h) in [(640, 480), (960, 540)] {
        let mut g = living_at(w, h);
        assert_eq!(chat_rect(&g), g.screen.dock, "at rest the chat is the dock");
        g.open_line();
        assert!(say::typing(&g));
        let dock = g.screen.dock.unwrap();
        // Nothing said yet: the box is no higher than the dock.
        let r = chat_rect(&g).unwrap();
        assert_eq!((r.y + r.h, r.h), (h, dock.h), "{w}x{h}: the box stands on the foot");
        // Three lines fit the dock; more make the box grow by exactly their rows, to the cap.
        fill(&mut g, 3);
        assert_eq!(chat_rect(&g).unwrap().h, dock.h, "{w}x{h}: three lines fit");
        fill(&mut g, 4);
        let seven = chat_rect(&g).unwrap().h;
        assert!(seven > dock.h && seven <= h * 35 / 100, "{w}x{h}: seven lines make it {seven}");
        fill(&mut g, 60);
        let r = chat_rect(&g).unwrap();
        assert_eq!((r.y + r.h, r.h), (h, h * 35 / 100), "{w}x{h}: many lines stop at 35 percent");
        // At the cap the stream above the input row keeps eight text rows.
        let stream = r.h - say::box_height(&font);
        assert!((stream - 6) / font.line >= 8, "{w}x{h}: the stream is {stream} high");
    }
}

#[test]
fn a_long_draft_wraps_and_grows_the_box_without_passing_the_cap() {
    let font = Font::proportional();
    for (w, h) in [(640, 480), (960, 540)] {
        let mut g = living_at(w, h);
        fill(&mut g, 12);
        g.open_line();
        let short = chat_rect(&g).unwrap().h;
        for _ in 0..6 {
            g.say.editor.paste("the grain is late and the cart has not come ");
        }
        let inp = say::Input::of(&g, &font, w);
        assert!(inp.rows.len() > 1 && inp.shown > 1, "{w}x{h}: the draft is one row");
        assert!(inp.shown <= say::DRAFT_ROWS);
        let long = chat_rect(&g).unwrap().h;
        assert!(long >= short && long <= h * 35 / 100, "{w}x{h}: {short} then {long}");
        // The row the cursor is in is drawn, and every drawn row is whole inside the box.
        assert!(inp.first + inp.shown <= inp.rows.len());
        assert_eq!(inp.rows.last().unwrap().1, inp.glyphs.len());
    }
}

#[test]
fn the_open_chat_leaves_the_status_and_focus_cards_and_the_player_in_view() {
    for (w, h) in [(640, 480), (960, 540)] {
        let mut g = living_at(w, h);
        g.open_line();
        let r = chat_rect(&g).unwrap();
        let placed = crate::screen::solve(g.screen.table, g.screen.frame).unwrap();
        for id in ["status", "focus"] {
            let card = pane::layout::find(&placed, id).unwrap().rect;
            assert!(card.y + card.h <= r.y, "{w}x{h}: {id} {card:?} meets the open chat {r:?}");
        }
        // The player is drawn near the middle of the world.
        let v = g.screen.world;
        crate::view::settle(&mut g);
        let feet = crate::view::project::spot_px(&g, g.spot(), 0).unwrap().1;
        assert!(v.contains(v.x, feet));
        assert!(feet + 8 <= r.y, "{w}x{h}: the player at {feet} is under the open chat from {}", r.y);
    }
}

#[test]
fn opening_the_chat_draws_only_the_foot_of_the_frame() {
    let mut g = living_at(640, 480);
    g.hints_on = false;
    let closed = picture(&g);
    g.open_line();
    let open = picture(&g);
    let (w, r) = (g.screen.frame.w, chat_rect(&g).unwrap());
    assert_ne!(closed, open, "the box shows while typing");
    for y in 0..r.y {
        for x in 0..w {
            let i = (y * w + x) as usize;
            assert_eq!(closed[i], open[i], "drawn above the open chat at {x},{y}");
        }
    }
}

#[test]
fn while_typing_no_key_strip_is_drawn_over_the_open_chat() {
    for (w, h) in [(640, 480), (960, 540)] {
        let mut g = living_at(w, h);
        assert!(strip_drawn(&g), "{w}x{h}: at rest the strip is drawn");
        fill(&mut g, 40);
        g.open_line();
        assert!(!strip_drawn(&g), "{w}x{h}: no strip while typing");
        let r = chat_rect(&g).unwrap();
        // The strip would sit at the foot of the world, inside the open chat: the skip matters.
        let (v, sh) = (g.screen.world, crate::hints::strip_height(&g));
        assert!(sh > 0, "{w}x{h}: the strip has keys to show");
        assert!(v.y + v.h > r.y && v.y + v.h - sh < r.y + r.h, "{w}x{h}: the strip would not meet the open chat");
        // The pixels of the open chat are the same with the strip on and off.
        let with = picture(&g);
        g.hints_on = false;
        let without = picture(&g);
        let fw = g.screen.frame.w;
        for y in r.y..r.y + r.h {
            for x in 0..fw {
                let i = (y * fw + x) as usize;
                assert_eq!(with[i], without[i], "{w}x{h}: a key strip is drawn in the open chat at {x},{y}");
            }
        }
    }
}

#[test]
fn enter_and_esc_fold_the_chat_back_to_its_resting_dock() {
    let mut g = living_at(640, 480);
    let dock = g.screen.dock;
    g.open_line();
    g.typed('h');
    g.typed('i');
    assert_eq!(g.say.editor.text(), "hi");
    assert_eq!(chat_rect(&g).map(|r| r.h), dock.map(|d| d.h), "open with nothing said, as high as the dock");
    g.typed('\r');
    assert!(!say::typing(&g));
    assert_eq!(chat_rect(&g), dock, "Enter sends and folds back");
    let here = chat::model(&g);
    assert!(here.threads().iter().find(|t| t.id == ThreadId::Here).is_some_and(|t| t.lines.iter().any(|l| l.text == "hi")));
    g.open_line();
    g.typed('x');
    assert!(say::key(&mut g, Key::Cancel, true));
    assert!(!say::typing(&g) && g.say.editor.text().is_empty());
    assert_eq!(chat_rect(&g), dock, "Esc drops the draft and folds back");
}

#[test]
fn a_click_on_the_dock_opens_typing_when_the_free_line_is_on() {
    let mut g = living_at(640, 480);
    let d = g.screen.dock.unwrap();
    let (x, y) = (d.x + d.w / 2, d.y + d.h / 2);
    assert!(click(&mut g, x, y));
    assert!(say::typing(&g), "a click on the dock opens the typed line");
    // While typing, a click on the box over the world is kept from the world (no walk).
    let r = chat_rect(&g).unwrap();
    assert!(click(&mut g, 5, r.y + 2));
    assert!(say::typing(&g));

    let mut quiet = noon();
    quiet.screen = Screen::from_table_at(crate::screen::TABLE, 640, 480).unwrap();
    assert!(!quiet.say.on);
    assert!(click(&mut quiet, x, y));
    assert!(!say::typing(&quiet));
    assert_eq!(quiet.focus.holder(), Holder::Chat, "without the free line the dock takes the keys");
}

/// Thirty lines in the stream, so that a page has room to move.
fn thirty_lines(g: &mut Game) {
    for i in 0..30 {
        g.note_line(Thread::Here, Source::Saw, None, format!("thing {i}"), None);
    }
}

#[test]
fn page_keys_scroll_the_stream_while_typing_and_neither_walk_nor_type() {
    let mut g = living_at(640, 480);
    thirty_lines(&mut g);
    picture(&g);
    g.open_line();
    g.typed('h');
    let tile = g.player_tile();
    g.key(Key::PageUp, true);
    g.key(Key::PageUp, false);
    assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "PageUp moves the stream back by a page");
    assert!(crate::side::say::typing(&g), "the typed line keeps the keys");
    assert_eq!(g.say.editor.text(), "h", "a page key is not typed");
    // The draw keeps the view: the open thread is unchanged, so the scroll stays.
    picture(&g);
    assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "the drawn stream keeps the view");
    // Steps come after the draws: the world may write a line into another thread, and the
    // next draw then starts that thread's scroll again (side/chat.rs `show`).
    for _ in 0..5 {
        g.step();
    }
    assert_eq!(g.player_tile(), tile, "a page key does not move the player");
    assert_eq!(g.say.editor.text(), "h");
    g.key(Key::PageDown, true);
    g.key(Key::PageDown, false);
    assert_eq!(g.side.scroll.get(), 0, "PageDown moves it forward again, never below the newest line");
    assert_eq!(g.say.editor.text(), "h");
}

#[test]
fn page_keys_scroll_the_stream_while_the_dock_has_the_keys_and_the_world_keeps_them() {
    let mut g = living_at(640, 480);
    thirty_lines(&mut g);
    picture(&g);
    let tile = g.player_tile();
    g.key(Key::PageUp, true);
    g.key(Key::PageUp, false);
    assert_eq!(g.side.scroll.get(), 0, "the world holds the keys: the page keys do nothing there");
    g.focus.give(Holder::Chat);
    g.key(Key::PageUp, true);
    g.key(Key::PageUp, false);
    picture(&g);
    assert_eq!(g.side.scroll.get(), chat::PAGE_LINES, "the chat has the keys: PageUp pages back");
    for _ in 0..5 {
        g.step();
    }
    assert_eq!(g.player_tile(), tile, "a page key does not move the player");
    g.key(Key::PageDown, true);
    g.key(Key::PageDown, false);
    assert_eq!(g.side.scroll.get(), 0);
    assert!(!crate::side::say::typing(&g) && g.say.editor.text().is_empty(), "nothing typed");
}

#[test]
fn the_wheel_scrolls_the_stream_while_typing() {
    let mut g = living_at(640, 480);
    thirty_lines(&mut g);
    g.open_line();
    picture(&g);
    let r = chat_rect(&g).unwrap();
    g.pointer.shown = true;
    (g.pointer.x, g.pointer.y) = (r.x + r.w / 2, r.y + 12);
    picture(&g);
    assert_eq!(g.side.scroll.get(), 0);
    g.wheel(2);
    picture(&g);
    assert_eq!(g.side.scroll.get(), 2, "the wheel over the stream scrolls it while the player types");
    assert!(crate::side::say::typing(&g));
    assert!(g.say.editor.text().is_empty());
}

#[test]
fn the_resting_stream_is_empty_until_a_line_is_said_or_heard() {
    assert!(stream_is_empty(&Chat::new()), "the hint 'Press T to chat.' shows");
    let mut c = Chat::new();
    let line = |source| pane::chat::Line { day: 1, minute: 0, speaker: "You".into(), text: "hi".into(), source, entry: None, who: None };
    // A line read on the board is not in the stream.
    c.push(ThreadId::Here, "", line(pane::chat::Source::Read));
    assert!(stream_is_empty(&c));
    c.push(ThreadId::Here, "", line(pane::chat::Source::Said));
    assert!(!stream_is_empty(&c));
}

fn within(v: pane::Rect, (x, y, w, h): (i32, i32, i32, i32)) -> bool {
    x >= v.x && y >= v.y && x + w <= v.x + v.w && y + h <= v.y + v.h
}

#[test]
fn the_default_table_gives_the_world_six_tenths_and_the_dock_the_foot() {
    let s = Screen::from_table(crate::screen::TABLE).unwrap();
    let (w, h) = (DEFAULT_W as i32, DEFAULT_H as i32);
    let dock = s.dock.unwrap();
    assert!((s.world.w - w * 60 / 100).abs() <= 1, "world {}", s.world.w);
    assert_eq!((s.world.x, s.world.y, s.world.h), (0, 0, h - dock.h));
    assert_eq!(s.side.x, s.world.x + s.world.w);
    assert_eq!(s.side.x + s.side.w, w);
    assert_eq!(s.side.h, h - dock.h);
    assert_eq!((dock.x, dock.w, dock.y + dock.h), (0, w, h));
}

#[test]
fn the_side_draws_nothing_inside_the_world_and_fills_its_own_part_and_the_dock() {
    const SENTINEL: u8 = 250;
    let mut g = noon();
    // The teaching mode draws its strip and cards in the world (hints.rs); it is off here.
    g.hints_on = false;
    let mut frame = crate::screen::test_frame();
    present::palette::apply(&present::palette::PALETTES[0], &mut frame);
    frame.pixels.fill(SENTINEL);
    draw(&mut frame, &g);
    let (v, s, d) = (g.screen.world, g.screen.side, g.screen.dock.unwrap());
    let w = DEFAULT_W as i32;
    let at = |x: i32, y: i32| frame.pixels[(y * w + x) as usize];
    // The two sound buttons are the one thing drawn over the world (audible.rs).
    let buttons = crate::audible::audible_rects(&g).unwrap();
    for y in v.y..v.y + v.h {
        for x in v.x..v.x + v.w {
            if buttons.iter().any(|r| r.contains(x, y)) {
                continue;
            }
            assert_eq!(at(x, y), SENTINEL, "the side drew at {x},{y} in the world");
        }
    }
    for r in [s, d] {
        let touched = (r.y..r.y + r.h).flat_map(|y| (r.x..r.x + r.w).map(move |x| (x, y))).filter(|&(x, y)| at(x, y) != SENTINEL).count();
        assert_eq!(touched as i32, r.w * r.h, "a part of {r:?} is left undrawn");
    }
}

#[test]
fn the_world_layers_stay_out_of_the_side() {
    let mut frame = crate::screen::test_frame();
    let c = Canvas::new(&mut frame);
    let g = noon();
    let v = g.screen.world;
    let long = "The keeper of the store turns you away: the shelves are empty and the cart from the valley has not come since the snow began.";
    let (_, toast) = crate::view::toast_layout(&c, v, long);
    assert!(within(v, toast), "toast {toast:?}");
}

/// Words of a text, split at anything that is not a letter.
fn has_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic()).any(|w| w == word)
}

/// A person standing where the player can act on them, with the player at their feet.
fn someone_in_the_ring(g: &mut Game) -> PersonId {
    for i in 0..g.player.0 {
        let who = PersonId(i);
        if g.sim.bodies()[who.index()].inside().is_some() {
            continue;
        }
        g.stand_where(who);
        if g.target() == Some(Target::Person(who)) {
            return who;
        }
    }
    panic!("nobody outdoors can be put in the ring");
}

#[test]
fn a_person_whose_name_is_not_known_is_worded_by_what_can_be_seen() {
    let mut g = noon();
    let who = someone_in_the_ring(&mut g);
    assert!(!g.known.named(who));
    let name = g.sim.world().person(who).name.clone();
    let seen = g.known.describe(g.sim.world(), who);
    let card = focus::model(&g);
    assert_eq!(card.title.to_lowercase(), seen.to_lowercase());
    assert_eq!(card.offers.first().map(|o| o.0), Some('T'));
    g.note_line(Thread::Person(who), Source::Heard, Some(who), "Good day to you.".to_string(), None);
    g.note_line(Thread::Here, Source::Heard, Some(who), "The well is low.".to_string(), None);
    let talk = chat::model(&g);
    let lines: Vec<&pane::chat::Line> = talk.threads().iter().flat_map(|t| t.lines.iter()).collect();
    assert!(lines.len() >= 2);
    for l in &lines {
        assert_eq!(l.speaker, seen);
    }
    for part in name.split_whitespace() {
        assert!(!has_word(&card.title, part), "the card names {part}");
        for th in talk.threads() {
            assert!(!has_word(&th.title, part), "a thread names {part}");
            assert!(th.lines.iter().all(|l| !has_word(&l.speaker, part)), "a line names {part}");
        }
    }
    // Once the name is tied to the face, both show it.
    g.known.introduce(who, crate::known::How::Greeted, 0);
    let first = name.split(' ').next().unwrap();
    assert!(has_word(&focus::model(&g).title, first));
    assert!(chat::model(&g).threads().iter().flat_map(|t| t.lines.iter()).all(|l| l.speaker == first));
}

#[test]
fn with_nothing_in_the_ring_the_card_shows_the_character() {
    let mut g = noon();
    g.stand_on(world::Pos::new(-1000, -1000));
    assert_eq!(g.target(), None);
    let card = focus::model(&g);
    assert_eq!(card.title, "You");
    assert!(card.offers.is_empty() && card.portrait.is_some());
}

#[test]
fn the_status_says_where_when_and_how_the_player_is() {
    let g = noon();
    let s = status::model(&g);
    let now = g.sim.now();
    assert_eq!(s.place, g.sim.world().name);
    assert_eq!((s.day, s.hour, s.minute), (1, now.hour(), now.minute()));
    assert_eq!(s.health, g.soc.health[g.player.index()]);
    assert_eq!(s.coins, g.soc.goods[g.player.index()].coins);
    let b = book::model(&g);
    assert_eq!(b.tab, 1);
    assert!(!book::model_of(&g, 0).self_lines.is_empty());
}

/// A game with the target put at its feet, the card read, and the player back.
fn card_of(g: &mut Game, t: Target) -> pane::model::Focus {
    let menu = crate::game::OfferMenu { target: t, cursor: 0 };
    g.offer = Some(menu);
    let open = focus::model(g);
    g.offer = None;
    assert!(open.title == focus::model(g).title || g.target() != Some(t));
    open
}

#[test]
fn every_kind_of_target_has_a_card() {
    let mut g = noon();
    let world = g.sim.world();
    let store = world.places.iter().find(|p| p.kind == world::PlaceKind::Store).unwrap().id;
    let home = world.places.iter().find(|p| p.kind == world::PlaceKind::Home).unwrap().id;
    let who = someone_in_the_ring(&mut g);
    let kinds = [Target::Person(who), Target::Stall(world::Pos::new(3, 3)), Target::Store(store), Target::Door(home), Target::Board, Target::Beast(0), Target::Exit];
    for t in kinds {
        if matches!(t, Target::Beast(_)) && g.beasts.is_empty() {
            continue;
        }
        let card = card_of(&mut g, t);
        assert!(!card.title.is_empty(), "{t:?}");
        assert!(!card.lines.is_empty(), "{t:?}");
        let plain = g.known.title(g.sim.world(), who);
        let text = card.lines.join(" ");
        assert!(!text.contains(&g.sim.world().person(who).name) || g.known.recognised(who) || !matches!(t, Target::Person(_)), "{plain}");
    }
}

#[test]
fn the_open_list_shows_the_same_offers_with_the_cursor_marked() {
    let mut g = noon();
    let who = someone_in_the_ring(&mut g);
    g.soc.goods[g.player.index()].add(world::items::Item::Meat, 1);
    let t = Target::Person(who);
    let list: Vec<&str> = g.offers(t).iter().map(|o| o.label()).collect();
    assert!(list.len() >= 2);
    for cursor in 0..list.len() {
        g.offer = Some(crate::game::OfferMenu { target: t, cursor });
        let card = focus::model(&g);
        assert_eq!(card.lines.len(), list.len());
        for (i, (line, label)) in card.lines.iter().zip(&list).enumerate() {
            assert_eq!(line, &format!("{} {label}", if i == cursor { ">" } else { "-" }));
        }
    }
}

#[test]
fn a_card_never_holds_a_number_from_another_mind() {
    let mut g = noon();
    let who = someone_in_the_ring(&mut g);
    let card = focus::model(&g);
    for l in &card.lines {
        for word in ["mood", "standing", "tension", "liking", "regard"] {
            assert!(!l.to_lowercase().contains(word), "{l}");
        }
    }
    assert!(card.lines.iter().any(|l| l.contains("not learnt their name")), "{:?} {who:?}", card.lines);
}

#[test]
fn the_status_day_counts_from_the_start_in_a_normal_run_and_in_a_demo() {
    let mut g = noon();
    g.sim.advance(2 * 86_400);
    assert_eq!(status::model(&g).day, 3);
    g.open_winter(town::demo::Span::Week, false);
    assert_eq!(status::model(&g).day, 1);
    g.sim.advance(86_400);
    assert_eq!(status::model(&g).day, 2);
    g.stand_on(world::Pos::new(-1000, -1000));
    assert!(focus::model(&g).lines.iter().any(|l| l.contains("bell rings at 20:00")));
}

#[test]
fn the_bar_says_the_weekday_and_the_season_of_the_clock() {
    const DAY: u64 = kernel::GameTime::DAY;
    // Day 60 of the world (day 1 on the bar) is a Friday, the 5th of autumn.
    assert_eq!(calendar_words(kernel::GameTime(60 * DAY + 9 * 3600), false), "Friday 5 autumn");
    assert_eq!(calendar_words(kernel::GameTime(60 * DAY), true), "Fri 5 autumn");
    assert_eq!(calendar_words(kernel::GameTime(0), false), "Monday 1 spring");
    assert_eq!(calendar_words(kernel::GameTime(112 * DAY), false), "Monday 1 spring");
}

#[test]
fn a_resting_chat_that_is_not_drawn_has_seen_nothing() {
    let mut g = noon();
    g.screen = g.screen.shaped(crate::screen::Layout::Overlay).viewed(true);
    let who = Thread::Person(PersonId(1));
    g.note_line(who, Source::Heard, Some(PersonId(1)), "Good day to you.".to_string(), None);
    picture(&g);
    assert_eq!(g.side.seen_of(who), 0, "nothing showed the line");
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    picture(&g);
    assert_eq!(g.side.seen_of(who), 1, "the dock drew it");
}

#[test]
fn the_stream_a_frame_draws_is_the_tail_of_the_whole_chat() {
    let mut g = noon();
    for i in 0..60u32 {
        let thread = match i % 4 {
            0 => Thread::Here,
            1 => Thread::Person(PersonId(1)),
            2 => Thread::Board,
            _ => Thread::Hints,
        };
        let source = [Source::Heard, Source::Said, Source::Read, Source::Hint][(i % 5 % 4) as usize];
        g.note_line(thread, source, Some(PersonId(1)), format!("Remark {}.", i / 2), None);
    }
    let whole = chat::model(&g);
    let whole = &whole.threads()[0].lines;
    let stream = chat::Stream::of(&g);
    assert_eq!(stream.len(&g), whole.len());
    for tail in [1, 7, whole.len(), whole.len() + 5] {
        let c = stream.tail(&g, tail);
        assert_eq!(c.opened().id, pane::chat::ThreadId::Here);
        assert_eq!(c.opened().lines, whole[whole.len().saturating_sub(tail)..], "tail {tail}");
    }
}

#[test]
fn lines_wrapped_for_the_height_draw_as_lines_wrapped_again() {
    let mut g = noon();
    fill(&mut g, 60);
    let chat = chat::model(&g);
    let font = Font::proportional();
    let theme = pane::Theme::generate(1, &present::palette::PALETTES[0].colors);
    let area = Rect::new(0, 0, 400, 150);
    let wrapped = widgets::wrap_lines(&font, &chat, area.w);
    assert_eq!(wrapped.height(&font), widgets::lines_height(&font, &chat, area.w));
    for back in [0, 5, 50] {
        let draw = |with: Option<&widgets::Wrapped>| {
            let mut frame = platform::Frame::new(400, 150);
            let mut surface = FrameSurface::new(&mut frame);
            let mut painter = Painter::new(&mut surface);
            let input = Input { pointer: Pointer { x: -1000, y: -1000, ..Default::default() }, nav: Vec::new() };
            let mut ui = Ui::docked(&mut painter, &theme, &font, &input, area, false);
            let mut scroll = back;
            widgets::lines_wrapped(&mut ui, area, &chat, false, &mut scroll, with);
            frame.pixels
        };
        assert_eq!(draw(Some(&wrapped)), draw(None), "scrolled back {back}");
    }
}

#[test]
fn the_book_builds_the_open_page_alone() {
    let mut g = noon();
    g.soc.goods[g.player.index()].add(world::items::Item::Spear, 1);
    for t in 0..7 {
        let b = book::model_of(&g, t);
        let built = [!b.self_lines.is_empty(), !b.things.is_empty(), !b.people.is_empty(), !b.requests.is_empty(), !b.journal.is_empty(), !b.gear.is_empty(), b.map.size != (0, 0)];
        assert!(built.iter().enumerate().all(|(i, &filled)| !filled || i == t), "page {t}: {built:?}");
    }
    assert!(!book::model_of(&g, 1).things.is_empty());
}

#[test]
fn thirty_frames_of_an_unchanged_game_build_each_model_at_most_once_a_frame() {
    use super::frame::{built, Built};
    // The town of the board tests: its board has papers that are work.
    let args = ["--at", "board", "--board", "12"].map(String::from);
    let mut g = crate::session_old(&crate::parse_options(&args), false);
    g.screen = Screen::from_table(crate::screen::TABLE).unwrap();
    fill(&mut g, 5);
    // A paper followed: the town's list is made for the line, the ring and the way.
    g.tracked = g.opportunities().first().map(|o| o.id);
    assert!(g.tracked.is_some(), "the town offers some work");
    super::book::open_tab(&mut g, 6);
    let before = [built(Built::Book), built(Built::Chat), built(Built::Followed)];
    let first = picture(&g);
    for _ in 1..30 {
        assert_eq!(picture(&g), first);
    }
    assert!(built(Built::Book) - before[0] <= 30, "the book");
    assert!(built(Built::Chat) - before[1] <= 30, "the chat");
    assert_eq!(built(Built::Followed) - before[2], 1, "the followed paper is sought once a step");
}

#[test]
fn a_click_on_a_drawn_book_does_not_draw_it_again() {
    use super::frame::{built, Built};
    let mut g = noon();
    super::book::open_tab(&mut g, 1);
    picture(&g);
    let item = g.inventory()[0].0;
    let drawn = built(Built::Scratch);
    let (x, y) = book::row_pixel(&g, item).expect("a row");
    let r = pane::layout::find(&crate::screen::solve(g.screen.table, g.screen.frame).unwrap(), "book").unwrap().rect;
    assert_eq!(book::hit(&g, g.screen.frame, r, x, y).row, Some(0));
    assert_eq!(built(Built::Scratch), drawn);
}

