//! The widgets of the side and of the world's overlay, one function each, named as in
//! `layout::DEFAULT`. Each draws only inside its rectangle (the painter is clipped to
//! it), measures text with the font, and says what the player chose.
//! `focused` tells a widget that it has the keys; no widget decides this for itself.

use crate::chat::{Chat, Source, ThreadId};
use crate::hints::Hints;
use crate::layout::{self, Placed};
use crate::model::{Book, Composer, Map, Focus, Portrait, Prompt, Status};
use crate::{icon, round_fill_sides, Font, Nav, Rect, Role, Theme, Ui, TITLE};
use present::palette as pal;

/// What the player chose in one frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    None,
    /// A tab of the book.
    Tab(usize),
    /// A thread of the chat.
    Thread(ThreadId),
    /// An action offered by the focus card or the prompt, by its index.
    Offer(usize),
    /// An option of the composer, by its index.
    Option(usize),
    /// A chat line that opens a journal entry.
    Entry(u32),
    /// The hint card was clicked away.
    Dismiss,
}

/// The tabs of the book, in order.
pub const BOOK_TABS: [&str; 7] = ["Self", "Things", "People", "Requests", "Journal", "Gear", "Map"];

/// The smallest size at which a widget still shows everything it must.
pub fn smallest(id: &str) -> Option<(i32, i32)> {
    Some(match id {
        "status" => (240, 24),
        "focus" => (160, 76),
        "book" => (150, 80),
        "threads" => (80, 14),
        "lines" => (120, 40),
        "composer" => (180, 38),
        "hint" => (120, 30),
        "prompt" => (60, 26),
        "keys" => (100, 16),
        _ => return None,
    })
}

/// Every widget's smallest size, in the form `layout::too_small` takes.
pub fn smallest_all() -> Vec<(&'static str, i32, i32)> {
    ["status", "focus", "book", "threads", "lines", "composer", "hint", "prompt", "keys"]
        .iter()
        .filter_map(|id| smallest(id).map(|(w, h)| (*id, w, h)))
        .collect()
}

/// The height of a window whose content is `rows` rows of `row_h` pixels each: the content
/// of `Desk::ui` is the window less its frame and its title bar, so a window of this height
/// holds the rows with no empty band under them.
pub fn window_height(rows: usize, row_h: i32) -> i32 {
    window_height_of(&vec![row_h; rows])
}

/// As `window_height`, for rows of different heights.
pub fn window_height_of(heights: &[i32]) -> i32 {
    heights.iter().sum::<i32>() + WINDOW_CHROME
}

/// What a window takes besides its content: two pixels of frame each side, the title bar and
/// three pixels of margin each side of the content (see `window_frame`).
pub const WINDOW_CHROME: i32 = TITLE + 10;

// ---------------------------------------------------------------- text helpers

/// Cuts a text to `w` pixels with a visible mark (two dots) when it is cut.
pub fn fit(font: &Font, s: &str, w: i32) -> String {
    if font.measure_as(s, Role::Body) <= w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while out.pop().is_some() {
        let t = format!("{}..", out.trim_end());
        if font.measure_as(&t, Role::Body) <= w {
            return t;
        }
    }
    if font.measure_as("..", Role::Body) <= w { "..".to_string() } else { String::new() }
}

/// The width of text drawn bold: each glyph twice, a pixel apart.
fn bold_w(font: &Font, s: &str) -> i32 {
    font.measure_as(s, Role::Heading)
}

/// Greedy wrap at spaces; the first line may be `w1` wide, the others `w2`. A word wider
/// than a line is cut. No line is wider than its limit unless one glyph is.
pub fn wrap2(font: &Font, text: &str, w1: i32, w2: i32) -> Vec<String> {
    let space = font.advance_as(' ', Role::Body);
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cw = 0;
    let mut lim = w1.max(1);
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        loop {
            let ww = font.measure_as(&word, Role::Body);
            let sep = if cw > 0 { space } else { 0 };
            if cw + sep + ww <= lim {
                if cw > 0 {
                    cur.push(' ');
                }
                cur.push_str(&word);
                cw += sep + ww;
                break;
            }
            if cw > 0 {
                lines.push(std::mem::take(&mut cur));
                cw = 0;
                lim = w2.max(1);
                continue;
            }
            // A word too wide for the narrow first line but not for a full one starts line two.
            if lines.is_empty() && lim != w2.max(1) && ww <= w2.max(1) {
                lines.push(String::new());
                lim = w2.max(1);
                continue;
            }
            let (mut head, mut rest, mut hw, mut cutting) = (String::new(), String::new(), 0, true);
            for ch in word.chars() {
                let a = font.advance_as(ch, Role::Body);
                if cutting && (hw + a <= lim || head.is_empty()) {
                    head.push(ch);
                    hw += a;
                } else {
                    cutting = false;
                    rest.push(ch);
                }
            }
            if rest.is_empty() {
                cur = head;
                cw = hw;
                break;
            }
            lines.push(head);
            lim = w2.max(1);
            word = rest;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Keeps at most `n` lines; if lines were dropped the last one ends in the mark.
fn limit_lines(font: &Font, mut ls: Vec<String>, n: usize, w: i32) -> Vec<String> {
    if ls.len() > n {
        ls.truncate(n);
        if let Some(last) = ls.last_mut() {
            *last = fit(font, &format!("{last}.."), w);
            if !last.ends_with("..") {
                *last = fit(font, &format!("{last} .."), w);
            }
        }
    }
    ls
}

/// Runs a widget with the painter clipped to its rectangle and the keys only if it has them.
fn scope<'d, 'p, R>(ui: &mut Ui<'d, 'p>, r: Rect, focused: bool, f: impl FnOnce(&mut Ui<'d, 'p>) -> R) -> R {
    let saved = ui.nav;
    if !focused {
        ui.nav = &[];
    }
    let old = ui.p.set_clip(r);
    let out = f(ui);
    ui.p.set_clip(old);
    ui.nav = saved;
    out
}

/// The one mark of the side widget that has the keys: a three-pixel accent edge on the
/// left and a two-pixel accent line along the top. Every side widget draws it with this.
fn key_mark(ui: &mut Ui, r: Rect) {
    let t = *ui.theme;
    ui.p.fill(Rect::new(r.x, r.y, 3.min(r.w), r.h), t.accent);
    ui.p.fill(Rect::new(r.x, r.y, r.w, 2.min(r.h)), t.accent);
}

fn up_mark(ui: &mut Ui, cx: i32, y: i32, c: u8) {
    for i in 0..3 {
        ui.p.fill(Rect::new(cx - i, y + i, 1 + 2 * i, 1), c);
    }
}

/// A small floating card with a shadow; `edge` is the colour of its left edge.
fn float_card(ui: &mut Ui, b: Rect, edge: u8) {
    let t = *ui.theme;
    ui.p.dither(Rect::new(b.x + 2, b.y + b.h, b.w, 2), t.shadow);
    ui.p.dither(Rect::new(b.x + b.w, b.y + 2, 2, b.h), t.shadow);
    ui.p.fill(b, t.ink);
    ui.p.fill(b.inset(1), t.paper);
    ui.p.fill(Rect::new(b.x + 1, b.y + 1, 3, (b.h - 2).max(0)), edge);
}

fn key_cap_w(font: &Font, key: char) -> i32 {
    font.measure_as(&key.to_string(), Role::Body) + 8
}

// ---------------------------------------------------------------- status

fn status_parts(m: &Status) -> (String, String, String) {
    let coins = if m.coins == 1 { "1 coin".to_string() } else { format!("{} coins", m.coins) };
    (format!("day {}", m.day), format!("{:02}:{:02} {}", m.hour, m.minute, m.part), coins)
}

/// The three texts of the status strip, the clock's part of the day among them. The word for the
/// part of the day goes first: it is left out when the whole place name would be cut beside it
/// in a strip `w` wide.
fn parts_fitting(font: &Font, m: &Status, w: i32) -> (String, String, String) {
    let (d, tm, c) = status_parts(m);
    if line_one(font, m, &d, &tm) <= w {
        return (d, tm, c);
    }
    (d, format!("{:02}:{:02}", m.hour, m.minute), c)
}

/// The width of line one of the status strip: the place in bold, the day and the clock.
fn line_one(font: &Font, m: &Status, d: &str, tm: &str) -> i32 {
    6 + bold_w(font, &m.place) + 14 + font.measure_as(d, Role::Body) + 14 + font.measure_as(tm, Role::Body) + 6
}

/// The width of the health meter at its fullest, and the least it is shrunk to when the
/// strip is narrow.
const BAR_W: i32 = 54;
const BAR_MIN: i32 = 24;

/// The widths the two lines of the status strip need when nothing is cut and the meter has
/// its full width (`status_bar_width` shrinks it, so line two needs less at a narrow side).
pub fn status_widths(font: &Font, m: &Status) -> (i32, i32) {
    let (d, tm, c) = status_parts(m);
    let l1 = 6 + bold_w(font, &m.place) + 14 + font.measure_as(&d, Role::Body) + 14 + font.measure_as(&tm, Role::Body) + 6;
    let l2 = 6 + font.measure_as("health", Role::Body) + 8 + BAR_W + 6 + font.measure_as(&m.health_word, Role::Body) + 14 + font.measure_as(&c, Role::Body) + 6;
    (l1, l2)
}

/// The width the health meter is drawn at in a strip `w` wide: full when the second line fits,
/// otherwise shrunk, down to `BAR_MIN`, so that the word and the coins stay whole.
pub fn status_bar_width(font: &Font, m: &Status, w: i32) -> i32 {
    let over = status_widths(font, m).1 - w;
    (BAR_W - over.max(0)).clamp(BAR_MIN, BAR_W)
}

/// Town, day, hour; health as a meter with its word; coins.
pub fn status(ui: &mut Ui, r: Rect, m: &Status) -> Choice {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.frame);
        let (d, tm, c) = parts_fitting(font, m, r.w);
        let tail = 14 + font.measure_as(&d, Role::Body) + 14 + font.measure_as(&tm, Role::Body) + 6;
        let room = r.w - 6 - tail - m.place.chars().count() as i32;
        let place = fit(font, &m.place, room.max(0));
        let x = font.draw_as(ui.p, r.x + 6, r.y + 3, &place, t.paper, Role::Heading) + 14;
        let x = ui.label(x, r.y + 3, &d, t.paper) + 14;
        ui.label(x, r.y + 3, &tm, t.paper);
        let y = r.y + 13;
        let x = ui.label(r.x + 6, y, "health", t.paper) + 8;
        let bar = Rect::new(x, y, status_bar_width(font, m, r.w), 8);
        ui.p.fill(bar, t.paper);
        ui.p.fill(bar.inset(1), t.frame);
        let w = (bar.w - 2) * m.health.min(100) as i32 / 100;
        ui.p.fill(Rect::new(bar.x + 1, bar.y + 1, w, 6), pal::CLOTH + 3);
        let cw = font.measure_as(&c, Role::Body);
        let cx = r.x + r.w - 6 - cw;
        ui.label(cx, y, &c, t.paper);
        let wx = bar.x + bar.w + 6;
        let word = fit(font, &m.health_word, (cx - 14 - wx).max(0));
        ui.label(wx, y, &word, t.paper);
        Choice::None
    })
}

