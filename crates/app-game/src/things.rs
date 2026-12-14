//! Draws the player's own state: the inventory screen, and the small badge
//! with the player's face and tension shown beside a talk.

use crate::game::Game;
use crate::view::{face, figure, mark};
use platform::{SCREEN_H, SCREEN_W};
use present::canvas::Canvas;
use present::palette as pal;
use present::{sprite, ui};
use world::items::{Item, Kind};
use world::Skill;

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;

/// What an item does, in a few words.
fn does(item: Item) -> String {
    let e = item.effect();
    let what = match item.kind() {
        Kind::Weapon => format!("wield it: +{} to blows", e.attack),
        Kind::Armour => format!("wear it: -{} from blows", e.guard),
        Kind::Potion if e.calm > 0 => format!("drink it: tension -{}", e.calm),
        Kind::Potion | Kind::Food => format!("use it: health +{}", e.heal),
        Kind::Goods => "goods to sell".to_string(),
    };
    format!("{what}; worth about {} coins", item.base())
}

/// The player's face, with the sign of their tension, at the top left of a small panel.
pub fn player_badge(c: &mut Canvas, g: &Game, x: i32, y: i32) {
    ui::panel(c, x, y, 56, 64);
    c.fill(x + 3, y + 3, 50, 46, pal::GRASS);
    let expression = g.player_tension.expression();
    let f = figure(g.look, sim::Facing::Down, face(expression), 0);
    sprite::person(c, x + 28, y + 50, 2, &f);
    if let Some(rows) = mark(expression) {
        c.pattern(x + 42, y + 5, &rows[..], 8, 1, pal::INK);
    }
    c.text(x + 16, y + 52, "you", pal::INK, 1);
}

/// The full-screen list of what the player holds, with their face, tension, health and skills.
pub fn inventory(c: &mut Canvas, g: &Game) {
    let cursor = g.inv.unwrap_or(0);
    let held = g.soc.goods[g.player.index()];
    c.clear(pal::SHADE);
    ui::panel(c, 8, 8, W - 16, H - 16);
    c.text(24, 22, "Your things", pal::INK, 2);

    // The player, large, with the face of their tension.
    ui::panel(c, 24, 48, 136, 176);
    c.fill(27, 51, 130, 170, pal::GRASS);
    let expression = g.player_tension.expression();
    sprite::person(c, 92, 214, 7, &figure(g.look, sim::Facing::Down, face(expression), 0));
    if let Some(rows) = mark(expression) {
        ui::panel(c, 128, 54, 26, 26);
        c.pattern(133, 59, &rows[..], 8, 2, pal::INK);
    }
    let t = g.player_tension;
    ui::meter(c, 24, 232, "anxiety  ", t.anxiety.0);
    ui::meter(c, 24, 246, "irritab. ", t.irritability.0);
    ui::meter(c, 24, 260, "suspicion", t.suspicion.0);
    let health = g.soc.health[g.player.index()];
    ui::meter(c, 24, 274, "health   ", (health as u32 * 65535 / 100) as u16);
    let sheet = g.soc.people[g.player.index()].sheet;
    for (i, s) in Skill::ALL.iter().enumerate() {
        let name = ["read", "speak", "charm", "guile", "grit", "lore"][i];
        let (col, row) = (i as i32 % 2, i as i32 / 2);
        c.text(24 + col * 72, 294 + row * 12, &format!("{name} {}", sheet.skill(*s)), pal::INK, 1);
    }

    // Coins, what is in hand and on the back, and the list.
    let worn = |i: Option<Item>| i.map_or("nothing".to_string(), |i| i.name().to_string());
    c.text(180, 52, &format!("{} coins", held.coins), pal::INK, 2);
    c.text(180, 76, &format!("In hand: {}", worn(held.wielded)), pal::INK, 1);
    c.text(180, 90, &format!("Worn: {}", worn(held.worn)), pal::INK, 1);
    let rows = g.inventory();
    ui::panel(c, 172, 108, W - 196, 236);
    if rows.is_empty() {
        c.text(188, 120, "You carry nothing.", pal::INK, 2);
    }
    for (i, &(item, n)) in rows.iter().enumerate().take(10) {
        let y = 118 + i as i32 * 22;
        let on = held.wielded == Some(item) || held.worn == Some(item);
        let label = format!("{n} x {}{}", item.name(), if on { "  (on)" } else { "" });
        if i == cursor {
            c.fill(180, y - 2, W - 212, 19, pal::ACCENT);
            c.text(186, y, ">", pal::PAPER, 2);
        }
        c.text(206, y, &label, if i == cursor { pal::PAPER } else { pal::INK }, 2);
    }
    if let Some(&(item, _)) = rows.get(cursor) {
        let lines = ui::wrap(&does(item), W - 220);
        ui::panel(c, 172, 352, W - 196, 18 + lines.len() as i32 * 12);
        for (k, line) in lines.iter().enumerate() {
            c.text(184, 361 + k as i32 * 12, line, pal::INK, 1);
        }
    }
    c.text(24, H - 30, "Up/Down choose   Z use, wield or wear   Tab or X close", pal::SHADE, 1);
}
