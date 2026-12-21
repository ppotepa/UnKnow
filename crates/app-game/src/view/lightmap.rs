//! The light map of a frame (decision K9): the light that falls on each pixel of the world rectangle, as
//! `present::lighting::Light` (8.8 fixed point, 256 is 1.0). The ground takes the sky's ambient light and its
//! sun and moon, less the shadows they have (`shadows.rs`), and the lamps and windows that see it. Each lamp
//! falls off with the physical law, H cubed over the cube of the distance from its head, in an ellipse (the
//! view is seen at a slant, so y counts 4/3). A thing standing on the ground (`cover.rs`) is lit at its own 3D
//! point, with no shadow of its own, and a lamp south of its foot lights the face we see. Integers only, and no
//! dither: the light is smooth, so its bands are plain rings.
//!
//! The work is by runs: the ground is filled with one value per sun share, then each lamp and window adds its
//! pattern (a falloff, centred on it, kept in a cache) over its own pool only.

use super::cover::Cover;
use super::lighting::stops_light;
use super::lights::Lights;
use super::shadows::Shadows;
use crate::game::Game;
use present::light;
use present::lighting::{lamp_light, sky_light, Light};
use std::cell::RefCell;
use std::rc::Rc;

/// The code of an object pixel with no lamp on it: the levels of the ground are 0 to 3 (the sun's share lost).
const OBJECT: u8 = 4;
/// The bits of a code that give its level (the ground's, or `OBJECT`).
pub(crate) const LEVEL: u8 = 0x07;
/// The bit of a code that says a lamp or a window reaches the pixel: its light is then in `LightMap::lamp`.
pub(crate) const LIT: u8 = 0x80;

/// The light of the world rectangle `v` as the compose step reads it, in three parts and never a light per pixel:
/// `code` a byte per pixel, row-major: its level (`LEVEL`), and `LIT` where a lamp or window reaches it; `level`
/// the light of each level (the ground in four shares, then the object); `lamp` the light of the lamps and the
/// windows, over the box `lamp_box` of the view (x, y from the view's corner, w, h), added to a `LIT` pixel's level.
pub(crate) struct LightMap {
    pub v: pane::Rect,
    pub code: Vec<u8>,
    pub level: [Light; 5],
    pub lamp: Vec<Light>,
    pub lamp_box: (i32, i32, i32, i32),
}

impl LightMap {
    /// The lamp and window light on the view pixel (x, y), zero outside the box.
    pub(crate) fn lamp_at(&self, x: i32, y: i32) -> Light {
        let (bx, by, bw, bh) = self.lamp_box;
        if x < bx || y < by || x >= bx + bw || y >= by + bh {
            return Light::default();
        }
        self.lamp[((y - by) * bw + (x - bx)) as usize]
    }
}

/// Adds the light of a lamp or a window to the view pixel `i` (local x, y), and marks the pixel as lit.
fn add_at(code: &mut [u8], lamp: &mut [Light], lamp_box: (i32, i32, i32, i32), i: usize, (x, y): (i32, i32), l: Light) {
    code[i] |= LIT;
    let (bx, by, bw, _) = lamp_box;
    let a = ((y - by) * bw + (x - bx)) as usize;
    lamp[a] = lamp[a].add(l);
}

/// The height of a lamp's head above the ground, in pixels: 1.5 tiles.
fn lamp_height(t: i32) -> i32 {
    3 * t / 2
}

/// The height of a window's light above the ground, in pixels: half a tile up its wall.
fn window_height(t: i32) -> i32 {
    (t / 2).max(1)
}

