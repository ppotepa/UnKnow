//! The lines offered at the talk box: chips above the input row, walked by Down and Up or clicked.

use pane::widgets::{composer_rows, CHIP_ROW};
use pane::{Font, Rect, Ui};

use super::{input_height, typing};
use crate::game::Game;

/// The height the offered lines take in a box `w` wide; none when nothing is offered.
pub(crate) fn chips_height(g: &Game, font: &Font, w: i32) -> i32 {
    if g.say.hints.is_empty() {
        return 0;
    }
    composer_rows(font, &g.say.hints, (w - 10).max(0)).len() as i32 * CHIP_ROW + 6
}

/// Each offered line with its number, its label and where it lies in `r`.
fn chip_rects(font: &Font, r: Rect, labels: &[String]) -> Vec<(usize, String, Rect)> {
    let mut out = Vec::new();
    for (row, chips) in composer_rows(font, labels, (r.w - 10).max(0)).into_iter().enumerate() {
        let mut x = r.x + 5;
        for (i, label, w) in chips {
            out.push((i, label, Rect::new(x, r.y + 4 + row as i32 * CHIP_ROW, w, 14)));
            x += w + 3;
        }
    }
    out
}

/// Draws the offered lines in `r`, the one now in the box marked.
pub(crate) fn draw_chips(ui: &mut Ui, r: Rect, g: &Game) {
    let old = ui.p.set_clip(r);
    let t = *ui.theme;
    let font = ui.font;
    ui.p.fill(r, t.paper);
    for (i, label, at) in chip_rects(font, r, &g.say.hints) {
        let chosen = g.say.hint == Some(i);
        ui.p.fill(at, if chosen { t.accent } else { t.frame });
        if !chosen {
            ui.p.fill(Rect::new(at.x + 1, at.y + 1, (at.w - 2).max(0), at.h - 2), t.paper_dark);
        }
        ui.label(at.x + 6, at.y + (at.h - font.line) / 2, &label, if chosen { t.on_accent } else { t.ink });
    }
    ui.p.set_clip(old);
}

/// The offered line at a frame pixel.
pub(crate) fn chip_at(g: &Game, x: i32, y: i32) -> Option<usize> {
    if !typing(g) {
        return None;
    }
    let area = super::super::chat_rect(g)?;
    let font = Font::proportional();
    let h = chips_height(g, &font, area.w);
    if h == 0 {
        return None;
    }
    // The chips lie where the chat draws them: over the note and the input row at the foot.
    let r = Rect::new(area.x, area.y + area.h - input_height(g, &font, area.w) - h, area.w, h);
    chip_rects(&font, r, &g.say.hints).into_iter().find(|c| c.2.contains(x, y)).map(|c| c.0)
}
