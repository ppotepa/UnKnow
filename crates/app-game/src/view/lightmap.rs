//! The light map of a frame (decision K9): the light that falls on each pixel of the world rectangle, as
//! `present::lighting::Light` (8.8 fixed point, 256 is 1.0). The ground takes the sky's ambient light and its
//! sun and moon, less the shadows they have (`shadows.rs`), and the lamps and windows that see it. Each lamp
//! falls off with the physical law, H cubed over the cube of the distance from its head, in an ellipse (the
//! view is seen at a slant, so y counts 4/3). A thing standing on the ground (`cover.rs`) is lit at its own 3D
//! point, with no shadow of its own, and a lamp south of its foot lights the face we see. Integers only, and no
//! dither: the light is smooth, so its bands are plain rings.
//!
//! The work is by runs: the ground is filled with one value per sun share, then each point light and window adds its
//! pattern (a falloff, centred on it, kept in a cache) over its own pool only. A point light is a `sources::Point`:
//! a lamp, a fire, a candle, or a window in a back wall (`cone`: it lights only the ground south of it, widening).
//! The rows are shared out in bands among a few threads (`view/bands.rs`); no row reads another, so the light does not
//! depend on how many there are.

use super::bands;
use super::compose::Mark;
use super::cover::Cover;
use super::lighting::stops_light;
use super::shadows::Shadows;
use super::sources::{Point, Scene};
use crate::game::Game;
use present::light;
use present::lighting::{lamp_light, Light};
use std::cell::RefCell;
use std::sync::Arc;

/// The code of an object pixel with no lamp on it: the levels of the ground are 0 to 3 (the sun's share lost).
const OBJECT: u8 = 4;
/// The bits of a code that give its level (the ground's, or `OBJECT`).
pub(crate) const LEVEL: u8 = 0x07;
/// The bit of a code that says a lamp or a window reaches the pixel: its light is then in `LightMap::lamp`.
pub(crate) const LIT: u8 = 0x80;

/// The light of the world's view as the compose step reads it, in three parts and never a light per pixel:
/// `code` a byte per pixel, row-major: its level (`LEVEL`), and `LIT` where a lamp or window reaches it; `level`
/// the light of each level (the ground in four shares, then the object); `lamp` the light of the lamps and the
/// windows, over the box `lamp_box` of the view (x, y from the view's corner, w, h), added to a `LIT` pixel's level.
pub(crate) struct LightMap {
    pub code: Vec<u8>,
    pub level: [Light; 5],
    pub lamp: Vec<Light>,
    pub lamp_box: (i32, i32, i32, i32),
}

impl LightMap {
    /// The lamp and window light on the view pixel (x, y), one whose code says `LIT`.
    pub(crate) fn lamp_at(&self, x: i32, y: i32) -> Light {
        let (bx, by, bw, _) = self.lamp_box;
        self.lamp[((y - by) * bw + (x - bx)) as usize]
    }
}

