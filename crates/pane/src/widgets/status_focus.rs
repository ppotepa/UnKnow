//! The status line and the focus card.

use super::*;

// ---------------------------------------------------------------- status

pub(super) fn status_parts(m: &Status) -> (String, String, String) {
    let coins = if m.coins == 1 { "1 coin".to_string() } else { format!("{} coins", m.coins) };
    (format!("day {}", m.day), format!("{:02}:{:02} {}", m.hour, m.minute, m.part), coins)
}

/// The three texts of the status strip, the clock's part of the day among them. The word for the
/// part of the day goes first: it is left out when the whole place name would be cut beside it
/// in a strip `w` wide.
pub(super) fn parts_fitting(font: &Font, m: &Status, w: i32) -> (String, String, String) {
    let (d, tm, c) = status_parts(m);
    if line_one(font, m, &d, &tm) <= w {
        return (d, tm, c);
    }
    (d, format!("{:02}:{:02}", m.hour, m.minute), c)
}

/// The width of line one of the status strip: the place in bold, the day and the clock.
pub(super) fn line_one(font: &Font, m: &Status, d: &str, tm: &str) -> i32 {
    6 + bold_w(font, &m.place) + 14 + font.measure_as(d, Role::Body) + 14 + font.measure_as(tm, Role::Body) + 6
}

/// The width of the health meter at its fullest, and the least it is shrunk to when the
/// strip is narrow.
pub(super) const BAR_W: i32 = 54;
pub(super) const BAR_MIN: i32 = 24;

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

pub(super) fn portrait(ui: &mut Ui, face: Rect, p: &Portrait, outer: Rect) {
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
            // The frame is as tall as the picture, so that no empty strip stands over it.
            let tall = if p.w > 0 { p.px.len() as i32 / p.w + 2 } else { r.h };
            let face = Rect::new(r.x + 4, r.y + 4, 44, (r.h - 8).min(tall).max(0));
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