/// The integer square root of `n` (not negative), rounded down.
fn isqrt(n: i64) -> i64 {
    if n < 2 {
        return n;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

thread_local! {
    // The falloff tables by height and tile size, the last few kept.
    static TABLES: RefCell<Vec<(i32, i32, Rc<Vec<u16>>)>> = const { RefCell::new(Vec::new()) };
    // The patterns by reach, height and tile size, the last few kept.
    static PATTERNS: RefCell<Vec<((i32, i32, i32), Rc<Pattern>)>> = const { RefCell::new(Vec::new()) };
}

/// The falloff of a light `h` pixels up: entry `d2` (a squared distance in pixels from the light's head) is
/// `256 * h^3 / d2^(3/2)`, at most 256. Distances nearer than `h` count as `h`, so a point under the head is
/// at full strength. The reach of a lamp is far inside the table.
fn falloff_table(h: i32, t: i32) -> Rc<Vec<u16>> {
    TABLES.with(|tables| {
        let mut tables = tables.borrow_mut();
        if let Some((_, _, tab)) = tables.iter().find(|(hh, tt, _)| *hh == h && *tt == t) {
            return Rc::clone(tab);
        }
        let len = 26 * i64::from(t) * i64::from(t) + i64::from(h) * i64::from(h) + 2;
        let tab: Vec<u16> = (0..len)
            .map(|d2| {
                let d2 = d2.max(i64::from(h) * i64::from(h)).max(1);
                let d = isqrt(d2);
                (256 * i64::from(h).pow(3) / (d2 * d)).min(256) as u16
            })
            .collect();
        let tab = Rc::new(tab);
        if tables.len() >= 4 {
            tables.remove(0);
        }
        tables.push((h, t, Rc::clone(&tab)));
        tab
    })
}

/// How much of the light of a lamp (its head `h` above the ground, reaching `reach` pixels on the ground) a
/// point `d` pixels from the lamp's ground point gets, at `ph` above the ground, in 256ths (0 to 256). The
/// squared distance is in the ellipse, y counting 4/3, plus the height difference. The light is smooth to
/// nothing at the reach.
pub(crate) fn lamp_scalar(tab: &[u16], h: i32, reach: i32, d: (i32, i32), ph: i32) -> u32 {
    let (dx, dy) = (i64::from(d.0), i64::from(d.1));
    let r = i64::from(reach);
    if r <= 0 || dx.abs() > r || dy.abs() > r {
        return 0;
    }
    let gd2 = (9 * dx * dx + 16 * dy * dy) / 9;
    let r2 = r * r;
    if gd2 >= r2 {
        return 0;
    }
    // (r2 - gd2)^2 / r2^2, in 256ths: smooth to nothing at the reach.
    let a = (r2 - gd2) * 256 / r2;
    let smooth = a * a / 256;
    let dz = i64::from(h - ph);
    match tab.get((gd2 + dz * dz) as usize) {
        Some(&v) => (i64::from(v) * smooth / 256) as u32,
        None => 0,
    }
}

/// The falloff of a lamp on the ground, as a square of scalars centred on the lamp's ground point.
pub(crate) struct Pattern {
    r: i32,
    data: Vec<u16>,
    /// Per row, the first and last column offsets where the falloff is not zero.
    spans: Vec<Option<(i32, i32)>>,
}

impl Pattern {
    /// The columns (offsets from the centre) where row `dy` of the falloff is not zero.
    fn span(&self, dy: i32) -> Option<(i32, i32)> {
        if dy.abs() > self.r {
            return None;
        }
        self.spans[(dy + self.r) as usize]
    }

    /// The scalar at `d` pixels from the lamp's ground point; 0 outside the square.
    fn at(&self, d: (i32, i32)) -> u32 {
        let side = 2 * self.r + 1;
        let (x, y) = (d.0 + self.r, d.1 + self.r);
        if x < 0 || y < 0 || x >= side || y >= side {
            0
        } else {
            u32::from(self.data[(y * side + x) as usize])
        }
    }
}

/// The pattern of a light `h` pixels up reaching `reach` pixels, at `t` pixels a tile: made once, then kept.
fn pattern(reach: i32, h: i32, t: i32) -> Rc<Pattern> {
    PATTERNS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, p)) = cache.iter().find(|(k, _)| *k == (reach, h, t)) {
            return Rc::clone(p);
        }
        let tab = falloff_table(h, t);
        let r = reach.max(0);
        let mut data = Vec::with_capacity(((2 * r + 1) * (2 * r + 1)) as usize);
        for dy in -r..=r {
            for dx in -r..=r {
                data.push(lamp_scalar(&tab, h, reach, (dx, dy), 0).min(256) as u16);
            }
        }
        let side = 2 * r + 1;
        let spans = (0..side)
            .map(|row| {
                let line = &data[(row * side) as usize..((row + 1) * side) as usize];
                let (lo, hi) = (line.iter().position(|&v| v != 0), line.iter().rposition(|&v| v != 0));
                lo.zip(hi).map(|(a, b)| (a as i32 - r, b as i32 - r))
            })
            .collect();
        let p = Rc::new(Pattern { r, data, spans });
        if cache.len() >= 8 {
            cache.remove(0);
        }
        cache.push(((reach, h, t), Rc::clone(&p)));
        p
    })
}

