//! A yard of plain solids: every tool of the kit and every texture once, small enough to read. The scene the parts of
//! this crate are compared on with the mock-up, which builds the same yard in `spikes/world-2d5/fixtures.mjs`; change
//! both together.
use crate::kit::{BallOpt, BeamOpt, BoxMats, BoxOpt, Hole, Kit, LatheOpt, More, SheetOpt, TubeOpt, WallMats};
use crate::math::{mix, noise};
use crate::mesh::{Lamp, Mesh, Stuff, When};
use crate::tex::{self, Cloth, Plaster, Rough, Stone, Thatch, Tiles, Wood};
use crate::world::{Take, World};
use std::f64::consts::PI;

pub fn yard(k: &mut Kit) {
    let wood = k.mat("#80593a", Stuff::Wood, tex::wood(Wood { board: 0.14, long: 1.1, seed: 2.0, ..Wood::default() }));
    let joint = k.mat("#5b574f", Stuff::Stone, None);
    let stone = k.mat("#958e80", Stuff::Stone, tex::stone(Stone { joint: Some(joint), seed: 3.0, ..Stone::default() }));
    let plaster = k.mat("#cdbf9f", Stuff::Plaster, tex::plaster(Plaster { seed: 1.0, ..Plaster::default() }));
    let tile = k.mat("#9a4f38", Stuff::Tile, tex::tiles(Tiles { seed: 4.0, ..Tiles::default() }));
    let straw = k.mat("#b59a52", Stuff::Thatch, tex::thatch(Thatch { seed: 5.0, ..Thatch::default() }));
    let dye = k.mat("#46648a", Stuff::Cloth, None);
    let cloth = k.mat("#9a463c", Stuff::Cloth, tex::cloth(Cloth { stripe: 0.12, to: Some(dye), seed: 6.0 }));
    let leaf = k.mat("#4f7a3a", Stuff::Leaf, tex::rough(Rough { size: 0.09, much: 0.3, seed: 7.0 }));
    let iron = k.mat("#59585a", Stuff::Metal, None);
    let glass = k.mat("#9fc4d8", Stuff::Glass, None);
    let flame = k.mat_more("#ffc860", Stuff::Glow, None, More { glow: 1.0, always: true, ..More::default() });
    let pane = k.mat_more("#f2d27a", Stuff::Glass, None, More { glow: 0.8, ..More::default() });
    let mixed = tex::both(vec![tex::rough(Rough { size: 0.3, seed: 8.0, ..Rough::default() }), tex::plaster(Plaster { stains: 0.5, seed: 9.0 })]);
    let both2 = k.mat("#7a6a55", Stuff::Earth, mixed);
    k.block("floor", stone, [0.0, -0.2, 0.0], [9.0, 0.2, 7.0], BoxOpt::default());
    k.at([-2.5, 0.0, -2.0], 0.0, |k| {
        let holes = [Hole { x0: -1.4, x1: -0.5, y0: 0.0, y1: 2.0 }, Hole { x0: 0.4, x1: 1.3, y0: 1.0, y1: 1.9 }];
        k.tag("front", |k| k.wall("wall", plaster, -2.0, 2.0, 0.0, 2.6, 0.3, &holes, WallMats { back: Some(both2), edge: Some(wood), end: None }));
        k.face("pane", pane, &[[0.4, 1.0, -0.15], [1.3, 1.0, -0.15], [1.3, 1.9, -0.15], [0.4, 1.9, -0.15]], None);
        k.tag("roof", |k| {
            k.sheet("roof", tile, 4, 6, |s, t| [mix(-2.2, 2.2, t), 2.6 + (s * PI).sin() * 0.9, mix(0.4, -1.6, s)], SheetOpt { out: Some([0.0, 1.0, 0.0]), ..SheetOpt::default() });
        });
        k.tag("roof", |k| {
            let uv = |s: f64, t: f64| [t * 4.4, s * 0.6];
            k.sheet("thatch", straw, 3, 5, |s, t| [mix(-2.2, 2.2, t), 2.62 + s * 0.3, mix(0.45, 0.9, s)], SheetOpt { uv: Some(&uv), ..SheetOpt::default() });
        });
    });
    k.at([1.5, 0.0, -1.0], [0.0, 30.0, 0.0], |k| {
        k.block("chest", wood, [0.0; 3], [0.9, 0.5, 0.5], BoxOpt { taper: [1.0, 0.8], mats: BoxMats { top: Some(iron), ..BoxMats::default() }, shift: 0.3, ..BoxOpt::default() });
        k.beam("rail", wood, [-0.6, 0.7, 0.0], [0.6, 0.9, 0.2], 0.06, 0.1, BeamOpt { over: 0.05, up: [0.0, 0.0, 1.0], end: Some(iron), ..BeamOpt::default() });
    });
    k.at([2.6, 0.0, 1.4], [10.0, -20.0, 5.0], |k| {
        let profile = [[0.0, 0.0], [0.2, 0.0], [0.26, 0.2], [0.26, 0.2], [0.18, 0.42], [0.2, 0.46], [0.0, 0.44]];
        k.lathe("pot", stone, [0.0; 3], &profile, LatheOpt { sides: 10, ..LatheOpt::default() });
    });
    k.lathe("half", cloth, [-0.5, 0.0, 1.8], &[[0.3, 0.0], [0.3, 0.5], [0.1, 0.8]], LatheOpt { sides: 6, from: 30.0, to: 210.0 });
    k.tube("rope", cloth, &[[-3.0, 0.9, 1.5], [-2.0, 0.6, 1.9], [-1.0, 0.7, 1.6], [0.0, 1.0, 1.7]], &[0.03, 0.05, 0.04, 0.02], TubeOpt { sides: 6, cap: true });
    k.tube("pole", iron, &[[3.4, 0.0, -2.4], [3.4, 2.4, -2.4]], &[0.05], TubeOpt { sides: 7, cap: false });
    let bump = |d: [f64; 3]| 1.0 + 0.25 * (noise(d[0] * 3.0 + 1.0, d[2] * 3.0 + d[1]) - 0.5);
    k.ball("bush", leaf, [3.2, 0.6, 2.2], [0.7, 0.6, 0.65], BallOpt { rows: 6, sides: 9, bump: Some(&bump), ..BallOpt::default() });
    k.ball("dome", glass, [-3.4, 0.0, 2.4], [0.5; 3], BallOpt { rows: 4, sides: 8, from: 0.0, to: 0.5, ..BallOpt::default() });
    k.ball("flame", flame, [3.4, 2.5, -2.4], [0.08, 0.14, 0.08], BallOpt { rows: 4, sides: 6, ..BallOpt::default() });
    k.lamp(Lamp { p: [3.4, 2.5, -2.4], reach: 7.0, when: When::Always, strength: 0.9, ..Lamp::default() });
    k.at([-2.5, 0.0, -2.0], 0.0, |k| k.lamp(Lamp { p: [0.85, 1.45, -0.6], color: [1.2, 0.9, 0.5], reach: 5.0, ..Lamp::default() }));
}

