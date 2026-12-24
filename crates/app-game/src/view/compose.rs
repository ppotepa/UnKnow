//! The last step of a frame (decisions 349, 434): the world, drawn in the colours of its materials, times the light of
//! the frame (view/lightmap.rs), and over it the interface in the frame's own palette, into the full-colour picture the
//! window shows (`platform::Frame::rgb`).

use super::lightmap::{LightMap, LEVEL, LIT};
use crate::game::Game;
use present::lighting::{albedo, lit as lit_colour, rgb32};
use present::palette as pal;

/// The index of a pixel of the frame nothing of the interface was drawn on: the world shows there. No colour has it (it
/// is `art::CLEAR`).
pub(crate) const HOLE: u8 = art::CLEAR;

thread_local! {
    /// The day colours of the world for the last sky and season.
    static ALBEDO: std::cell::RefCell<Option<((u8, u8), [platform::Rgb; 256])>> = const { std::cell::RefCell::new(None) };
    /// The buffer of the last scene's indices, for the next.
    static SCENE: std::cell::Cell<Vec<u8>> = const { std::cell::Cell::new(Vec::new()) };
}

/// The kept buffer a scene's indices are read into (`scene::snapshot`); `light` gives it back.
pub(crate) fn spare() -> Vec<u8> {
    SCENE.take()
}

/// The sky of the game's weather and the season's number, as the palette reads them.
pub(crate) fn sky_of(g: &Game) -> (pal::Sky, u8) {
    let sky = match g.sim.weather() {
        sim::weather::Weather::Clear => pal::Sky::Clear,
        sim::weather::Weather::Cloudy => pal::Sky::Cloudy,
        sim::weather::Weather::Rain => pal::Sky::Rain,
        sim::weather::Weather::Snow => pal::Sky::Snow,
        sim::weather::Weather::Fog => pal::Sky::Fog,
    };
    let season = match g.sim.now().season() {
        kernel::time::Season::Spring => 0,
        kernel::time::Season::Summer => 1,
        kernel::time::Season::Autumn => 2,
        kernel::time::Season::Winter => 3,
    };
    (sky, season)
}

fn colours(g: &Game) -> [platform::Rgb; 256] {
    let (sky, season) = sky_of(g);
    let key = (sky as u8, season);
    ALBEDO.with(|a| {
        let mut a = a.borrow_mut();
        match &*a {
            Some((k, c)) if *k == key => *c,
            _ => {
                let c = albedo(sky, season);
                *a = Some((key, c));
                c
            }
        }
    })
}

