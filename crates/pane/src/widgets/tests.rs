mod t_book;
mod t_chat;
mod t_side;

use super::*;
use crate::chat::Line;
use crate::hints::{self, Trigger};
use crate::model::{Gear, Person};
use crate::{window_frame, Buffer, Input, Painter, Pointer, Theme};

const MARK: u8 = 254;

fn theme() -> Theme {
    Theme::generate(1, &present::palette::PALETTES[0].colors)
}

fn line(speaker: &str, text: &str, source: Source, entry: Option<u32>) -> Line {
    Line { day: 1, minute: 0, speaker: speaker.into(), text: text.into(), source, entry, who: None }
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
    Status { place: "Dunmere".into(), day: 61, hour: 12, minute: 0, part: "midday".into(), health_word: "winded".into(), health: 40, coins: 40 }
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
        gear: vec![Gear { name: String::new(), text: "In hand: nothing.".into() }, Gear { name: "a loaf of bread".into(), text: "Food: eat.".into() }],
        map: Default::default(),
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
            "lines" => lines(&mut ui, r, &ch, focused, &mut 0),
            "composer" => composer(&mut ui, r, &composer_model(), focused),
            "hint" => hint(&mut ui, r, &hs),
            "prompt" => prompt(&mut ui, r, &Prompt { at: (r.x + r.w / 2, r.y + r.h / 2), offers: hints::prompt(&["Talk", "Trade", "Give"]) }),
            "keys" => keys_from(&mut ui, r, &[("WASD", "walk"), ("E", "act"), ("T", "talk"), ("Esc", "close"), ("Tab", "switch"), ("H", "hints off")]),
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

// ------------------------------------------------ sides of 200 to 520 pixels

const SIDE_WIDTHS: [i32; 7] = [200, 240, 256, 300, 384, 440, 520];
const FRAME_HEIGHTS: [i32; 2] = [480, 540];

/// A frame of height `h` whose side is exactly `side_w` wide, cut by the default table.
fn frame_for(side_w: i32, h: i32) -> (Rect, Vec<Placed>) {
    let root = layout::parse(layout::DEFAULT).unwrap();
    for w in side_w * 2..side_w * 4 {
        let frame = Rect::new(0, 0, w, h);
        let placed = layout::solve(&root, frame, 2);
        if layout::find(&placed, "side").unwrap().rect.w == side_w {
            return (frame, placed);
        }
    }
    panic!("no frame has a side of {side_w}");
}

fn rect_of(placed: &[Placed], id: &str) -> Rect {
    layout::find(placed, id).unwrap_or_else(|| panic!("no {id}")).rect
}

/// Draws one widget in its place on a frame of marker pixels.
fn draw_placed(id: &str, frame: Rect, placed: &[Placed], focused: bool, tab: usize, chosen: usize) -> Buffer {
    let (th, font, inp) = (theme(), Font::proportional(), input());
    let mut buf = Buffer::new(frame.w, frame.h);
    buf.px.fill(MARK);
    let r = rect_of(placed, id);
    let mut hs = Hints::new();
    hs.fire(Trigger::Stranger);
    let ch = chat();
    let mut comp = composer_model();
    comp.chosen = chosen;
    {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, frame, focused);
        match id {
            "status" => status(&mut ui, r, &status_model()),
            "focus" => focus(&mut ui, r, &focus_model(), focused),
            "book" => book(&mut ui, r, &book_model(tab), focused),
            "threads" => threads(&mut ui, r, &ch, focused),
            "lines" => lines(&mut ui, r, &ch, focused, &mut 0),
            "composer" => composer(&mut ui, r, &comp, focused),
            "hint" => hint(&mut ui, r, &hs),
            "prompt" => prompt(&mut ui, r, &Prompt { at: (r.x + r.w / 2, r.y + r.h / 2), offers: hints::prompt(&["Talk", "Trade", "Give"]) }),
            "keys" => keys_from(&mut ui, r, &[("WASD", "walk"), ("E", "act"), ("T", "talk"), ("Esc", "close"), ("Tab", "switch"), ("H", "hints off")]),
            _ => panic!("no widget {id}"),
        };
    }
    buf
}

// ------------------------------------------------ the fixes

