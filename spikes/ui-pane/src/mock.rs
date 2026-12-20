//! The 60/40 layout of docs/gameplay.md#screen-and-controls as pictures, drawn through the library of `pane`.
//! `ui-mock --state walk|talk|board [--tab self|things|people|requests|journal] [--layout FILE]
//!          [--size 960x540] [--palette N] [--seed N] [--press "W,T,Left"] [--waited N] --shot out.bmp`
//! Every rectangle comes from the layout table (`pane::layout`); the side and the world's
//! overlay are drawn by `pane::widgets`; who has the keys, and the key strip, come from
//! `pane::keys`; the sign of a person's patience comes from `pane::wait`.
//! `--press` feeds more key words (W A S D, Up Down Left Right, E, T, Enter, Esc, Tab,
//! C I P R J, H, Shift) after the state's own. An unknown word is an error.
//! `--waited N` is game seconds the person addressed has waited (state talk).

#[path = "../../ui-common/common.rs"]
mod common;

use common::{faces, text};
use pane::chat::{Chat, Line, Source, ThreadId};
use pane::hints::{self, Hints, Trigger};
use pane::keys::{self, BookTab, Dir, Holder, Key, Outcome};
use pane::layout::{self, Placed};
use pane::model::{Book, Composer, Focus as Card, Person, Portrait, Prompt, Status};
use pane::wait::{self, Mood, Wait};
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

/// The rectangles the world layer uses, read from the solved table.
#[derive(Clone, Copy)]
struct Rects {
    world: Rect,
    view: Rect,
    prompt: Rect,
    hint: Rect,
    keys: Rect,
    focus: Rect,
    book: Rect,
}

fn rects(placed: &[Placed]) -> Rects {
    let g = |id: &str| {
        layout::find(placed, id)
            .unwrap_or_else(|| {
                eprintln!("the layout table has no '{id}'");
                std::process::exit(2)
            })
            .rect
    };
    Rects { world: g("world"), view: g("view"), prompt: g("prompt"), hint: g("hint"), keys: g("keys"), focus: g("focus"), book: g("book") }
}

struct S {
    mode: Mode,
    window: bool,
    talk: bool,
    has: Option<&'static str>,
    strip: Vec<(&'static str, &'static str)>,
    btab: usize,
    blist: [ListState; 4],
    desk: Desk,
    chat: Chat,
    hints: Hints,
    status: Status,
    card: Card,
    book: Book,
    composer: Composer,
    cursor: Option<usize>,
    pulses: Vec<&'static str>,
    r: Rects,
}

/// A person drawn by the game's own sprite code, cut out as a block of indexes (255 is clear).
fn sprite(f: &Figure, unit: i32) -> (i32, Vec<u8>) {
    let mut fr = platform::Frame::new();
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
    Portrait { w, px, clear: 255 }
}

fn ring(p: &mut Painter, cx: i32, cy: i32, a: i32, b: i32, c: u8, halo: u8) {
    let inside = |x: i32, y: i32, a: i32, b: i32| x * x * b * b + y * y * a * a <= a * a * b * b;
    for y in -(b + 2)..=b + 2 {
        for x in -(a + 2)..=a + 2 {
            let c2 = if inside(x, y, a, b) && !inside(x, y, a - 2, b - 2) {
                Some(c)
            } else if (inside(x, y, a + 1, b + 1) && !inside(x, y, a, b)) || (inside(x, y, a - 2, b - 2) && !inside(x, y, a - 3, b - 3)) {
                Some(halo)
            } else {
                None
            };
            if let Some(c2) = c2 {
                p.pixel(cx + x, cy + y, c2);
            }
        }
    }
}

/// Lays the key strip out in rows of whole pairs (a key and its word never part).
fn strip_rows(font: &Font, items: &[(&str, &str)], w: i32) -> Vec<Vec<(i32, usize)>> {
    let mut rows: Vec<Vec<(i32, usize)>> = vec![Vec::new()];
    let mut x = 4;
    for (i, (k, d)) in items.iter().enumerate() {
        let iw = font.measure(k, 1) + 8 + 4 + font.measure(d, 1);
        if x + iw > w - 4 && x > 4 {
            rows.push(Vec::new());
            x = 4;
        }
        rows.last_mut().unwrap().push((x, i));
        x += iw + 10;
    }
    rows
}

struct Place {
    keeper: (i32, i32),
}

fn background(p: &mut Painter, wr: Rect, world: &[u8], avail: i32) -> Place {
    const T0: i32 = 24;
    const TH: i32 = 424;
    let xoff = (411 - wr.w * 55 / 100).clamp(0, (640 - wr.w).max(0));
    let ty = avail * 62 / 100;
    let oy = (268 - T0 - ty).rem_euclid(TH);
    for y in 0..avail.min(wr.h) {
        let sy = (T0 + (y + oy).rem_euclid(TH)) as usize;
        for x in 0..wr.w.min(640) {
            p.pixel(wr.x + x, wr.y + y, world[sy * 640 + (xoff + x) as usize]);
        }
    }
    Place { keeper: (411 - xoff, ty) }
}

