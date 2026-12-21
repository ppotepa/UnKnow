//! The "You" page of the book: the player's portrait in a chosen size, smaller and larger buttons, and what is
//! in hand and on the body. The portrait is drawn by the art crate at the size asked for, so the page blits it 1:1.

use super::*;
use std::cell::Cell;

/// The sizes of the portrait, in pixels, from which the page picks by an index.
pub const YOU_SIZES: [i32; 3] = [48, 72, 96];

/// What the page is given: the portrait already drawn at `YOU_SIZES[size]`, and the words under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct YouModel {
    pub portrait: Portrait,
    /// An index into `YOU_SIZES`.
    pub size: usize,
    /// "In hand: a spear.", "Worn on the body: a leather jerkin.", how the character is.
    pub lines: Vec<String>,
}

/// What a book is drawn with besides `Book`: item rows for the things page and the You page for the self tab.
/// `step` is set to -1 or +1 when the smaller or larger button was clicked in the frame (the caller reads it and
/// moves the size; a `Cell` so that the draw call stays `&`).
#[derive(Clone, Debug, Default)]
pub struct BookExtras {
    pub rows: Vec<ItemRow>,
    pub you: Option<YouModel>,
    pub step: Cell<i8>,
}

/// The size index one step from `size` (`step` -1 or +1), kept inside `YOU_SIZES`.
pub fn you_size_after(size: usize, step: i8) -> usize {
    (size as i32 + step as i32).clamp(0, YOU_SIZES.len() as i32 - 1) as usize
}

/// A small square button: pressed when `on`, only its mark when not. True when clicked.
fn pad(ui: &mut Ui, r: Rect, label: &str, on: bool) -> bool {
    if on {
        return ui.button(r, label);
    }
    let t = *ui.theme;
    ui.well(r);
    let w = ui.font.measure_as(label, Role::Body);
    ui.font.draw_as(ui.p, r.x + (r.w - w) / 2, r.y + (r.h - 8) / 2, label, t.faint, Role::Body);
    false
}

/// Draws the page in `a`; returns -1 or +1 when the smaller or larger button was clicked, else 0.
pub(super) fn you_page(ui: &mut Ui, a: Rect, m: &YouModel) -> i8 {
    let t = *ui.theme;
    let size = m.size.min(YOU_SIZES.len() - 1);
    let mut step = 0;
    let label = format!("Portrait {} px", YOU_SIZES[size]);
    ui.label(a.x + 2, a.y + 3, &label, t.faint);
    let plus = Rect::new(a.x + a.w - 15, a.y, 13, 13);
    let minus = Rect::new(plus.x - 15, a.y, 13, 13);
    if pad(ui, minus, "-", size > 0) {
        step = -1;
    }
    if pad(ui, plus, "+", size + 1 < YOU_SIZES.len()) {
        step = 1;
    }
    let mut y = a.y + 17;
    let p = &m.portrait;
    if p.w > 0 {
        let h = p.px.len() as i32 / p.w;
        let face = Rect::new(a.x + (a.w - p.w - 2) / 2, y, p.w + 2, h + 2);
        ui.p.fill(face, t.frame);
        ui.p.blit(face.x + 1, face.y + 1, p.w, &p.px, p.clear);
        ui.p.outline(face, t.frame_light);
        y += face.h + 4;
    }
    for l in &m.lines {
        for w in ui.font.wrap_as(l, a.w - 4, Role::Body) {
            ui.label(a.x + 2, y, &w, t.ink);
            y += ui.font.line;
        }
    }
    step
}