// ---------------------------------------------------------------- focus

/// Where each offer goes in the offers block of the focus card: index, x offset,
/// row, and the label cut to the room. `w` is the width of the block.
pub fn offer_rows(font: &Font, offers: &[(char, String)], w: i32) -> Vec<(usize, i32, i32, String)> {
    let (mut x, mut row) = (0, 0);
    let mut out = Vec::new();
    for (i, (k, label)) in offers.iter().enumerate() {
        let cap = key_cap_w(font, *k);
        let label = fit(font, label, (w - cap - 3).max(0));
        let iw = cap + 3 + font.measure_as(&label, Role::Body);
        if x > 0 && x + iw > w {
            row += 1;
            x = 0;
        }
        out.push((i, x, row, label));
        x += iw + 10;
    }
    out
}

fn portrait(ui: &mut Ui, face: Rect, p: &Portrait, outer: Rect) {
    let t = *ui.theme;
    ui.p.fill(face, t.frame);
    ui.p.fill(face.inset(1), t.paper_dark);
    if p.w > 0 {
        let h = p.px.len() as i32 / p.w;
        let inner = face.inset(1);
        let old = ui.p.set_clip(inner.intersect(outer));
        ui.p.blit(inner.x + (inner.w - p.w) / 2, inner.y + inner.h - h, p.w, &p.px, p.clear);
        ui.p.set_clip(old);
    }
    ui.p.outline(face.inset(1), t.frame_light);
}

/// A bold title in at most two lines of `w` pixels: it wraps at spaces first and is
/// shortened (with a mark) only if two lines are not enough.
pub fn title_lines(font: &Font, title: &str, w: i32) -> Vec<String> {
    let w = w.max(1);
    let space = font.advance_as(' ', Role::Body) + 1;
    let mut lines: Vec<String> = vec![String::new()];
    for word in title.split_whitespace() {
        let cur = lines.last().unwrap();
        let need = if cur.is_empty() { bold_w(font, word) } else { bold_w(font, cur) + space + bold_w(font, word) };
        if need <= w {
            let cur = lines.last_mut().unwrap();
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        } else if cur.is_empty() {
            lines.last_mut().unwrap().push_str(word);
        } else {
            lines.push(word.to_string());
        }
    }
    if lines.len() > 2 {
        let rest = lines[1..].join(" ");
        lines.truncate(1);
        lines.push(rest);
    }
    // Each line is cut to the width, counting the second pixel of every bold glyph.
    lines
        .into_iter()
        .map(|l| {
            let mut s = fit(font, &l, w - l.chars().count() as i32);
            while bold_w(font, &s) > w && s.pop().is_some() {}
            s
        })
        .collect()
}

/// The card of whoever or whatever is in the ring: face, name, what is known, actions.
pub fn focus(ui: &mut Ui, r: Rect, m: &Focus, focused: bool) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let line = font.line;
        ui.p.fill(r, t.paper);
        if focused {
            key_mark(ui, r);
        }
        let mut tx = r.x + 6;
        if let Some(p) = &m.portrait {
            let face = Rect::new(r.x + 4, r.y + 4, 44, (r.h - 8).max(0));
            portrait(ui, face, p, r);
            tx = face.x + face.w + 8;
        }
        let tw = (r.x + r.w - tx - 4).max(8);
        let mut y = r.y + 5;
        for l in title_lines(font, &m.title, tw) {
            font.draw_as(ui.p, tx, y, &l, t.ink, Role::Heading);
            y += line;
        }
        y += 1;
        // Actions at the foot, in as many rows as they need.
        let rows = offer_rows(font, &m.offers, tw);
        let nrows = rows.iter().map(|o| o.2 + 1).max().unwrap_or(0);
        let foot = if nrows > 0 { nrows * 13 + 4 } else { 0 };
        let room = (r.y + r.h - 3 - foot - y).max(0);
        let fits = (room / line).max(0) as usize;
        let mut ls: Vec<String> = Vec::new();
        for l in &m.lines {
            ls.extend(wrap2(font, l, tw, tw));
        }
        for (i, l) in limit_lines(font, ls, fits, tw).iter().enumerate() {
            ui.label(tx, y + i as i32 * line, l, t.ink);
        }
        let mut out = Choice::None;
        if nrows > 0 {
            let top = r.y + r.h - foot;
            ui.p.fill(Rect::new(tx, top, tw, 1), t.paper_dark);
            for (i, x, row, label) in rows {
                let by = top + 3 + row * 13;
                let cap = ui.key_cap(tx + x, by, &m.offers[i].0.to_string());
                let lw = ui.label(tx + x + cap + 3, by + 2, &label, t.ink) - (tx + x + cap + 3);
                if ui.clicked(Rect::new(tx + x, by, cap + 3 + lw, 11)) {
                    out = Choice::Offer(i);
                }
            }
        }
        out
    })
}

// ---------------------------------------------------------------- book

struct Item {
    head: String,
    body: String,
    icon: bool,
}

fn items(m: &Book, tab: usize) -> Vec<Item> {
    let plain = |v: &[String]| v.iter().map(|s| Item { head: String::new(), body: s.clone(), icon: false }).collect();
    match tab {
        0 => plain(&m.self_lines),
        1 => m.things.iter().map(|s| Item { head: s.clone(), body: String::new(), icon: true }).collect(),
        2 => m.people.iter().map(|p| Item { head: p.name.clone(), body: p.known.clone(), icon: true }).collect(),
        3 => plain(&m.requests),
        4 => plain(&m.journal),
        5 => m.gear.iter().map(|g| Item { head: g.name.clone(), body: g.text.clone(), icon: !g.name.is_empty() }).collect(),
        _ => m.map.places.iter().map(|p| Item { head: p.name.clone(), body: if p.here { format!("{}. You are here.", p.kind) } else { format!("{}.", p.kind) }, icon: true }).collect(),
    }
}

