//! The flat pictures over the world, in pixels of the frame: the beasts, the farther ones first, and the ring round what
//! can be acted on.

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
        let mut list: Vec<usize> = (0..g.beasts.len()).filter(|&i| g.beasts[i].alive || beasts::pose_of(g, i) == beasts::BeastPose::Dead).collect();
        let down = |i: usize| g.turned.in_picture((g.beasts[i].at.x, g.beasts[i].at.y)).1;
        list.sort_by(|&a, &b| down(a).total_cmp(&down(b)));
        for i in list {
            let at = g.beasts[i].at;
            let Some((x, y, ..)) = project::flat_box(g, at) else { continue };
            // what stands nearer hides it: those pixels of it are put back as they were
            let around = (x - t / 2, y - t / 2, 2 * t, 2 * t);
            let under: Vec<(i32, i32, u8)> = (around.1..around.1 + around.3)
                .flat_map(|py| (around.0..around.0 + around.2).map(move |px| (px, py)))
                .filter(|&(px, py)| v.contains(px, py))
                .filter_map(|(px, py)| Some((px, py, c.at(px, py)?)))
                .collect();
            let (kx, ky) = crate::combat::knock(g, i);
            beasts::posed(&mut c, g.beasts[i].beast, beasts::pose_of(g, i), beasts::seed_of(g, i), x + kx, y + ky, t, g.anim + 31 * i as u64);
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
}
