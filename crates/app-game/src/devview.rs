//! The developer's view (packet 7G5): the collisions of the tiles in view and the player's feet box,
//! each villager's route, the points of interaction, the person ids, the seed and the frame timings.
//! Drawn only with `--dev` and the view on (key 0). The corner line of the rates (speeds.rs) is drawn
//! with `--dev` alone. Both are drawn last, over the hints and the side, so they read at any time.
//! Ordinary play draws neither. Reads the game, never changes it.

use crate::game::Game;
use kernel::PersonId;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use world::Pos;

/// The world part of the developer's view: `cam` is the camera's offset, as in `view::game`.
pub(crate) fn draw(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    let v = g.screen.world;
    let t = g.tile;
    // Collisions: a tile the player cannot stand on is outlined; the player's feet box is drawn.
    let (first_x, first_y) = ((cam.0 + v.x).div_euclid(t), (cam.1 + v.y).div_euclid(t));
    for ty in first_y..=first_y + v.h / t + 1 {
        for tx in first_x..=first_x + v.w / t + 1 {
            if !g.standable(Pos::new(tx, ty)) {
                c.outline(tx * t - cam.0, ty * t - cam.1, t, t, pal::ACCENT);
            }
        }
    }
    let half = t / 4;
    c.outline(g.x - half - cam.0, g.y - t / 4 - cam.1, 2 * half, t / 4, pal::ACCENT);
    // Routes: the tiles each villager is walking through now, and their feet as points of interaction.
    let n = g.sim.bodies().len();
    for i in 0..n {
        let who = PersonId(i as u32);
        for p in g.sim.route(who) {
            let (x, y) = (p.x * t + t / 2 - cam.0, p.y * t + t / 2 - cam.1);
            if (v.x..v.x + v.w).contains(&x) && (v.y..v.y + v.h).contains(&y) {
                c.fill(x - 2, y - 2, 4, 4, pal::PAPER);
            }
        }
        let (fx, fy) = g.feet(who);
        let (x, y) = (fx - cam.0, fy - cam.1);
        if (v.x..v.x + v.w).contains(&x) && (v.y..v.y + v.h).contains(&y) {
            c.outline(x - 3, y - 3, 7, 7, pal::INK);
            c.text(x - 4, y - t - 6, &i.to_string(), pal::INK, 1);
        }
    }
    // The point the action ring marks: the target in reach.
    if let Some((x, y)) = crate::view::ring_point(g) {
        c.outline(x - 5, y - 5, 11, 11, pal::ACCENT);
    }
}

/// The top layer of the developer's tools, drawn last over the whole frame: the corner line of the
/// rates (always with `--dev`) and, with the view on, a panel of seed, people, routes and timings.
pub(crate) fn top(c: &mut Canvas, g: &Game) {
    if !g.dev() {
        return;
    }
    let text = g.speeds().line();
    ui::panel(c, 0, 0, c.text_width(&text, 1) + 16, 16);
    c.text(8, 4, &text, pal::INK, 1);
    if !g.developer_view() {
        return;
    }
    let (x, y, w) = (0, 18, 300);
    ui::panel(c, x, y, w, 64);
    let seed = g.sim.world().params.seed;
    let n = g.sim.bodies().len();
    let walking = (0..n).filter(|&i| !g.sim.route(PersonId(i as u32)).is_empty()).count();
    let t = g.tile;
    c.text(x + 8, y + 6, &format!("developer view  seed {seed:#x}"), pal::INK, 1);
    c.text(x + 8, y + 18, &format!("people {n}  walking {walking}  player tile {},{}", g.x / t, g.y / t), pal::INK, 1);
    let (step, draw) = g.frame_us;
    c.text(x + 8, y + 30, &format!("frame: step {step} us, draw {draw} us"), pal::INK, 1);
    c.text(x + 8, y + 42, "8 sim  7 player  6 anim  5 draw  0 view", pal::INK, 1);
}
