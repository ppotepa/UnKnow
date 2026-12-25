//! The book: its pages, tabs and the click answer.

use super::*;

// ---------------------------------------------------------------- book

pub(super) struct Item {
    pub(super) head: String,
    pub(super) body: String,
    pub(super) icon: bool,
    /// The art of an item (`IconId::Item`) drawn in place of the maker's mark.
    pub(super) glyph: Option<u8>,
    /// What a tooltip says over the row; empty for none.
    pub(super) tip: String,
}

pub(super) fn items(m: &Book, tab: usize) -> Vec<Item> {
    let plain = |v: &[String]| v.iter().map(|s| Item { head: String::new(), body: s.clone(), icon: false, glyph: None, tip: String::new() }).collect();
    match tab {
        0 => plain(&m.self_lines),
        1 => m.things.iter().map(|s| Item { head: s.clone(), body: String::new(), icon: true, glyph: None, tip: String::new() }).collect(),
        2 => m.people.iter().map(|p| Item { head: p.name.clone(), body: p.known.clone(), icon: true, glyph: None, tip: String::new() }).collect(),
        3 => plain(&m.requests),
        4 => plain(&m.journal),
        5 => m.gear.iter().map(|g| Item { head: g.name.clone(), body: g.text.clone(), icon: !g.name.is_empty(), glyph: None, tip: String::new() }).collect(),
        _ => m.map.places.iter().map(|p| Item { head: p.name.clone(), body: if p.here { format!("{}. You are here.", p.kind) } else { format!("{}.", p.kind) }, icon: true, glyph: None, tip: String::new() }).collect(),
    }
}

/// The rows of the things page when the caller gives item rows: the item's art, its name, its stat line, and the
/// tooltip with the description.
pub(super) fn item_rows(rows: &[ItemRow]) -> Vec<Item> {
    rows.iter().map(|r| Item { head: r.head.clone(), body: r.stat.clone(), icon: true, glyph: Some(r.item), tip: r.tip.clone() }).collect()
}

/// The map page: the town drawn small (each learned place a block, the player a dot, the chosen
/// place outlined in the accent), and the names of the places beneath it as a list. Returns the
/// row of the list clicked this frame.
pub(super) fn map_page(ui: &mut Ui, a: Rect, m: &Map, cursor: Option<usize>, marked: &mut BookLayout) -> Option<usize> {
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
        let at = Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2);
        marked.marks.push((at, Mark::Place(i)));
        if ui.clicked(at) {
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
    // The way there along the streets, as dots.
    for &(x, y) in &m.route {
        let (cx, cy) = ((ex(x) + ex(x + 1)) / 2, (ey(y) + ey(y + 1)) / 2);
        ui.p.fill(Rect::new(cx - 1, cy - 1, 2, 2).intersect(mr), t.accent);
    }
    // Where the player is going: a double ring round the place and its label.
    for k in &m.marks {
        let r = Rect::new(ex(k.x) - 2, ey(k.y) - 2, (ex(k.x + k.w) - ex(k.x)).max(3) + 4, (ey(k.y + k.h) - ey(k.y)).max(3) + 4);
        for (d, c) in [(0, t.accent), (1, t.ink)] {
            let q = r.inset(-d);
            for o in [Rect::new(q.x, q.y, q.w, 1), Rect::new(q.x, q.y + q.h - 1, q.w, 1), Rect::new(q.x, q.y, 1, q.h), Rect::new(q.x + q.w - 1, q.y, 1, q.h)] {
                ui.p.fill(o.intersect(mr), c);
            }
        }
        let lx = (r.x + r.w + 2).min(mr.x + mr.w - ui.font.measure_as(&k.label, Role::Body)).max(mr.x);
        ui.label(lx, (r.y + r.h / 2 - 4).clamp(mr.y, mr.y + mr.h - 8), &k.label, t.ink);
    }
    let (px, py) = ((ex(m.you.0.clamp(0, tw - 1)) + ex(m.you.0.clamp(0, tw - 1) + 1)) / 2, (ey(m.you.1.clamp(0, th - 1)) + ey(m.you.1.clamp(0, th - 1) + 1)) / 2);
    ui.p.fill(Rect::new(px - 3, py - 3, 7, 7).intersect(mr), t.ink);
    ui.p.fill(Rect::new(px - 2, py - 2, 5, 5).intersect(mr), t.paper);
    ui.p.fill(Rect::new(px - 1, py - 1, 3, 3).intersect(mr), t.accent);
    let gap = mh + 4;
    let legend = if m.note.is_empty() { "The ringed dot is you.".to_string() } else { format!("The ringed dot is you. {}", m.note) };
    ui.label(a.x + 2, a.y + mh + 2, &fit(ui.font, &legend, (a.w - 4).max(0)), t.faint);
    let rest = Rect::new(a.x, a.y + gap + font_line(ui), a.w, (a.h - gap - font_line(ui)).max(0));
    let row = page(ui, rest, &items_of_map(m), cursor, marked);
    clicked.or(row)
}