/// The flicker of a brazier or a lantern at a frame, 0 to 255: it changes with the animation, not with the frame.
fn flicker(anim: u32, x: i32, y: i32) -> u32 {
    let h = anim.wrapping_mul(0x9E37_79B9) ^ (x as u32).wrapping_mul(0x85EB_CA6B) ^ (y as u32).wrapping_mul(0xC2B2_AE35);
    (h >> 24) & 255
}

/// How much of a lamp's light a surface `ph` above its ground gets, in 256ths: all of it up to the lamp's head, and
/// then as the fourth power of the head's height over its own. Light from a lamp below reaches the eaves, not the face
/// of a roof above it, so a roof a little over the head takes a fifth of it, and one far over it almost none.
fn above_head(ph: i32, lamp_h: i32) -> u32 {
    if ph <= lamp_h {
        256
    } else {
        let q = i64::from(256 * lamp_h / ph);
        (q.pow(4) / (256 * 256 * 256)) as u32
    }
}

/// How much of a lamp's light a thing with its foot on the ground line `foot_y` gets, in 256ths: a lamp south of
/// the foot (in front of the face we see) lights it in full; a lamp north of it lights it at most a quarter.
pub(crate) fn facing(lamp_y: i32, foot_y: i32, t: i32) -> u32 {
    let s = i64::from(lamp_y - foot_y) + i64::from(t / 2);
    (64 + s * 192 / i64::from(t.max(1))).clamp(64, 256) as u32
}

