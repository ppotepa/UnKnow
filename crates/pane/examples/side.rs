//! The whole side of the game's screen, drawn through `pane::widgets` beside an empty grey world.
//! `side --size WxH --state walk|talk|board --shot out.bmp [--tab self|things|people|requests|journal]
//!       [--palette N] [--seed N]`. Every rectangle comes from `layout::DEFAULT`. The sample text is
//! the prototype's, copied from the game; the game is not wired to any of it. Prints the picture's hash.

#[path = "../../../spikes/ui-common/common.rs"]
#[allow(clippy::all)]
mod common;

use common::{faces, text};
use pane::chat::{Chat, Line, Source, ThreadId};
use pane::hints::{self, Hints, Trigger};
use pane::layout::{self, Placed};
use pane::model::{Book, Composer, Focus as Card, Person, Portrait, Prompt, Status};
use pane::widgets::{self, Side};
use pane::*;
use present::palette as pal;
use present::sprite::Figure;

const BOARD: u32 = 3;
const GROUPS: [&str; 5] = ["Ask", "Tell", "Regard", "Press", "Leave"];

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Walk,
    Talk,
    Board,
}

fn opt<'a>(argv: &'a [String], name: &str) -> Option<&'a str> {
    argv.iter().position(|x| x == name).and_then(|i| argv.get(i + 1)).map(|x| x.as_str())
}

fn die(msg: String) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}

fn rect(placed: &[Placed], id: &str) -> Rect {
    layout::find(placed, id).unwrap_or_else(|| die(format!("the layout table has no '{id}'"))).rect
}

/// A person drawn by the game's own sprite code, cut out as a block of indexes (255 is clear).
fn sprite(f: &Figure, unit: i32) -> (i32, Vec<u8>) {
    let mut fr = platform::Frame::new(640, 480);
    fr.pixels.fill(255);
    present::sprite::person(&mut present::Canvas::new(&mut fr), 200, 300, unit, f);
    let (x0, y0, w, h) = (200 - 5 * unit, 300 - 22 * unit, 10 * unit, 22 * unit);
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in y0..y0 + h {
        out.extend_from_slice(&fr.pixels[(y as usize) * 640 + x0 as usize..(y as usize) * 640 + (x0 + w) as usize]);
    }
    (w, out)
}

/// The block of indexes the focus card shows: grass, a path, and the person standing on it.
fn face_block(w: i32, h: i32, f: &Figure, unit: i32) -> Portrait {
    let mut px = vec![pal::GRASS; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            if y < h / 3 && (x + y) % 2 == 0 {
                px[i] = pal::GRASS_ALT;
            }
            if y >= h - 7 {
                px[i] = pal::PATH;
            }
        }
    }
    let (sw, sp) = sprite(f, unit);
    let sh = 22 * unit;
    let (ox, oy) = ((w - sw) / 2, h - 5 - sh);
    for y in 0..sh {
        for x in 0..sw {
            let c = sp[(y * sw + x) as usize];
            let (dx, dy) = (ox + x, oy + y);
            if c != 255 && dx >= 0 && dy >= 0 && dx < w && dy < h {
                px[(dy * w + dx) as usize] = c;
            }
        }
    }
    Portrait { w, px: px.into(), clear: 255 }
}