/// The world's layers: the picture, the key strip, the ring, the prompt, the hint card.
/// Returns the part of the view left free of the strip.
fn world_layer(ui: &mut Ui, s: &S, world: &[u8]) -> Rect {
    let t = *ui.theme;
    let r = s.r;
    let rows = strip_rows(ui.font, &s.strip, r.keys.w);
    let sh = (rows.len() as i32 * 13 + 3).min(r.keys.h);
    let strip = Rect::new(r.keys.x, r.keys.y + r.keys.h - sh, r.keys.w, sh);
    let vh = if strip.y > r.view.y && strip.y < r.view.y + r.view.h { strip.y - r.view.y } else { r.view.h };
    let vis = Rect::new(r.view.x, r.view.y, r.view.w, vh);
    let place = background(ui.p, vis, world, vis.h);
    widgets::keys_from(ui, r.keys, &s.strip);
    if s.has.is_none() && !s.window {
        ui.p.fill(Rect::new(strip.x, strip.y, strip.w, 2), t.accent);
    }
    if !s.window {
        let (kx, ky) = place.keeper;
        ring(ui.p, vis.x + kx, vis.y + ky - 1, 15, 6, t.accent, t.ink);
        if !s.talk {
            let m = Prompt { at: (vis.x + kx, vis.y + ky), offers: hints::prompt(&["Talk", "Trade"]) };
            widgets::prompt(ui, r.prompt, &m);
            widgets::hint(ui, r.hint, &s.hints);
        }
    }
    vis
}

// ---------------------------------------------------------------- the board window

fn board(ui: &mut Ui, s: &mut S) {
    let t = *ui.theme;
    let mut a = ui.area;
    let font = ui.font;
    // The foot is one line: the longest wording that fits, an "Esc close" pair never split.
    let counts = [text::NEWS.len(), 0, 1, text::GOODS.len()];
    let names = ["News", "Work", "Requests", "Goods"];
    let labels: Vec<String> = names.iter().zip(counts).map(|(n, c)| format!("{n} ({c})")).collect();
    let refs: Vec<&str> = labels.iter().map(|l| l.as_str()).collect();
    ui.tabs(a.take_top(18), &refs, &mut s.btab);
    a.take_top(6);
    ui.well(a);
    let inner = a.inset(3);
    let tw = inner.w - 52;
    let rows: Vec<(Option<u8>, String)> = match s.btab {
        0 => text::NEWS.iter().map(|x| (None, x.to_string())).collect(),
        2 => vec![(None, text::BOARD_REQUEST.to_string())],
        3 => text::GOODS.iter().map(|&(f, _, x)| (f, x.to_string())).collect(),
        _ => Vec::new(),
    };
    let hs: Vec<i32> = rows.iter().map(|r| (font.wrap(&r.1, tw, 1).len() as i32 * font.line + 8).max(30)).collect();
    let tab = s.btab;
    ui.list(inner, &mut s.blist[tab], &hs, &mut |ui, i, r, look| {
        let (face, x) = &rows[i];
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
    if rows.is_empty() {
        ui.label(inner.x + 8, inner.y + 8, "-", t.faint);
    }
}

fn frame(p: &mut Painter, theme: &Theme, font: &Font, input: &Input, s: &mut S, world: &[u8], placed: &[Placed]) {
    let b = p.bounds();
    p.fill(b, theme.frame);
    let mut vis = s.r.view;
    {
        let quiet = Input { pointer: input.pointer, nav: Vec::new() };
        let mut ui = Ui::docked(p, theme, font, &quiet, s.r.world, false);
        vis = world_layer(&mut ui, s, world).intersect(vis);
        let has = s.has.unwrap_or("none");
        let m = Side { status: &s.status, focus: &s.card, book: &s.book, chat: &s.chat, composer: &s.composer };
        let pulses: Vec<&str> = s.pulses.clone();
        widgets::side_pulsing(&mut ui, placed, &m, has, &pulses);
        let cur = if has == "book" { Some(s.cursor.unwrap_or(0)) } else { None };
        widgets::book_at(&mut ui, s.r.book, &s.book, has == "book", &pulses, cur);
    }
    if s.window {
        s.desk.begin(input, s.r.world);
        let bw = (vis.w - 24).min(520);
        let tw = bw - 68;
        let tall: i32 = match s.btab {
            0 => text::NEWS.iter().map(|x| x.to_string()).collect::<Vec<_>>(),
            2 => vec![text::BOARD_REQUEST.to_string()],
            3 => text::GOODS.iter().map(|g| g.2.to_string()).collect(),
            _ => Vec::new(),
        }
        .iter()
        .map(|x| (font.wrap(x, tw, 1).len() as i32 * font.line + 8).max(30))
        .sum();
        let bh = (tall + 58).max(100).min(vis.h - 24);
        s.desk.open_in(BOARD, Rect::new(vis.x + (vis.w - bw) / 2, vis.y + (vis.h - bh) / 2, bw, bh), vis);
        let (mut ui, _) = s.desk.ui(BOARD, p, theme, font, input, text::BOARD);
        board(&mut ui, s);
        let tips = std::mem::take(&mut ui.tips);
        draw_tips(p, theme, font, &tips);
        // The window alone has the keys: an accent edge inside its left side, under the title bar.
        let w = s.desk.rect(BOARD);
        p.fill(Rect::new(w.x + 1, w.y + TITLE + 5, 3, (w.h - TITLE - 10).max(0)), theme.accent);
    }
}

// ---------------------------------------------------------------- the state

fn opt<'a>(argv: &'a [String], name: &str) -> Option<&'a str> {
    argv.iter().position(|x| x == name).and_then(|i| argv.get(i + 1)).map(|x| x.as_str())
}