thread_local! {
    /// The buffers of the last light map dropped: the next one fills them again.
    static SPARE: RefCell<(Vec<u8>, Vec<Light>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// Drops the kept buffers, so that the next light map is made in new ones.
#[cfg(test)]
pub(super) fn forget() {
    SPARE.with(|s| *s.borrow_mut() = Default::default());
}

impl Drop for LightMap {
    fn drop(&mut self) {
        let (code, lamp) = (std::mem::take(&mut self.code), std::mem::take(&mut self.lamp));
        SPARE.with(|s| *s.borrow_mut() = (code, lamp));
    }
}

/// Adds the light of a lamp or a window to the view pixel `i` (local x, y), and marks the pixel as lit. The first
/// light of a pixel is written over what the buffer holds, so the buffer needs no clearing.
fn add_at(code: &mut [u8], lamp: &mut [Light], lamp_box: (i32, i32, i32, i32), i: usize, (x, y): (i32, i32), l: Light) {
    let (bx, by, bw, _) = lamp_box;
    let a = ((y - by) * bw + (x - bx)) as usize;
    lamp[a] = if code[i] & LIT == 0 { l } else { lamp[a].add(l) };
    code[i] |= LIT;
}

/// The height of a lamp's head above the ground, in pixels: 1.5 tiles.
#[cfg(test)]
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
    static TABLES: RefCell<Vec<(i32, i32, Arc<Vec<u16>>)>> = const { RefCell::new(Vec::new()) };
    // The patterns by reach, height, tile size and cone, the last few kept.
    static PATTERNS: RefCell<Vec<((i32, i32, i32, bool), Arc<Pattern>)>> = const { RefCell::new(Vec::new()) };
}

/// The falloff of a light `h` pixels up: entry `d2` (a squared distance in pixels from the light's head) is
/// `256 * h^3 / d2^(3/2)`, at most 256. Distances nearer than `h` count as `h`, so a point under the head is
/// at full strength. The table is long enough for a light reaching `reach` pixels (at least five tiles), and a
/// table made for a nearer reach is made again when a farther one asks.
fn falloff_table(h: i32, t: i32, reach: i32) -> Arc<Vec<u16>> {
    let (t64, r64) = (i64::from(t), i64::from(reach.max(0)));
    let len = (26 * t64 * t64).max(r64 * r64 + t64 * t64) + i64::from(h) * i64::from(h) + 2;
    TABLES.with(|tables| {
        let mut tables = tables.borrow_mut();
        if let Some(at) = tables.iter().position(|(hh, tt, tab)| *hh == h && *tt == t && tab.len() as i64 >= len) {
            return Arc::clone(&tables[at].2);
        }
        tables.retain(|(hh, tt, _)| !(*hh == h && *tt == t));
        let tab: Vec<u16> = (0..len)
            .map(|d2| {
                let d2 = d2.max(i64::from(h) * i64::from(h)).max(1);
                let d = isqrt(d2);
                (256 * i64::from(h).pow(3) / (d2 * d)).min(256) as u16
            })
            .collect();
        let tab = Arc::new(tab);
        if tables.len() >= 4 {
            tables.remove(0);
        }
        tables.push((h, t, Arc::clone(&tab)));
        tab
    })
}

/// How much of the light of a lamp (its head `h` above the ground, reaching `reach` pixels on the ground) a
/// point `d` pixels from the lamp's ground point gets, at `ph` above the ground, in 256ths (0 to 256). The
/// squared distance is in the ellipse, y counting 4/3, plus the height difference. The light is smooth to
/// nothing at the reach.
pub(crate) fn lamp_scalar(tab: &[u16], h: i32, reach: i32, d: (i32, i32), ph: i32) -> u32 {
    match pool(reach, d) {
        Some(pool) => at_height(tab, h, ph, pool),
        None => 0,
    }
}

/// The part of a lamp's light that is of the ground distance `d` alone: the squared distance in the ellipse and the
/// smooth fall to nothing at `reach` (in 256ths); none beyond the reach.
fn pool(reach: i32, d: (i32, i32)) -> Option<(i64, i64)> {
    let (dx, dy) = (i64::from(d.0), i64::from(d.1));
    let r = i64::from(reach);
    if r <= 0 || dx.abs() > r || dy.abs() > r {
        return None;
    }
    let gd2 = (9 * dx * dx + 16 * dy * dy) / 9;
    let r2 = r * r;
    if gd2 >= r2 {
        return None;
    }
    // (r2 - gd2)^2 / r2^2, in 256ths: smooth to nothing at the reach.
    let a = (r2 - gd2) * 256 / r2;
    Some((gd2, a * a / 256))
}

/// The light of a lamp with head `h` at a point `ph` up, of which `pool` is known.
fn at_height(tab: &[u16], h: i32, ph: i32, (gd2, smooth): (i64, i64)) -> u32 {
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

    /// The `len` scalars of row `dy` from the column `dx` (offsets from the centre), all inside the square.
    fn row(&self, dy: i32, dx: i32, len: usize) -> &[u16] {
        let from = ((dy + self.r) * (2 * self.r + 1) + dx + self.r) as usize;
        &self.data[from..from + len]
    }

    /// The scalar at `d` pixels from the lamp's ground point; 0 outside the square.
    #[cfg(test)]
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

/// Whether the ground point `d` from a window's foot lies in its cone: south of it, and within `t/2 + dy/2`
/// of its axis.
pub(crate) fn in_cone(d: (i32, i32), t: i32) -> bool {
    d.1 >= 0 && d.0.abs() <= t / 2 + d.1 / 2
}

/// The pattern of a light `h` pixels up reaching `reach` pixels, at `t` pixels a tile: made once, then kept.
/// A `cone` pattern is the falloff only where `in_cone`.
fn pattern(reach: i32, h: i32, t: i32, cone: bool) -> Arc<Pattern> {
    PATTERNS.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((_, p)) = cache.iter().find(|(k, _)| *k == (reach, h, t, cone)) {
            return Arc::clone(p);
        }
        let tab = falloff_table(h, t, reach);
        let r = reach.max(0);
        let mut data = Vec::with_capacity(((2 * r + 1) * (2 * r + 1)) as usize);
        for dy in -r..=r {
            for dx in -r..=r {
                let s = if cone && !in_cone((dx, dy), t) { 0 } else { lamp_scalar(&tab, h, reach, (dx, dy), 0).min(256) };
                data.push(s as u16);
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
        let p = Arc::new(Pattern { r, data, spans });
        if cache.len() >= 12 {
            cache.remove(0);
        }
        cache.push(((reach, h, t, cone), Arc::clone(&p)));
        p
    })
}

/// The flicker of a brazier or a lantern at a frame, 0 to 255: it changes with the animation, not with the frame.
pub(super) fn flicker(anim: u32, x: i32, y: i32) -> u32 {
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

/// What the light map knows of a run of object pixels with one foot in one column: the point it was worked out for,
/// the foot, whether the point sees it, whether it is a building's, the ground part of the light, and the facing.
#[derive(Clone, Copy)]
struct Column {
    k: usize,
    foot: i32,
    seen: bool,
    roof: bool,
    pool: Option<(i64, i64)>,
    facing: u32,
}

impl Default for Column {
    fn default() -> Column {
        Column { k: usize::MAX, foot: 0, seen: false, roof: false, pool: None, facing: 0 }
    }
}

/// Whether the point `k` (its ground point `from`) sees the foot of a thing at `foot`. A thing stands in its own
/// contact shadow, so a foot is also looked at a little in front of it toward the light (an eighth and a quarter of a
/// tile); it is hidden only when the ground all the way there is, as behind another house or a fence.
fn sees_foot(sh: &Shadows, k: usize, from: (i32, i32), foot: (i32, i32), t: i32) -> bool {
    [0, t / 8, t / 4].into_iter().any(|step| {
        let (dx, dy) = ((from.0 - foot.0).clamp(-step, step), (from.1 - foot.1).clamp(-step, step));
        !sh.lamp_hidden(k, foot.0 + dx, foot.1 + dy)
    })
}

/// The footprints of the town's buildings that the view touches, as (left, right, foot) in world pixels. A
/// building is one picture: its bottom tile row is the wall, and every row above it is roof (`art::buildings`).
/// Indoors the world pixels are the room's, and no building is in them.
fn buildings(g: &Game, v: pane::Rect, cam: (i32, i32), t: i32) -> Vec<(i32, i32, i32)> {
    if g.room.is_some() {
        return Vec::new();
    }
    let (top, bottom) = (v.y + cam.1, v.y + v.h + cam.1);
    let (left, right) = (v.x + cam.0, v.x + v.w + cam.0);
    let places = &g.sim.world().places;
    let rows = places.iter().filter(|p| p.indoor && p.width > 0 && p.height > 0);
    let all = rows.map(|p| (p.corner.x * t, (p.corner.x + p.width) * t, (p.corner.y + p.height) * t, p.height));
    all.filter(|&(x0, x1, foot, rows)| x1 > left && x0 < right && foot > top && foot - (rows + 1) * t < bottom).map(|(x0, x1, foot, _)| (x0, x1, foot)).collect()
}

/// Where the roof pixel `ph` above the foot of its building (a wall `t` high) really is: the roof is seen from above
/// and rises as it goes back, a pixel for a pixel (45 degrees, as a thatch or a tile roof is laid), so a pixel
/// `ph - t` above the eave is that far back from the foot (its ground) and that far above the eave's height.
/// Returns that ground y and that height.
fn roof_point(foot: i32, ph: i32, t: i32) -> (i32, i32) {
    let back = ph - t;
    (foot - back, t + back)
}

/// A point of the scene with what its light needs: the head it is worked out for, the falloff and the pattern, and its
/// pool cut to the view (world pixels: left, right, top, bottom).
struct Lit<'a> {
    k: usize,
    p: &'a Point,
    head: i32,
    tab: Arc<Vec<u16>>,
    pat: Arc<Pattern>,
    pool: (i32, i32, i32, i32),
}

/// A tile that a window of the town lights: its part of the view (world pixels: left, right, top, bottom), the
/// window's ground point and its pattern.
struct Pane {
    part: (i32, i32, i32, i32),
    at: (i32, i32),
    pat: Arc<Pattern>,
}

/// What every band of rows reads. World pixel (`ox`, `oy`) is the view's corner, and the view is `w` wide.
struct Work<'a> {
    ox: i32,
    oy: i32,
    w: i32,
    t: i32,
    /// Whether the shadow buffer shares the view's geometry, so that a pixel's index is its index there.
    aligned: bool,
    sh: &'a Shadows,
    cover: &'a Cover,
    points: Vec<Lit<'a>>,
    panes: Vec<Pane>,
    window: Light,
    roofs: Vec<(i32, i32, i32)>,
    lamp_box: (i32, i32, i32, i32),
}

/// The rows of the light map one thread fills: from the view's row `top`, their codes, and the lamps' light of those
/// of them that are in the box.
struct Band<'a> {
    top: i32,
    code: &'a mut [u8],
    lamp: &'a mut [Light],
}