/// The colours of the world's picture into `world.rgb`: a pixel still as the scene left it (`scene`, its indices before
/// the marks) takes its day colour under the light of its code, a mark over it the palette. An index that glows (a lit
/// window, fire) keeps its own colour under any light. The rows are shared out among threads (`view/bands.rs`).
pub(crate) fn light(g: &Game, world: &mut platform::Frame, scene: Vec<u8>, map: &LightMap) {
    mark(Mark::LightIn);
    let albedo = colours(g);
    let glow: [bool; 256] = std::array::from_fn(|i| pal::emissive(pal::base(i as u8)));
    // The colour of each code and index, made once a frame: five codes of 256 indices.
    let mut table = Vec::with_capacity(5 * 256);
    for level in map.level {
        for b in 0..256 {
            table.push(if glow[b] { rgb32(albedo[b]) } else { lit_colour(albedo[b], level) });
        }
    }
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(world.palette[i]));
    // The same by level and index, 256 to a level: a code is at most 7, so no look up can miss.
    let mut by_code = [0u32; 8 * 256];
    by_code[..table.len()].copy_from_slice(&table);
    let w = world.w;
    let platform::Frame { pixels, rgb, .. } = world;
    rgb.resize(pixels.len(), 0);
    let mut rest = &mut rgb[..];
    let bands = super::bands::rows((pixels.len() / w.max(1)) as i32).into_iter().map(|rows| {
        let (band, others) = std::mem::take(&mut rest).split_at_mut((rows.end - rows.start) as usize * w);
        rest = others;
        (rows.start as usize, band)
    });
    super::bands::each(bands.collect(), |(top, band): (usize, &mut [u32])| {
        for (y, dst) in (top..).zip(band.chunks_exact_mut(w)) {
            let row = y * w..(y + 1) * w;
            let from = pixels[row.clone()].iter().zip(&scene[row.clone()]).zip(&map.code[row]);
            for (x, (d, ((&p, &b), &c))) in dst.iter_mut().zip(from).enumerate() {
                *d = if p != b {
                    palette[usize::from(p)]
                } else if c & LIT == 0 {
                    by_code[usize::from(c & LEVEL) << 8 | usize::from(b)]
                } else if glow[usize::from(b)] {
                    rgb32(albedo[usize::from(b)])
                } else {
                    lit_colour(albedo[usize::from(b)], map.level[usize::from(c & LEVEL)].add(map.lamp_at(x as i32, y as i32)))
                };
            }
        }
    });
    SCENE.set(scene);
    mark(Mark::LightOut);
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
/// the frame's palette, the world (`world.rgb`) in the holes, each of its pixels `zoom` colours wide. The holes of
/// `frame.pixels` take the index of the world's pixel in their corner, so the indexed frame is whole too. Each colour of
/// the picture is written once.
pub(crate) fn finish(frame: &mut platform::Frame, world: &platform::Frame, screen: &crate::screen::Screen, zoom: i32) {
    mark(Mark::FinishIn);
    let (fine, zoom) = (screen.fine.max(1) as usize, zoom.max(1) as usize);
    let (columns, rows) = inside(frame, screen.world);
    let (vx, vy) = (screen.world.x, screen.world.y);
    let palette: [u32; 256] = std::array::from_fn(|i| rgb32(frame.palette[i]));
    let w = frame.w;
    frame.fine = fine;
    let platform::Frame { pixels, rgb, .. } = frame;
    rgb.resize(pixels.len() * fine * fine, 0);
    let wide = w * fine;
    for (y, (row, out)) in pixels.chunks_exact_mut(w).zip(rgb.chunks_exact_mut(wide * fine)).enumerate() {
        let open = if rows.contains(&y) { columns.clone() } else { 0..0 };
        let down = (y as i32 - vy) as usize * fine;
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
                    let from = &world.rgb[(down + k) / zoom * world.w..][..world.w];
                    stretch(&mut line[span.clone()], from, across, zoom);
                }
                let from = &world.pixels[down / zoom * world.w..][..world.w];
                if zoom == 1 {
                    for (p, &under) in row[x..end].iter_mut().zip(from[across..].iter().step_by(fine)) {
                        *p = under;
                    }
                } else {
                    for (i, p) in row[x..end].iter_mut().enumerate() {
                        *p = from[(across + i * fine) / zoom];
                    }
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
    mark(Mark::FinishOut);
}

/// A point of a frame's drawing that the benchmark times (`draw_bench.rs`): where the light map, the light on the
/// world and the last step begin and end.
#[derive(Clone, Copy)]
pub(crate) enum Mark {
    MapIn,
    MapOut,
    LightIn,
    LightOut,
    FinishIn,
    FinishOut,
}

/// Notes the time of a point, in a test build.
#[cfg_attr(not(test), allow(unused_variables))]
pub(crate) fn mark(at: Mark) {
    #[cfg(test)]
    MARKS.with(|m| m.borrow_mut()[at as usize] = Some(std::time::Instant::now()));
}

#[cfg(test)]
thread_local! {
    static MARKS: std::cell::RefCell<[Option<std::time::Instant>; 6]> = const { std::cell::RefCell::new([None; 6]) };
}

/// The times of the last frame's points, in the order of `Mark`.
#[cfg(test)]
pub(crate) fn marks() -> [std::time::Instant; 6] {
    let now = std::time::Instant::now();
    MARKS.with(|m| m.borrow().map(|at| at.unwrap_or(now)))
}

#[cfg(test)]
mod tests {
    use crate::game::Game;
    use crate::room::Room;
    use crate::screen::{Screen, TABLE};

    /// The picture of the game at `w` by `h` frame pixels once all of it is drawn: the frame's counter runs on to
    /// `anim`, so that what waits for a later frame (a new tree, a lamp's shadows, a pose) has had it.
    fn settled(g: &mut Game, (w, h): (i32, i32), anim: u64) -> Vec<u32> {
        g.screen = Screen::from_table_at(TABLE, w, h).unwrap().finer(1);
        let mut frame = platform::Frame::new(w as usize, h as usize);
        for k in (0..30).rev() {
            g.anim = anim - k;
            crate::view::frame(&mut frame, g);
        }
        frame.rgb
    }

    /// Drops every buffer kept from one frame to the next.
    fn forget(g: &mut Game) {
        g.world_frame = None;
        super::super::cover::forget();
        super::super::lightmap::forget();
        super::super::shadows::forget();
    }

    #[test]
    fn kept_buffers_leave_no_trace_of_another_scene() {
        const SIZE: (i32, i32) = (640, 360);
        // 22:00 with the lamps lit, so that every kept buffer is in use.
        let mut g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() }, 64);
        g.sim.advance(16 * 3600);
        let _ = settled(&mut g, SIZE, 100);
        let outside = (g.x, g.y);
        let home = g.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Home).map(|p| p.id).expect("a home");
        let room = Room::lay(g.sim.world(), home);
        (g.x, g.y) = (room.door * g.tile + g.tile / 2, (room.h - 2) * g.tile + g.tile * 3 / 4);
        g.room = Some(room);
        let _ = settled(&mut g, SIZE, 200);
        g.room = None;
        (g.x, g.y) = outside;
        let _ = settled(&mut g, (960, 540), 300);
        let reused = settled(&mut g, SIZE, 400);
        forget(&mut g);
        let mut frame = platform::Frame::new(SIZE.0 as usize, SIZE.1 as usize);
        crate::view::frame(&mut frame, &mut g);
        let differ = frame.rgb.iter().zip(&reused).filter(|(a, b)| a != b).count();
        assert_eq!((frame.rgb.len(), differ), (reused.len(), 0), "colours that differ");
    }
}
