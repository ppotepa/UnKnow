//! The flat pictures over the world, in pixels of the frame: the notice board, the beasts, the ring round what can be
//! acted on, and the signs over heads. Farther ones are drawn first.

use super::*;
use crate::beasts;

/// Draws them into the frame.
pub(super) fn draw(c: &mut Canvas, g: &Game) {
    // the first thing laid over a new picture: what was found for the last one is let go
    g.bubble_cache.borrow_mut().clear();
    let t = project::tile_px(g);
    if let Some(goal) = ringed(g) {
        project::ring(g, goal, |x, y| c.pixel(x, y, pal::ACCENT));
    }
    let v = g.screen.world;
    let mut c = c.part(0, 0, v.x + v.w, v.y + v.h);
    if !g.indoors() {
        let mut list: Vec<(i32, Option<usize>)> = vec![(g.board.at.y, None)];
        for (i, b) in g.beasts.iter().enumerate() {
            if b.alive || beasts::pose_of(g, i) == beasts::BeastPose::Dead {
                list.push((b.at.y, Some(i)));
            }
        }
        list.sort_by_key(|l| l.0);
        for (_, what) in list {
            let at = what.map_or(g.board.at, |i| g.beasts[i].at);
            let Some((x, y, ..)) = project::flat_box(g, at) else { continue };
            // what stands nearer hides it: those pixels of it are put back as they were
            let around = (x - t / 2, y - t / 2, 2 * t, 2 * t);
            let under: Vec<(i32, i32, u8)> = (around.1..around.1 + around.3)
                .flat_map(|py| (around.0..around.0 + around.2).map(move |px| (px, py)))
                .filter(|&(px, py)| v.contains(px, py))
                .filter_map(|(px, py)| Some((px, py, c.at(px, py)?)))
                .collect();
            match what {
                None => beasts::board_post(&mut c, x, y, t),
                Some(i) => {
                    let (kx, ky) = crate::combat::knock(g, i);
                    beasts::posed(&mut c, g.beasts[i].beast, beasts::pose_of(g, i), beasts::seed_of(g, i), x + kx, y + ky, t, g.anim + 31 * i as u64);
                }
            }
            // only what the picture of it changed is asked about
            if let Some(behind) = project::behind(g, at) {
                for (px, py, was) in under {
                    if c.at(px, py) != Some(was) && behind(px, py) {
                        c.pixel(px, py, was);
                    }
                }
            }
        }
    }
    signs(&mut c, g, t);
}

/// How much of the frame the sign over a person's head takes, upwards from the head; nothing when they have none.
pub(crate) fn sign_height(g: &Game, who: PersonId) -> i32 {
    let u = (project::tile_px(g) / 16).max(1);
    let has = who != g.player && g.with_player(who) && !project::hidden(g, who) && kind_of(g.sim.tension(who).expression(), g.marks.iter().any(|m| m.0 == who)) != 0;
    if has { 9 * (8 * u + (2 * u).max(4)) / 8 } else { 0 }
}

/// The signs over the heads of who is with the player, but for who is hidden behind something.
fn signs(c: &mut Canvas, g: &Game, t: i32) {
    let mut people: Vec<PersonId> = (0..g.sim.bodies().len() as u32).map(PersonId).filter(|&p| p != g.player && g.with_player(p)).collect();
    people.sort_by_key(|&p| (g.feet(p).1, p.0));
    for who in people {
        let heard = g.marks.iter().any(|m| m.0 == who);
        let Some((kind, eighths)) = track(who.0, kind_of(g.sim.tension(who).expression(), heard), g.anim) else { continue };
        let ((Some(rows), ink), Some((x, y))) = (sign_rows(kind), project::head(g, who)) else { continue };
        if !project::hidden(g, who) {
            sign_box(c, x, y, (t / 16).max(1), rows, ink, pal::INK, eighths);
        }
    }
}