/// The light of the world rectangle `v` (screen pixels; `cam` is the world pixel of the screen's origin), as codes
/// and the point lights' light beside them (`LightMap`), from the frame's `scene`. A ground pixel takes the sky
/// less the shadows, the points and the windows that see it. An object pixel (`cover`) takes the sky in full, and
/// the points at its 3D point, its foot's ground under it.
pub(crate) fn light_map(g: &Game, v: pane::Rect, cam: (i32, i32), scene: &Scene, sh: &Shadows, cover: &Cover) -> LightMap {
    super::compose::mark(Mark::MapIn);
    let t = g.tile.max(1);
    let (w, h) = (v.w.max(0), v.h.max(0));
    let (ox, oy) = (v.x + cam.0, v.y + cam.1);
    debug_assert!(cover.v.w == v.w && cover.v.h == v.h, "the cover is over the view");
    // The points and windows: a pool cut to the view and, in a room, to its walls (no light falls on the dark round a
    // room); the light is kept over the box of all of them.
    let (bx0, by0, bx1, by1) = scene.bounds.unwrap_or((i32::MIN / 4, i32::MIN / 4, i32::MAX / 4, i32::MAX / 4));
    let clip = |(a, b, c, d): (i32, i32, i32, i32)| (a.max(ox), b.min(ox + w), c.max(oy), d.min(oy + h));
    let any = |&(a, b, c, d): &(i32, i32, i32, i32)| a < b && c < d;
    let points = scene.points.iter().enumerate().filter_map(|(k, p)| {
        let pool = clip(((p.x - p.reach).max(bx0), (p.x + p.reach + 1).min(bx1), (p.y - p.reach).max(by0), (p.y + p.reach + 1).min(by1)));
        any(&pool).then(|| {
            // Indoors the walls and the ceiling give the light back, so a low flame's pool is as broad as one hung a
            // third of its reach up; its shadows are still cast from the flame itself (shadows.rs).
            let head = if scene.sun { p.h } else { p.h.max(p.reach / 3) };
            Lit { k, p, head, tab: falloff_table(head, t, p.reach), pat: pattern(p.reach, head, t, p.cone), pool }
        })
    });
    let points: Vec<Lit> = points.collect();
    let panes: Vec<Pane> = panes(g, &scene.windows, t).into_iter().map(|p| Pane { part: clip(p.part), ..p }).filter(|p| any(&p.part)).collect();
    let (mut x0, mut x1, mut y0, mut y1) = (i32::MAX, i32::MIN, i32::MAX, i32::MIN);
    for (a, b, c, d) in points.iter().map(|p| p.pool).chain(panes.iter().map(|p| p.part)) {
        (x0, x1, y0, y1) = (x0.min(a), x1.max(b), y0.min(c), y1.max(d));
    }
    let lamp_box = if x0 < x1 { (x0 - ox, y0 - oy, x1 - x0, y1 - y0) } else { (0, 0, 0, 0) };
    // Neither is cleared: each band writes the codes of its rows whole, and `add_at` a pixel's first light over what is
    // there; only lit pixels are read.
    let (mut code, mut lamp) = SPARE.with(|s| std::mem::take(&mut *s.borrow_mut()));
    code.resize((w * h) as usize, 0);
    lamp.resize((lamp_box.2 * lamp_box.3) as usize, Light::default());
    let work = Work {
        ox,
        oy,
        w,
        t,
        aligned: sh.covers((ox, oy), w, h),
        sh,
        cover,
        roofs: if points.is_empty() { Vec::new() } else { buildings(g, v, cam, t) },
        points,
        panes,
        window: window_light(g),
        lamp_box,
    };
    let (mut codes, mut lamps) = (&mut code[..], &mut lamp[..]);
    let bands = bands::rows(h).into_iter().map(|rows| {
        let (top, down) = (rows.start, rows.end - rows.start);
        let lit = (rows.end.min(lamp_box.1 + lamp_box.3) - top.max(lamp_box.1)).max(0);
        let (a, rest) = std::mem::take(&mut codes).split_at_mut((down * w) as usize);
        let (b, others) = std::mem::take(&mut lamps).split_at_mut((lit * lamp_box.2) as usize);
        (codes, lamps) = (rest, others);
        Band { top, code: a, lamp: b }
    });
    bands::each(bands.collect(), |band| fill(&work, band));
    super::compose::mark(Mark::MapOut);
    LightMap { code, level: scene.level, lamp, lamp_box }
}