/// The map page: the town drawn small (each learned place a block, the player a dot, the chosen
/// place outlined in the accent), and the names of the places beneath it as a list. Returns the
/// row of the list clicked this frame.
fn map_page(ui: &mut Ui, a: Rect, m: &Map, cursor: Option<usize>) -> Option<usize> {
    let t = *ui.theme;
    let (tw, th) = (m.size.0.max(1), m.size.1.max(1));
    let top = a.h * 62 / 100;
    // The town's whole bounds fill a square box as wide as the page allows; a tile is `b / tw`
    // pixels, and each edge is rounded in the same way so that neighbours meet.
    let b = a.w.min(top).max(8);
    let (mw, mh) = (b, b * th / tw);
    let mr = Rect::new(a.x + (a.w - mw) / 2, a.y, mw, mh);
    let ex = |x: i32| mr.x + x * mw / tw;
    let ey = |y: i32| mr.y + y * mh / th;
    ui.p.fill(mr.inset(-1), t.frame);
    ui.p.fill(mr, t.paper_dark);
    // The streets of the whole town, so that its shape reads.
    for (i, &road) in m.streets.iter().enumerate() {
        if road {
            let (x, y) = (i as i32 % tw, i as i32 / tw);
            ui.p.fill(Rect::new(ex(x), ey(y), (ex(x + 1) - ex(x)).max(1), (ey(y + 1) - ey(y)).max(1)).intersect(mr), t.paper);
        }
    }
    let mut clicked = None;
    let mut outline = None;
    for (i, p) in m.places.iter().enumerate() {
        let r = Rect::new(ex(p.x), ey(p.y), (ex(p.x + p.w) - ex(p.x)).max(3), (ey(p.y + p.h) - ey(p.y)).max(3)).intersect(mr);
        ui.p.fill(r, map_colour(&p.kind));
        if p.here {
            ui.p.fill(Rect::new(r.x, r.y, r.w, 1), t.accent);
        }
        let initial: String = p.name.trim_start_matches("The ").chars().take(1).collect();
        if r.w >= ui.font.measure_as(&initial, Role::Body) + 3 && r.h >= ui.font.line + 1 && !initial.is_empty() {
            ui.label(r.x + 2, r.y + 1, &initial, t.paper);
        }
        if ui.clicked(Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2)) {
            clicked = Some(i);
        }
        if cursor == Some(i) {
            outline = Some(r);
        }
    }
    if let Some(r) = outline {
        for o in [Rect::new(r.x - 1, r.y - 1, r.w + 2, 1), Rect::new(r.x - 1, r.y + r.h, r.w + 2, 1), Rect::new(r.x - 1, r.y, 1, r.h), Rect::new(r.x + r.w, r.y, 1, r.h)] {
            ui.p.fill(o.intersect(mr.inset(-1)), t.accent);
        }
    }
    let (px, py) = ((ex(m.you.0.clamp(0, tw - 1)) + ex(m.you.0.clamp(0, tw - 1) + 1)) / 2, (ey(m.you.1.clamp(0, th - 1)) + ey(m.you.1.clamp(0, th - 1) + 1)) / 2);
    ui.p.fill(Rect::new(px - 3, py - 3, 7, 7).intersect(mr), t.ink);
    ui.p.fill(Rect::new(px - 2, py - 2, 5, 5).intersect(mr), t.paper);
    ui.p.fill(Rect::new(px - 1, py - 1, 3, 3).intersect(mr), t.accent);
    let gap = mh + 4;
    ui.label(a.x + 2, a.y + mh + 2, "The ringed dot is you.", t.faint);
    let rest = Rect::new(a.x, a.y + gap + font_line(ui), a.w, (a.h - gap - font_line(ui)).max(0));
    let row = page(ui, rest, &items_of_map(m), cursor);
    clicked.or(row)
}

/// The colour of a kind of place on the map.
fn map_colour(kind: &str) -> u8 {
    match kind {
        "Home" => pal::ROOF,
        "Farm" => pal::CROP,
        "Workshop" => pal::ROCK_DARK,
        "Store" => pal::DOOR,
        "Tavern" => pal::TRUNK,
        "Shrine" => pal::WATER,
        "Square" => pal::WALL_ALT,
        _ => pal::WATER_ALT,
    }
}

fn font_line(ui: &Ui) -> i32 {
    ui.font.line
}

fn items_of_map(m: &Map) -> Vec<Item> {
    items(&Book { tab: 6, map: m.clone(), ..Book::default() }, 6)
}

/// How many whole entries of these heights are drawn in `h` pixels, and how many are
/// counted in "+N more". Everything that fits whole is shown; when some are left out, one
/// line is kept for the count, and when no entry fits beside that line only the count is
/// drawn. `shown + more` is always the number of entries.
fn page_counts(heights: &[i32], h: i32, line: i32) -> (usize, usize) {
    let n = heights.len();
    let count = |avail: i32| {
        let (mut k, mut sum) = (0, 0);
        while k < n && sum + heights[k] <= avail {
            sum += heights[k];
            k += 1;
        }
        k
    };
    let mut shown = count(h);
    if shown < n {
        shown = count(h - line);
    }
    (shown, n - shown)
}

/// One entry of a page laid out in a page `page_w` wide: its head lines (bold), its body
/// lines, and its height.
fn lay_item(font: &Font, page_w: i32, it: &Item) -> (Vec<String>, Vec<String>, i32) {
    let w = (page_w - 4 - if it.icon { 14 } else { 0 }).max(8);
    let h = if it.head.is_empty() { Vec::new() } else { wrap2(font, &it.head, w - it.head.chars().count() as i32, w - it.head.chars().count() as i32) };
    let b = wrap2(font, &it.body, w, w);
    let n = (h.len() + b.len()).max(1) as i32;
    (h, b, n * font.line + 4)
}

/// The page of the open tab: whole entries only, and a count of those that did not fit.
/// Returns the entry clicked this frame, if one was.
fn page(ui: &mut Ui, a: Rect, list: &[Item], cursor: Option<usize>) -> Option<usize> {
    let t = *ui.theme;
    let font = ui.font;
    let line = font.line;
    if list.is_empty() {
        ui.label(a.x + 2, a.y + 2, "Nothing yet.", t.faint);
        return None;
    }
    let laid: Vec<(Vec<String>, Vec<String>, i32)> = list.iter().map(|it| lay_item(font, a.w, it)).collect();
    let heights: Vec<i32> = laid.iter().map(|l| l.2).collect();
    // The first row drawn: the least that keeps the chosen row whole on the page.
    let mut start = 0;
    let cursor = cursor.filter(|c| *c < list.len());
    if let Some(c) = cursor {
        while start < c {
            let (s, _) = page_counts(&heights[start..], a.h, line);
            if c < start + s {
                break;
            }
            start += 1;
        }
    }
    let (shown, below) = page_counts(&heights[start..], a.h, line);
    let more = start + below;
    let mut y = a.y;
    let mut clicked = None;
    for (i, it) in list.iter().enumerate().skip(start).take(shown) {
        let (h, b, eh) = &laid[i];
        let sel = cursor == Some(i);
        let row = Rect::new(a.x, y, a.w, *eh);
        if ui.clicked(row) {
            clicked = Some(i);
        }
        if !sel && ui.hovered(row) {
            ui.p.dither(row, t.frame_light);
        }
        let (ink, faint) = if sel { (t.on_accent, t.on_accent) } else { (t.ink, t.faint) };
        if sel {
            ui.p.fill(Rect::new(a.x, y, a.w, *eh), t.accent);
            ui.p.fill(Rect::new(a.x, y + eh - 1, a.w, 1), t.frame);
        }
        let x0 = a.x + 2 + if it.icon { 14 } else { 0 };
        if it.icon {
            ui.p.bits(a.x + 3, y + 2, &icon(t.seed, &it.head), 1, faint);
        }
        let mut ly = y + 1;
        for l in h {
            font.draw_as(ui.p, x0, ly, l, ink, Role::Heading);
            ly += line;
        }
        for l in b {
            ui.label(x0, ly, l, if h.is_empty() { ink } else { faint });
            ly += line;
        }
        if !sel {
            ui.p.fill(Rect::new(a.x, y + eh - 2, a.w, 1), t.paper_dark);
        }
        y += eh;
    }
    if more > 0 {
        ui.label(a.x + 2, (a.y + a.h - line + 1).max(a.y), &format!("+{more} more"), t.faint);
    }
    clicked
}

/// The book: its tabs (Self, Things, People, Requests, Journal) and the page of the open one.
pub fn book(ui: &mut Ui, r: Rect, m: &Book, focused: bool) -> Choice {
    book_pulsing(ui, r, m, focused, &[])
}

/// The short labels used when the full ones do not fit the row.
pub const BOOK_TABS_SHORT: [&str; 7] = ["Self", "Things", "People", "Req", "Jrnl", "Gear", "Map"];

