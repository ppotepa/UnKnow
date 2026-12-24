//! The weather over the scene: rain, snow and fog, the smoke of the chimneys and the leaves of
//! autumn. It is drawn over the world after the scene, from the sky, the season, the world's seed
//! and the frame counter alone, so the same frame draws the same weather (integers only). Rain falls
//! on the screen; snow, leaves, smoke and fog are fixed to the world and scroll with the camera.
//! At most `MAX_PARTICLES` particles a frame. Every size, step and speed is in units of `Scene::unit`, which
//! follows the tile.

use crate::game::Game;
use art::particles::{mix, wrap_track};
use pane::Rect;
use present::canvas::Canvas;
use present::palette as pal;
use sim::weather::Weather;
use std::ops::RangeInclusive;

/// The most particles drawn in one frame.
pub const MAX_PARTICLES: u32 = 400;
/// The side of the squares of the world in which snow and leaves are placed, in units.
const BLOCK: i32 = 96;
/// The sway of snow and leaves across a frame, in units, over eight steps.
const SWAY: [i32; 8] = [0, 1, 2, 1, 0, -1, -2, -1];

/// What the weather is drawn from.
pub struct Scene<'a> {
    pub sky: Weather,
    pub autumn: bool,
    pub seed: u64,
    pub frame: u64,
    /// The rectangle of the canvas that the world fills.
    pub view: Rect,
    /// Where the camera stands: a world pixel (x, y) is drawn at (x - cam.0, y - cam.1).
    pub cam: (i32, i32),
    /// The chimney tops that smoke, in world pixels.
    pub chimneys: &'a [(i32, i32)],
    /// The size of a tile, in pixels.
    pub tile: i32,
}

impl Scene<'_> {
    /// The pixels of one unit of the weather: one at a tile of 32.
    fn unit(&self) -> i32 {
        (self.tile / 32).max(1)
    }
}

/// Draws the weather of the game over the view `v`. `cam` and `chimneys` are as the view has them.
pub(super) fn weather(c: &mut Canvas<'_>, g: &Game, v: Rect, cam: (i32, i32), chimneys: &[(i32, i32)]) {
    let scene = Scene {
        sky: g.sim.weather(),
        autumn: matches!(g.sim.now().season(), kernel::time::Season::Autumn),
        seed: g.sim.world().params.seed,
        frame: g.anim,
        view: v,
        cam,
        chimneys,
        tile: g.tile,
    };
    draw(c, &scene);
}

/// Draws the weather of a scene, and returns how many particles it drew. Fog is a dither over the
/// whole view and is not counted. Clear and cloudy skies draw nothing but the smoke and the leaves.
pub fn draw(c: &mut Canvas<'_>, s: &Scene) -> u32 {
    let mut n = 0;
    smoke(c, s, &mut n);
    if s.autumn {
        leaves(c, s, &mut n);
    }
    match s.sky {
        Weather::Rain => rain(c, s, &mut n),
        Weather::Snow => snow(c, s, &mut n),
        Weather::Fog => fog(c, s),
        Weather::Clear | Weather::Cloudy => {}
    }
    n
}

/// Takes one particle from the frame's budget; false when the budget is spent.
fn take(n: &mut u32) -> bool {
    if *n >= MAX_PARTICLES {
        return false;
    }
    *n += 1;
    true
}

/// Draws a pixel at a canvas position, if the view holds it.
fn plot(c: &mut Canvas<'_>, s: &Scene, x: i32, y: i32, color: u8) {
    if s.view.contains(x, y) {
        c.pixel(x, y, color);
    }
}

/// Draws a square of one unit with its top left at (x, y), where the view holds it.
fn dot(c: &mut Canvas<'_>, s: &Scene, x: i32, y: i32, color: u8) {
    let (k, v) = (s.unit(), s.view);
    let (x0, y0, x1, y1) = (x.max(v.x), y.max(v.y), (x + k).min(v.x + v.w), (y + k).min(v.y + v.h));
    c.fill(x0, y0, x1 - x0, y1 - y0, color);
}

/// The blocks of the world that the view shows, as ranges of block coordinates.
fn blocks(s: &Scene) -> (RangeInclusive<i32>, RangeInclusive<i32>) {
    let (x0, y0) = (s.cam.0 + s.view.x, s.cam.1 + s.view.y);
    let (x1, y1) = (x0 + s.view.w - 1, y0 + s.view.h - 1);
    let b = BLOCK * s.unit();
    (x0.div_euclid(b)..=x1.div_euclid(b), y0.div_euclid(b)..=y1.div_euclid(b))
}

