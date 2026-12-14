//! Route C prototype: the book, a shop and the notice board drawn with `pane`
//! over the live world. `--screen book|shop|board --keys "..." --shot out.bmp
//! [--size 960x540] [--palette N] [--seed N]`. Prints the frame's hash.

#[path = "../../../spikes/ui-common/common.rs"]
#[allow(clippy::all)]
mod common;

use common::{faces, text, Step};
use pane::*;
use present::palette as pal;
use present::sprite::Figure;

const BOOK: u32 = 1;
const SHOP: u32 = 2;
const BOARD: u32 = 3;
const NOTE: u32 = 4;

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

/// A portrait in a sunken frame, the figure standing on a strip of grass.
fn portrait(ui: &mut Ui, r: Rect, f: &Figure, unit: i32) {
    let t = *ui.theme;
    ui.p.fill(r, t.frame);
    ui.p.fill(r.inset(1), pal::GRASS);
    ui.p.dither(Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h / 3), pal::GRASS_ALT);
    ui.p.fill(Rect::new(r.x + 1, r.y + r.h - 8, r.w - 2, 7), pal::PATH);
    let (w, px) = sprite(f, unit);
    ui.p.blit(r.x + (r.w - w) / 2, r.y + r.h - 6 - 22 * unit, w, &px, 255);
    ui.p.outline(r.inset(1), t.frame_light);
}

struct State {
    desk: Desk,
    tab: usize,
    lists: [ListState; 5],
    wares: ListState,
    btab: usize,
    board: [ListState; 4],
}

fn background(p: &mut Painter, world: &[u8]) {
    let b = p.bounds();
    for ty in (0..b.h).step_by(480) {
        for tx in (0..b.w).step_by(640) {
            p.blit(tx, ty, 640, world, 255);
        }
    }
}

fn hint(ui: &mut Ui, r: Rect, s: &str) {
    let t = *ui.theme;
    ui.p.fill(Rect::new(r.x, r.y, r.w, 1), t.paper_dark);
    ui.label(r.x + 2, r.y + 4, s, t.faint);
}