/// The light of the world rectangle `v` (screen pixels; `cam` is the world pixel of the screen's origin), as codes
/// and the lamps' light beside them (`LightMap`). A ground pixel takes the sky less the shadows, the lamps and the
/// windows that see it. An object pixel (`cover`) takes the sky in full, and the lamps at its 3D point, its foot's
/// ground under it.
pub(crate) fn light_map(g: &Game, v: pane::Rect, cam: (i32, i32), local: &Lights, sh: &Shadows, cover: &Cover) -> LightMap {
    let t = g.tile.max(1);
    let now = g.sim.now();
    let minute = now.hour() * 60 + now.minute();
    let (sky, season) = super::compose::sky_of(g);
    let sl = sky_light(minute, now.moon(), sky, season);
    let fade = local.fade();
    let world = g.sim.world();
    let anim = g.anim as u32;
    let (w, h) = (v.w.max(0), v.h.max(0));
    let n = (w * h) as usize;
    debug_assert!(cover.v.w == v.w && cover.v.h == v.h, "the cover is over the view");
    // The ground is constant but for the shadows of the sun and the moon: one value per share, 3 being all of it
    // lost. An object takes the sky in full.
    let ground = [0u32, 1, 2, 3].map(|level| {
        let share = 256 * (3 - level) / 3;
        sl.ambient.add(sl.sun.scale(share)).add(sl.moon.scale(share))
    });
    let level = [ground[0], ground[1], ground[2], ground[3], sl.ambient.add(sl.sun).add(sl.moon)];
    // The codes: the rows of the sun's levels, copied as they are, then the objects over them.
    // The shadow buffer shares the view's geometry, so its index is the pixel's index; else it is asked by world pixel.
    let aligned = sh.covers((v.x + cam.0, v.y + cam.1), w, h);
    let mut code: Vec<u8> = Vec::with_capacity(n);
    for y in 0..h {
        if aligned {
            match sh.sun_row(y as usize * w as usize, w as usize) {
                Some(levels) => code.extend_from_slice(levels),
                None => code.resize(code.len() + w as usize, 0),
            }
        } else {
            code.extend((0..w).map(|x| sh.sun_at(v.x + x + cam.0, v.y + y + cam.1).min(3)));
        }
    }
    debug_assert!(code.iter().all(|&c| c <= 3), "the sun's levels are 0 to 3");
    for (c, &ph) in code.iter_mut().zip(&cover.height) {
        if ph != 0 {
            *c = OBJECT;
        }
    }
    // The lamps and windows: each pool cut to the view; the light is kept over the box of all of them.
    let lamp_h = lamp_height(t);
    let lamp_tab = falloff_table(lamp_h, t);
    let lamps = local.lamps();
    let clip = |cx: i32, cy: i32, reach: i32| {
        ((cx - reach - cam.0).max(v.x), (cx + reach + 1 - cam.0).min(v.x + v.w), (cy - reach - cam.1).max(v.y), (cy + reach + 1 - cam.1).min(v.y + v.h))
    };
    let mut boxes: Vec<(i32, i32, i32, i32)> = lamps.iter().map(|l| clip(l.x * t + t / 2, l.y * t + t / 2, l.reach * t)).collect();
    boxes.extend(local.windows().iter().map(|s| clip(s.x * t + t / 2, s.y * t + t / 2, s.reach * t)));
    let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for &(a, b, c, d) in boxes.iter().filter(|b| b.0 < b.1 && b.2 < b.3) {
        (x0, x1, y0, y1) = (x0.min(a), x1.max(b), y0.min(c), y1.max(d));
    }
    let lamp_box = if x0 < x1 && y0 < y1 { (x0 - v.x, y0 - v.y, x1 - x0, y1 - y0) } else { (0, 0, 0, 0) };
    let mut lamp = vec![Light::default(); (lamp_box.2 * lamp_box.3).max(0) as usize];
    for (k, l) in lamps.iter().enumerate() {
        let reach = l.reach * t;
        let (cx, cy) = (l.x * t + t / 2, l.y * t + t / 2);
        let pat = pattern(reach, lamp_h, t);
        let col = lamp_light(l.kind, flicker(anim, l.x, l.y)).scale(fade);
        let (sx0, sx1, sy0, sy1) = clip(cx, cy, reach);
        for y in sy0..sy1 {
            let wy = y + cam.1;
            let ly = y - v.y;
            let row = ly * w;
            // The ground, where the falloff is not zero (the pattern's span of this row).
            if let Some((lo, hi)) = pat.span(wy - cy) {
                for x in (cx + lo - cam.0).max(sx0)..(cx + hi + 1 - cam.0).min(sx1) {
                    let (wx, lx) = (x + cam.0, x - v.x);
                    let i = (row + lx) as usize;
                    if cover.height.get(i).copied().unwrap_or(0) != 0 {
                        continue;
                    }
                    let s = pat.at((wx - cx, wy - cy));
                    if s == 0 || sh.lamp_hidden(k, wx, wy) {
                        continue;
                    }
                    add_at(&mut code, &mut lamp, lamp_box, i, (lx, ly), col.scale(s));
                }
            }
            // The things standing on the ground, lit at their own 3D points.
            for x in sx0..sx1 {
                let (wx, lx) = (x + cam.0, x - v.x);
                let i = (row + lx) as usize;
                let ph = i32::from(cover.height.get(i).copied().unwrap_or(0));
                if ph == 0 {
                    continue;
                }
                let foot = cover.foot.get(i).copied().unwrap_or(wy);
                if sh.lamp_hidden(k, wx, foot) {
                    continue;
                }
                let s = lamp_scalar(&lamp_tab, lamp_h, reach, (wx - cx, foot - cy), ph) * facing(cy, foot, t) / 256 * above_head(ph, lamp_h) / 256;
                if s != 0 {
                    add_at(&mut code, &mut lamp, lamp_box, i, (lx, ly), col.scale(s));
                }
            }
        }
    }
    // The windows: small warm sources on their walls, seen by their tiles and lighting the ground only.
    let win_h = window_height(t);
    let win_col = lamp_light(1, 0).scale(fade);
    let blocks = |x: i32, y: i32| stops_light(&world.map, x, y);
    for s in local.windows() {
        let reach = s.reach * t;
        let (cx, cy) = (s.x * t + t / 2, s.y * t + t / 2);
        let pat = pattern(reach, win_h, t);
        for ty in (cy - reach).div_euclid(t)..=(cy + reach).div_euclid(t) {
            for tx in (cx - reach).div_euclid(t)..=(cx + reach).div_euclid(t) {
                if !light::sees_tile(s, (tx, ty), &blocks) {
                    continue;
                }
                let (wx0, wx1) = ((tx * t).max(cx - reach), ((tx + 1) * t).min(cx + reach + 1));
                let (wy0, wy1) = ((ty * t).max(cy - reach), ((ty + 1) * t).min(cy + reach + 1));
                for wy in wy0.max(v.y + cam.1)..wy1.min(v.y + v.h + cam.1) {
                    for wx in wx0.max(v.x + cam.0)..wx1.min(v.x + v.w + cam.0) {
                        let (lx, ly) = (wx - cam.0 - v.x, wy - cam.1 - v.y);
                        let i = (ly * w + lx) as usize;
                        if cover.height.get(i).copied().unwrap_or(0) != 0 {
                            continue;
                        }
                        let s = pat.at((wx - cx, wy - cy));
                        if s != 0 {
                            add_at(&mut code, &mut lamp, lamp_box, i, (lx, ly), win_col.scale(s));
                        }
                    }
                }
            }
        }
    }
    LightMap { v, code, level, lamp, lamp_box }
}