/// Extra width of a tab with an icon, and of a tab without one: the room round the label.
const ICON_PAD: i32 = 22;
const PLAIN_PAD: i32 = 4;
/// The most a plain tab is widened beyond its label and padding when the row has room to spare.
const PLAIN_SPREAD: i32 = 8;
/// The gap between plain tabs.
const PLAIN_GAP: i32 = 1;

/// The least width of a plain tab (no icon): its label and a little room each side. The same
/// in every state, so the row never shifts when another tab opens.
fn plain_tab_w(font: &Font, label: &str) -> i32 {
    font.measure_as(label, Role::Body) + PLAIN_PAD
}

/// The widths of plain tabs in `w` pixels: each its least, and what is left over shared out
/// evenly (the first tabs take the odd pixels), at most `PLAIN_SPREAD` pixels to a tab.
fn plain_tab_widths(font: &Font, labels: &[&str], w: i32) -> Vec<i32> {
    let least: Vec<i32> = labels.iter().map(|l| plain_tab_w(font, l)).collect();
    let n = labels.len() as i32;
    if n == 0 {
        return least;
    }
    let spare = (w - least.iter().map(|x| x + PLAIN_GAP).sum::<i32>() + PLAIN_GAP).max(0).min(n * PLAIN_SPREAD);
    least.iter().enumerate().map(|(i, x)| x + spare / n + i32::from((i as i32) < spare % n)).collect()
}

/// How the tab row of the book is drawn in `w` pixels: the labels, and whether each tab
/// carries an icon. In order of preference: full labels with icons; short labels without
/// icons (`BOOK_TABS_SHORT`, which at a side of 200 to 260 pixels is what fits, every label
/// whole). Only when even those do not fit, the short labels with icons, which `Ui::tabs` then
/// collapses to icons (the old behaviour, below the book's smallest width).
pub fn book_tab_plan(font: &Font, w: i32) -> ([&'static str; 7], bool) {
    let icons = |l: &[&str; 7]| l.iter().map(|s| font.measure_as(s, Role::Body) + ICON_PAD + 2).sum::<i32>() - 2;
    let plain = |l: &[&str; 7]| l.iter().map(|s| plain_tab_w(font, s) + PLAIN_GAP).sum::<i32>() - PLAIN_GAP;
    if icons(&BOOK_TABS) <= w {
        (BOOK_TABS, true)
    } else if plain(&BOOK_TABS_SHORT) <= w {
        (BOOK_TABS_SHORT, false)
    } else {
        (BOOK_TABS_SHORT, true)
    }
}

/// The labels the tab row shows in `w` pixels (see `book_tab_plan`).
pub fn book_tab_labels(font: &Font, w: i32) -> [&'static str; 7] {
    book_tab_plan(font, w).0
}

/// The ids of `BOOK_TABS` that a hint's `about` can name, by tab index.
fn tab_pulse_id(i: usize) -> Option<&'static str> {
    match i {
        2 => Some("people"),
        3 => Some("requests"),
        4 => Some("journal"),
        _ => None,
    }
}

/// Where `ui.tabs` puts each tab of `labels` in `r` with `sel` open, and which are whole.
/// `icons` is true when the tabs carry icons (`Ui::tabs`), false for the plain tabs of
/// `plain_tabs`, which never collapse.
fn tab_rects(font: &Font, r: Rect, labels: &[&str], sel: usize, icons: bool) -> Vec<(Rect, bool)> {
    if labels.is_empty() {
        return Vec::new();
    }
    if !icons {
        let mut x = r.x;
        return plain_tab_widths(font, labels, r.w)
            .into_iter()
            .map(|w| {
                let tr = Rect::new(x, r.y, w, r.h);
                x += w + PLAIN_GAP;
                (tr, tr.x >= r.x && tr.x + tr.w <= r.x + r.w)
            })
            .collect();
    }
    let sel = sel.min(labels.len() - 1);
    let full: Vec<i32> = labels.iter().map(|l| font.measure_as(l, Role::Body) + ICON_PAD).collect();
    let total: i32 = full.iter().map(|w| w + 2).sum::<i32>() - 2;
    let widths: Vec<i32> = if total <= r.w { full } else { full.iter().enumerate().map(|(i, w)| if i == sel { *w } else { 16 }).collect() };
    let span: i32 = widths.iter().map(|w| w + 2).sum::<i32>() - 2;
    let mut off = 0;
    if span > r.w {
        let sx: i32 = widths[..sel].iter().map(|w| w + 2).sum();
        let sw = widths[sel].min(r.w);
        if sx + sw > r.w {
            off = sx + sw - r.w;
        }
        off = off.min(span - r.w);
    }
    let mut x = r.x - off;
    widths
        .iter()
        .map(|w| {
            let tr = Rect::new(x, r.y, *w, r.h);
            x += w + 2;
            (tr, tr.x >= r.x && tr.x + tr.w <= r.x + r.w)
        })
        .collect()
}

/// Tabs without icons, as `Ui::tabs` looks otherwise: the same shapes and the same keys
/// (Left and Right switch, a click opens). The caller has checked that they fit `r`.
fn plain_tabs(ui: &mut Ui, r: Rect, labels: &[&str], sel: &mut usize) -> bool {
    let t = *ui.theme;
    let old = *sel;
    if labels.is_empty() {
        return false;
    }
    for n in ui.nav {
        match n {
            Nav::Left => *sel = sel.saturating_sub(1),
            Nav::Right => *sel = (*sel + 1).min(labels.len() - 1),
            _ => {}
        }
    }
    *sel = (*sel).min(labels.len() - 1);
    let rects = tab_rects(ui.font, r, labels, *sel, false);
    for (i, (tr, whole)) in rects.iter().enumerate() {
        if *whole && ui.clicked(*tr) {
            *sel = i;
        }
    }
    let k = t.corner.min(3);
    ui.p.fill(Rect::new(r.x, r.y + r.h - 1, r.w, 1), t.frame);
    for (i, ((tr, whole), l)) in rects.iter().zip(labels).enumerate() {
        if !whole {
            continue;
        }
        let on = i == *sel;
        let hover = ui.hovered(*tr);
        let body = if on { *tr } else { Rect::new(tr.x, tr.y + 2, tr.w, tr.h - 3) };
        round_fill_sides(ui.p, body, k, t.frame, true, false);
        round_fill_sides(ui.p, body.inset(1), (k - 1).max(0), if on { t.paper } else if hover { t.frame_light } else { t.paper_dark }, true, false);
        if on {
            ui.p.fill(Rect::new(tr.x + 1, tr.y + tr.h - 1, tr.w - 2, 1), t.paper);
            round_fill_sides(ui.p, Rect::new(tr.x + 1, tr.y + 1, tr.w - 2, 2), (k - 1).max(0), t.accent, true, false);
            ui.p.fill(Rect::new(tr.x + 2, tr.y + 3, tr.w - 4, 1), t.frame_light);
        }
        let ty = body.y + (body.h - 8) / 2 + 1;
        let lw = ui.font.measure_as(l, Role::Body);
        ui.font.draw_as(ui.p, tr.x + (tr.w - lw) / 2, ty, l, t.ink, Role::Body);
    }
    *sel != old
}

/// A small ring, to draw attention: unlike the unread dot it is hollow.
fn pulse_mark(ui: &mut Ui, x: i32, y: i32) {
    let t = *ui.theme;
    ui.p.fill(Rect::new(x, y, 5, 5), t.ink);
    ui.p.fill(Rect::new(x + 1, y + 1, 3, 3), t.paper);
    ui.p.fill(Rect::new(x + 2, y + 2, 1, 1), t.accent);
}

/// `book` that also marks the tabs named in `pulses` (`"people"`, `"requests"`,
/// `"journal"`) with a ring at the corner of the tab.
pub fn book_pulsing(ui: &mut Ui, r: Rect, m: &Book, focused: bool, pulses: &[&str]) -> Choice {
    book_at(ui, r, m, focused, pulses, None).choice
}

/// What `book_at` gives back: the choice of the tabs, and the row of the open page that
/// was clicked this frame, as an index into that tab's list (`Book::people`, and so on).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BookHit {
    pub choice: Choice,
    pub row: Option<usize>,
}