fn book(ui: &mut Ui, st: &mut State) {
    let t = *ui.theme;
    let mut a = ui.area;
    let tabs = a.take_top(18);
    ui.tabs(tabs, &text::BOOK_TABS, &mut st.tab);
    let foot = a.take_bottom(14);
    a.take_top(6);
    // Left: who you are, always in view.
    let mut left = a.take_left(150);
    a.take_left(10);
    let card = left.take_top(124);
    portrait(ui, card, &faces::player(), 5);
    left.take_top(6);
    for (name, v) in text::METERS {
        let c = if name == "health" { pal::CLOTH + 3 } else { t.accent };
        ui.meter(left.take_top(11), name, v, c);
    }
    left.take_top(4);
    for pair in text::SKILLS.chunks(2) {
        let mut row = left.take_top(11);
        for (name, v) in pair {
            let cell = row.take_left(75);
            ui.label(cell.x, cell.y + 1, name, t.faint);
            let s = v.to_string();
            ui.label(cell.x + 66 - ui.font.measure(&s, 1), cell.y + 1, &s, t.ink);
        }
    }
    // Right: the open section.
    let tab = st.tab;
    match tab {
        0 => {
            let head = a.take_top(36);
            ui.font.draw(ui.p, head.x, head.y, text::COINS, t.ink, 2, false);
            ui.label(head.x, head.y + 20, text::IN_HAND, t.faint);
            ui.label(head.x + 120, head.y + 20, text::WORN, t.faint);
            let hs = [18, 18];
            let wh = (hs.iter().sum::<i32>() + 8).max(44);
            let well = a.take_top(wh);
            a.take_top(6);
            let detail = a;
            ui.well(well);
            let hov = ui.list(well.inset(4), &mut st.lists[0], &hs, &mut |ui, i, r, look| {
                ui.p.bits(r.x + 4, r.y + 5, &icon(ui.theme.seed, text::THINGS[i]), 1, look.faint);
                ui.font.draw(ui.p, r.x + 16, r.y + 5, text::THINGS[i], look.ink, 1, look.selected);
            });
            if let Some(i) = hov {
                ui.tooltip(text::THING_USE[i]);
            }
            ui.well(detail);
            let i = st.lists[0].cursor;
            ui.text(detail.inset(8), text::THING_USE[i], t.ink);
        }
        1 => {
            ui.well(a);
            let hs = [12; 11];
            ui.list(a.inset(4), &mut st.lists[1], &hs, &mut |ui, i, r, look| {
                ui.font.draw(ui.p, r.x + 4, r.y + 2, text::SELF[i], look.ink, 1, false);
            });
        }
        2 | 3 => {
            ui.well(a);
            let s = if tab == 2 { text::REQUESTS } else { text::JOURNAL };
            let mid = a.centred(a.w - 40, 60, 0);
            ui.p.bits(mid.x + mid.w / 2 - 16, mid.y, &icon(t.seed, text::BOOK_TABS[tab]), 4, t.paper);
            let w = ui.font.measure(s, 1);
            ui.label(mid.x + (mid.w - w) / 2, mid.y + 42, s, t.faint);
        }
        _ => {
            ui.well(a);
            let hs = [40, 40];
            ui.list(a.inset(3), &mut st.lists[4], &hs, &mut |ui, i, r, look| {
                let e = text::PEOPLE[i];
                ui.p.bits(r.x + 4, r.y + 4, &icon(ui.theme.seed, e[0]), 1, look.faint);
                ui.font.draw(ui.p, r.x + 16, r.y + 4, e[0], look.ink, 1, true);
                ui.font.draw(ui.p, r.x + 16, r.y + 16, e[1], look.faint, 1, false);
                ui.font.draw(ui.p, r.x + 16, r.y + 26, e[2], look.faint, 1, false);
            });
        }
    }
    hint(ui, foot, text::BOOK_KEYS);
}

fn shop(ui: &mut Ui, st: &mut State) {
    let t = *ui.theme;
    let mut a = ui.area;
    let foot = a.take_bottom(14);
    let mut top = a.take_top(118);
    let card = top.take_left(96);
    portrait(ui, card, &faces::keeper(), 4);
    top.take_left(12);
    let badge = top.take_right(40);
    portrait(ui, Rect::new(badge.x, badge.y, 40, 52), &faces::player(), 2);
    let w = ui.font.measure("you", 1);
    ui.label(badge.x + (40 - w) / 2, badge.y + 55, "you", t.faint);
    ui.font.draw(ui.p, top.x, top.y + 2, text::KEEPER, t.ink, 2, false);
    ui.label(top.x, top.y + 22, text::KEEPER_ABOUT, t.faint);
    let ax = top.x + ui.font.measure(text::KEEPER_ABOUT, 1) + 16;
    ui.label(ax, top.y + 22, text::EXCHANGE, t.faint);
    // Their line, in a bubble whose tail points at them.
    let b = Rect::new(top.x + 6, top.y + 44, top.w - 12, 50);
    ui.p.fill(b, t.ink);
    ui.p.fill(b.inset(1), t.paper);
    for i in 0..7 {
        ui.p.fill(Rect::new(b.x - 7 + i, b.y + 14 + i, 1, 13 - 2 * i), t.ink);
        ui.p.fill(Rect::new(b.x - 6 + i, b.y + 15 + i, 1, (11 - 2 * i).max(0)), t.paper);
    }
    ui.font.draw(ui.p, b.x + 12, b.y + 12, text::KEEPER_LINE, t.ink, 2, false);
    a.take_top(8);
    let head = a.take_top(14);
    ui.p.bits(head.x, head.y + 2, &icon(t.seed, "coins"), 1, pal::CLOTH + 2);
    ui.label(head.x + 12, head.y + 3, text::SHOP_TITLE, t.ink);
    let more = format!("{}/{}", st.wares.cursor + 1, text::WARES.len());
    ui.label(head.x + head.w - ui.font.measure(&more, 1), head.y + 3, &more, t.faint);
    ui.well(a);
    let hs = [18; 8];
    ui.list(a.inset(3), &mut st.wares, &hs, &mut |ui, i, r, look| {
        let s = text::WARES[i];
        let (what, price) = s.rsplit_once(' ').unwrap_or((s, ""));
        let selling = what.starts_with("sell");
        ui.p.bits(r.x + 4, r.y + 5, &icon(ui.theme.seed, if selling { "sell" } else { "buy" }), 1, look.faint);
        ui.font.draw(ui.p, r.x + 16, r.y + 5, what, look.ink, 1, look.selected);
        let pw = ui.font.measure(price, 1);
        ui.font.draw(ui.p, r.x + r.w - pw - 8, r.y + 5, price, look.ink, 1, true);
    });
    hint(ui, foot, text::SHOP_KEYS);
}