/// The seed of one block of the world.
fn block_seed(seed: u64, bx: i32, by: i32) -> u64 {
    mix(seed, (i64::from(bx) as u64) ^ ((i64::from(by) as u64) << 32), 5)
}

/// Smoke: from each chimney top three puffs that rise, widen and drift, fixed to the world.
fn smoke(c: &mut Canvas<'_>, s: &Scene, n: &mut u32) {
    for &(cx, cy) in s.chimneys {
        let phase = mix(s.seed, (i64::from(cx) as u64) << 20 ^ (i64::from(cy) as u64), 9);
        for i in 0..3u64 {
            if !take(n) {
                return;
            }
            // The age of the puff in frames of the loop: it rises for 36 steps, then starts again.
            let age = ((s.frame / 4 + phase % 36 + i * 12) % 36) as i32;
            let drift = ((phase >> (i * 3)) % 5) as i32 - 2;
            let k = s.unit();
            let (x, y) = (cx - s.cam.0 + drift * age / 12 * k, cy - s.cam.1 - age * 2 * k);
            disc(c, s, x, y, (1 + age / 9) * k, pal::FIRE + 3);
        }
    }
}

/// Draws a filled disc of radius `r` on the canvas.
fn disc(c: &mut Canvas<'_>, s: &Scene, x: i32, y: i32, r: i32, color: u8) {
    for dy in -r..=r {
        for dx in -r..=r {
            if dx * dx + dy * dy <= r * r {
                plot(c, s, x + dx, y + dy, color);
            }
        }
    }
}

/// Autumn leaves: about one block in three has a leaf that falls slowly and sways.
fn leaves(c: &mut Canvas<'_>, s: &Scene, n: &mut u32) {
    let (xs, ys) = blocks(s);
    for by in ys {
        for bx in xs.clone() {
            let seed = block_seed(s.seed, bx, by);
            if seed % 3 != 0 {
                continue;
            }
            if !take(n) {
                return;
            }
            let (k, b) = (s.unit(), BLOCK * s.unit());
            let (lx, ly) = wrap_track(seed, 3, s.frame / 6, b, b, 0, k);
            let sway = SWAY[((s.frame / 10) as usize + seed as usize) % 8] * k;
            let (x, y) = (bx * b + lx + sway - s.cam.0, by * b + ly - s.cam.1);
            let colour = if seed & 4 == 0 { pal::LEAF_AUTUMN } else { pal::LEAF_AUTUMN + 1 };
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                dot(c, s, x + dx * k, y + dy * k, colour);
            }
        }
    }
}

/// Snow: one flake to a block, drifting down and swaying, fixed to the world.
fn snow(c: &mut Canvas<'_>, s: &Scene, n: &mut u32) {
    let (xs, ys) = blocks(s);
    for by in ys {
        for bx in xs.clone() {
            if !take(n) {
                return;
            }
            let seed = block_seed(s.seed, bx, by);
            let (k, b) = (s.unit(), BLOCK * s.unit());
            let (fx, fy) = wrap_track(seed, 1, s.frame / 4, b, b, 0, k);
            let sway = SWAY[((s.frame / 16) as usize + seed as usize) % 8] * k;
            let (x, y) = (bx * b + fx + sway - s.cam.0, by * b + fy - s.cam.1);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                dot(c, s, x + dx * k, y + dy * k, pal::SNOW);
            }
        }
    }
}

/// Rain: two layers of slanted streaks falling on the screen, the near one longer and faster, and
/// a few splashes on the ground that come and go.
fn rain(c: &mut Canvas<'_>, s: &Scene, n: &mut u32) {
    // (seed salt, count, fall a frame, length, slant: the streak moves one pixel across per `slant` rows)
    let layers = [(1u64, 60u64, 2, 4, 2), (2u64, 36u64, 4, 7, 4)];
    let unit = s.unit();
    for (salt, count, fall, len, slant) in layers {
        for i in 0..count {
            if !take(n) {
                return;
            }
            let (x, y) = wrap_track(s.seed, salt * 1000 + i, s.frame, s.view.w, s.view.h, -unit, fall * unit);
            let (x, y) = (s.view.x + x, s.view.y + y);
            for k in 0..len {
                dot(c, s, x + k / slant * unit, y - k * unit, pal::RAIN);
            }
        }
    }
    for i in 0..10u64 {
        if !take(n) {
            return;
        }
        // A splash sits at a place on the screen and shows for three frames of each sixteen.
        if (s.frame / 3 + i * 5) % 16 >= 3 {
            continue;
        }
        let (x, y) = wrap_track(s.seed, 500 + i, 0, s.view.w, s.view.h, 0, 0);
        let (x, y) = (s.view.x + x, s.view.y + y);
        for (dx, dy) in [(-1, 0), (1, 0), (0, -1)] {
            dot(c, s, x + dx * unit, y + dy * unit, pal::FOAM);
        }
    }
}

