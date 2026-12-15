//! The developer's view (packet 7G5): the collisions of the tiles in view and the player's feet box,
//! each villager's route, the points of interaction, the person ids, the seed and the frame timings.
//! Drawn only with `--dev` and the view on (key 0). The corner line of the rates (speeds.rs) is drawn
//! with `--dev` alone. The world's part (`draw`) is clipped to the world view and drawn before the
//! panels of the world, so no box covers a panel or the side; the top layer (`top`) is drawn last.
//! Ordinary play draws neither. Reads the game, never changes it.

use crate::game::Game;
use kernel::PersonId;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use world::Pos;

/// The world part of the developer's view: `cam` is the camera's offset, as in `view::game`.
/// Everything is drawn in a part of the canvas that is the world view, so nothing lies outside it.
pub(crate) fn draw(c: &mut Canvas, g: &Game, cam: (i32, i32)) {
    let v = g.screen.world;
    let t = g.tile;
    let mut c = c.part(v.x, v.y, v.w, v.h);
    // The frame's points are moved into the part by the world's corner.
    let (ox, oy) = (v.x + cam.0, v.y + cam.1);
    // Collisions: a tile the player cannot stand on is outlined; the player's feet box is drawn.
    let (first_x, first_y) = ((cam.0 + v.x).div_euclid(t), (cam.1 + v.y).div_euclid(t));
    for ty in first_y..=first_y + v.h / t + 1 {
        for tx in first_x..=first_x + v.w / t + 1 {
            if !g.standable(Pos::new(tx, ty)) {
                c.outline(tx * t - ox, ty * t - oy, t, t, pal::ACCENT);
            }
        }
    }
    let half = t / 4;
    c.outline(g.x - half - ox, g.y - t / 4 - oy, 2 * half, t / 4, pal::ACCENT);
    // Routes: the tiles each villager is walking through now, two pixels each, and their feet as
    // points of interaction with the person's id.
    let n = g.sim.bodies().len();
    for i in 0..n {
        let who = PersonId(i as u32);
        for p in g.sim.route(who) {
            let (x, y) = (p.x * t + t / 2 - ox, p.y * t + t / 2 - oy);
            c.fill(x - 1, y - 1, 2, 2, pal::INK);
        }
        let (fx, fy) = g.feet(who);
        let (x, y) = (fx - ox, fy - oy);
        c.outline(x - 3, y - 3, 7, 7, pal::INK);
        c.text(x - 4, y - t - 6, &i.to_string(), pal::INK, 1);
    }
    // The point the action ring marks: the target in reach (frame pixels, as `ring_point` gives).
    if let Some((x, y)) = crate::view::ring_point(g) {
        c.outline(x - v.x - 5, y - v.y - 5, 11, 11, pal::ACCENT);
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
    // Below the corner line with a gap of six pixels, and narrow: it stays left of the overlay's panel
    // (view.rs) at 640 wide, where the world is 384 pixels.
    let (x, y) = (0, 22);
    let seed = g.sim.world().params.seed;
    let n = g.sim.bodies().len();
    let walking = (0..n).filter(|&i| !g.sim.route(PersonId(i as u32)).is_empty()).count();
    let t = g.tile;
    // The timings are microseconds by the platform's clock, measured by the play loop (main.rs).
    // A picture is taken with no frame loop and no clock, so it shows "-" there.
    let (step, draw) = match g.frame_us {
        Some((step, draw)) => (step.to_string(), draw.to_string()),
        None => ("-".to_string(), "-".to_string()),
    };
    let body = [
        "developer view".to_string(),
        format!("seed {seed:#x}  people {n}"),
        format!("walk {walking}  tile {},{}", g.x / t, g.y / t),
        format!("step {step} us  draw {draw} us"),
        "8 sim  7 player  6 anim  5 draw  0 view".to_string(),
    ];
    let rows: Vec<String> = body.iter().flat_map(|l| ui::wrap(l, 160)).collect();
    ui::panel(c, x, y, 176, 12 + 12 * rows.len() as i32);
    for (i, row) in rows.iter().enumerate() {
        c.text(x + 8, y + 6 + 12 * i as i32, row, pal::INK, 1);
    }
}
