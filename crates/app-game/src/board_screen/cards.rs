//! The two drawn papers of the board screen: a card pinned to the cork and a sheet open in full.

use super::*;

/// One paper pinned to the cork: its pin, its category and day, the first words, the author's
/// portrait and name; a mark when it is new, a tick when read, a bookmark when noted.
pub(super) fn card(ui: &mut pane::Ui, g: &Game, font: &Font, r: Rect, p: &Paper, chosen: bool, seed: u64) {
    cell(if p.read { 2 } else { 1 }, seed ^ p.id as u64, r.w, r.h, |c| blit(ui.p, r.x, r.y, c));
    if chosen {
        ui.p.outline(r.inset(-1), pal::ACCENT);
        ui.p.outline(r.inset(-2), pal::ACCENT);
    }
    cell(3, seed ^ p.id as u64, 6, 6, |c| blit(ui.p, r.x + r.w / 2 - 3, r.y - 3, c));
    let x = r.x + 5;
    let mut y = r.y + 6;
    font.draw_as(ui.p, x, y, p.category, pal::ACCENT, Role::Body);
    let day = font.measure_as(&p.date, Role::Body);
    font.draw_as(ui.p, r.x + r.w - 6 - day, y, &p.date, pal::SHADE, Role::Body);
    y += font.line + 1;
    let lines = font.wrap_as(&p.text, r.w - 10, Role::Body);
    for (k, line) in lines.iter().take(2).enumerate() {
        let more = k == 1 && lines.len() > 2;
        let text = if more { fit(font, &format!("{line} ..."), r.w - 10) } else { line.clone() };
        font.draw_as(ui.p, x, y + k as i32 * font.line, &text, pal::INK, Role::Body);
    }
    // The reward with its coin, and where the work stands when it is not open.
    let ry = y + 2 * font.line;
    let mut sx = x;
    if p.reward > 0 {
        sx += pane::draw_money(ui.p, font, x, ry, p.reward, pal::INK) + 6;
    }
    if let Some(status) = &p.status {
        let room = (r.x + r.w - 6 - sx).max(0);
        font.draw_as(ui.p, sx, ry, &fit(font, status, room), pal::SHADE, Role::Body);
    }
    let foot = r.y + r.h - 14;
    match p.author {
        Some(a) => {
            portrait(ui.p, g, a, x, foot, 1);
            let name = fit(font, &author_label(g, font, a, r.w - 50), r.w - 56);
            font.draw_as(ui.p, x + 13, foot + 1, &name, pal::SHADE, Role::Body);
        }
        None => {
            font.draw_as(ui.p, x, foot + 1, "The town", pal::SHADE, Role::Body);
        }
    }
    // The marks, at the foot's right end: new, noted, read.
    let mut mx = r.x + r.w - 6;
    let mut mark = |ui: &mut pane::Ui, text: &str, back: u8, ink: u8| {
        let w = font.measure_as(text, Role::Body) + 4;
        mx -= w;
        ui.p.fill(Rect::new(mx, foot, w, 11), back);
        font.draw_as(ui.p, mx + 2, foot + 1, text, ink, Role::Body);
        mx -= 2;
    };
    if p.tracked {
        mark(ui, "TRK", pal::ACCENT, pal::PAPER);
    }
    if p.marked {
        mark(ui, "NEW", pal::ACCENT, pal::PAPER);
    } else if p.noted {
        mark(ui, "J", pal::SHADE, pal::PAPER);
    } else if p.read {
        mark(ui, "ok", pal::PAPER, pal::SHADE);
    }
}

/// A paper open in full over the cork: its words whole, who wrote it and when, what is offered,
/// and what the player has done with it.
pub(super) fn sheet(ui: &mut pane::Ui, g: &Game, font: &Font, l: &Layout, p: &Paper) -> Rect {
    let seed = g.sim.world().params.seed;
    let r = l.cork.inset(8);
    cell(1, seed ^ p.id as u64, r.w - 2, r.h - 2, |c| blit(ui.p, r.x, r.y, c));
    cell(3, seed ^ p.id as u64, 6, 6, |c| blit(ui.p, r.x + r.w / 2 - 3, r.y - 3, c));
    let inner = r.inset(10);
    let mut y = inner.y;
    font.draw_as(ui.p, inner.x, y, p.category, pal::ACCENT, Role::Heading);
    let day = font.measure_as(&p.date, Role::Body);
    font.draw_as(ui.p, inner.x + inner.w - day, y + 1, &p.date, pal::SHADE, Role::Body);
    y += font.line + 4;
    // Who wrote it.
    let text_x = inner.x + 26;
    match p.author {
        Some(a) => {
            portrait(ui.p, g, a, inner.x, y, 2);
            font.draw_as(ui.p, text_x, y + 2, "Posted by", pal::SHADE, Role::Body);
            let name = fit(font, &author_label(g, font, a, inner.w - 40), inner.w - 30);
            font.draw_as(ui.p, text_x, y + 2 + font.line, &name, pal::INK, Role::Body);
        }
        None => {
            font.draw_as(ui.p, inner.x, y + 2, "Posted by", pal::SHADE, Role::Body);
            font.draw_as(ui.p, inner.x, y + 2 + font.line, "the town", pal::INK, Role::Body);
        }
    }
    y += 24;
    ui.p.fill(Rect::new(inner.x, y, inner.w, 1), pal::SHADE);
    y += 5;
    let standing = g.standing(p);
    let room = ((inner.y + inner.h - y) / font.line - standing.len() as i32 - 1).max(1) as usize;
    let lines = font.wrap_as(&p.text, inner.w, Role::Body);
    for (k, line) in lines.iter().take(room).enumerate() {
        let last = k + 1 == room && lines.len() > room;
        let text = if last { fit(font, &format!("{line} ..."), inner.w) } else { line.clone() };
        font.draw_as(ui.p, inner.x, y + k as i32 * font.line, &text, pal::INK, Role::Body);
    }
    let mut y = inner.y + inner.h - standing.len() as i32 * font.line;
    for s in &standing {
        font.draw_as(ui.p, inner.x, y, s, pal::SHADE, Role::Body);
        y += font.line;
    }
    r
}