/// Fog: an ordered dither of the fog colour in cells of one unit, thickest at the top of the view and gone at the
/// bottom. The pattern is fixed to the world.
fn fog(c: &mut Canvas<'_>, s: &Scene) {
    let (h, k) = (s.view.h.max(1), s.unit());
    let mut line = vec![0u8; s.view.w.max(0) as usize];
    let left = s.view.x + s.cam.0;
    for row in 0..s.view.h {
        // 192 of 256 at the top of the view, falling to none at the bottom.
        let f = 192 * (s.view.h - row) / h;
        if f <= 0 {
            continue;
        }
        let y = s.view.y + row;
        let cell_y = (y + s.cam.1).div_euclid(k);
        // The dither repeats every four cells across: which of the four are lit in this row.
        let lit: [bool; 4] = std::array::from_fn(|i| art::lighting::lit_pixel(f as u32, i as i32, cell_y));
        c.read_row(s.view.x, y, &mut line, 0);
        let mut at = 0;
        while at < line.len() {
            let wx = left + at as i32;
            let end = (at + (k - wx.rem_euclid(k)) as usize).min(line.len());
            if lit[wx.div_euclid(k).rem_euclid(4) as usize] {
                line[at..end].fill(pal::FOG);
            }
            at = end;
        }
        c.put_row(s.view.x, y, &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;

    fn scene(sky: Weather, frame: u64) -> Scene<'static> {
        Scene { sky, autumn: false, seed: 7, frame, view: Rect::new(0, 0, 160, 120), cam: (0, 0), chimneys: &[], tile: 32 }
    }

    #[test]
    fn clear_weather_draws_nothing() {
        let mut f = Frame::new(160, 120);
        let before = f.pixels.clone();
        let n = draw(&mut Canvas::new(&mut f), &scene(Weather::Clear, 40));
        assert_eq!(n, 0, "no particles in a clear sky");
        assert!(f.pixels == before, "a clear sky changes no pixel");
    }

    #[test]
    fn rain_draws_a_bounded_number_of_drops() {
        let mut f = Frame::new(160, 120);
        let n = draw(&mut Canvas::new(&mut f), &scene(Weather::Rain, 40));
        assert!(n > 0, "rain falls");
        assert!(n <= MAX_PARTICLES, "{n} drops");
        // A large view does not draw more than the budget, whatever the sky.
        let mut big = Frame::new(1920, 1080);
        let wide = Scene { view: Rect::new(0, 0, 1920, 1080), ..scene(Weather::Rain, 40) };
        let m = draw(&mut Canvas::new(&mut big), &wide);
        assert!(m <= MAX_PARTICLES, "{m} drops on a large view");
        let snowy = Scene { sky: Weather::Snow, ..wide };
        let k = draw(&mut Canvas::new(&mut big), &snowy);
        assert!(k <= MAX_PARTICLES, "{k} flakes on a large view");
    }

    #[test]
    fn the_same_frame_draws_the_same_weather() {
        for sky in [Weather::Rain, Weather::Snow, Weather::Fog] {
            let (mut a, mut b) = (Frame::new(160, 120), Frame::new(160, 120));
            let na = draw(&mut Canvas::new(&mut a), &scene(sky, 40));
            let nb = draw(&mut Canvas::new(&mut b), &scene(sky, 40));
            assert_eq!(na, nb, "{sky:?}");
            assert!(a.pixels == b.pixels, "{sky:?}: the same frame, the same pixels");
        }
        let (mut a, mut b) = (Frame::new(160, 120), Frame::new(160, 120));
        draw(&mut Canvas::new(&mut a), &scene(Weather::Rain, 40));
        draw(&mut Canvas::new(&mut b), &scene(Weather::Rain, 41));
        assert!(a.pixels != b.pixels, "the next frame moves the drops");
    }
}