/// `book_pulsing` with a cursor: `cursor` is the index of the chosen row of the open tab,
/// drawn as `Ui::list` draws a selected row (accent fill, light ink). The page scrolls to
/// keep it whole. A caller shows it only while the book has the keys. The row under the
/// pointer is lit, and a click on a row drawn whole comes back as `BookHit::row`.
pub fn book_at(ui: &mut Ui, r: Rect, m: &Book, focused: bool, pulses: &[&str], cursor: Option<usize>) -> BookHit {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        ui.p.fill(r, t.paper);
        if focused {
            key_mark(ui, r);
        }
        let mut a = r.inset(3);
        a.x += 1;
        a.w = (a.w - 1).max(0);
        let tabs = a.take_top(18);
        let mut sel = m.tab.min(BOOK_TABS.len() - 1);
        let (labels, icons) = book_tab_plan(ui.font, tabs.w);
        let changed = if icons { ui.tabs(tabs, &labels, &mut sel) } else { plain_tabs(ui, tabs, &labels, &mut sel) };
        for (i, (tr, whole)) in tab_rects(ui.font, tabs, &labels, sel, icons).iter().enumerate() {
            if *whole && tab_pulse_id(i).is_some_and(|id| pulses.contains(&id)) {
                pulse_mark(ui, tr.x + tr.w - 6, tr.y + 2);
            }
        }
        a.take_top(4);
        let old = ui.p.set_clip(a.intersect(r));
        let row = if sel == 6 { map_page(ui, a, &m.map, cursor) } else { page(ui, a, &items(m, sel), cursor) };
        ui.p.set_clip(old);
        BookHit { choice: if changed { Choice::Tab(sel) } else { Choice::None }, row }
    })
}

// ---------------------------------------------------------------- chat

/// The row of threads, one line, a dot on those with something new. The open one is
/// always shown whole; the row marks with `<` and `>` that others lie beyond it.
pub fn threads(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool) -> Choice {
    threads_pulsing(ui, r, chat, focused, &[])
}

/// `threads` that also marks the open chip with a ring when `pulses` holds `"chat"`.
pub fn threads_pulsing(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool, pulses: &[&str]) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.paper);
        let list = chat.threads();
        let open = list.iter().position(|th| th.id == chat.opened().id).unwrap_or(0);
        let mut sel = open;
        for n in ui.nav {
            match n {
                Nav::Left => sel = sel.saturating_sub(1),
                Nav::Right => sel = (sel + 1).min(list.len().saturating_sub(1)),
                _ => {}
            }
        }
        let labels: Vec<String> = list.iter().map(|th| fit(font, &th.title, 60)).collect();
        let unread: Vec<bool> = list.iter().enumerate().map(|(i, th)| th.unread > 0 && i != sel).collect();
        let widths: Vec<i32> = labels.iter().zip(&unread).map(|(l, d)| font.measure_as(l, Role::Body) + 12 + if *d { 6 } else { 0 } + 3).collect();
        let tr = Rect::new(r.x + 2, r.y + 1, (r.w - 4).max(0), (r.h - 1).max(0));
        let all: i32 = widths.iter().sum();
        let mut start = 0;
        if all > tr.w {
            start = sel;
            for s in 0..=sel {
                let left = if s > 0 { 8 } else { 0 };
                if widths[s..=sel].iter().sum::<i32>() + left + 8 <= tr.w {
                    start = s;
                    break;
                }
            }
        }
        let left = if start > 0 { 8 } else { 0 };
        let beyond = widths[start..].iter().sum::<i32>() + left > tr.w;
        let right = if beyond { 8 } else { 0 };
        let area = Rect::new(tr.x + left, tr.y, (tr.w - left - right).max(0), tr.h);
        if start > 0 {
            ui.label(tr.x, tr.y + 3, "<", t.faint);
        }
        if beyond {
            ui.label(tr.x + tr.w - 6, tr.y + 3, ">", t.faint);
        }
        let refs: Vec<&str> = labels[start..].iter().map(|s| s.as_str()).collect();
        let saved = ui.nav;
        ui.nav = &[];
        let mut local = sel - start;
        let clicked = ui.chips(area, &refs, &unread[start..], &mut local);
        ui.nav = saved;
        if pulses.contains(&"chat") && !list.is_empty() {
            // The chip of the open thread, where `chips` drew it.
            let x = area.x + widths.iter().take(sel.max(start)).skip(start).sum::<i32>();
            let w = widths[sel.max(start)] - 3;
            if x + w <= area.x + area.w {
                pulse_mark(ui, x + w - 6, area.y);
            }
        }
        if focused {
            key_mark(ui, r);
        }
        let chosen = if clicked { start + local } else { sel };
        if chosen != open { Choice::Thread(list[chosen].id) } else { Choice::None }
    })
}

/// How a line of the chat is inked: the player's own words in the accent, what was overheard or
/// seen dimmed, a call in the dark frame tone and bold, the rest in ink.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tone {
    Plain,
    Dim,
    You,
    Call,
}

impl Tone {
    fn of(source: Source) -> Tone {
        match source {
            Source::Overheard | Source::Seen => Tone::Dim,
            Source::Said => Tone::You,
            Source::Called => Tone::Call,
            _ => Tone::Plain,
        }
    }

    fn ink(self, t: &Theme) -> u8 {
        match self {
            Tone::Plain => t.ink,
            Tone::Dim => t.faint,
            Tone::You => t.accent,
            Tone::Call => t.frame,
        }
    }
}

/// Most characters of a speaker's label in the stream, the ".." included.
pub const LABEL_MOST: usize = 22;

/// A speaker's label as the stream writes it. A name stays whole. A description the character
/// has no name for loses its article ("a ", "an ") and, when it is longer than `LABEL_MOST`,
/// keeps its END, the words that tell one stranger from another ("keeper in orange"), behind
/// a ".." mark. Only a single word too long for that is cut inside. The record keeps the
/// full label.
pub fn short_speaker(full: &str) -> String {
    let Some(words) = full.strip_prefix("a ").or_else(|| full.strip_prefix("an ")) else {
        return full.to_string();
    };
    if words.chars().count() <= LABEL_MOST {
        return words.to_string();
    }
    let room = LABEL_MOST - 2;
    let mut tail = String::new();
    for w in words.rsplit(' ') {
        let next = if tail.is_empty() { w.to_string() } else { format!("{w} {tail}") };
        if next.chars().count() > room {
            break;
        }
        tail = next;
    }
    if tail.is_empty() {
        let n = words.chars().count();
        tail = words.chars().skip(n - room).collect();
    }
    format!("..{tail}")
}

/// The height the stream needs for every line of the thread `Here` (up to the most drawn at
/// once) in a box `w` wide, as `lines` draws them, with its frame. The caller caps it.
pub fn lines_height(font: &Font, chat: &Chat, w: i32) -> i32 {
    let inner_w = (w - 4 - 6).max(0);
    let th = chat.threads().iter().find(|t| t.id == crate::chat::ThreadId::Here).unwrap_or_else(|| chat.opened());
    let from = th.lines.len().saturating_sub(LINES_SHOWN);
    let rows: i32 = th.lines[from..].iter().map(|l| ent(font, l, inner_w).ls.len() as i32 * font.line + 3).sum();
    rows + 6
}

struct Ent {
    mark: &'static str,
    prefix: String,
    pw: i32,
    ls: Vec<String>,
    tone: Tone,
    entry: Option<u32>,
    who: Option<u32>,
}

fn ent(font: &Font, l: &crate::chat::Line, inner_w: i32) -> Ent {
    let tw = (inner_w - 18).max(8);
    let said = matches!(l.source, Source::Said | Source::Told | Source::Overheard | Source::Called) && !l.speaker.is_empty();
    let who = short_speaker(&l.speaker);
    let prefix = if said { format!("{}:", fit(font, &who, tw / 2 - who.chars().count() as i32)) } else { String::new() };
    let pw = if said { bold_w(font, &prefix) + font.advance_as(' ', Role::Body) } else { 0 };
    let mut ls = wrap2(font, &l.text, tw - pw, tw);
    if ls.is_empty() {
        ls.push(String::new());
    }
    Ent { mark: Chat::mark(l.source), prefix, pw, ls, tone: Tone::of(l.source), entry: l.entry, who: l.who }
}

/// The most lines of a thread drawn at once, counted back from the one at the bottom.
const LINES_SHOWN: usize = 40;

/// Moves `scroll` (lines counted from the newest, 0 showing the newest at the bottom) by
/// what the keys and the wheel say: Up and a wheel turned away from the player go to older
/// lines, Down and the other way to newer. It never goes below 0 and never past the first
/// line of the thread, which is `n - 1` lines from the end.
fn scroll_lines(ui: &Ui, r: Rect, scroll: &mut i32, n: usize) {
    for nav in ui.nav {
        match nav {
            Nav::Up => *scroll += 1,
            Nav::Down => *scroll -= 1,
            _ => {}
        }
    }
    let wheel = ui.pointer.wheel;
    if wheel != 0 && ui.hovered(r) {
        *scroll += wheel.signum() * wheel.abs().min(3);
    }
    *scroll = (*scroll).clamp(0, (n as i32 - 1).max(0));
}