/// The colour of a lit window's light now.
fn window_light(g: &Game) -> Light {
    let now = g.sim.now();
    lamp_light(1, 0).scale(light::fade(now.hour() * 60 + now.minute()))
}

/// The tiles the town's lit windows light: small warm sources on their walls, seen by their tiles (`light::sees_tile`)
/// and lighting the ground only.
fn panes(g: &Game, sources: &[light::Source], t: i32) -> Vec<Pane> {
    let map = &g.sim.world().map;
    let blocks = |x: i32, y: i32| stops_light(map, x, y);
    let mut out = Vec::new();
    for s in sources {
        let reach = s.reach * t;
        let at = (s.x * t + t / 2, s.y * t + t / 2);
        let pat = pattern(reach, window_height(t), t, false);
        for ty in (at.1 - reach).div_euclid(t)..=(at.1 + reach).div_euclid(t) {
            for tx in (at.0 - reach).div_euclid(t)..=(at.0 + reach).div_euclid(t) {
                if light::sees_tile(s, (tx, ty), &blocks) {
                    let part = ((tx * t).max(at.0 - reach), ((tx + 1) * t).min(at.0 + reach + 1), (ty * t).max(at.1 - reach), ((ty + 1) * t).min(at.1 + reach + 1));
                    out.push(Pane { part, at, pat: Arc::clone(&pat) });
                }
            }
        }
    }
    out
}

