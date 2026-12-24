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

/// The world part of the developer's view, in frame pixels: each point of the world comes to the frame
/// through `on_frame`. Everything is drawn in a part of the canvas that is the world view, so nothing
/// lies outside it.
pub(crate) fn draw(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    let t = g.tile;
    let mut c = c.part(v.x, v.y, v.w, v.h);
    let at = |x: i32, y: i32| {
        let (fx, fy) = g.on_frame((x, y));
        (fx - v.x, fy - v.y)
    };
    let side = g.shown_size(t);
    // Collisions: a tile the player cannot stand on is outlined; the player's feet box is drawn.
    let ((cx, cy), seen) = (g.camera(), g.view());
    let (first_x, first_y) = (cx.div_euclid(t), cy.div_euclid(t));
    for ty in first_y..=first_y + seen.h / t + 1 {
        for tx in first_x..=first_x + seen.w / t + 1 {
            if !g.standable(Pos::new(tx, ty)) {
                let (x, y) = at(tx * t, ty * t);
                c.outline(x, y, side, side, pal::ACCENT);
            }
        }
    }
    let half = t / 4;
    let (x, y) = at(g.x - half, g.y - t / 4);
    c.outline(x, y, g.shown_size(2 * half), g.shown_size(t / 4), pal::ACCENT);
    // Routes: the tiles each villager is walking through now, two pixels each, and their feet as
    // points of interaction with the person's id.
    let n = g.sim.bodies().len();
    for i in 0..n {
        let who = PersonId(i as u32);
        for p in g.sim.route(who) {
            let (x, y) = at(p.x * t + t / 2, p.y * t + t / 2);
            c.fill(x - 1, y - 1, 2, 2, pal::INK);
        }
        let (fx, fy) = g.feet(who);
        let (x, y) = at(fx, fy);
        c.outline(x - 3, y - 3, 7, 7, pal::INK);
        c.text(x - 4, y - side - 6, &i.to_string(), pal::INK, 1);
    }
    // The point the action ring marks: the target in reach.
    if let Some((wx, wy)) = crate::view::ring_point(g) {
        let (x, y) = at(wx, wy);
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