fn board(ui: &mut Ui, st: &mut State) {
    let t = *ui.theme;
    let mut a = ui.area;
    let foot = a.take_bottom(14);
    ui.tabs(a.take_top(18), &text::BOARD_TABS, &mut st.btab);
    a.take_top(6);
    ui.well(a);
    let inner = a.inset(3);
    let tw = inner.w - 52;
    let rows: Vec<(Option<u8>, &str, String)> = match st.btab {
        0 => text::NEWS.iter().map(|s| (None, "", s.to_string())).collect(),
        2 => vec![(None, "Alta", text::BOARD_REQUEST.to_string())],
        3 => text::GOODS.iter().map(|&(f, n, s)| (f, n, s.to_string())).collect(),
        _ => Vec::new(),
    };
    let font = ui.font;
    let hs: Vec<i32> = rows.iter().map(|r| (font.wrap(&r.2, tw, 1).len() as i32 * font.line + 8).max(30)).collect();
    let tab = st.btab;
    let hov = ui.list(inner, &mut st.board[tab], &hs, &mut |ui, i, r, look| {
        let (face, name, s) = &rows[i];
        match face {
            Some(c) => {
                let (w, px) = sprite(&faces::board(*c), 1);
                ui.p.fill(Rect::new(r.x + 6, r.y + 3, 34, 24), pal::GRASS);
                ui.p.blit(r.x + 6 + (34 - w) / 2, r.y + 4, w, &px, 255);
            }
            None if !name.is_empty() => {
                ui.font.draw(ui.p, r.x + 6, r.y + 5, name, look.ink, 1, true);
            }
            None => ui.p.bits(r.x + 18, r.y + 4, &icon(ui.theme.seed, "news"), 1, look.faint),
        }
        for (k, l) in ui.font.wrap(s, tw, 1).iter().enumerate() {
            ui.font.draw(ui.p, r.x + 46, r.y + 4 + k as i32 * ui.font.line, l, look.ink, 1, false);
        }
        ui.p.fill(Rect::new(r.x + 4, r.y + r.h - 1, r.w - 8, 1), ui.theme.paper_dark);
    });
    if rows.is_empty() {
        ui.label(inner.x + 8, inner.y + 8, "-", t.faint);
    }
    let _ = hov;
    hint(ui, foot, text::BOARD_KEYS);
}

fn note(ui: &mut Ui) {
    let t = *ui.theme;
    let mut a = ui.area;
    let card = a.take_left(40);
    portrait(ui, Rect::new(card.x, card.y, 34, 48), &faces::board(1), 2);
    a.take_left(6);
    ui.text(a, text::BOARD_REQUEST, t.ink);
}

