//! The world's overlay (the prompt, the hint, the keys) and the side as one call.

use super::*;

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

pub(super) fn key_rows(font: &Font, items: &[(&str, &str)], w: i32) -> Vec<Vec<(i32, usize, String)>> {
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
pub(super) fn key_layout(font: &Font, pairs: &[(&str, &str)], w: i32, max_rows: usize) -> (Vec<Vec<(i32, usize, String)>>, usize, bool) {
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