/// Who walks in the yard: a body of cloth and a head of skin.
pub fn walker(k: &mut Kit) {
    let coat = k.mat("#6e4a68", Stuff::Cloth, tex::cloth(Cloth { seed: 11.0, ..Cloth::default() }));
    let skin = k.mat("#d9a27c", Stuff::Skin, None);
    let hair = k.mat("#3b2a1e", Stuff::Hair, None);
    k.tube("body", coat, &[[0.0, 0.05, 0.0], [0.0, 0.8, 0.0], [0.0, 1.35, 0.02]], &[0.2, 0.24, 0.16], TubeOpt { sides: 8, cap: true });
    k.ball("head", skin, [0.0, 1.56, 0.02], [0.11, 0.13, 0.12], BallOpt { rows: 6, sides: 8, ..BallOpt::default() });
    k.ball("hair", hair, [0.0, 1.6, 0.0], [0.12, 0.11, 0.13], BallOpt { rows: 4, sides: 8, from: 0.0, to: 0.55, ..BallOpt::default() });
}

/// A flame that throws no shadow.
pub fn spark(k: &mut Kit) {
    let f = k.mat_more("#ffd070", Stuff::Glow, None, More { glow: 1.0, always: true, ..More::default() });
    k.ball("spark", f, [0.0, 0.1, 0.0], [0.06, 0.1, 0.06], BallOpt { rows: 3, sides: 5, ..BallOpt::default() });
}

fn built(f: fn(&mut Kit)) -> Mesh {
    let mut k = Kit::new();
    f(&mut k);
    k.mesh
}

/// The still world of the yard: ground, the yard, a walker taken in as a thing that can be used, and the yard's lamps
/// once more from afar.
pub fn world() -> World {
    let mut slab = Kit::new();
    let grass = slab.mat("#6f7d4f", Stuff::Grass, None);
    slab.block("ground", grass, [0.0, -0.25, 0.0], [40.0, 0.05, 40.0], BoxOpt::default());
    let (yard, walker) = (built(yard), built(walker));
    let mut f = World::new();
    f.take(&slab.mesh, &Take { ground: true, ..Take::default() });
    f.take(&yard, &Take { at: [0.5, 0.0, -0.5], turn: 15.0, thing: 0, ..Take::default() });
    f.take(&walker, &Take { at: [1.0, 0.0, 1.5], turn: 200.0, scale: 1.1, thing: 1, useful: true, ..Take::default() });
    f.take_lamps(&yard, &Take { at: [20.0, 0.0, 20.0], thing: 2, ..Take::default() });
    f
}
