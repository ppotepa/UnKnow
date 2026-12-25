//! The developer's view (packet 7G5): what the player cannot stand on, the player's feet,
//! each villager's route, the points of interaction, the person ids, the seed, the frame timings and
//! the counts of the people's poses.
//! Drawn only with `--dev` and the view on (key 0). The corner line of the rates (speeds.rs) is drawn
//! with `--dev` alone. The world's part (`draw`) is clipped to the world view and drawn before the
//! panels of the world, so no box covers a panel or the side; the top layer (`top`) is drawn last.
//! Ordinary play draws neither. Reads the game, never changes it.

use crate::game::{spot_of_tile, spot_on, Game};
use crate::view::project;
use kernel::PersonId;
use present::canvas::Canvas;
use present::palette as pal;
use present::ui;
use world::built::Cell;
use world::Pos;

/// The world part of the developer's view, in frame pixels: each point of the world comes to the frame through
/// `view::project`. Everything is drawn in a part of the canvas that is the world view, so nothing lies outside it.
pub(crate) fn draw(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    let mut c = c.part(v.x, v.y, v.w, v.h);
    let at = |spot| project::spot_px(g, spot, 0).map(|(x, y)| (x - v.x, y - v.y));
    // Collisions: a tile or a cell the player cannot stand on has a cross.
    let mut cross = |spot| {
        if let Some((x, y)) = at(spot) {
            c.fill(x - 2, y, 5, 1, pal::ACCENT);
            c.fill(x, y - 2, 1, 5, pal::ACCENT);
        }
    };
    if let Some(b) = g.building() {
        let level = g.floor.level();
        let r = b.level(level).map_or(world::built::Rect::new(0, 0, 0, 0), |l| l.cells);
        for y in r.y0..r.y1 {
            for x in r.x0..r.x1 {
                let cell = Cell::new(x, y);
                if !g.free_cell(level, cell) {
                    let (x, y) = cell.middle();
                    cross(spot_on(g.floor, x, y));
                }
            }
        }
    } else {
        let here = g.player_tile();
        for y in here.y - 16..=here.y + 16 {
            for x in here.x - 20..=here.x + 20 {
                if !g.standable(Pos::new(x, y)) {
                    cross(spot_of_tile(Pos::new(x, y)));
                }
            }
        }
    }
    if let Some((x, y)) = at(g.spot()) {
        c.outline(x - 4, y - 2, 9, 5, pal::ACCENT);
    }
    // Routes: the places each villager is walking through now, two pixels each, and their feet as
    // points of interaction with the person's id.
    for who in (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| g.with_player(p)) {
        for (_, x, y) in g.sim.route(who).into_iter().filter(|leg| leg.0 == g.floor.level()) {
            if let Some((x, y)) = at(spot_on(g.floor, x, y)) {
                c.fill(x - 1, y - 1, 2, 2, pal::INK);
            }
        }
        if let Some((x, y)) = at(g.spot_of(who)) {
            c.outline(x - 3, y - 3, 7, 7, pal::INK);
        }
        if let Some((x, y)) = project::head(g, who) {
            c.text(x - v.x - 4, y - v.y - 6, &who.0.to_string(), pal::INK, 1);
        }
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
    let seed = g.sim.world().params.seed;
    let n = g.sim.bodies().len();
    let walking = (0..n).filter(|&i| !g.sim.route(PersonId(i as u32)).is_empty()).count();
    // The timings are microseconds by the platform's clock, measured by the play loop (main.rs).
    // A picture is taken with no frame loop and no clock, so it shows "-" there.
    let (step, draw) = match g.frame_us {
        Some((step, draw)) => (step.to_string(), draw.to_string()),
        None => ("-".to_string(), "-".to_string()),
    };
    // whether the building of poses keeps up: with "stale" near zero it does
    let poses = faces::folk::tally();
    let body = [
        "developer view".to_string(),
        format!("seed {seed:#x}  people {n}"),
        format!("walk {walking}  tile {},{}", g.player_tile().x, g.player_tile().y),
        format!("step {step} us  draw {draw} us"),
        format!("poses {} wait {}", poses.kept, poses.waiting),
        format!("stale {} built {}", poses.stale, poses.built),
        "8 sim  7 player  6 anim  5 draw  0 view".to_string(),
    ];
    let (x, y, w, most) = room(g);
    let rows: Vec<String> = body.iter().flat_map(|l| ui::wrap(l, w - 16)).take(most).collect();
    ui::panel(c, x, y, w, 12 + 12 * rows.len() as i32);
    for (i, row) in rows.iter().enumerate() {
        c.text(x + 8, y + 6 + 12 * i as i32, row, pal::INK, 1);
    }
}

/// Where the developer's panel goes, its width and how many rows it may have. It stands below the corner line with a gap
/// of six pixels, narrow enough to stay left of the overlay's panel (view.rs) at 640 wide, where the world is 384 pixels;
/// it gives way to the small map beside it and ends above the strip of hints.
fn room(g: &Game) -> (i32, i32, i32, usize) {
    const WIDE: i32 = 176;
    let (x, y) = (0, 22);
    let w = match crate::minimap::covers(g) {
        Some((left, top, _, high)) if top + high > y && left < x + WIDE + 4 => (left - x - 4).max(40),
        _ => WIDE,
    };
    let foot = g.screen.world.y + g.screen.world.h - crate::hints::strip_height(g);
    (x, y, w, ((foot - y - 12) / 12).max(0) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_lies_clear_of_the_small_map_and_the_strip_of_hints() {
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        if !crate::minimap::shown(&g) {
            crate::minimap::toggle(&g);
        }
        for (w, h) in [(640, 480), (960, 540), (400, 200)] {
            g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, w, h).unwrap();
            let (x, y, wide, most) = room(&g);
            let bottom = y + 12 + 12 * most.min(10) as i32;
            let map = crate::minimap::covers(&g).expect("the small map");
            assert!(x + wide <= map.0 || map.1 + map.3 <= y || map.1 >= bottom, "{w}x{h}: {map:?}");
            assert!(bottom <= g.screen.world.y + g.screen.world.h - crate::hints::strip_height(&g), "{w}x{h}");
        }
        crate::minimap::toggle(&g);
    }
}
