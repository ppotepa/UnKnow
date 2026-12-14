//! A small portrait in a corner of the street, with a label, while the player
//! stands within reach of a person or a beast, before any key is pressed.

use crate::game::Game;
use present::canvas::Canvas;
use present::palette as pal;
use present::{sprite, ui};

/// Width and height of the corner panel.
const BOX: (i32, i32) = (104, 82);

/// The label under the portrait: how the player may call whoever is in reach.
pub fn label(g: &Game) -> Option<String> {
    if let Some(who) = g.nearest() {
        return Some(g.known.title(g.sim.world(), who));
    }
    g.beast_in_reach().map(|i| crate::beasts::title(g.beasts[i].beast).to_string())
}

/// Draws the corner portrait when someone or something is within reach and
/// nothing else is open.
pub fn corner(c: &mut Canvas, g: &Game) {
    if g.busy() {
        return;
    }
    let Some(text) = label(g) else { return };
    let v = g.screen.world;
    let (x, y) = (v.x + 4, v.y + 26);
    let lines = ui::wrap(&text, BOX.0 - 12);
    let h = BOX.1 + (lines.len() as i32 - 1).max(0) * 12;
    if y + h > v.y + v.h {
        return;
    }
    ui::panel(c, x, y, BOX.0, h);
    c.fill(x + 3, y + 3, BOX.0 - 6, 52, pal::GRASS);
    match g.nearest() {
        Some(who) => {
            let look = g.sim.world().person(who).look;
            let expression = g.sim.tension(who).expression();
            let f = crate::view::figure(look, sim::Facing::Down, crate::view::face(expression), 0);
            sprite::person(c, x + BOX.0 / 2, y + 50, 2, &f);
            if let Some(rows) = crate::view::mark(expression) {
                c.pattern(x + BOX.0 - 16, y + 6, &rows[..], 8, 1, pal::INK);
            }
        }
        None => {
            if let Some(i) = g.beast_in_reach() {
                crate::beasts::beast(c, g.beasts[i].beast, x + BOX.0 / 2 - 24, y + 10, 48, g.age);
            }
        }
    }
    for (k, line) in lines.iter().enumerate() {
        c.text(x + 6, y + 60 + k as i32 * 12, line, pal::INK, 1);
    }
}