/// The lines the chat holds. `named`: the player has spoken with Malin, so there is a thread.
fn build_chat(named: bool, mode: Mode, fired: &[&'static hints::Hint]) -> Chat {
    let mut c = Chat::new();
    let n = text::NEWS;
    let line = |speaker: &str, t: &str, source: Source| Line { day: 61, minute: 720, speaker: speaker.into(), text: t.into(), source, entry: None, who: None };
    c.push(ThreadId::Here, "", line("", n[1], Source::Overheard));
    c.push(ThreadId::Here, "", line("", n[2], Source::Overheard));
    if named {
        let malin = ThreadId::Person(1);
        c.push(malin, "Malin", line("You", "Good day.", Source::Said));
        c.push(malin, "Malin", line(text::KEEPER, text::KEEPER_LINE, Source::Told));
    }
    if mode == Mode::Board {
        for k in [0, 3, 4, 5] {
            c.push(ThreadId::Board, "", line("", n[k], Source::Read));
        }
    }
    for h in fired {
        c.push(ThreadId::Hints, "", line("", h.text, Source::Hint));
    }
    c.open(if named { ThreadId::Person(1) } else if mode == Mode::Board { ThreadId::Board } else { ThreadId::Here });
    c
}

/// What the journal says, from what the chat holds: lines heard, lines read.
fn journal_of(chat: &Chat) -> Vec<String> {
    let mut out = Vec::new();
    for th in chat.threads() {
        for l in &th.lines {
            match (th.id, l.source) {
                (ThreadId::Here, Source::Overheard) => out.push(format!("Heard on day {}: {}", l.day, l.text)),
                (ThreadId::Board, Source::Read) => out.push(format!("Read on the board, day {}: {}", l.day, l.text)),
                _ => {}
            }
        }
    }
    if out.is_empty() {
        out.push(text::JOURNAL.to_string());
    }
    out
}

/// The rows of the board's window: each a notice, as tall as its wrapped text.
fn board_rows(font: &Font, tw: i32) -> Vec<(Option<u8>, String, i32)> {
    text::GOODS
        .iter()
        .map(|&(f, _, x)| (f, x.to_string()))
        .chain(text::NEWS.iter().take(2).map(|x| (None, x.to_string())))
        .map(|(f, x)| {
            let h = (font.wrap(&x, tw, 1).len() as i32 * font.line + 8).max(30);
            (f, x, h)
        })
        .collect()
}

/// The notice board over the world, as tall as its rows (`widgets::window_height_of`).
fn board_window(p: &mut Painter, theme: &Theme, font: &Font, input: &Input, world: Rect) {
    let bw = (world.w - 24).min(520);
    let tw = bw - 4 - 6 - 6 - 7 - 52;
    let rows = board_rows(font, tw);
    let heights: Vec<i32> = rows.iter().map(|r| r.2).collect();
    // The content: a row of tabs (18), a gap (6), the well's margin (3 each side), then the rows.
    let mut parts = vec![18, 6, 6];
    parts.extend_from_slice(&heights);
    let bh = widgets::window_height_of(&parts).min(world.h - 24);
    let mut desk = Desk::default();
    desk.open_in(BOARD, Rect::new(world.x + (world.w - bw) / 2, world.y + (world.h - bh) / 2, bw, bh), world);
    desk.begin(input, world);
    let (mut ui, _) = desk.ui(BOARD, p, theme, font, input, text::BOARD);
    let mut a = ui.area;
    let mut tab = 3;
    let labels = ["News (6)", "Work (0)", "Requests (1)", "Goods (6)"];
    ui.tabs(a.take_top(18), &labels, &mut tab);
    a.take_top(6);
    ui.well(a);
    let inner = a.inset(3);
    let mut st = ListState::default();
    ui.list(inner, &mut st, &heights, &mut |ui, i, r, look| {
        let (face, x, _) = &rows[i];
        match face {
            Some(c) => {
                let (w, px) = sprite(&faces::board(*c), 1);
                ui.p.fill(Rect::new(r.x + 6, r.y + 3, 34, 24), pal::GRASS);
                ui.p.blit(r.x + 6 + (34 - w) / 2, r.y + 4, w, &px, 255);
            }
            None => ui.p.bits(r.x + 18, r.y + 4, &icon(ui.theme.seed, "news"), 1, look.faint),
        }
        for (k, l) in ui.font.wrap(x, tw, 1).iter().enumerate() {
            ui.font.draw(ui.p, r.x + 46, r.y + 4 + k as i32 * ui.font.line, l, look.ink, 1, false);
        }
        ui.p.fill(Rect::new(r.x + 4, r.y + r.h - 1, r.w - 8, 1), ui.theme.paper_dark);
    });
    let tips = std::mem::take(&mut ui.tips);
    draw_tips(p, theme, font, &tips);
}

fn main() {
    let mut a = common::args();
    let argv: Vec<String> = std::env::args().collect();
    if opt(&argv, "--size").is_none() {
        a.w = 960;
        a.h = 540;
    }
    let mode = match opt(&argv, "--state").unwrap_or("walk") {
        "walk" => Mode::Walk,
        "talk" => Mode::Talk,
        "board" => Mode::Board,
        other => die(format!("unknown state '{other}' (walk, talk, board)")),
    };
    let tab = match opt(&argv, "--tab").unwrap_or(match mode {
        Mode::Walk => "things",
        Mode::Talk => "people",
        Mode::Board => "journal",
    }) {
        "self" => 0,
        "things" => 1,
        "people" => 2,
        "requests" => 3,
        "journal" => 4,
        other => die(format!("unknown tab '{other}'")),
    };
    let root = layout::parse(layout::DEFAULT).unwrap_or_else(|e| die(format!("layout: {e}")));
    let frame = Rect::new(0, 0, a.w as i32, a.h as i32);
    let placed = layout::solve(&root, frame, 2);
    for id in layout::too_small(&placed, &widgets::smallest_all()) {
        let (sw, sh) = widgets::smallest(&id).unwrap_or((0, 0));
        let r = rect(&placed, &id);
        println!("warning: {id} is {}x{} at {}x{}, smaller than its smallest {sw}x{sh}", r.w, r.h, a.w, a.h);
    }

    let named = mode == Mode::Talk;
    let mut hints = Hints::new();
    let fired: Vec<&'static hints::Hint> = hints.fire(Trigger::Stranger).into_iter().collect();
    let chat = build_chat(named, mode, &fired);

    let focus_r = rect(&placed, "focus");
    let desc = text::STORE.split_once("kept by ").map_or("", |s| s.1);
    let shop = text::STORE.split_once(", kept by").map_or("", |s| s.0);
    let card = Card {
        title: if named { text::KEEPER.to_string() } else { desc.to_string() },
        lines: vec![format!("keeps {shop}")],
        offers: hints::prompt(&if named { vec!["Trade"] } else { vec!["Talk", "Trade"] }),
        portrait: Some(face_block(44 - 2, focus_r.h - 8 - 2, &faces::keeper(), 3)),
    };
    let met = if named { "They have spoken with you." } else { "They have not spoken with you." };
    let mut people = vec![Person {
        name: if named { text::KEEPER.to_string() } else { let mut c = desc.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) },
        known: if named { format!("You met them on day 61. {met}") } else { format!("You saw them on day 61. {met}") },
    }];
    people.extend(text::PEOPLE.iter().map(|p| Person { name: p[0].to_string(), known: format!("{} {}", p[1].replace("met", "saw"), p[2]) }));
    let book = Book {
        tab,
        self_lines: text::SELF.iter().map(|s| s.to_string()).collect(),
        things: text::THINGS.iter().chain([&text::IN_HAND, &text::WORN]).map(|s| s.to_string()).collect(),
        people,
        requests: vec![text::REQUESTS.to_string()],
        journal: journal_of(&chat),
        gear: Vec::new(),
        map: Default::default(),
    };
    let composer = if named {
        Composer { options: GROUPS.iter().map(|g| g.to_string()).collect(), chosen: 2, hint: "Enter choose   Esc back".to_string() }
    } else {
        Composer { options: Vec::new(), chosen: 0, hint: "T to talk".to_string() }
    };
    let coins = text::COINS.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let status = Status { place: "Dunmere".into(), day: 61, hour: 12, minute: 0, part: "midday".into(), health_word: "well".into(), health: text::METERS[3].1, coins };
    let strip: Vec<(&str, &str)> = match mode {
        Mode::Walk => vec![("WASD", "walk"), ("E", "act"), ("T", "talk"), ("Tab", "switch"), ("H", "hints off")],
        Mode::Talk => vec![("Left", "group"), ("Enter", "say"), ("Esc", "back")],
        Mode::Board => vec![("Up", "choose"), ("Esc", "close")],
    };
    let has = match mode {
        Mode::Talk => "composer",
        _ => "none",
    };

    let colors = common::colors(a.palette);
    let theme = Theme::generate(a.seed, &colors);
    let font = Font::proportional();
    let grey = common::nearest(&colors, 120, 120, 120);
    let mut buf = Buffer::new(a.w as i32, a.h as i32);
    let far = Pointer { x: -1000, y: -1000, ..Default::default() };
    let input = Input { pointer: far, nav: Vec::new() };
    {
        let mut p = Painter::new(&mut buf);
        let b = p.bounds();
        p.fill(b, theme.frame);
        let world = rect(&placed, "world");
        p.fill(world, grey);
        let mut ui = Ui::docked(&mut p, &theme, &font, &input, world, false);
        widgets::keys_from(&mut ui, rect(&placed, "keys"), &strip);
        if mode == Mode::Walk {
            let view = rect(&placed, "view");
            let at = (view.x + view.w * 55 / 100, view.y + view.h * 62 / 100);
            widgets::prompt(&mut ui, rect(&placed, "prompt"), &Prompt { at, offers: hints::prompt(&["Talk", "Trade"]) });
            widgets::hint(&mut ui, rect(&placed, "hint"), &hints);
        }
        let m = Side { status: &status, focus: &card, book: &book, chat: &chat, composer: &composer };
        let pulses: Vec<&str> = ["people", "requests", "journal", "chat"].into_iter().filter(|id| hints.pulses(id, 0)).collect();
        widgets::side_pulsing(&mut ui, &placed, &m, has, &pulses, &mut 0);
        if mode == Mode::Board {
            board_window(&mut p, &theme, &font, &input, rect(&placed, "view"));
        }
    }
    common::write_bmp(&a.shot, a.w, a.h, &buf.px, &colors);
    println!("{} {:016x}", a.shot, common::fnv(&buf.px));
}