fn frame(p: &mut Painter, theme: &Theme, font: &Font, input: &Input, st: &mut State, world: &[u8]) {
    background(p, world);
    let bounds = p.bounds();
    st.desk.begin(input, bounds);
    let mut tips = Vec::new();
    for id in st.desk.order() {
        let title = match id {
            BOOK => "Your book",
            SHOP => "Sarner Goods",
            BOARD => text::BOARD,
            _ => "Requests (1)",
        };
        let (mut ui, close) = st.desk.ui(id, p, theme, font, input, title);
        match id {
            BOOK => book(&mut ui, st),
            SHOP => shop(&mut ui, st),
            BOARD => board(&mut ui, st),
            _ => note(&mut ui),
        }
        tips.append(&mut ui.tips);
        if close {
            st.desk.close(id);
        }
    }
    draw_tips(p, theme, font, &tips);
}

fn main() {
    let a = common::args();
    let colors = common::colors(a.palette);
    let theme = Theme::generate(a.seed, &colors);
    let font = Font::proportional();
    let world = common::world();
    let bounds = Rect::new(0, 0, a.w as i32, a.h as i32);
    let mut st = State { desk: Desk::default(), tab: 0, lists: [ListState::default(); 5], wares: ListState::default(), btab: 0, board: [ListState::default(); 4] };
    match a.screen.as_str() {
        "shop" => st.desk.open_in(SHOP, bounds.centred(470, 300, 16), bounds),
        "board" => {
            let r = bounds.centred(520, 360, 16);
            st.desk.open_in(BOARD, Rect::new(r.x - 30, r.y + 10, r.w, r.h), bounds);
            st.desk.open_in(NOTE, Rect::new(r.x + r.w - 250, r.y - 20 + r.h / 2, 280, 96), bounds);
        }
        _ => st.desk.open_in(BOOK, bounds.centred(580, 390, 16), bounds),
    }
    // One frame per step, then a last frame with no keys.
    let mut steps = common::parse_keys(&a.keys);
    steps.push(Step::Move(-1000, -1000));
    let mut pointer = Pointer { x: -1000, y: -1000, ..Default::default() };
    let mut held = false;
    let mut fr = platform::Frame::new(640, 480);
    let mut buf = Buffer::new(a.w as i32, a.h as i32);
    let last = steps.len() - 1;
    for (k, s) in steps.iter().enumerate() {
        let mut input = Input::default();
        let (px, py) = (pointer.x, pointer.y);
        pointer = Pointer { x: px, y: py, down: held, ..Default::default() };
        match *s {
            Step::Left => input.nav.push(Nav::Left),
            Step::Right => input.nav.push(Nav::Right),
            Step::Up => input.nav.push(Nav::Up),
            Step::Down => input.nav.push(Nav::Down),
            Step::Confirm => input.nav.push(Nav::Confirm),
            Step::Cancel => input.nav.push(Nav::Cancel),
            Step::Move(x, y) if k == last => {
                let _ = (x, y);
            }
            Step::Move(x, y) => (pointer.x, pointer.y) = (x, y),
            Step::Click(x, y) => pointer = Pointer { x, y, pressed: true, released: true, ..pointer },
            Step::Press(x, y) => {
                held = true;
                pointer = Pointer { x, y, pressed: true, down: true, ..pointer };
            }
            Step::Release(x, y) => {
                held = false;
                pointer = Pointer { x, y, released: true, down: false, ..pointer };
            }
            Step::Wheel(n) => pointer.wheel = n,
        }
        input.pointer = pointer;
        if a.w == 640 && a.h == 480 {
            let mut c = FrameSurface::new(&mut fr);
            frame(&mut Painter::new(&mut c), &theme, &font, &input, &mut st, &world);
        } else {
            frame(&mut Painter::new(&mut buf), &theme, &font, &input, &mut st, &world);
        }
    }
    let px = if a.w == 640 && a.h == 480 { &fr.pixels } else { &buf.px };
    common::write_bmp(&a.shot, a.w, a.h, px, &colors);
    println!("{} {:016x}", a.shot, common::fnv(px));
}