#[cfg(test)]
mod tests {
    use super::*;
    use present::light;

    const T: i32 = 32;
    const CENTRE: (i32, i32) = (500, 500);

    /// The light of a post's lamp (kind 0) at `p`, a point `ph` above the ground, at a 32-pixel tile.
    fn at(p: (i32, i32), ph: i32) -> Light {
        let s = lamp_scalar(&falloff_table(lamp_height(T), T), lamp_height(T), 5 * T, (p.0 - CENTRE.0, p.1 - CENTRE.1), ph);
        lamp_light(0, 0).scale(s)
    }

    #[test]
    fn the_pool_is_an_ellipse() {
        // Seen at a slant, 4 pixels across are 3 down the screen: the same light at (d, 0) and (0, 3d/4).
        for d in [16, 40, 64] {
            assert_eq!(at((CENTRE.0 + d, CENTRE.1), 0), at((CENTRE.0, CENTRE.1 + 3 * d / 4), 0), "distance {d}");
        }
        assert_ne!(at((CENTRE.0, CENTRE.1 + 60), 0), at((CENTRE.0 + 60, CENTRE.1), 0), "the pool is longer across than down");
    }

    #[test]
    fn a_facade_facing_the_lamp_is_lit() {
        assert_eq!(facing(500 + T, 500, T), 256, "a lamp south of the foot lights the face we see in full");
        assert_eq!(facing(500 - T, 500, T), 64, "a lamp north of it lights it at a quarter at most");
        // The face at height is lit at its 3D point, not only its foot.
        assert!(at((520, 500), 10).r > 0, "a point up the face gets the lamp's light");
    }

    #[test]
    fn a_roof_far_over_the_head_takes_little_of_the_lamp() {
        let h = lamp_height(T);
        assert_eq!(above_head(h, h), 256, "up to the head, in full");
        assert!(above_head(3 * h / 2, h) <= 64, "a roof half a head over the lamp takes a quarter at most");
        assert!(above_head(3 * h, h) <= 8, "a roof three heads up takes next to nothing");
        assert!(above_head(2 * h, h) >= above_head(3 * h, h), "and less the higher it is");
    }

    #[test]
    fn no_lamp_glow_at_noon() {
        assert_eq!(light::fade(12 * 60), 0, "the fade is 0 at noon");
        assert_eq!(lamp_light(1, 0).scale(light::fade(12 * 60)), Light::default(), "a lamp gives no light by day");
        assert_eq!(lamp_light(2, 255).scale(0), Light::default());
    }

    #[test]
    fn light_never_dithers() {
        // Along a row from the lamp the light only falls, in small steps, with no reversal.
        let mut last = at(CENTRE, 0).r;
        for d in 1..=5 * T {
            let v = at((CENTRE.0 + d, CENTRE.1), 0).r;
            assert!(v <= last && last - v <= 16, "step at {d}: {last} then {v}");
            last = v;
        }
        // Neighbouring pixels across the pool differ by a small step, never a checker of levels.
        for y in 470..530 {
            for x in 470..530 {
                let (a, b) = (at((x, y), 0).r, at((x + 1, y), 0).r);
                assert!(a.abs_diff(b) <= 16, "pixels {x},{y}: {a} and {b}");
            }
        }
    }

    #[test]
    fn the_pattern_is_the_falloff_centred_on_the_lamp() {
        let p = pattern(5 * T, lamp_height(T), T);
        assert_eq!(p.at((0, 0)), 256, "full light under the head");
        assert_eq!(p.at((5 * T, 0)), 0, "nothing at the reach");
        assert_eq!(p.at((-40, 30)), p.at((40, -30)), "the pattern is symmetric");
    }
}
