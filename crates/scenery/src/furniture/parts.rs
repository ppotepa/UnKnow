//! What the furniture is put together from: its materials, sticks, planks, soft lumps, covers and flames.
use crate::goods::goods;
use crate::materials::{flame, shine, wood, INDOOR_FLAME};
pub(super) use crate::materials::{light, rough};
use solid::math::{mix, noise, sign, V3};
use solid::tex::{self, Cloth, Rough, Wood};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, LatheOpt, SheetOpt, Stuff, TubeOpt, Turn, Val};

/// The colours of oak.
pub(super) const OAK: [&str; 6] = ["#80593a", "#66462f", "#96714a", "#5e4334", "#9c7a52", "#855a38"];
/// Some chests and cupboards were painted once, in quiet colours.
pub(super) const PAINT: [&str; 4] = ["#7d4438", "#4f6350", "#46586e", "#8a6a3a"];

/// Wood of a colour with a grain of its own.
pub(super) fn wd(k: &mut Kit, c: &str, o: Wood) -> usize {
    k.mat(c, Stuff::Wood, tex::wood(o))
}
/// Wood with a grain drawn from a seed.
pub(super) fn wd_seed(k: &mut Kit, c: &str, seed: f64) -> usize {
    wd(k, c, Wood { seed, ..Wood::default() })
}
/// Oak of one of its colours.
pub(super) fn oak(k: &mut Kit, r: &mut Draw) -> usize {
    // the colour is drawn before the seed of the grain, as the mock-up's call works its arguments out
    let c = *r.of(&OAK);
    let seed = r.next() * 9.0;
    wood(k, c, seed)
}
/// Forged iron.
pub(super) fn iron(k: &mut Kit) -> usize {
    rough(k, "#4c4e55", Stuff::Metal, 0.1, 0.08, Rough::default().seed)
}
/// Cloth of a colour.
pub(super) fn cloth(k: &mut Kit, c: &str) -> usize {
    k.mat(c, Stuff::Cloth, tex::cloth(Cloth::default()))
}
/// Cloth with stripes so wide, though of no second material.
pub(super) fn striped(k: &mut Kit, c: &str, stripe: f64) -> usize {
    k.mat(c, Stuff::Cloth, tex::cloth(Cloth { stripe, ..Cloth::default() }))
}
/// A material without anything drawn on it.
pub(super) fn bare(k: &mut Kit, c: &str, kind: Stuff) -> usize {
    k.mat(c, kind, None)
}
/// One of the goods with its plain settings.
pub(super) fn goods_on(k: &mut Kit, name: &str, at: V3, turn: f64, r: &mut Draw) {
    goods(k, name, at, turn, Some(r), &Val::map());
}

/// A block as it is.
pub(super) fn bx(k: &mut Kit, name: &str, m: usize, p: V3, size: V3) {
    k.block(name, m, p, size, BoxOpt::default());
}
/// A block turned round the standing axis, its grain moved along by `shift`.
pub(super) fn turned(turn: f64, shift: f64) -> BoxOpt {
    BoxOpt { turn: Turn::Y(turn), shift, ..BoxOpt::default() }
}
/// A block whose grain is moved along by `shift`.
pub(super) fn shifted(shift: f64) -> BoxOpt {
    BoxOpt { shift, ..BoxOpt::default() }
}
/// A block narrowed toward its top.
pub(super) fn tapered(x: f64, z: f64) -> BoxOpt {
    BoxOpt { taper: [x, z], ..BoxOpt::default() }
}
/// A beam, `w` wide and `h` high.
pub(super) fn beam(k: &mut Kit, name: &str, m: usize, a: V3, b: V3, w: f64, h: f64) {
    k.beam(name, m, a, b, w, h, BeamOpt::default());
}
/// A beam whose height goes the way `up`.
#[allow(clippy::too_many_arguments)]
pub(super) fn beam_up(k: &mut Kit, name: &str, m: usize, a: V3, b: V3, w: f64, h: f64, up: V3) {
    k.beam(name, m, a, b, w, h, BeamOpt { up, ..BeamOpt::default() });
}
/// A turned part with so many sides.
pub(super) fn sides(sides: usize) -> LatheOpt {
    LatheOpt { sides, ..LatheOpt::default() }
}
/// A rod with so many sides.
pub(super) fn round_rod(sides: usize) -> TubeOpt {
    TubeOpt { sides, ..TubeOpt::default() }
}
/// A rod with so many sides and open ends.
pub(super) fn open_rod(sides: usize) -> TubeOpt {
    TubeOpt { sides, cap: false }
}
/// A lump of so many rows and sides.
pub(super) fn lump(rows: usize, sides: usize) -> BallOpt<'static> {
    BallOpt { rows, sides, ..BallOpt::default() }
}
/// A sheet whose outward way is `out`.
pub(super) fn out(out: V3) -> SheetOpt<'static> {
    SheetOpt { out: Some(out), ..SheetOpt::default() }
}
/// A sheet that closes on itself round its columns.
pub(super) fn closed() -> SheetOpt<'static> {
    SheetOpt { closed: true, ..SheetOpt::default() }
}