/// Fills a band: the codes of its rows (the sun's levels as they are, then the objects over them), then the light of
/// each point and each window on them.
fn fill(work: &Work, band: Band) {
    let Work { ox, oy, w, sh, cover, lamp_box, .. } = *work;
    let Band { top, code, lamp } = band;
    let rows = top..top + code.len() as i32 / w.max(1);
    let first = (top * w) as usize;
    let height = &cover.height[first..first + code.len()];
    for (y, line) in rows.clone().zip(code.chunks_exact_mut(w.max(1) as usize)) {
        if !work.aligned {
            for (x, c) in (0..).zip(line.iter_mut()) {
                *c = sh.sun_at(ox + x, oy + y).min(3);
            }
        } else if let Some(levels) = sh.sun_row((y * w) as usize, w as usize) {
            line.copy_from_slice(levels);
        } else {
            line.fill(0);
        }
    }
    debug_assert!(code.iter().all(|&c| c <= 3), "the sun's levels are 0 to 3");
    for (c, &ph) in code.iter_mut().zip(height) {
        if ph != 0 {
            *c = OBJECT;
        }
    }
    // The box of the band's own part of the lamps' light.
    let lamp_box = (lamp_box.0, lamp_box.1.max(top), lamp_box.2, lamp_box.3);
    let mut memo = vec![Column::default(); w as usize];
    let world = oy + rows.start..oy + rows.end;
    for l in &work.points {
        let (a, b, c, d) = l.pool;
        for wy in c.max(world.start)..d.min(world.end) {
            point_row(work, l, (a, b, wy), top, (code, lamp, lamp_box), &mut memo);
        }
    }
    for p in &work.panes {
        let (a, b, c, d) = p.part;
        for wy in c.max(world.start)..d.min(world.end) {
            let (lx, ly) = (a - ox, wy - oy);
            let (at, len) = (((ly - top) * w + lx) as usize, (b - a) as usize);
            let falloff = p.pat.row(wy - p.at.1, a - p.at.0, len);
            for (j, (&ph, &s)) in height[at..at + len].iter().zip(falloff).enumerate() {
                if ph == 0 && s != 0 {
                    add_at(code, lamp, lamp_box, at + j, (lx + j as i32, ly), work.window.scale(u32::from(s)));
                }
            }
        }
    }
}