/// The lines of the open thread: a mark for the source, the speaker in bold, wrapped text
/// hanging under the speaker, and a sign when older lines lie above. A line that opens a
/// journal entry returns `Choice::Entry`. Overheard and seen lines are dimmed in the faint ink,
/// the player's own in the accent, calls in the dark frame tone and bold (see `Tone`); the marks
/// and the signs are drawn in the frame's dark colour.
///
/// `scroll` is how many lines the view is moved back from the newest (0 shows the newest at
/// the bottom). Up and Down move it while the widget has the keys, and so does the wheel while
/// the pointer is over the widget; it stays between 0 and the first line. The caller keeps it
/// and sets it to 0 when another thread opens. A sign at the foot says when newer lines lie below.
pub fn lines(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool, scroll: &mut i32) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let line = font.line;
        ui.p.fill(r, t.paper);
        let lr = Rect::new(r.x + 2, r.y, (r.w - 4).max(0), r.h);
        ui.well(lr);
        if focused {
            key_mark(ui, r);
        }
        let inner = lr.inset(3);
        let th = chat.opened();
        scroll_lines(ui, r, scroll, th.lines.len());
        let end = th.lines.len() - (*scroll as usize).min(th.lines.len());
        let skip = end.saturating_sub(LINES_SHOWN);
        let mut ents: Vec<Ent> = th.lines[skip..end].iter().map(|l| ent(font, l, inner.w)).collect();
        if ents.is_empty() {
            ui.label(inner.x + 1, inner.y + 1, "Nothing yet.", t.frame);
            return Choice::None;
        }
        // One text line of 9 px is kept at the foot for "newer" while the view is moved back.
        let foot = if *scroll > 0 { 9 } else { 0 };
        let hs: Vec<i32> = ents.iter().map(|e| e.ls.len() as i32 * line + 3).collect();
        let from = |avail: i32| {
            let mut sum: i32 = hs.iter().sum();
            let mut first = 0;
            while first + 1 < hs.len() && sum > avail {
                sum -= hs[first];
                first += 1;
            }
            first
        };
        let mut first = from(inner.h - foot);
        let mut top = inner.y;
        let mut room = inner.h - foot;
        if first > 0 || skip > 0 {
            first = from(inner.h - foot - 9);
            top += 9;
            room -= 9;
            up_mark(ui, inner.x + 4, inner.y + 3, t.frame);
            ui.label(inner.x + 10, inner.y + 1, "earlier", t.frame);
        }
        if foot > 0 {
            let fy = inner.y + inner.h - foot;
            for i in 0..3 {
                ui.p.fill(Rect::new(inner.x + 2 + i, fy + 3 + i, 5 - 2 * i, 1), t.frame);
            }
            ui.label(inner.x + 10, fy + 1, "newer", t.frame);
        }
        // The newest entry alone may be taller than the room: keep its last lines.
        let last = ents.len() - 1;
        let mut hs = hs;
        if first == last && hs[last] > room {
            let keep = ((room - 3) / line).max(1) as usize;
            let e = &mut ents[last];
            let cut = e.ls.len() - keep.min(e.ls.len());
            e.ls.drain(..cut);
            if cut > 0 {
                e.pw = 0;
                e.prefix.clear();
            }
            hs[last] = e.ls.len() as i32 * line + 3;
        }
        let shown: i32 = hs[first..].iter().sum();
        let mut y = top + (room - shown).max(0);
        let mut out = Choice::None;
        for i in first..ents.len() {
            let e = &ents[i];
            let row = Rect::new(inner.x, y, inner.w, hs[i]);
            if e.entry.is_some() && ui.hovered(row) {
                ui.p.dither(row, t.frame_light);
            }
            if let (Some(id), true) = (e.entry, ui.clicked(row)) {
                out = Choice::Entry(id);
            }
            ui.label(inner.x, y + 1, e.mark, t.frame);
            // The speaker's small portrait stands in the margin by the first row of the line.
            if let Some(p) = e.who.and_then(|w| chat.portrait(w)).filter(|p| p.w > 0) {
                ui.p.blit(inner.x + 3, y + 1, p.w, &p.px, p.clear);
            }
            let ink = e.tone.ink(&t);
            let bold = e.tone == Tone::Call;
            let x0 = inner.x + 18;
            for (k, l) in e.ls.iter().enumerate() {
                let ly = y + k as i32 * line + 1;
                if k == 0 && e.pw > 0 {
                    font.draw_as(ui.p, x0, ly, &e.prefix, ink, Role::Heading);
                    font.draw_as(ui.p, x0 + e.pw, ly, l, ink, Role::text(bold));
                } else {
                    font.draw_as(ui.p, x0, ly, l, ink, Role::text(bold));
                }
            }
            y += hs[i];
        }
        out
    })
}

/// Which options of the composer are shown, as `start..end`, so that the chosen one is
/// whole and the row fits `w`, with a mark `<` or `>` (8 px) where options lie beyond.
pub fn composer_window(font: &Font, options: &[String], chosen: usize, w: i32) -> (usize, usize) {
    let widths: Vec<i32> = options.iter().map(|o| bold_w(font, o) + 12 + 3).collect();
    let n = options.len();
    if n == 0 {
        return (0, 0);
    }
    let chosen = chosen.min(n - 1);
    for start in 0..=chosen {
        let left = if start > 0 { 8 } else { 0 };
        let mut end = start;
        let mut used = left;
        while end < n && used + widths[end] <= w - 8 {
            used += widths[end];
            end += 1;
        }
        if end == n && used <= w {
            return (start, end);
        }
        if end > chosen {
            return (start, end);
        }
    }
    (chosen, chosen + 1)
}

/// The pitch of the composer's rows: a chip 14 px tall and a gap of one.
pub const CHIP_ROW: i32 = 15;

/// Every option of the composer in rows of at most `w` pixels, wrapping between chips so
/// that none is hidden: per chip its index, its label (cut only if wider than a row alone)
/// and its width. Each row takes `CHIP_ROW` px.
pub fn composer_rows(font: &Font, options: &[String], w: i32) -> Vec<Vec<(usize, String, i32)>> {
    let mut rows: Vec<Vec<(usize, String, i32)>> = vec![Vec::new()];
    let mut x = 0;
    for (i, o) in options.iter().enumerate() {
        let label = fit(font, o, (w - 12 - o.chars().count() as i32).max(0));
        let cw = bold_w(font, &label) + 12;
        if x > 0 && x + cw > w {
            rows.push(Vec::new());
            x = 0;
        }
        rows.last_mut().unwrap().push((i, label, cw));
        x += cw + 3;
    }
    rows
}

/// The composer: the options to choose from in a row, and a line of help beneath.
/// Left and Right (when it has the keys) move the choice; a click chooses.
pub fn composer(ui: &mut Ui, r: Rect, m: &Composer, focused: bool) -> Choice {
    scope(ui, r, focused, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.paper);
        let comp = Rect::new(r.x + 2, r.y + 1, (r.w - 4).max(0), (r.h - 1).max(0));
        ui.p.fill(Rect::new(comp.x, comp.y, comp.w, 1), t.frame);
        if focused {
            key_mark(ui, r);
        }
        let mut chosen = m.chosen.min(m.options.len().saturating_sub(1));
        let mut out = Choice::None;
        let hint_y = if m.options.is_empty() {
            comp.y + 4
        } else {
            for n in ui.nav {
                match n {
                    Nav::Left if chosen > 0 => {
                        chosen -= 1;
                        out = Choice::Option(chosen);
                    }
                    Nav::Right if chosen + 1 < m.options.len() => {
                        chosen += 1;
                        out = Choice::Option(chosen);
                    }
                    _ => {}
                }
            }
            let rows = composer_rows(font, &m.options, comp.w - 6);
            for (ri, row) in rows.iter().enumerate() {
                let mut x = comp.x + 3;
                for (i, label, w) in row {
                    let on = *i == chosen;
                    let b = Rect::new(x, comp.y + 3 + ri as i32 * CHIP_ROW, *w, 14);
                    if ui.clicked(b) {
                        out = Choice::Option(*i);
                    }
                    ui.p.fill(b, t.frame);
                    ui.p.fill(b.inset(1), if on { t.accent } else if ui.hovered(b) { t.frame_light } else { t.paper_dark });
                    font.draw_as(ui.p, b.x + 6, b.y + 3, label, if on { t.on_accent } else { t.ink }, Role::text(on));
                    x += w + 3;
                }
            }
            comp.y + 3 + rows.len() as i32 * CHIP_ROW
        };
        if !m.hint.is_empty() && hint_y + 8 <= r.y + r.h {
            let h = fit(font, &m.hint, (comp.w - 8).max(0));
            ui.label(comp.x + 4, hint_y, &h, t.faint);
        }
        out
    })
}

