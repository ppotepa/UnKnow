//! The widgets of the side and of the world's overlay, one function each, named as in
//! `layout::DEFAULT`. Each draws only inside its rectangle (the painter is clipped to
//! it), measures text with the font, and says what the player chose.
//! `focused` tells a widget that it has the keys; no widget decides this for itself.

use crate::chat::{Chat, Source, ThreadId};
use crate::hints::{self, Context, Hints};
use crate::layout::{self, Placed};
use crate::model::{Book, Composer, Focus, Portrait, Prompt, Status};
use crate::{icon, Font, Nav, Rect, Ui};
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
pub const BOOK_TABS: [&str; 5] = ["Self", "Things", "People", "Requests", "Journal"];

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

// ---------------------------------------------------------------- text helpers

/// Cuts a text to `w` pixels with a visible mark (two dots) when it is cut.
pub fn fit(font: &Font, s: &str, w: i32) -> String {
    if font.measure(s, 1) <= w {
        return s.to_string();
    }
    let mut out: String = s.to_string();
    while out.pop().is_some() {
        let t = format!("{}..", out.trim_end());
        if font.measure(&t, 1) <= w {
            return t;
        }
    }
    if font.measure("..", 1) <= w { "..".to_string() } else { String::new() }
}

/// The width of text drawn bold: each glyph twice, a pixel apart.
fn bold_w(font: &Font, s: &str) -> i32 {
    font.measure(s, 1) + s.chars().count() as i32
}

