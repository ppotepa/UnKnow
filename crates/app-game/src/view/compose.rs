//! The last step of a frame (decision 434): the picture of the world and over it the interface in the frame's own
//! palette, into the full-colour picture the window shows (`platform::Frame::rgb`).

use crate::game::Game;
use present::lighting::rgb32;
use present::palette as pal;

/// The index of a pixel of the frame nothing of the interface was drawn on: the world shows there. No colour has it (it
/// is `art::CLEAR`).
pub(crate) const HOLE: u8 = art::CLEAR;

/// The picture of the world: its points, 0x00RRGGBB each, and how many a row has.
#[derive(Clone, Copy)]
pub(crate) struct Picture<'a> {
    pub rgb: &'a [u32],
    pub wide: usize,
}

/// The sky of the game's weather and the season's number, as the palette reads them.
pub(crate) fn sky_of(g: &Game) -> (pal::Sky, u8) {
    let d = super::sky::day_of(g);
    (d.sky, d.number)
}

/// The columns and rows of `v` that lie in the frame.
fn inside(frame: &platform::Frame, v: pane::Rect) -> (std::ops::Range<usize>, std::ops::Range<usize>) {
    let (w, h) = (frame.w as i32, frame.h as i32);
    let cut = |a: i32, n: i32, most: i32| a.clamp(0, most) as usize..(a + n).clamp(0, most) as usize;
    (cut(v.x, v.w, w), cut(v.y, v.h, h))
}

/// Clears the world's rectangle of the frame for the interface: the world shows through until something is drawn there.
pub(crate) fn open(frame: &mut platform::Frame, v: pane::Rect) {
    let (columns, rows) = inside(frame, v);
    for y in rows {
        frame.pixels[y * frame.w..][columns.clone()].fill(HOLE);
    }
}

/// A row of the world's picture onto `dst`, each pixel `zoom` colours wide, from the colour `across` of the row.
fn stretch(dst: &mut [u32], from: &[u32], across: usize, zoom: usize) {
    if zoom == 1 {
        dst.copy_from_slice(&from[across..across + dst.len()]);
        return;
    }
    let mut at = across / zoom;
    let (head, rest) = dst.split_at_mut((zoom - across % zoom).min(dst.len()));
    head.fill(from[at]);
    for block in rest.chunks_mut(zoom) {
        at += 1;
        block.fill(from[at]);
    }
}

/// The whole picture into `frame.rgb`, `screen.fine` colours each way to a pixel of the frame: the interface in blocks of
/// the frame's palette, the world's picture in the holes, each of its points `zoom` colours wide. Each colour is
/// written once.
pub(crate) fn finish(frame: &mut platform::Frame, world: Picture, screen: &crate::screen::Screen, zoom: i32) {
    let (fine, zoom) = (screen.fine.max(1) as usize, zoom.max(1) as usize);
    let (columns, rows) = inside(frame, screen.world);
    let (vx, vy) = (screen.world.x, screen.world.y);
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(frame.palette[i]));
    let w = frame.w;
    frame.fine = fine;
    let platform::Frame { pixels, rgb, .. } = frame;
    rgb.resize(pixels.len() * fine * fine, 0);
    let wide = w * fine;
    for (y, (row, out)) in pixels.chunks_exact(w).zip(rgb.chunks_exact_mut(wide * fine)).enumerate() {
        let open = if rows.contains(&y) { columns.clone() } else { 0..0 };
        // Only a row of the world has a place in the picture; a row above it has none.
        let down = (y as i32).saturating_sub(vy).max(0) as usize * fine;
        let mut x = 0;
        while x < w {
            let hole = open.contains(&x) && row[x] == HOLE;
            let mut end = x + 1;
            while end < w && (open.contains(&end) && row[end] == HOLE) == hole {
                end += 1;
            }
            let span = x * fine..end * fine;
            if hole {
                let across = (x as i32 - vx) as usize * fine;
                for (k, line) in out.chunks_exact_mut(wide).enumerate() {
                    let from = &world.rgb[(down + k) / zoom * world.wide..][..world.wide];
                    stretch(&mut line[span.clone()], from, across, zoom);
                }
            } else {
                // The first row of colours holds the interface's blocks; the others of this row of pixels repeat it.
                let (first, rest) = out.split_at_mut(wide);
                for (block, &p) in first[span.clone()].chunks_exact_mut(fine).zip(row[x..end].iter()) {
                    block.fill(palette[usize::from(p)]);
                }
                for line in rest.chunks_exact_mut(wide) {
                    line[span.clone()].copy_from_slice(&first[span.clone()]);
                }
            }
            x = end;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_world_lower_than_the_frame_s_top_leaves_the_rows_above_it_to_the_interface() {
        let mut screen = crate::screen::Screen::split();
        screen.world = pane::Rect::new(0, 3, 4, 2);
        screen.fine = 1;
        let mut frame = platform::Frame::new(4, 5);
        open(&mut frame, screen.world);
        finish(&mut frame, Picture { rgb: &[0x0012_3456; 8], wide: 4 }, &screen, 1);
        assert!(frame.rgb[..12].iter().all(|&c| c == rgb32(frame.palette[0])), "{:?}", &frame.rgb[..12]);
        assert!(frame.rgb[12..].iter().all(|&c| c == 0x0012_3456));
    }
}
