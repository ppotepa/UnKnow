//! What the pointer is over: the thing under it gets a light outline and a
//! small label ("a grey-haired stranger in purple", "the board", "a door").
//! The same thing is what a click would walk to. Only drawn; no state changes.

use crate::game::Game;
use crate::pointer::Goal;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use world::PlaceKind;

/// The label of a thing under the pointer, and its outline (x, y, w, h) in world pixels.
pub fn under(g: &Game, goal: Goal) -> Option<(String, (i32, i32, i32, i32))> {
    let t = g.tile;
    let world = g.sim.world();
    match goal {
        Goal::Person(p) => {
            let (x, y) = g.feet(p);
            Some((g.known.face_label(world, p), (x - t / 2 + 2, y - t * 3 / 2, t - 4, t * 3 / 2 + 3)))
        }
        Goal::Beast(i) => {
            let b = g.beasts.get(i)?;
            Some((crate::beasts::title(b.beast).to_string(), (b.at.x * t, b.at.y * t, t, t)))
        }
        Goal::Door(id) => {
            let place = world.place(id);
            let label = if place.kind == PlaceKind::Home { "a door".to_string() } else { format!("the door of {}", place.name) };
            Some((label, (place.entry.x * t, place.entry.y * t, t, t)))
        }
        Goal::Board => Some(("the board".to_string(), (g.board.at.x * t, g.board.at.y * t, t, t))),
        Goal::Exit => {
            let at = g.room.as_ref()?.door_tile();
            Some(("the way out".to_string(), (at.x * t, at.y * t, t, t)))
        }
        Goal::Tile(_) => None,
    }
}

/// Draws the outline and the label of what lies under the pointer, when nothing is open.
pub fn draw(c: &mut Canvas, g: &Game) {
    if g.busy() {
        return;
    }
    let (px, py) = (g.pointer.x, g.pointer.y);
    let (cx, cy) = g.camera();
    let Some((wx, wy)) = g.to_world(px, py) else { return };
    let Some((label, (x, y, w, h))) = under(g, g.hit(wx, wy)) else { return };
    let (x, y) = (x - cx, y - cy);
    c.outline(x - 1, y - 1, w + 2, h + 2, pal::INK);
    c.outline(x, y, w, h, pal::PAPER);
    let width = c.text_width(&label, 1) + 12;
    let (lx, ly) = label_at(g.screen.world, px, py, width);
    ui::panel(c, lx, ly, width, 16);
    c.text(lx + 6, ly + 4, &label, pal::INK, 1);
}

/// Where the label of a thing under the pointer at (px, py) stands, kept inside the world.
pub(crate) fn label_at(v: pane::Rect, px: i32, py: i32, width: i32) -> (i32, i32) {
    let lx = (px + 14).clamp(v.x + 2, (v.x + v.w - width - 2).max(v.x + 2));
    let ly = (py + 16).clamp(v.y + 2, (v.y + v.h - 22).max(v.y + 2));
    (lx, ly)
}