// ---------------------------------------------------------------- the world's overlay

/// The prompt by the ring: each offered action with its key, on the side with more room.
pub fn prompt(ui: &mut Ui, r: Rect, m: &Prompt) -> Choice {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        if m.offers.is_empty() {
            return Choice::None;
        }
        let max_label = (r.w - 4 - 6 - 6 - 2 - 4).max(0);
        let rows: Vec<(char, i32, String)> = m
            .offers
            .iter()
            .map(|(k, d)| {
                let cap = key_cap_w(font, *k);
                (*k, cap, fit(font, d, (max_label - cap).max(0)))
            })
            .collect();
        let pw = rows.iter().map(|(_, cap, d)| cap + 4 + font.measure_as(d, Role::Body)).max().unwrap_or(0) + 12;
        let ph = rows.len() as i32 * 13 + 7;
        let (kx, ky) = (m.at.0 - r.x, m.at.1 - r.y);
        let mut px = if r.w - kx > kx { r.x + kx + 10 } else { r.x + kx - 10 - pw };
        px = px.clamp(r.x + 2, (r.x + r.w - pw - 4).max(r.x + 2));
        let py = (r.y + ky - 44).clamp(r.y + 2, (r.y + r.h - ph - 4).max(r.y + 2));
        let b = Rect::new(px, py, pw, ph);
        float_card(ui, b, t.frame);
        let mut out = Choice::None;
        for (i, (k, cap, d)) in rows.iter().enumerate() {
            let y = b.y + 4 + i as i32 * 13;
            ui.key_cap(b.x + 6, y, &k.to_string());
            ui.label(b.x + 6 + cap + 4, y + 2, d, t.ink);
            if ui.clicked(Rect::new(b.x + 4, y - 1, b.w - 8, 13)) {
                out = Choice::Offer(i);
            }
        }
        out
    })
}

/// The hint card, top left of its rectangle, if one is up. A click puts it away.
pub fn hint(ui: &mut Ui, r: Rect, h: &Hints) -> Choice {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let Some(card) = h.card() else { return Choice::None };
        let cw = (r.w * 55 / 100).clamp(60, 190).min((r.w - 16).max(0));
        let max_lines = ((r.h - 10 - 8) / font.line).max(0) as usize;
        if max_lines == 0 || cw < 24 {
            return Choice::None;
        }
        let ls = limit_lines(font, wrap2(font, card.text, cw - 16, cw - 16), max_lines, cw - 16);
        let ch = ls.len() as i32 * font.line + 8;
        let c = Rect::new(r.x + 8, r.y + 8, cw, ch);
        float_card(ui, c, t.faint);
        for (i, l) in ls.iter().enumerate() {
            ui.label(c.x + 9, c.y + 5 + i as i32 * font.line, l, t.ink);
        }
        if ui.clicked(c) { Choice::Dismiss } else { Choice::None }
    })
}

fn key_rows(font: &Font, items: &[(&str, &str)], w: i32) -> Vec<Vec<(i32, usize, String)>> {
    let mut rows: Vec<Vec<(i32, usize, String)>> = vec![Vec::new()];
    let mut x = 4;
    for (i, (k, d)) in items.iter().enumerate() {
        let cap = font.measure_as(k, Role::Body) + 8;
        let d = fit(font, d, (w - 8 - cap - 4).max(0));
        let iw = cap + 4 + font.measure_as(&d, Role::Body);
        if x + iw > w - 4 && x > 4 {
            rows.push(Vec::new());
            x = 4;
        }
        rows.last_mut().unwrap().push((x, i, d));
        x += iw + 10;
    }
    rows
}

/// The rows of a key strip that fits `max_rows`: pairs are dropped from the end when
/// they do not all fit, leaving room on the last row for the mark. Returns the rows, the
/// pairs kept, and whether some were dropped.
/// The rows of a key strip: per pair its x, its index and its word cut to the room.
type KeyRows = Vec<Vec<(i32, usize, String)>>;

fn key_layout(font: &Font, pairs: &[(&str, &str)], w: i32, max_rows: usize) -> (KeyRows, usize, bool) {
    let n = pairs.len();
    let mark = font.measure_as("..", Role::Body);
    for k in (0..=n).rev() {
        let rows = key_rows(font, &pairs[..k], w);
        if rows.len() > max_rows {
            continue;
        }
        if k == n {
            return (rows, k, false);
        }
        let end = rows
            .last()
            .and_then(|row| row.last())
            .map(|(x, i, d)| x + font.measure_as(pairs[*i].0, Role::Body) + 8 + 4 + font.measure_as(d, Role::Body) + 6)
            .unwrap_or(4);
        if end + mark <= w - 4 {
            return (rows, k, true);
        }
    }
    (vec![Vec::new()], 0, n > 0)
}

/// Draws exactly these pairs of a key and its word along the bottom of `r`, as many rows
/// as they need. At a narrow width it wraps between pairs, never inside one; when not all
/// fit the height, pairs are dropped from the end and a mark (two dots) shows more exist.
pub fn keys_from(ui: &mut Ui, r: Rect, pairs: &[(&str, &str)]) -> Choice {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        let max_rows = (((r.h - 3) / 13).max(1)) as usize;
        let (rows, kept, dropped) = key_layout(font, pairs, r.w, max_rows);
        let sh = (rows.len() as i32 * 13 + 3).min(r.h);
        let strip = Rect::new(r.x, r.y + r.h - sh, r.w, sh);
        ui.p.fill(strip, t.frame);
        ui.p.fill(Rect::new(strip.x, strip.y, strip.w, 1), t.frame_light);
        let mut last_end = 4;
        for (ri, row) in rows.iter().enumerate() {
            let y = strip.y + 3 + ri as i32 * 13;
            for (x, i, d) in row {
                let cap = ui.key_cap(strip.x + x, y, pairs[*i].0);
                let e = ui.label(strip.x + x + cap + 4, y + 2, d, t.paper);
                if ri + 1 == rows.len() {
                    last_end = e - strip.x + 6;
                }
            }
        }
        if dropped {
            let y = strip.y + 3 + (rows.len() as i32 - 1) * 13 + 2;
            ui.label(strip.x + last_end, y, "..", t.paper);
        }
        let _ = kept;
        Choice::None
    })
}

// ---------------------------------------------------------------- the side as one call

/// Everything the side widgets are given.
pub struct Side<'a> {
    pub status: &'a Status,
    pub focus: &'a Focus,
    pub book: &'a Book,
    pub chat: &'a Chat,
    pub composer: &'a Composer,
}

/// Draws status, focus, book, threads, lines and composer from a solved layout.
/// `has_keys` is the id of the widget that has the keys ("book", "threads", "lines",
/// "composer" or "focus"). `scroll` is the chat lines' scroll (see `lines`).
/// Returns the choice made, the last if several.
pub fn side(ui: &mut Ui, placed: &[Placed], m: &Side, has_keys: &str, scroll: &mut i32) -> Choice {
    side_pulsing(ui, placed, m, has_keys, &[], scroll)
}

