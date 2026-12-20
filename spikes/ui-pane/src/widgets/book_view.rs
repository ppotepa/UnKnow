//! The book: its pages, its tabs and the pulsing marks.

use super::*;

// ---------------------------------------------------------------- book

pub(super) struct Item {
    pub(super) head: String,
    pub(super) body: String,
    pub(super) icon: bool,
}

pub(super) fn items(m: &Book, tab: usize) -> Vec<Item> {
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
pub(super) fn page_counts(heights: &[i32], h: i32, line: i32) -> (usize, usize) {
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
pub(super) fn page(ui: &mut Ui, a: Rect, list: &[Item], cursor: Option<usize>) {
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
pub(super) fn tab_pulse_id(i: usize) -> Option<&'static str> {
    match i {
        2 => Some("people"),
        3 => Some("requests"),
        4 => Some("journal"),
        _ => None,
    }
}

/// Where `ui.tabs` puts each tab of `labels` in `r` with `sel` open, and which are whole.
pub(super) fn tab_rects(font: &Font, r: Rect, labels: &[&str], sel: usize) -> Vec<(Rect, bool)> {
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
pub(super) fn pulse_mark(ui: &mut Ui, x: i32, y: i32) {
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