fn scrolled(nav: &[Nav], wheel: i32, at: (i32, i32), focused: bool, start: i32) -> (i32, Vec<u8>) {
    let (th, font) = (theme(), Font::proportional());
    let ch = chat();
    let r = Rect::new(20, 20, 220, 120);
    let inp = Input { pointer: Pointer { x: at.0, y: at.1, wheel, ..Default::default() }, nav: nav.to_vec() };
    let mut buf = Buffer::new(300, 200);
    buf.px.fill(MARK);
    let mut s = start;
    {
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
        lines(&mut ui, r, &ch, focused, &mut s);
    }
    assert!(outside_is_marker(&buf, r));
    (s, buf.px)
}

fn click_book(r: Rect, tab: usize, at: (i32, i32)) -> BookHit {
    let (th, font) = (theme(), Font::proportional());
    let mut buf = Buffer::new(400, 300);
    let mut p = Painter::new(&mut buf);
    let inp = Input { pointer: Pointer { x: at.0, y: at.1, released: true, ..Default::default() }, nav: Vec::new() };
    let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
    book_at(&mut ui, r, &book_model(tab), true, &[], None)
}

#[test]
fn a_window_is_as_tall_as_its_rows() {
    let (th, font) = (theme(), Font::proportional());
    for (n, row_h) in [(1usize, 30), (3, 30), (6, 22), (0, 30)] {
        let h = window_height(n, row_h);
        let r = Rect::new(20, 20, 200, h);
        let mut buf = Buffer::new(300, 300);
        let mut p = Painter::new(&mut buf);
        let content = window_frame(&mut p, &th, &font, r, "Board", true, false);
        assert_eq!(content.h, n as i32 * row_h, "{n} rows of {row_h}");
        assert!(content.y >= r.y && content.y + content.h <= r.y + r.h);
    }
    assert_eq!(window_height_of(&[10, 20, 30]), 60 + WINDOW_CHROME);
    assert_eq!(window_height(2, 25), window_height_of(&[25, 25]));
}

/// Every source file of the widgets: the parent, its sibling modules of the crate, and each
/// submodule in `widgets/`. A new submodule must be added here; the next test checks that.
const SOURCES: [(&str, &str); 10] = [
    ("widgets.rs", include_str!("../widgets.rs")),
    ("model.rs", include_str!("../model.rs")),
    ("chat.rs", include_str!("../chat.rs")),
    ("hints.rs", include_str!("../hints.rs")),
    ("widgets/text.rs", include_str!("text.rs")),
    ("widgets/status_focus.rs", include_str!("status_focus.rs")),
    ("widgets/book_view.rs", include_str!("book_view.rs")),
    ("widgets/chat_view.rs", include_str!("chat_view.rs")),
    ("widgets/composer_view.rs", include_str!("composer_view.rs")),
    ("widgets/overlay.rs", include_str!("overlay.rs")),
];

#[test]
fn the_four_modules_keep_to_the_rules_of_the_crate() {
    // Split so that this list does not match itself.
    let banned = [["f", "32"].concat(), ["f", "64"].concat(), ["Hash", "Map"].concat(), ["Hash", "Set"].concat(), ["Inst", "ant"].concat(), ["SystemT", "ime"].concat(), ["std::th", "read"].concat(), ["std::", "fs"].concat(), ["uns", "afe "].concat(), ["uns", "afe{"].concat()];
    for (name, src) in SOURCES {
        let code = src.split("#[cfg(test)]").next().unwrap_or("");
        for b in &banned {
            assert!(!code.lines().filter(|l| !l.trim_start().starts_with("//")).any(|l| l.contains(b.as_str())), "{name} contains {b}");
        }
    }
}

#[test]
fn every_source_file_of_the_widgets_is_checked_for_the_rules() {
    // Reads the folder, so a submodule added later and left off `SOURCES` fails here.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("widgets");
    let mut found = 0;
    for entry in std::fs::read_dir(&dir).expect("the widgets folder") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
        if path.is_file() && name.ends_with(".rs") && name != "tests.rs" {
            found += 1;
            let key = format!("widgets/{name}");
            assert!(SOURCES.iter().any(|(n, _)| *n == key), "{key} is not in SOURCES");
        }
    }
    assert_eq!(found, SOURCES.len() - 4, "SOURCES lists a file that is not in the folder");
}
