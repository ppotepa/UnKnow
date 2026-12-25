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
    match zoom {
        1 => dst.copy_from_slice(&from[across..across + dst.len()]),
        2 => spread::<2>(dst, from, across),
        3 => spread::<3>(dst, from, across),
        _ => dst.iter_mut().enumerate().for_each(|(i, c)| *c = from[(across + i) / zoom]),
    }
}

/// `stretch` at a zoom known when built: the part of a block `dst` begins in, the whole blocks, the part it ends in.
fn spread<const Z: usize>(dst: &mut [u32], from: &[u32], across: usize) {
    let mut at = across / Z;
    let (head, rest) = dst.split_at_mut(((Z - across % Z) % Z).min(dst.len()));
    if !head.is_empty() {
        head.fill(from[at]);
        at += 1;
    }
    let (blocks, tail) = rest.as_chunks_mut::<Z>();
    for (block, &c) in blocks.iter_mut().zip(&from[at..]) {
        *block = [c; Z];
    }
    if !tail.is_empty() {
        tail.fill(from[at + blocks.len()]);
    }
}

/// A block of `N` colours for each pixel of `pixels`.
fn blocks<const N: usize>(dst: &mut [u32], pixels: &[u8], palette: &[u32; 256]) {
    for (block, &p) in dst.as_chunks_mut::<N>().0.iter_mut().zip(pixels) {
        *block = [palette[usize::from(p)]; N];
    }
}

/// What every band of a frame is put together from.
struct Join<'a> {
    palette: [u32; 256],
    world: Picture<'a>,
    /// The world's rectangle as far as it lies in the frame.
    columns: std::ops::Range<usize>,
    rows: std::ops::Range<usize>,
    vx: i32,
    vy: i32,
    w: usize,
    fine: usize,
    zoom: usize,
}

impl Join<'_> {
    /// The rows of pixels from `top` on, `pixels`, into their colours, `out`.
    fn band(&self, top: usize, pixels: &[u8], out: &mut [u32]) {
        let w = self.w;
        for (i, (row, out)) in pixels.chunks_exact(w).zip(out.chunks_exact_mut(w * self.fine * self.fine)).enumerate() {
            let y = top + i;
            if !self.rows.contains(&y) || self.columns.is_empty() {
                self.interface(row, out, 0, w);
                continue;
            }
            // Left of the world, the world's span in runs of holes and of the interface, right of it.
            let (left, right) = (self.columns.start, self.columns.end);
            self.interface(row, out, 0, left);
            let mut x = left;
            while x < right {
                let shut = row[x..right].iter().position(|&p| p != HOLE).map_or(right, |n| x + n);
                if shut > x {
                    self.holes(y, out, x, shut);
                }
                x = row[shut..right].iter().position(|&p| p == HOLE).map_or(right, |n| shut + n);
                self.interface(row, out, shut, x);
            }
            self.interface(row, out, right, w);
        }
    }

    /// The interface's pixels `from..to` of a row, each a block of its colour of the palette.
    fn interface(&self, row: &[u8], out: &mut [u32], from: usize, to: usize) {
        if from == to {
            return;
        }
        let (fine, wide) = (self.fine, self.w * self.fine);
        let span = from * fine..to * fine;
        // The first row of colours holds the blocks; the others of this row of pixels repeat it.
        let (first, rest) = out.split_at_mut(wide);
        let (dst, pixels) = (&mut first[span.clone()], &row[from..to]);
        match fine {
            1 => dst.iter_mut().zip(pixels).for_each(|(c, &p)| *c = self.palette[usize::from(p)]),
            2 => blocks::<2>(dst, pixels, &self.palette),
            3 => blocks::<3>(dst, pixels, &self.palette),
            _ => dst.chunks_exact_mut(fine).zip(pixels).for_each(|(block, &p)| block.fill(self.palette[usize::from(p)])),
        }
        for line in rest.chunks_exact_mut(wide) {
            line[span.clone()].copy_from_slice(&first[span.clone()]);
        }
    }

    /// The holes `from..to` of the row `y`, filled from the world's picture.
    fn holes(&self, y: usize, out: &mut [u32], from: usize, to: usize) {
        let (fine, zoom, world) = (self.fine, self.zoom, self.world);
        let span = from * fine..to * fine;
        let across = (from as i32 - self.vx) as usize * fine;
        // Only a row of the world has a place in the picture; a row above it has none.
        let down = (y as i32).saturating_sub(self.vy).max(0) as usize * fine;
        for (k, line) in out.chunks_exact_mut(self.w * fine).enumerate() {
            let source = &world.rgb[(down + k) / zoom * world.wide..][..world.wide];
            stretch(&mut line[span.clone()], source, across, zoom);
        }
    }
}