fn die(msg: String) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}

fn tab_index(t: BookTab) -> usize {
    match t {
        BookTab::SelfTab => 0,
        BookTab::Things => 1,
        BookTab::People => 2,
        BookTab::Requests => 3,
        BookTab::Journal => 4,
    }
}

/// The lines the chat holds. `named`: the player has spoken with Malin, so there is a thread.
fn build_chat(named: bool, mode: Mode, fired: &[&'static hints::Hint]) -> Chat {
    let mut c = Chat::new();
    let n = text::NEWS;
    let line = |speaker: &str, t: &str, source: Source| Line { day: 61, minute: 720, speaker: speaker.into(), text: t.into(), source, entry: None };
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
    // The card of the first stranger was up, and is kept in Hints, which arrived while it was closed.
    for h in fired {
        c.push(ThreadId::Hints, "", line("", h.text, Source::Hint));
    }
    c.open(ThreadId::Here);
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
    let mut tab = match opt(&argv, "--tab").unwrap_or("things") {
        "self" => 0,
        "things" => 1,
        "people" => 2,
        "requests" => 3,
        "journal" => 4,
        other => die(format!("unknown tab '{other}'")),
    };
    let waited: u32 = opt(&argv, "--waited").map_or(0, |v| v.parse().unwrap_or_else(|_| die(format!("bad --waited '{v}'"))));
    // The layout table: the default, or a text file.
    let table = match opt(&argv, "--layout") {
        Some(f) => std::fs::read_to_string(f).unwrap_or_else(|e| die(format!("cannot read {f}: {e}"))),
        None => layout::DEFAULT.to_string(),
    };
    let root = layout::parse(&table).unwrap_or_else(|e| die(format!("layout: {e}")));
    let placed = layout::solve(&root, Rect::new(0, 0, a.w as i32, a.h as i32), 2);
    for id in layout::too_small(&placed, &widgets::smallest_all()) {
        let (sw, sh) = widgets::smallest(&id).unwrap_or((0, 0));
        let r = layout::find(&placed, &id).map_or(Rect::default(), |p| p.rect);
        println!("warning: {id} is {}x{} at {}x{}, smaller than its smallest {sw}x{sh}", r.w, r.h, a.w, a.h);
    }

    // The keys: the state's own words, then --press. A person is near, with a target in the ring.
    let mut fx = keys::Focus::new();
    fx.set_target(true);
    fx.set_near(true);
    let mut words: Vec<String> = Vec::new();
    match mode {
        Mode::Talk => words.push("T".into()),
        Mode::Board => fx.open_window(BOARD),
        Mode::Walk => {}
    }
    if let Some(extra) = opt(&argv, "--press") {
        words.extend(extra.split(',').map(str::trim).filter(|w| !w.is_empty()).map(String::from));
    }
    let mut outcomes: Vec<Outcome> = Vec::new();
    for w in &words {
        let k: Key = keys::from_word(w).unwrap_or_else(|| die(format!("unknown key word '{w}'")));
        outcomes.push(fx.press(k));
    }
    let named = mode == Mode::Talk || outcomes.contains(&Outcome::OpenTalk);

    let mut hints = Hints::new();
    let fired: Vec<&'static hints::Hint> = hints.fire(Trigger::Stranger).into_iter().collect();
    let mut chat = build_chat(named, mode, &fired);
    match mode {
        Mode::Board => chat.open(ThreadId::Board),
        _ => {}
    }
    // Replay what the keys did to what is seen.
    let (mut group, mut wnav) = (0usize, Vec::new());
    let mut cursor: Option<usize> = None;
    for o in &outcomes {
        keys::apply_hints(o, &mut hints);
        match *o {
            Outcome::OpenTalk => chat.open(ThreadId::Person(1)),
            Outcome::OpenTab(t) => {
                tab = tab_index(t);
                cursor = None;
            }
            Outcome::Cursor(h, d) => match (h, d) {
                (Holder::Composer, Dir::Left) => group = group.saturating_sub(1),
                (Holder::Composer, Dir::Right) => group = (group + 1).min(GROUPS.len() - 1),
                (Holder::Book, Dir::Up) => cursor = Some(cursor.unwrap_or(0).saturating_sub(1)),
                (Holder::Book, Dir::Down) => cursor = Some(cursor.map_or(1, |c| c + 1)),
                (Holder::Book, Dir::Left) => tab = tab.saturating_sub(1),
                (Holder::Book, Dir::Right) => tab = (tab + 1).min(4),
                (Holder::Chat, Dir::Left | Dir::Right) => {
                    let ids: Vec<ThreadId> = chat.threads().iter().map(|t| t.id).collect();
                    let at = ids.iter().position(|i| *i == chat.opened().id).unwrap_or(0);
                    let to = if d == Dir::Left { at.saturating_sub(1) } else { (at + 1).min(ids.len() - 1) };
                    chat.open(ids[to]);
                }
                (Holder::Window(_), _) => wnav.push(match d {
                    Dir::Up => Nav::Up,
                    Dir::Down => Nav::Down,
                    Dir::Left => Nav::Left,
                    Dir::Right => Nav::Right,
                }),
                _ => {}
            },
            _ => {}
        }
    }

    // The person addressed waits; the composer shows only the sign of it.
    let mut w = Wait::new(&wait::Person {
        openness: 50, discipline: 50, sociability: 50, warmth: 50, neuroticism: 50,
        anxiety: 20, irritability: 20, suspicion: 20, familiarity: 30, liking: 0, trust: 0, busy: false,
    });
    if waited > 0 {
        w.tick(waited);
        w.tick(0);
    }
    let mood: Mood = w.mood();

    let r = rects(&placed);
    let desc = text::STORE.split_once("kept by ").map_or("", |s| s.1);
    let shop = text::STORE.split_once(", kept by").map_or("", |s| s.0);
    let talk = fx.talk_open();
    let (fw, fh) = (44 - 2, r.focus.h - 8 - 2);
    let card = Card {
        title: if named { text::KEEPER.to_string() } else { desc.to_string() },
        lines: vec![format!("keeps {shop}")],
        offers: [('T', "Talk", Key::Talk), ('E', "Trade", Key::Act)].iter().filter(|(_, _, k)| fx.clone().press(*k) != Outcome::Nothing).map(|(c, w, _)| (*c, w.to_string())).collect(),
        portrait: Some(face_block(fw, fh, &faces::keeper(), 3)),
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
    };
    let composer = if talk {
        Composer { options: GROUPS.iter().map(|g| g.to_string()).collect(), chosen: group, hint: wait::sign(mood).to_string() }
    } else {
        Composer { options: Vec::new(), chosen: 0, hint: "T to talk".to_string() }
    };
    let coins = text::COINS.split(' ').next().and_then(|n| n.parse().ok()).unwrap_or(0);
    let status = Status { place: "Dunmere".into(), day: 61, hour: 12, minute: 0, health_word: "well".into(), health: text::METERS[3].1, coins };

    let colors = common::colors(a.palette);
    let theme = Theme::generate(a.seed, &colors);
    let font = Font::proportional();
    let world = common::world();
    let pulses: Vec<&'static str> = ["people", "requests", "journal", "chat"].into_iter().filter(|id| hints.pulses(id, 0)).collect();
    let mut s = S {
        mode,
        window: matches!(fx.holder(), Holder::Window(_)),
        talk,
        has: fx.widget(),
        strip: fx.strip(),
        btab: 0,
        blist: [ListState::default(); 4],
        desk: Desk::default(),
        chat,
        hints,
        status,
        card,
        book,
        composer,
        cursor,
        pulses,
        r,
    };
    let _ = s.mode;
    let mut buf = Buffer::new(a.w as i32, a.h as i32);
    let far = Pointer { x: -1000, y: -1000, ..Default::default() };
    // Keys that moved the board's list or sections each get a frame, as in play.
    for n in wnav {
        let input = Input { pointer: far, nav: vec![n] };
        frame(&mut Painter::new(&mut buf), &theme, &font, &input, &mut s, &world, &placed);
    }
    let input = Input { pointer: far, nav: Vec::new() };
    frame(&mut Painter::new(&mut buf), &theme, &font, &input, &mut s, &world, &placed);
    common::write_bmp(&a.shot, a.w, a.h, &buf.px, &colors);
    println!("{} {:016x}", a.shot, common::fnv(&buf.px));
}

