//! The flat pictures over the world, in pixels of the frame: the notice board, the beasts, the ring round what can be
//! acted on, and the signs over heads. Farther ones are drawn first.

use super::*;
use crate::beasts;
use crate::game::spot_of_tile;

/// Draws them, with the origin of `c` at the corner of the frame.
pub(super) fn draw(c: &mut Canvas, g: &Game) {
    let v = g.screen.world;
    let mut c = c.part(v.x, v.y, v.w, v.h);
    let t = project::tile_px(g);
    if let Some((x, y)) = ring_point(g) {
        ring(&mut c, x - v.x, y - v.y, (t / 16).max(1));
    }
    if !g.indoors() {
        // The north-west corner of the square a flat picture of a tile is drawn in: its foot is the middle of the tile.
        let corner = |at| project::spot_px(g, spot_of_tile(at), 0).map(|(x, y)| (x - v.x - t / 2, y - v.y + t / 4 - t));
        let mut list: Vec<(i32, Option<usize>)> = vec![(g.board.at.y, None)];
        for (i, b) in g.beasts.iter().enumerate() {
            if b.alive || beasts::pose_of(g, i) == beasts::BeastPose::Dead {
                list.push((b.at.y, Some(i)));
            }
        }
        list.sort_by_key(|l| l.0);
        for (_, what) in list {
            match what {
                None => {
                    if let Some((x, y)) = corner(g.board.at) {
                        beasts::board_post(&mut c, x, y, t);
                    }
                }
                Some(i) => {
                    let b = &g.beasts[i];
                    if let Some((x, y)) = corner(b.at) {
                        let (kx, ky) = crate::combat::knock(g, i);
                        beasts::posed(&mut c, b.beast, beasts::pose_of(g, i), beasts::seed_of(g, i), x + kx, y + ky, t, g.anim + 31 * i as u64);
                    }
                }
            }
        }
    }
    signs(&mut c, g, t);
}

/// The signs over the heads of who is with the player.
fn signs(c: &mut Canvas, g: &Game, t: i32) {
    let v = g.screen.world;
    let mut people: Vec<PersonId> = (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| p != g.player && g.with_player(p)).collect();
    people.sort_by_key(|&p| (g.feet(p).1, p.0));
    for who in people {
        let heard = g.marks.iter().any(|m| m.0 == who);
        let Some((kind, eighths)) = track(who.0, kind_of(g.sim.tension(who).expression(), heard), g.anim) else { continue };
        let ((Some(rows), ink), Some((x, y))) = (sign_rows(kind), project::head(g, who)) else { continue };
        sign_box(c, x - v.x, y - v.y, (t / 16).max(1), rows, ink, pal::INK, eighths);
    }
}
