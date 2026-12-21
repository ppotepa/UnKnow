//! The cover of the world rect: for every pixel, what stands on it in the depth order, its height above its foot
//! and the world y of that foot. The light map reads it: a pixel of the ground has height 0. Each layer's silhouette
//! is replayed in the order `paint` draws, at the place `paint` draws it, so the last thing painted is the one kept.

use super::layers::{order, silhouette, Layer};
use art::CLEAR;

/// Per pixel of the world rect `v` (screen coordinates, row-major): the height above the foot of what is painted
/// there, 0 for ground; and the world y of that foot (for ground, the pixel's own world y).
pub(crate) struct Cover {
    // K10 field; the light map reads only `height` and `foot`.
    #[allow(dead_code)]
    pub v: pane::Rect,
    pub height: Vec<u16>,
    pub foot: Vec<i32>,
}

thread_local! {
    /// The buffers of the last cover dropped: a frame's cover is the size of the last one, so it is filled again
    /// rather than allocated, which keeps the pages it lies in.
    static SPARE: std::cell::RefCell<(Vec<u16>, Vec<i32>)> = Default::default();
}

impl Drop for Cover {
    fn drop(&mut self) {
        let (height, foot) = (std::mem::take(&mut self.height), std::mem::take(&mut self.foot));
        SPARE.with(|s| *s.borrow_mut() = (height, foot));
    }
}

/// The cover of `v` for the list `paint` draws with the camera `cam` at tile size `t`.
pub(crate) fn cover(list: &[Layer], cam: (i32, i32), v: pane::Rect, t: i32) -> Cover {
    let (w, h) = (v.w.max(0), v.h.max(0));
    let (wu, hu) = (w as usize, h as usize);
    let (mut height, mut foot) = SPARE.with(|s| std::mem::take(&mut *s.borrow_mut()));
    height.clear();
    height.resize(wu * hu, 0);
    foot.clear();
    foot.resize(wu * hu, 0);
    let mut out = Cover { v, height, foot };
    // Ground: each row's own world y, one fill per row.
    for row in 0..hu {
        out.foot[row * wu..(row + 1) * wu].fill(v.y + row as i32 + cam.1);
    }
    for i in order(list) {
        let l = &list[i];
        silhouette(l, t, |cell, (fx, fy)| {
            // The cell's top left corner on the screen, where `paint` puts it: the layer's x and base less the foot.
            let (ox, oy) = (l.x - cam.0 - fx, l.base - cam.1 - fy);
            let (j0, j1) = ((v.y - oy).max(0), (v.y + h - oy).min(cell.h));
            let (k0, k1) = ((v.x - ox).max(0), (v.x + w - ox).min(cell.w));
            if j0 >= j1 || k0 >= k1 {
                return;
            }
            let cw = cell.w as usize;
            let end = k1 as usize;
            for j in j0..j1 {
                let line = &cell.px[j as usize * cw..(j as usize + 1) * cw];
                let row = (oy + j - v.y) as usize * wu;
                let height = (fy - j).max(1).min(i32::from(u16::MAX)) as u16;
                // Only the runs of visible pixels are written, each as one fill.
                let mut k = k0 as usize;
                while k < end {
                    let Some(skip) = line[k..end].iter().position(|&p| p != CLEAR) else { break };
                    let start = k + skip;
                    let len = line[start..end].iter().take_while(|&&p| p != CLEAR).count();
                    let at = row + (ox + start as i32 - v.x) as usize;
                    out.height[at..at + len].fill(height);
                    out.foot[at..at + len].fill(l.base);
                    k = start + len;
                }
            }
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::layers::{paint, What};
    use present::canvas::Canvas;

    /// A small list of every kind of layer that paints a silhouette, with a figure's foot blob on the ground.
    fn list(g: &crate::game::Game) -> Vec<Layer> {
        let dress = crate::figures::Dress {
            who: crate::figures::of(g, g.player),
            seed: crate::figures::seed_of(g.player),
            facing: art::people::Facing::Down,
            step: 0,
        };
        vec![
            Layer { base: 32, rank: 0, x: 16, what: What::Tile(world::Tile::Rock, 0, 0, 16) },
            Layer { base: 80, rank: 3, x: 56, what: What::Person(dress, None) },
            Layer { base: 96, rank: 2, x: 32, what: What::Beast(overmind::Beast::Squirrel, crate::beasts::BeastPose::Idle, 0, 1) },
            Layer { base: 40, rank: 0, x: 80, what: What::Sprite(std::rc::Rc::new(art::Cell::filled(4, 6, 1)), 2, 3) },
        ]
    }

    #[test]
    fn the_cover_matches_what_paint_draws() {
        let t = 16;
        let g = crate::game::Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 32);
        let v = pane::Rect { x: 0, y: 0, w: 96, h: 96 };
        let mut frame = platform::Frame::new(96, 96);
        {
            let mut c = Canvas::new(&mut frame);
            c.clear(0);
            paint(&mut c, list(&g), (0, 0), t);
        }
        let cov = cover(&list(&g), (0, 0), v, t);
        let mut painted = 0;
        for (i, &p) in frame.pixels.iter().enumerate() {
            // Untouched pixels are not painted; the foot blob is the shadow index, drawn on the ground.
            if p == 0 || p == present::palette::SHADOW {
                continue;
            }
            painted += 1;
            assert!(cov.height[i] > 0, "pixel {i} is painted {p} but its cover is ground");
        }
        assert!(painted > 0, "the list paints something");
        assert!(cov.height.iter().any(|&h| h > 0), "the cover sees the standing things");
    }
}
