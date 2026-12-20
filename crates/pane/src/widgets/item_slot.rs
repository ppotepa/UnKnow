//! One square of a grid of goods: the item's icon, how many, and whether it is chosen.

use super::*;

/// What a slot shows. `icon` is the picture of the item (`IconId::Item(..)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub icon: crate::IconId,
    pub count: u16,
    /// Outlined in the accent colour.
    pub chosen: bool,
    /// Out of stock or not for sale: drawn in the faint ink.
    pub dim: bool,
}

/// What the pointer did to a slot. `rect` is the slot itself, for the caller to place a hover card beside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlotHit {
    pub rect: Rect,
    pub hovered: bool,
    pub clicked: bool,
}

/// The size of the icon a slot of this rectangle holds: 12 pixels when it fits with a margin, else 8.
pub fn slot_icon_size(r: Rect) -> u8 {
    if r.w >= 14 && r.h >= 14 {
        12
    } else {
        8
    }
}

/// Draws one slot and says whether the pointer is on it or clicked it. The icon is centred; the count (when more than one)
/// sits in the bottom right corner; nothing leaves `r`.
pub fn item_slot(ui: &mut Ui, r: Rect, s: &Slot) -> SlotHit {
    let hit = SlotHit { rect: r, hovered: ui.hovered(r), clicked: ui.clicked(r) };
    scope(ui, r, false, |ui| {
        let t = *ui.theme;
        let font = ui.font;
        ui.p.fill(r, t.paper_dark);
        if hit.hovered {
            ui.p.dither(r, t.frame_light);
        }
        ui.p.outline(r, t.frame);
        if s.chosen {
            ui.p.outline(r, t.accent);
            ui.p.outline(r.inset(1), t.accent);
        }
        let size = slot_icon_size(r);
        let (rim, fill) = if s.dim { (t.faint, t.faint) } else { (t.ink, t.accent) };
        let (x, y) = (r.x + (r.w - size as i32) / 2, r.y + (r.h - size as i32) / 2);
        crate::draw(ui.p, s.icon, x, y, size, 1, rim, fill);
        if s.count > 1 {
            let text = s.count.to_string();
            let w = font.measure_as(&text, Role::Body);
            let (tx, ty) = (r.x + r.w - w - 2, r.y + r.h - 9);
            ui.p.fill(Rect::new(tx - 1, ty, w + 2, 9), t.paper_dark);
            font.draw_as(ui.p, tx, ty, &text, if s.dim { t.faint } else { t.ink }, Role::Body);
        }
    });
    hit
}