/// The colour of a kind of place on the map.
pub(super) fn map_colour(kind: &str) -> u8 {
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

pub(super) fn font_line(ui: &Ui) -> i32 {
    ui.font.line
}

pub(super) fn items_of_map(m: &Map) -> Vec<Item> {
    items(&Book { tab: 6, map: m.clone(), ..Book::default() }, 6)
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

/// One entry of a page laid out in a page `page_w` wide: its head lines (bold), its body
/// lines, and its height.
pub(super) fn lay_item(font: &Font, page_w: i32, it: &Item) -> (Vec<String>, Vec<String>, i32) {
    let w = (page_w - 4 - if it.icon { 14 } else { 0 }).max(8);
    let h = if it.head.is_empty() { Vec::new() } else { wrap2(font, &it.head, w - it.head.chars().count() as i32, w - it.head.chars().count() as i32) };
    let b = wrap2(font, &it.body, w, w);
    let n = (h.len() + b.len()).max(1) as i32;
    (h, b, n * font.line + 4)
}

/// The page of the open tab: whole entries only, and a count of those that did not fit.
/// Returns the entry clicked this frame, if one was.
pub(super) fn page(ui: &mut Ui, a: Rect, list: &[Item], cursor: Option<usize>, marked: &mut BookLayout) -> Option<usize> {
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
        marked.marks.push((row, Mark::Row(i)));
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
        if let Some(g) = it.glyph {
            let (rim, fill) = if sel { (t.on_accent, t.ink) } else { (t.ink, t.accent) };
            crate::draw(ui.p, IconId::Item(g), a.x + 2, y + 2, 12, 1, rim, fill);
        } else if it.icon {
            ui.p.bits(a.x + 3, y + 2, &icon(t.seed, &it.head), 1, faint);
        }
        if !it.tip.is_empty() && ui.hovered(row) {
            ui.tooltip(&it.tip);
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
pub(super) const ICON_PAD: i32 = 22;
pub(super) const PLAIN_PAD: i32 = 4;
/// The most a plain tab is widened beyond its label and padding when the row has room to spare.
pub(super) const PLAIN_SPREAD: i32 = 8;
/// The gap between plain tabs.
pub(super) const PLAIN_GAP: i32 = 1;

/// The least width of a plain tab (no icon): its label and a little room each side. The same
/// in every state, so the row never shifts when another tab opens.
pub(super) fn plain_tab_w(font: &Font, label: &str) -> i32 {
    font.measure_as(label, Role::Body) + PLAIN_PAD
}

/// The widths of plain tabs in `w` pixels: each its least, and what is left over shared out
/// evenly (the first tabs take the odd pixels), at most `PLAIN_SPREAD` pixels to a tab.
pub(super) fn plain_tab_widths(font: &Font, labels: &[&str], w: i32) -> Vec<i32> {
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
pub(super) fn tab_pulse_id(i: usize) -> Option<&'static str> {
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
pub(super) fn tab_rects(font: &Font, r: Rect, labels: &[&str], sel: usize, icons: bool) -> Vec<(Rect, bool)> {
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
pub(super) fn plain_tabs(ui: &mut Ui, r: Rect, labels: &[&str], sel: &mut usize) -> bool {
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
pub(super) fn pulse_mark(ui: &mut Ui, x: i32, y: i32) {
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

/// What a rectangle of a drawn book answers to a click.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Tab(usize),
    /// A block of the map page; it wins over the list under the map.
    Place(usize),
    Row(usize),
    /// The You page's smaller (-1) or larger (+1) button.
    Step(i8),
    Face,
}

/// Where the last drawing of a book put what answers a click, so that a click is read without drawing again.
#[derive(Clone, Debug, Default)]
pub struct BookLayout {
    open: usize,
    pub(super) marks: Vec<(Rect, Mark)>,
}

/// What a click on a drawn book meets: the tab or row, the step of the You page's size and its Face button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutHit {
    pub hit: BookHit,
    pub step: i8,
    pub face: bool,
}

impl BookLayout {
    /// A click at (x, y), as `book_with_rows` would have answered it.
    pub fn hit(&self, x: i32, y: i32) -> LayoutHit {
        let mut out = LayoutHit { hit: BookHit { choice: Choice::None, row: None }, step: 0, face: false };
        let (mut place, mut row) = (None, None);
        for &(r, mark) in &self.marks {
            if !r.contains(x, y) {
                continue;
            }
            match mark {
                Mark::Tab(t) => out.hit.choice = if t == self.open { Choice::None } else { Choice::Tab(t) },
                Mark::Place(i) => place = Some(i),
                Mark::Row(i) => row = Some(i),
                Mark::Step(s) => out.step = s,
                Mark::Face => out.face = true,
            }
        }
        out.hit.row = place.or(row);
        out
    }
}

/// `book_pulsing` with a cursor: `cursor` is the index of the chosen row of the open tab,
/// drawn as `Ui::list` draws a selected row (accent fill, light ink). The page scrolls to
/// keep it whole. A caller shows it only while the book has the keys. The row under the
/// pointer is lit, and a click on a row drawn whole comes back as `BookHit::row`.
pub fn book_at(ui: &mut Ui, r: Rect, m: &Book, focused: bool, pulses: &[&str], cursor: Option<usize>) -> BookHit {
    book_with_rows(ui, r, m, focused, pulses, cursor, &BookExtras::default())
}

/// `book_at` with `BookExtras`: when `extras.rows` is not empty the things tab draws them, each with the art of its
/// item, a stat line and a tooltip (drawn over the book, inside the caller's clip), in place of the plain text rows of
/// `Book::things` (the rows are in the order of `Book::things`, so a click answers the same index); when `extras.you`
/// is set the self tab is the You page, and a click on its smaller or larger button sets `extras.step`.
pub fn book_with_rows(ui: &mut Ui, r: Rect, m: &Book, focused: bool, pulses: &[&str], cursor: Option<usize>, extras: &BookExtras) -> BookHit {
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
        let mut marked = BookLayout { open: sel, marks: Vec::new() };
        for (i, (tr, whole)) in tab_rects(ui.font, tabs, &labels, sel, icons).iter().enumerate() {
            if *whole {
                marked.marks.push((*tr, Mark::Tab(i)));
            }
            if *whole && tab_pulse_id(i).is_some_and(|id| pulses.contains(&id)) {
                pulse_mark(ui, tr.x + tr.w - 6, tr.y + 2);
            }
        }
        a.take_top(4);
        let old = ui.p.set_clip(a.intersect(r));
        let tips_before = ui.tips.len();
        let list = if sel == 1 && !extras.rows.is_empty() { item_rows(&extras.rows) } else { items(m, sel) };
        let row = match (sel, &extras.you) {
            (6, _) => map_page(ui, a, &m.map, cursor, &mut marked),
            (0, Some(you)) => {
                extras.step.set(you_page(ui, a, you, &m.self_lines, &extras.face_flip, &mut marked));
                None
            }
            _ => page(ui, a, &list, cursor, &mut marked),
        };
        ui.p.set_clip(old);
        // Only the tooltips the rows queued; those of other widgets stay queued for their own caller.
        let tips = ui.tips.split_off(tips_before.min(ui.tips.len()));
        crate::draw_tips(ui.p, ui.theme, ui.font, &tips);
        *extras.layout.borrow_mut() = marked;
        BookHit { choice: if changed { Choice::Tab(sel) } else { Choice::None }, row }
    })
}