/// The whole picture into `frame.rgb`, `screen.fine` colours each way to a pixel of the frame: the interface in blocks of
/// the frame's palette, the world's picture in the holes, each of its points `zoom` colours wide. Each colour is
/// written once. The rows are split into bands over `threads` threads, this one among them.
pub(crate) fn finish(frame: &mut platform::Frame, world: Picture, screen: &crate::screen::Screen, zoom: i32, threads: usize) {
    let (fine, zoom) = (screen.fine.max(1) as usize, zoom.max(1) as usize);
    let (columns, rows) = inside(frame, screen.world);
    let (vx, vy) = (screen.world.x, screen.world.y);
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(frame.palette[i]));
    let w = frame.w;
    frame.fine = fine;
    let platform::Frame { pixels, rgb, .. } = frame;
    rgb.resize(pixels.len() * fine * fine, 0);
    let join = Join { palette, world, columns, rows, vx, vy, w, fine, zoom };
    let band = (pixels.len() / w).div_ceil(threads.max(1)).max(1);
    std::thread::scope(|scope| {
        let mut bands = pixels.chunks(band * w).zip(rgb.chunks_mut(band * w * fine * fine)).enumerate();
        let first = bands.next();
        for (n, (pixels, out)) in bands {
            let join = &join;
            scope.spawn(move || join.band(n * band, pixels, out));
        }
        if let Some((_, (pixels, out))) = first {
            join.band(0, pixels, out);
        }
    });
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
        finish(&mut frame, Picture { rgb: &[0x0012_3456; 8], wide: 4 }, &screen, 1, 2);
        assert!(frame.rgb[..12].iter().all(|&c| c == rgb32(frame.palette[0])), "{:?}", &frame.rgb[..12]);
        assert!(frame.rgb[12..].iter().all(|&c| c == 0x0012_3456));
    }

    /// The single loop `finish` had before it was split into bands, as the measure of its picture.
    fn finish_one(frame: &mut platform::Frame, world: Picture, screen: &crate::screen::Screen, zoom: i32) {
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
            let down = (y as i32).saturating_sub(vy).max(0) as usize * fine;
            for x in 0..w {
                let across = (x as i32 - vx).max(0) as usize * fine;
                for k in 0..fine {
                    for i in 0..fine {
                        out[k * wide + x * fine + i] = if open.contains(&x) && row[x] == HOLE {
                            world.rgb[(down + k) / zoom * world.wide + (across + i) / zoom]
                        } else {
                            palette[usize::from(row[x])]
                        };
                    }
                }
            }
        }
    }

    #[test]
    fn a_picture_joined_in_bands_is_the_one_of_the_single_loop() {
        let (w, h) = (37usize, 23usize);
        let rects = [pane::Rect::new(0, 0, 37, 23), pane::Rect::new(5, 0, 20, 14), pane::Rect::new(3, 7, 30, 11), pane::Rect::new(30, 18, 20, 20)];
        for (rect, fine) in rects.into_iter().flat_map(|r| [1, 2, 3].map(|f| (r, f))) {
            let mut screen = crate::screen::Screen::split();
            screen.world = rect;
            screen.fine = fine;
            // Every point of the world's picture has a colour of its own.
            let (wide, tall) = ((rect.w * fine) as usize, (rect.h * fine) as usize);
            let rgb: Vec<u32> = (0..wide * tall).map(|i| 0x0100_0000 + i as u32).collect();
            let mut frame = platform::Frame::new(w, h);
            // Runs of holes and of the interface of many lengths, inside the world and out of it.
            for (i, p) in frame.pixels.iter_mut().enumerate() {
                *p = if (i * i / 7 + i / 3) % 5 < 3 { HOLE } else { (i % 9) as u8 };
            }
            for zoom in [1, 2, 3] {
                let world = Picture { rgb: &rgb, wide };
                finish_one(&mut frame, world, &screen, zoom);
                let one = frame.rgb.clone();
                for threads in [1, 2, 7] {
                    frame.rgb.fill(0xFFFF_FFFF);
                    finish(&mut frame, world, &screen, zoom, threads);
                    assert!(frame.rgb == one, "world {},{} {}x{}, fine {fine}, zoom {zoom}, {threads} threads", rect.x, rect.y, rect.w, rect.h);
                }
            }
        }
    }
}