/// Adds the light of the point `l` to the world row `wy` from column `a` to `b`, in the band whose first row is `top`.
fn point_row(work: &Work, l: &Lit, (a, b, wy): (i32, i32, i32), top: i32, out: (&mut [u8], &mut [Light], (i32, i32, i32, i32)), memo: &mut [Column]) {
    let (code, lamp, lamp_box) = out;
    let Work { ox, oy, w, t, sh, cover, .. } = *work;
    let Lit { k, p, head, .. } = *l;
    let (cx, cy, reach, col) = (p.x, p.y, p.reach, p.light);
    let ly = wy - oy;
    // The index of a row's first pixel in the view and in the band.
    let (whole, part) = ((ly * w) as usize, ((ly - top) * w) as usize);
    // The ground, where the falloff is not zero (the pattern's span of this row).
    if let Some((lo, hi)) = l.pat.span(wy - cy) {
        let (a, b) = ((cx + lo).max(a), (cx + hi + 1).min(b));
        if a < b {
            let (lx, len) = ((a - ox) as usize, (b - a) as usize);
            let falloff = l.pat.row(wy - cy, a - cx, len);
            let dark = if p.shadows { sh.lamp_row(k, wy) } else { None };
            for (j, (&ph, &s)) in cover.height[whole + lx..whole + lx + len].iter().zip(falloff).enumerate() {
                if ph != 0 || s == 0 || dark.is_some_and(|d| d.hidden(a + j as i32)) {
                    continue;
                }
                add_at(code, lamp, lamp_box, part + lx + j, ((lx + j) as i32, ly), col.scale(u32::from(s)));
            }
        }
    }
    // The things standing on the ground, lit at their own 3D points.
    let (from, len) = (whole + (a - ox) as usize, (b - a) as usize);
    for (j, (&ph, &foot)) in cover.height[from..from + len].iter().zip(&cover.foot[from..from + len]).enumerate() {
        if ph == 0 {
            continue;
        }
        let (wx, ph) = (a + j as i32, i32::from(ph));
        let lx = wx - ox;
        if p.cone && !in_cone((wx - cx, foot - cy), t) {
            continue;
        }
        // What is of the column and the foot, not of the pixel, is worked out once for the run of pixels.
        let m = &mut memo[lx as usize];
        if (m.k, m.foot) != (k, foot) {
            let seen = !p.shadows || sees_foot(sh, k, (cx, cy), (wx, foot), t);
            let roof = work.roofs.iter().any(|r| r.2 == foot && (r.0..r.1).contains(&wx));
            *m = Column { k, foot, seen, roof, pool: pool(reach, (wx - cx, foot - cy)), facing: facing(cy, foot, t) };
        }
        if !m.seen {
            continue;
        }
        let s = if m.roof && ph > t {
            // A roof is no wall: its pixel is a point of the slope, further back and not as high as the pixel's height
            // over the building's foot says.
            let (gy, z) = roof_point(foot, ph, t);
            lamp_scalar(&l.tab, head, reach, (wx - cx, gy - cy), z) * facing(cy, gy, t) / 256 * above_head(z, head) / 256
        } else {
            m.pool.map_or(0, |pl| at_height(&l.tab, head, ph, pl) * m.facing / 256 * above_head(ph, head) / 256)
        };
        if s != 0 {
            add_at(code, lamp, lamp_box, part + lx as usize, (lx, ly), col.scale(s));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use present::light;

    const T: i32 = 32;
    const CENTRE: (i32, i32) = (500, 500);

    /// The light of a post's lamp (kind 0) at `p`, a point `ph` above the ground, at a 32-pixel tile.
    fn at(p: (i32, i32), ph: i32) -> Light {
        let s = lamp_scalar(&falloff_table(lamp_height(T), T, 5 * T), lamp_height(T), 5 * T, (p.0 - CENTRE.0, p.1 - CENTRE.1), ph);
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
        let p = pattern(5 * T, lamp_height(T), T, false);
        assert_eq!(p.at((0, 0)), 256, "full light under the head");
        assert_eq!(p.at((5 * T, 0)), 0, "nothing at the reach");
        assert_eq!(p.at((-40, 30)), p.at((40, -30)), "the pattern is symmetric");
    }
}
