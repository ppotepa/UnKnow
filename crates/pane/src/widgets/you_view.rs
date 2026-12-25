//! The "You" page of the book: the player's portrait in a chosen size, smaller and larger buttons, and what is
//! in hand and on the body. The portrait is drawn at the size asked for, so the page blits it 1:1.

use super::*;
use std::cell::{Cell, RefCell};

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
    /// Show the face: the head and shoulders cropped from the portrait and drawn larger (`face_crop`).
    pub face: bool,
}

/// What a book is drawn with besides `Book`: item rows for the things page and the You page for the self tab.
/// `step` is set to -1 or +1 when the smaller or larger button was clicked in the frame (the caller reads it and
/// moves the size; a `Cell` so that the draw call stays `&`).
#[derive(Clone, Debug, Default)]
pub struct BookExtras {
    pub rows: Vec<ItemRow>,
    pub you: Option<YouModel>,
    pub step: Cell<i8>,
    /// Set when the Face button was clicked in the frame.
    pub face_flip: Cell<bool>,
    /// Where the draw put what answers a click.
    pub layout: RefCell<BookLayout>,
}

/// The size index one step from `size` (`step` -1 or +1), kept inside `YOU_SIZES`.
pub fn you_size_after(size: usize, step: i8) -> usize {
    (size as i32 + step as i32).clamp(0, YOU_SIZES.len() as i32 - 1) as usize
}

/// The face of a portrait: its head and shoulders (the middle two thirds across, the top two thirds down) enlarged
/// by a whole factor, 3 for the smallest size and 2 for the others; no new art, the pixels of `p` repeated.
pub fn face_crop(p: &Portrait, size: usize) -> Portrait {
    if p.w <= 0 {
        return p.clone();
    }
    let h = p.px.len() as i32 / p.w;
    let (cw, ch) = (p.w * 2 / 3, h * 2 / 3);
    let (x0, scale) = ((p.w - cw) / 2, if size == 0 { 3 } else { 2 });
    let mut px = Vec::with_capacity((cw * ch * scale * scale) as usize);
    for y in 0..ch * scale {
        for x in 0..cw * scale {
            px.push(p.px[((y / scale) * p.w + x0 + x / scale) as usize]);
        }
    }
    Portrait { w: cw * scale, px: px.into(), clear: p.clear }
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
pub(super) fn you_page(ui: &mut Ui, a: Rect, m: &YouModel, more: &[String], flip: &Cell<bool>, marked: &mut BookLayout) -> i8 {
    let t = *ui.theme;
    let size = m.size.min(YOU_SIZES.len() - 1);
    let mut step = 0;
    let face_on = m.face;
    let label = format!("Portrait {} px", YOU_SIZES[size]);
    ui.label(a.x + 2, a.y + 3, &label, t.faint);
    let lw = ui.font.measure_as(&label, Role::Body);
    let fb = Rect::new(a.x + 6 + lw, a.y, 30, 13);
    if fb.x + fb.w < a.x + a.w - 32 {
        marked.marks.push((fb, super::book_view::Mark::Face));
        if ui.button_styled(fb, if face_on { "Body" } else { "Face" }, crate::ButtonStyle::Quiet) {
            flip.set(true);
        }
    }
    let plus = Rect::new(a.x + a.w - 15, a.y, 13, 13);
    let minus = Rect::new(plus.x - 15, a.y, 13, 13);
    if size > 0 {
        marked.marks.push((minus, super::book_view::Mark::Step(-1)));
    }
    if size + 1 < YOU_SIZES.len() {
        marked.marks.push((plus, super::book_view::Mark::Step(1)));
    }
    if pad(ui, minus, "-", size > 0) {
        step = -1;
    }
    if pad(ui, plus, "+", size + 1 < YOU_SIZES.len()) {
        step = 1;
    }
    let top = a.y + 17;
    let cropped = if m.face { face_crop(&m.portrait, size) } else { Portrait::default() };
    let p = if m.face { &cropped } else { &m.portrait };
    // The words go beside the portrait when the page is wide enough for them, else under it.
    let beside = p.w > 0 && a.w >= p.w + 2 + 4 + 80;
    let mut y = top;
    let mut tx = a.x + 2;
    let mut tw = a.w - 4;
    if p.w > 0 {
        let h = p.px.len() as i32 / p.w;
        let face = Rect::new(if beside { a.x + 2 } else { a.x + (a.w - p.w - 2) / 2 }, top, p.w + 2, h + 2);
        ui.p.fill(face, t.frame);
        ui.p.blit(face.x + 1, face.y + 1, p.w, &p.px, p.clear);
        ui.p.outline(face, t.frame_light);
        if beside {
            tx = face.x + face.w + 4;
            tw = a.x + a.w - tx - 2;
        } else {
            y += face.h + 4;
        }
    }
    // The page's own lines, then the rest of the self page: whole lines only, and a count of those left out.
    let mut lines: Vec<String> = Vec::new();
    for l in m.lines.iter().chain(more) {
        lines.extend(ui.font.wrap_as(l, tw.max(8), Role::Body));
    }
    let line = ui.font.line;
    let room = ((a.y + a.h - y) / line).max(0) as usize;
    let shown = if lines.len() <= room { lines.len() } else { room.saturating_sub(1) };
    for l in lines.iter().take(shown) {
        ui.label(tx, y, l, t.ink);
        y += line;
    }
    if shown < lines.len() {
        ui.label(tx, y, &format!("+{} more", lines.len() - shown), t.faint);
    }
    step
}