/// A rod from `a` to `b`, `ra` thick at the one end and `rb` at the other.
#[allow(clippy::too_many_arguments)]
pub(super) fn stick(k: &mut Kit, name: &str, m: usize, a: V3, b: V3, ra: f64, rb: f64, sides: usize) {
    k.tube(name, m, &[a, b], &[ra, rb], round_rod(sides));
}
/// Boards side by side along x, each a little its own: no top is one perfect slab.
#[allow(clippy::too_many_arguments)]
pub(super) fn planks(k: &mut Kit, name: &str, m: usize, [cx, y, cz]: V3, [long, th, deep]: V3, n: usize, r: &mut Draw, jit: f64) {
    let w = deep / n as f64;
    for i in 0..n {
        let x = cx + r.within(-jit, jit) * 0.5;
        let up = y + r.within(-0.003, 0.003);
        let l = long + r.within(-jit, jit);
        let turn = r.within(-0.35, 0.35);
        let shift = r.next() * 9.0;
        k.block(name, m, [x, up, cz - deep / 2.0 + w * (i as f64 + 0.5)], [l, th, w - 0.007], turned(turn, shift));
    }
}
/// A block between two levels whose top may be shifted and narrowed: hoods, anvils, bellows. `[w, d, dz]` at the
/// foot and at the top.
#[allow(clippy::too_many_arguments)]
pub(super) fn frust(k: &mut Kit, name: &str, m: usize, y0: f64, y1: f64, foot: V3, top: V3, x: f64) {
    let ring = |[w, d, z]: V3, y: f64| [[x - w / 2.0, y, z + d / 2.0], [x + w / 2.0, y, z + d / 2.0], [x + w / 2.0, y, z - d / 2.0], [x - w / 2.0, y, z - d / 2.0]];
    let (a, b) = (ring(foot, y0), ring(top, y1));
    for i in 0..4 {
        let j = (i + 1) % 4;
        k.face(name, m, &[a[i], a[j], b[j], b[i]], None);
    }
    k.face(name, m, &b, None);
    k.face(name, m, &[a[3], a[2], a[1], a[0]], None);
}
/// A soft lump: pillows, sacks of straw, wool.
#[allow(clippy::too_many_arguments)]
pub(super) fn soft(k: &mut Kit, name: &str, m: usize, p: V3, s: V3, seed: f64, rows: usize, sides: usize, much: f64) {
    let bump = move |v: V3| 1.0 + much * (noise(v[0] * 2.3 + seed, v[2] * 2.3 + v[1]) - 0.5) * 2.0;
    k.ball(name, m, p, s, BallOpt { rows, sides, bump: Some(&bump), ..BallOpt::default() });
}
/// The measures of a cover over a bed.
pub(super) struct Cover {
    pub hw: f64,
    pub top: f64,
    pub z0: f64,
    pub z1: f64,
    pub drop: f64,
    pub seed: f64,
    pub rows: usize,
    pub cols: usize,
    pub wr: f64,
}
/// A cover over a bed: flat and wrinkled on top, hanging in folds down both sides and a little over the foot.
pub(super) fn cover(k: &mut Kit, name: &str, m: usize, o: Cover) {
    let Cover { hw, top, z0, z1, drop, seed, rows, cols, wr } = o;
    let span = 2.0 * hw + 2.0 * drop;
    let at = |s: f64, t: f64| {
        let a = (t - 0.5) * span;
        let side = sign(a);
        let o = a.abs() - hw;
        let end = (s - 0.9).max(0.0) * 10.0;
        let z = mix(z0, z1, (s / 0.9).min(1.0));
        if o <= 0.0 {
            return [a, top + (noise(a * 5.0 + seed, z * 5.0) - 0.5) * wr * 2.0 - end * drop * 0.55, z + end * 0.03];
        }
        let fold = (z * 17.0 + seed + side).sin() * 0.022 * (o / 0.12).min(1.0);
        [side * (hw + 0.012 + o.min(0.04) * 0.5 + fold), top - o - end * drop * 0.3 + (noise(z * 6.0 + seed, side) - 0.5) * 0.02, z + end * 0.02]
    };
    k.sheet(name, m, rows, cols, at, out([0.0, 1.0, 0.0]));
}

/// The materials of a fire.
pub(super) struct FireMats {
    pub hot: usize,
    pub red: usize,
    pub yellow: usize,
    pub ember: usize,
    pub charred: usize,
}
/// The materials of a fire, made anew at every call.
pub(super) fn fire_mats(k: &mut Kit) -> FireMats {
    let hot = shine(k, "#ffb44a", 0.85);
    let red = shine(k, "#d2552a", 0.75);
    let yellow = shine(k, "#ffd878", 1.0);
    let ember = shine(k, "#8a2c1c", 0.55);
    let charred = rough(k, "#2e2522", Stuff::Bark, 0.05, 0.25, 0.0);
    FireMats { hot, red, yellow, ember, charred }
}
/// A candle in its holder, lit.
pub(super) fn candle_at(k: &mut Kit, x: f64, y: f64, z: f64, r: &mut Draw) {
    let f = fire_mats(k);
    let h = r.within(0.09, 0.15);
    let fe = iron(k);
    k.lathe("holder", fe, [x, y, z], &[[0.0, 0.0], [0.06, 0.0], [0.065, 0.014], [0.018, 0.02], [0.022, 0.04], [0.0, 0.04]], sides(8));
    let wax = cloth(k, "#ddd0aa");
    k.lathe("candle", wax, [x, y + 0.036, z], &[[0.019, 0.0], [0.017, h], [0.0, h + 0.008]], sides(7));
    flame(k, f.yellow, [x, y + 0.042 + h, z], 0.075, 0.019, 0.0, r, true, &INDOOR_FLAME);
    light(k, [x, y + h + 0.2, z], [1.25, 0.84, 0.46], 5.4, 1.15);
}