/// Greedy wrap at spaces; the first line may be `w1` wide, the others `w2`. A word wider
/// than a line is cut. No line is wider than its limit unless one glyph is.
pub fn wrap2(font: &Font, text: &str, w1: i32, w2: i32) -> Vec<String> {
    let space = font.advance(' ', 1);
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut cw = 0;
    let mut lim = w1.max(1);
    for word in text.split_whitespace() {
        let mut word = word.to_string();
        loop {
            let ww = font.measure(&word, 1);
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
                let a = font.advance(ch, 1);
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
    font.measure(&key.to_string(), 1) + 8
}

// ---------------------------------------------------------------- status

fn status_parts(m: &Status) -> (String, String, String) {
    let coins = if m.coins == 1 { "1 coin".to_string() } else { format!("{} coins", m.coins) };
    (format!("day {}", m.day), format!("{:02}:{:02}", m.hour, m.minute), coins)
}

/// The widths the two lines of the status strip need when nothing is cut.
pub fn status_widths(font: &Font, m: &Status) -> (i32, i32) {
    let (d, tm, c) = status_parts(m);
    let l1 = 6 + bold_w(font, &m.place) + 14 + font.measure(&d, 1) + 14 + font.measure(&tm, 1) + 6;
    let l2 = 6 + font.measure("health", 1) + 8 + 54 + 6 + font.measure(&m.health_word, 1) + 14 + font.measure(&c, 1) + 6;
    (l1, l2)
}

/// Town, day, hour; health as a meter with its word; coins.
pub fn status(ui: &mut Ui, r: Rect, m: &Status) -> Choice {
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.frame);
        let (d, tm, c) = status_parts(m);
        let tail = 14 + font.measure(&d, 1) + 14 + font.measure(&tm, 1) + 6;
        let room = r.w - 6 - tail - m.place.chars().count() as i32;
        let place = fit(font, &m.place, room.max(0));
        let x = font.draw(ui.p, r.x + 6, r.y + 3, &place, t.paper, 1, true) + 14;
        let x = ui.label(x, r.y + 3, &d, t.paper) + 14;
        ui.label(x, r.y + 3, &tm, t.paper);
        let y = r.y + 13;
        let x = ui.label(r.x + 6, y, "health", t.paper) + 8;
        let bar = Rect::new(x, y, 54, 8);
        ui.p.fill(bar, t.paper);
        ui.p.fill(bar.inset(1), t.frame);
        let w = (bar.w - 2) * m.health.min(100) as i32 / 100;
        ui.p.fill(Rect::new(bar.x + 1, bar.y + 1, w, 6), pal::CLOTH + 3);
        let cw = font.measure(&c, 1);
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
        let iw = cap + 3 + font.measure(&label, 1);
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
    let space = font.advance(' ', 1) + 1;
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
            font.draw(ui.p, tx, y, &l, t.ink, 1, true);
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
        _ => plain(&m.journal),
    }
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

/// The page of the open tab: whole entries only, and a count of those that did not fit.
fn page(ui: &mut Ui, a: Rect, list: &[Item], cursor: Option<usize>) {
    let t = *ui.theme;
    let font = ui.font;
    let line = font.line;
    if list.is_empty() {
        ui.label(a.x + 2, a.y + 2, "Nothing yet.", t.faint);
        return;
    }
    let laid: Vec<(Vec<String>, Vec<String>, i32)> = list
        .iter()
        .map(|it| {
            let w = (a.w - 4 - if it.icon { 14 } else { 0 }).max(8);
            let h = if it.head.is_empty() { Vec::new() } else { wrap2(font, &it.head, w - it.head.chars().count() as i32, w - it.head.chars().count() as i32) };
            let b = wrap2(font, &it.body, w, w);
            let n = (h.len() + b.len()).max(1) as i32;
            (h, b, n * line + 4)
        })
        .collect();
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
    for (i, it) in list.iter().enumerate().skip(start).take(shown) {
        let (h, b, eh) = &laid[i];
        let sel = cursor == Some(i);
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
            font.draw(ui.p, x0, ly, l, ink, 1, true);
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
}

/// The book: its tabs (Self, Things, People, Requests, Journal) and the page of the open one.
pub fn book(ui: &mut Ui, r: Rect, m: &Book, focused: bool) -> Choice {
    book_pulsing(ui, r, m, focused, &[])
}

/// The short labels used when the full ones do not fit the row.
pub const BOOK_TABS_SHORT: [&str; 5] = ["Self", "Things", "People", "Req", "Jrnl"];

/// The labels the tab row shows in `w` pixels: the full ones if the row fits them, else
/// the short ones if those fit, else the full ones (and the tabs collapse as before).
pub fn book_tab_labels(font: &Font, w: i32) -> [&'static str; 5] {
    let row = |l: &[&str; 5]| l.iter().map(|s| font.measure(s, 1) + 22 + 2).sum::<i32>() - 2;
    if row(&BOOK_TABS) <= w || row(&BOOK_TABS_SHORT) > w {
        BOOK_TABS
    } else {
        BOOK_TABS_SHORT
    }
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
fn tab_rects(font: &Font, r: Rect, labels: &[&str], sel: usize) -> Vec<(Rect, bool)> {
    if labels.is_empty() {
        return Vec::new();
    }
    let sel = sel.min(labels.len() - 1);
    let full: Vec<i32> = labels.iter().map(|l| font.measure(l, 1) + 22).collect();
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
    book_at(ui, r, m, focused, pulses, None)
}

/// `book_pulsing` with a cursor: `cursor` is the index of the chosen row of the open tab,
/// drawn as `Ui::list` draws a selected row (accent fill, light ink). The page scrolls to
/// keep it whole. A caller shows it only while the book has the keys.
pub fn book_at(ui: &mut Ui, r: Rect, m: &Book, focused: bool, pulses: &[&str], cursor: Option<usize>) -> Choice {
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
        let labels = book_tab_labels(ui.font, tabs.w);
        let changed = ui.tabs(tabs, &labels, &mut sel);
        for (i, (tr, whole)) in tab_rects(ui.font, tabs, &labels, sel).iter().enumerate() {
            if *whole && tab_pulse_id(i).map_or(false, |id| pulses.contains(&id)) {
                pulse_mark(ui, tr.x + tr.w - 6, tr.y + 2);
            }
        }
        a.take_top(4);
        let old = ui.p.set_clip(a.intersect(r));
        page(ui, a, &items(m, sel), cursor);
        ui.p.set_clip(old);
        if changed { Choice::Tab(sel) } else { Choice::None }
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
        let widths: Vec<i32> = labels.iter().zip(&unread).map(|(l, d)| font.measure(l, 1) + 12 + if *d { 6 } else { 0 } + 3).collect();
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
            let mut x = area.x;
            for i in start..sel.max(start) {
                x += widths[i];
            }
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

struct Ent {
    mark: &'static str,
    prefix: String,
    pw: i32,
    ls: Vec<String>,
    faint: bool,
    entry: Option<u32>,
}

fn ent(font: &Font, l: &crate::chat::Line, inner_w: i32) -> Ent {
    let tw = (inner_w - 18).max(8);
    let said = matches!(l.source, Source::Said | Source::Told | Source::Overheard) && !l.speaker.is_empty();
    let prefix = if said { format!("{}:", fit(font, &l.speaker, tw / 2 - l.speaker.chars().count() as i32)) } else { String::new() };
    let pw = if said { bold_w(font, &prefix) + font.advance(' ', 1) } else { 0 };
    let mut ls = wrap2(font, &l.text, tw - pw, tw);
    if ls.is_empty() {
        ls.push(String::new());
    }
    Ent { mark: Chat::mark(l.source), prefix, pw, ls, faint: l.source == Source::Overheard, entry: l.entry }
}

/// The lines of the open thread: a mark for the source, the speaker in bold, wrapped
/// text hanging under the speaker, newest at the bottom, and a sign when older lines
/// lie above. A line that opens a journal entry returns `Choice::Entry`.
pub fn lines(ui: &mut Ui, r: Rect, chat: &Chat, focused: bool) -> Choice {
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
        let skip = th.lines.len().saturating_sub(40);
        let mut ents: Vec<Ent> = th.lines[skip..].iter().map(|l| ent(font, l, inner.w)).collect();
        if ents.is_empty() {
            ui.label(inner.x + 1, inner.y + 1, "Nothing yet.", t.faint);
            return Choice::None;
        }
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
        let mut first = from(inner.h);
        let mut top = inner.y;
        let mut room = inner.h;
        if first > 0 || skip > 0 {
            first = from(inner.h - 9);
            top += 9;
            room -= 9;
            up_mark(ui, inner.x + 4, inner.y + 3, t.faint);
            ui.label(inner.x + 10, inner.y + 1, "earlier", t.faint);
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
            ui.label(inner.x, y + 1, e.mark, t.faint);
            let ink = if e.faint { t.faint } else { t.ink };
            let x0 = inner.x + 18;
            for (k, l) in e.ls.iter().enumerate() {
                let ly = y + k as i32 * line + 1;
                if k == 0 && e.pw > 0 {
                    font.draw(ui.p, x0, ly, &e.prefix, t.ink, 1, true);
                    ui.label(x0 + e.pw, ly, l, ink);
                } else {
                    ui.label(x0, ly, l, ink);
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

/// Every option of the composer in rows of at most `w` pixels, wrapping between chips so
/// that none is hidden: per chip its index, its label (cut only if wider than a row alone)
/// and its width. Each row is 17 px tall.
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
        let hint_y;
        if m.options.is_empty() {
            hint_y = comp.y + 4;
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
                    let b = Rect::new(x, comp.y + 3 + ri as i32 * 17, *w, 14);
                    if ui.clicked(b) {
                        out = Choice::Option(*i);
                    }
                    ui.p.fill(b, t.frame);
                    ui.p.fill(b.inset(1), if on { t.accent } else if ui.hovered(b) { t.frame_light } else { t.paper_dark });
                    font.draw(ui.p, b.x + 6, b.y + 3, label, if on { t.on_accent } else { t.ink }, 1, on);
                    x += w + 3;
                }
            }
            hint_y = comp.y + 3 + rows.len() as i32 * 17;
        }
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
        let pw = rows.iter().map(|(_, cap, d)| cap + 4 + font.measure(d, 1)).max().unwrap_or(0) + 12;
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
        let cw = (r.w * 55 / 100).min(190).max(60).min((r.w - 16).max(0));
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

/// Where the key strip sits inside its rectangle: along the bottom, as tall as its rows.
pub fn keys_strip(font: &Font, ctx: &Context, r: Rect) -> Rect {
    let rows = key_rows(font, &hints::keys(ctx), r.w).len() as i32;
    let sh = (rows * 13 + 3).min(r.h);
    Rect::new(r.x, r.y + r.h - sh, r.w, sh)
}

fn key_rows(font: &Font, items: &[(&str, &str)], w: i32) -> Vec<Vec<(i32, usize, String)>> {
    let mut rows: Vec<Vec<(i32, usize, String)>> = vec![Vec::new()];
    let mut x = 4;
    for (i, (k, d)) in items.iter().enumerate() {
        let cap = font.measure(k, 1) + 8;
        let d = fit(font, d, (w - 8 - cap - 4).max(0));
        let iw = cap + 4 + font.measure(&d, 1);
        if x + iw > w - 4 && x > 4 {
            rows.push(Vec::new());
            x = 4;
        }
        rows.last_mut().unwrap().push((x, i, d));
        x += iw + 10;
    }
    rows
}

/// The key strip: the keys that work now, each a cap and its word.
pub fn keys(ui: &mut Ui, r: Rect, ctx: &Context) -> Choice {
    keys_from(ui, r, &hints::keys(ctx))
}

/// The rows of a key strip that fits `max_rows`: pairs are dropped from the end when
/// they do not all fit, leaving room on the last row for the mark. Returns the rows, the
/// pairs kept, and whether some were dropped.
fn key_layout(font: &Font, pairs: &[(&str, &str)], w: i32, max_rows: usize) -> (Vec<Vec<(i32, usize, String)>>, usize, bool) {
    let n = pairs.len();
    let mark = font.measure("..", 1);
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
            .map(|(x, i, d)| x + font.measure(pairs[*i].0, 1) + 8 + 4 + font.measure(d, 1) + 6)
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
/// "composer" or "focus"). Returns the choice made, the last if several.
pub fn side(ui: &mut Ui, placed: &[Placed], m: &Side, has_keys: &str) -> Choice {
    side_pulsing(ui, placed, m, has_keys, &[])
}

/// `side` that also shows hint pulses: `pulses` holds the widget ids for which
/// `hints::Hints::pulses(id, frame)` is true now (`"people"`, `"requests"`, `"journal"`
/// mark book tabs; `"chat"` marks the open thread chip).
pub fn side_pulsing(ui: &mut Ui, placed: &[Placed], m: &Side, has_keys: &str, pulses: &[&str]) -> Choice {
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
        take(book_pulsing(ui, r, m.book, has_keys == "book", pulses));
    }
    for (id, f) in [("threads", 0), ("lines", 1), ("composer", 2)] {
        if let Some(r) = at(id) {
            let k = has_keys == id;
            take(match f {
                0 => threads_pulsing(ui, r, m.chat, k, pulses),
                1 => lines(ui, r, m.chat, k),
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
}
