//! The two drawn papers of the board screen: a card pinned to the cork and a sheet open in full.

use super::*;
use pane::ButtonStyle;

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

/// What the buttons inside an open paper met: a click on each, and the reason of the disabled one the
/// pointer is over, else the reason the paper cannot be taken up (shown when nothing is pointed at).
#[derive(Default)]
pub(super) struct SheetHit {
    pub accept: bool,
    pub decline: bool,
    pub track: bool,
    pub find: bool,
    pub why: Option<String>,
    pub default_why: Option<String>,
}

/// A paper open in full over the cork: its words whole, who wrote it and when, the reward, where the
/// author is to be found, what the player has done with it, and the buttons that act on it.
pub(super) fn sheet(ui: &mut pane::Ui, g: &Game, font: &Font, l: &Layout, p: &Paper, pointer: Pointer) -> (Rect, SheetHit) {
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
            let knows = if g.known.named(a) { "you know them" } else { "not met" };
            let name = fit(font, &format!("{} ({knows})", author_label(g, font, a, inner.w - 40)), inner.w - 30);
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
    // What is offered, and where the author is to be found.
    if p.reward > 0 {
        let w = pane::draw_money(ui.p, font, inner.x, y, p.reward, pal::INK);
        font.draw_as(ui.p, inner.x + w + 4, y, "reward", pal::SHADE, Role::Body);
        y += font.line + 2;
    }
    if let Some(place) = g.where_words(p) {
        let line = fit(font, &format!("Place: {place}"), inner.w);
        font.draw_as(ui.p, inner.x, y, &line, pal::INK, Role::Body);
        y += font.line + 2;
    }
    // The buttons at the foot, the standing above them, the words between.
    let can = g.board_can(p.note);
    let buttons = Rect::new(inner.x, inner.y + inner.h - BAR_H, inner.w, BAR_H);
    let standing = g.standing(p);
    let foot = buttons.y - standing.len() as i32 * font.line - 3;
    let room = ((foot - y) / font.line).max(1) as usize;
    let lines = font.wrap_as(&p.text, inner.w, Role::Body);
    for (k, line) in lines.iter().take(room).enumerate() {
        let last = k + 1 == room && lines.len() > room;
        let text = if last { fit(font, &format!("{line} ..."), inner.w) } else { line.clone() };
        font.draw_as(ui.p, inner.x, y + k as i32 * font.line, &text, pal::INK, Role::Body);
    }
    let mut sy = foot;
    for s in &standing {
        font.draw_as(ui.p, inner.x, sy, s, pal::SHADE, Role::Body);
        sy += font.line;
    }
    let mut hit = SheetHit { default_why: can.accept.clone().err(), ..SheetHit::default() };
    let track = if p.tracked { "Stop tracking" } else { "Track" };
    let acts = [
        ("Accept (T)", &can.accept, ButtonStyle::Primary),
        ("Decline", &can.decline, ButtonStyle::Quiet),
        (track, &can.track, ButtonStyle::Plain),
        ("Find author", &can.find, ButtonStyle::Quiet),
    ];
    let mut row = buttons;
    let each = (row.w - 3 * 4) / 4;
    for (k, (label, can, style)) in acts.into_iter().enumerate() {
        let b = row.take_left(each);
        row.take_left(4);
        let label = fit(font, label, b.w - 6);
        match can {
            Ok(()) => {
                if ui.button_styled(b, &label, style) {
                    match k {
                        0 => hit.accept = true,
                        1 => hit.decline = true,
                        2 => hit.track = true,
                        _ => hit.find = true,
                    }
                }
            }
            Err(why) => {
                ui.well(b);
                let w = font.measure_as(&label, Role::Body);
                font.draw_as(ui.p, b.x + (b.w - w) / 2, b.y + (b.h - 8) / 2, &label, ui.theme.faint, Role::Body);
                if b.contains(pointer.x, pointer.y) {
                    hit.why = Some(why.clone());
                }
            }
        }
    }
    (r, hit)
}