/// `side` that also shows hint pulses: `pulses` holds the widget ids for which
/// `hints::Hints::pulses(id, frame)` is true now (`"people"`, `"requests"`, `"journal"`
/// mark book tabs; `"chat"` marks the open thread chip).
pub fn side_pulsing(ui: &mut Ui, placed: &[Placed], m: &Side, has_keys: &str, pulses: &[&str], scroll: &mut i32) -> Choice {
    let mut out = Choice::None;
    let mut take = |c: Choice| {
        if c != Choice::None {
            out = c;
        }
    };
    if let Some(p) = layout::find(placed, "side") {
        let t = *ui.theme;
        let old = ui.p.set_clip(p.rect);
        ui.p.fill(p.rect, t.frame);
        ui.p.set_clip(old);
    }
    let at = |id: &str| layout::find(placed, id).map(|p| p.rect);
    if let Some(r) = at("status") {
        take(status(ui, r, m.status));
    }
    if let Some(r) = at("focus") {
        take(focus(ui, r, m.focus, has_keys == "focus"));
    }
    if let Some(r) = at("book") {
        take(book_at(ui, r, m.book, has_keys == "book", pulses, None).choice);
    }
    for (id, f) in [("threads", 0), ("lines", 1), ("composer", 2)] {
        if let Some(r) = at(id) {
            let k = has_keys == id;
            take(match f {
                0 => threads_pulsing(ui, r, m.chat, k, pulses),
                1 => lines(ui, r, m.chat, k, scroll),
                _ => composer(ui, r, m.composer, k),
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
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
    fn overheard_lines_show_their_speaker_when_known() {
        let font = Font::proportional();
        let known = ent(&font, &line("Kan to Alta", "the grain is late", Source::Overheard, None), 400);
        assert_eq!(known.prefix, "Kan to Alta:");
        assert!(known.pw > 0 && known.tone == Tone::Dim);
        let unseen = ent(&font, &line("", "the grain is late", Source::Overheard, None), 200);
        assert!(unseen.prefix.is_empty() && unseen.pw == 0);
    }

    #[test]
    fn stream_labels_cut_descriptions_and_keep_names() {
        assert_eq!(short_speaker("Ada Vance"), "Ada Vance");
        assert_eq!(short_speaker("an old woman"), "old woman");
        assert_eq!(short_speaker("a tall, thin man"), "tall, thin man");
        // Two strangers of one build are told apart by the end of the description.
        let a = short_speaker("a broad middle-aged balding keeper in orange");
        let b = short_speaker("a broad middle-aged balding stranger in yellow");
        assert_ne!(a, b);
        assert_eq!(a, "..keeper in orange");
        assert!(b.ends_with("in yellow"), "{b}");
        for full in ["a broad middle-aged balding stranger in orange", "an old woman in a grey shawl with a basket", "a man in a long brown coat with a hat"] {
            let s = short_speaker(full);
            assert!(s.chars().count() <= LABEL_MOST, "{s}");
            assert!(s.starts_with(".."), "{s}");
            assert!(full.ends_with(s.trim_start_matches("..")), "{s} is not the end of {full}");
        }
        // A single word too long for the room is cut inside: the only case that is.
        assert_eq!(short_speaker("a supercalifragilisticexpialidocious").chars().count(), LABEL_MOST);
    }

    #[test]
    fn the_stream_height_grows_with_its_lines() {
        let font = Font::proportional();
        let mut c = Chat::new();
        let empty = lines_height(&font, &c, 400);
        c.push(ThreadId::Here, "", line("You", "Hello.", Source::Said, None));
        let one = lines_height(&font, &c, 400);
        assert_eq!(one, empty + font.line + 3);
        c.push(ThreadId::Here, "", line("You", &"word ".repeat(80), Source::Said, None));
        assert!(lines_height(&font, &c, 400) > one + 2 * font.line);
        assert!(lines_height(&font, &c, 200) > lines_height(&font, &c, 400));
    }

    #[test]
    fn each_source_has_its_tone() {
        let font = Font::proportional();
        let tone = |source| ent(&font, &line("You", "words", source, None), 400).tone;
        assert_eq!(tone(Source::Said), Tone::You);
        assert_eq!(tone(Source::Called), Tone::Call);
        assert_eq!(tone(Source::Seen), Tone::Dim);
        assert_eq!(tone(Source::Told), Tone::Plain);
        assert_eq!(tone(Source::Read), Tone::Plain);
        assert_eq!(ent(&font, &line("You", "call: hi", Source::Called, None), 400).prefix, "You:");
        assert!(ent(&font, &line("", "A cart goes by.", Source::Seen, None), 400).prefix.is_empty());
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
        let (h_small, need) = (smallest("composer").unwrap().1, 1 + 3 + CHIP_ROW * composer_rows(&font, &m.options, smallest("composer").unwrap().0 - 10).len() as i32);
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

    // ------------------------------------------------ the fixes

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

    #[test]
    fn chat_lines_scroll_by_key_and_never_past_the_first_line() {
        let away = (-1, -1);
        let n = chat().opened().lines.len() as i32;
        assert!(n > 20);
        let (zero, pic0) = scrolled(&[], 0, away, true, 0);
        assert_eq!(zero, 0);
        // Up goes back one line per press, Down comes forward, never below 0.
        let (s, pic1) = scrolled(&[Nav::Up], 0, away, true, 0);
        assert_eq!(s, 1);
        assert_ne!(pic0, pic1, "the picture does not move");
        assert_eq!(scrolled(&[Nav::Up, Nav::Up, Nav::Down], 0, away, true, 0).0, 1);
        assert_eq!(scrolled(&[Nav::Down], 0, away, true, 0).0, 0);
        assert_eq!(scrolled(&[Nav::Down, Nav::Down], 0, away, true, 1).0, 0);
        // Without the keys nothing moves.
        assert_eq!(scrolled(&[Nav::Up], 0, away, false, 0).0, 0);
        // Never past the first line, however many presses or however far it was.
        assert_eq!(scrolled(&vec![Nav::Up; 500], 0, away, true, 0).0, n - 1);
        assert_eq!(scrolled(&[], 0, away, true, 9999).0, n - 1);
        assert_eq!(scrolled(&[], 0, away, true, -5).0, 0);
        // With the first line the only one in view, the sign for newer lines is drawn.
        let (_, first) = scrolled(&[], 0, away, true, n - 1);
        assert_ne!(first, pic0);
        // Left and Right are not the lines' keys.
        assert_eq!(scrolled(&[Nav::Left, Nav::Right], 0, away, true, 3).0, 3);
    }

    #[test]
    fn chat_lines_scroll_by_the_wheel_only_with_the_pointer_over_them() {
        let over = (100, 80);
        let (s, _) = scrolled(&[], 1, over, false, 0);
        assert_eq!(s, 1, "the wheel works without the keys");
        assert_eq!(scrolled(&[], 2, over, true, 0).0, 2);
        assert_eq!(scrolled(&[], 9, over, true, 0).0, 3, "three lines at most a frame");
        assert_eq!(scrolled(&[], -1, over, true, 4).0, 3);
        assert_eq!(scrolled(&[], -1, over, true, 0).0, 0);
        assert_eq!(scrolled(&[], 1, (250, 80), true, 0).0, 0, "the pointer is beside it");
        assert_eq!(scrolled(&[], 1, (100, 150), true, 0).0, 0, "the pointer is below it");
        let n = chat().opened().lines.len() as i32;
        assert_eq!(scrolled(&[], 3, over, true, n - 2).0, n - 1);
        assert!(scrolled(&[], 1, over, true, 0).1 != scrolled(&[], 0, over, true, 0).1);
    }

    #[test]
    fn a_line_with_a_portrait_draws_it_in_the_margin() {
        let (th, font, inp) = (theme(), Font::proportional(), Input::default());
        let draw = |who: Option<u32>, with: bool| {
            let mut c = Chat::new();
            let mut l = line("Ada", "Good day.", Source::Told, None);
            l.who = who;
            c.push(ThreadId::Here, "", l);
            if with {
                c.set_portrait(7, Portrait { w: 10, px: vec![5; 100], clear: 0 });
            }
            let r = Rect::new(20, 20, 220, 120);
            let mut buf = Buffer::new(300, 200);
            let mut p = Painter::new(&mut buf);
            let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
            let mut s = 0;
            lines(&mut ui, r, &c, false, &mut s);
            buf.px
        };
        let plain = draw(None, true);
        assert_eq!(plain, draw(Some(7), false), "a speaker without a portrait draws as none");
        assert_ne!(plain, draw(Some(7), true));
    }

    #[test]
    fn a_short_thread_does_not_scroll() {
        let (th, font, inp) = (theme(), Font::proportional(), Input { pointer: Pointer { x: 100, y: 80, wheel: 3, ..Default::default() }, nav: vec![Nav::Up] });
        let mut c = Chat::new();
        c.push(ThreadId::Here, "", line("", "one", Source::Happened, None));
        let r = Rect::new(20, 20, 220, 120);
        let mut buf = Buffer::new(300, 200);
        let mut p = Painter::new(&mut buf);
        let mut ui = Ui::docked(&mut p, &th, &font, &inp, r, true);
        let mut s = 0;
        lines(&mut ui, r, &c, true, &mut s);
        assert_eq!(s, 0);
        let empty = Chat::new();
        lines(&mut ui, r, &empty, true, &mut s);
        assert_eq!(s, 0);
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

    #[test]
    fn the_four_modules_keep_to_the_rules_of_the_crate() {
        // Split so that this list does not match itself.
        let banned = [["f", "32"].concat(), ["f", "64"].concat(), ["Hash", "Map"].concat(), ["Hash", "Set"].concat(), ["Inst", "ant"].concat(), ["SystemT", "ime"].concat(), ["std::th", "read"].concat(), ["std::", "fs"].concat(), ["uns", "afe "].concat(), ["uns", "afe{"].concat()];
        for (name, src) in [("widgets.rs", include_str!("widgets.rs")), ("model.rs", include_str!("model.rs")), ("chat.rs", include_str!("chat.rs")), ("hints.rs", include_str!("hints.rs"))] {
            let code = src.split("#[cfg(test)]").next().unwrap_or("");
            for b in &banned {
                assert!(!code.lines().filter(|l| !l.trim_start().starts_with("//")).any(|l| l.contains(b.as_str())), "{name} contains {b}");
            }
        }
    }
}
