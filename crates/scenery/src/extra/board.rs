//! The notice board of a town: two posts, a board of planks in a frame, a small roof, and papers pinned to it.
use super::{extra, iron, rough, season, wood};
use crate::goods::{blendc, on_top};
use crate::kinds::{range, Kind};
use solid::math::{RAD, TAU, V3};
use solid::{BallOpt, BeamOpt, BoxOpt, Draw, Kit, Stuff, Val};

/// How thick the planks are, and how far before their face the papers lie, each a little before the last.
const PLANK: f64 = 0.03;
const PAPER: f64 = 0.0025;

/// Something pinned to the board: its middle, its half sizes and its turn in degrees.
type Sheet = ([f64; 2], [f64; 2], f64);

fn board(k: &mut Kit, d: &Val, r: &mut Draw) {
    let (h, w) = (d.n("tall"), d.n("wide"));
    let age = d.n("age") / 100.0;
    let season = d.s("season");
    let post = wood(k, &blendc("#5a4836", "#746b5c", age), r.next() * 9.0);
    let plank = wood(k, &blendc("#8d6c48", "#857c6c", age), r.next() * 9.0);
    let frame = wood(k, &blendc("#6f543a", "#787062", age), r.next() * 9.0);
    let roof = wood(k, &blendc("#6b5644", "#6f695f", age), r.next() * 9.0);
    let stone = rough(k, "#8b847a", Stuff::Stone, 0.07, 0.25, 4.0);
    let iron = iron(k, d.n("age"));
    // the posts, with stones that hold them
    for s in [-1.0, 1.0] {
        let x = s * (w / 2.0 + 0.04);
        k.block("post", post, [x, 0.0, 0.0], [0.09, h, 0.09], BoxOpt::default());
        for i in 0..4 {
            let a = (f64::from(i) + r.within(0.0, 0.7)) / 4.0 * TAU;
            let size = r.within(0.035, 0.06);
            k.ball("stone", stone, [x + a.cos() * 0.075, 0.02, a.sin() * 0.075], [size, size * 0.7, size], BallOpt { rows: 4, sides: 7, ..BallOpt::default() });
        }
    }
    // the planks lie between the posts, in a frame
    let (low, high) = (h * 0.42, h * 0.9);
    let rows = d.n("planks").round().max(1.0) as usize;
    let each = (high - low) / rows as f64;
    for i in 0..rows {
        let deep = PLANK * r.within(0.9, 1.0);
        k.block("plank", plank, [0.0, low + each * i as f64 + 0.002, -deep / 2.0], [w, each - 0.004, deep], BoxOpt { shift: r.next() * 9.0, ..BoxOpt::default() });
    }
    for y in [low - 0.045, high] {
        k.block("rail", frame, [0.0, y, -0.01], [w + 0.02, 0.045, 0.06], BoxOpt::default());
    }
    // the roof: two boards that lean against each other over the posts
    let (long, out, rise) = (w + 0.34, 0.24, 0.13);
    let ridge = h + rise;
    for s in [-1.0, 1.0] {
        k.beam("arm", frame, [s * (w / 2.0 + 0.04), h - 0.03, -out * 0.8], [s * (w / 2.0 + 0.04), h - 0.03, out * 0.8], 0.05, 0.05, BeamOpt::default());
        let up = [0.0, out, s * rise];
        // two boards on each side, the upper over the lower
        for (z, lift) in [(0.18, 0.0), (0.065, 0.012)] {
            let y = ridge - rise * z / out + lift;
            let far = long / 2.0 + r.within(-0.02, 0.02);
            k.beam("shingle", roof, [-far, y, s * z], [far, y, s * z], 0.135, 0.02, BeamOpt { up, ..BeamOpt::default() });
        }
        k.beam("rafter", frame, [s * (w / 2.0 + 0.04), h - 0.01, 0.0], [s * (w / 2.0 + 0.04), ridge - 0.01, 0.0], 0.05, 0.05, BeamOpt { up: [0.0, 0.0, 1.0], ..BeamOpt::default() });
    }
    k.beam("ridge", frame, [-long / 2.0, ridge + 0.015, 0.0], [long / 2.0, ridge + 0.015, 0.0], 0.05, 0.03, BeamOpt::default());
    on_top(k, r, season, [0.0, ridge + 0.03, 0.0], long * 0.9, 0.05, Some(0.03));
    papers(k, r, d.n("papers").round() as usize, [w, low, high], iron);
}

/// The papers: each in a free place of the board, one or two over a corner of another; lines of writing, a pin, and a
/// seal on some.
fn papers(k: &mut Kit, r: &mut Draw, many: usize, [w, low, high]: [f64; 3], iron: usize) {
    let sheets = ["#e6dcc0", "#d8c9a4", "#efe8d6", "#cdb98e"].map(|c| rough(k, c, Stuff::Paper, 0.05, 0.12, r.next() * 9.0));
    let ink = k.mat("#3a3029", Stuff::Paper, None);
    let seal = k.mat("#8e2f2a", Stuff::Tile, None);
    let mut hung: Vec<Sheet> = Vec::new();
    for n in 0..many {
        let size = [r.within(0.055, 0.1), r.within(0.075, 0.125)];
        let mut best: Option<(f64, [f64; 2])> = None;
        for _ in 0..12 {
            let at = [r.within(-w / 2.0 + size[0] + 0.02, w / 2.0 - size[0] - 0.02), r.within(low + size[1] + 0.02, high - size[1] - 0.03)];
            let free = hung.iter().map(|(p, s, _)| ((p[0] - at[0]).abs() - s[0] - size[0]).max((p[1] - at[1]).abs() - s[1] - size[1])).fold(1.0, f64::min);
            if best.is_none_or(|b| free > b.0) {
                best = Some((free, at));
            }
        }
        let Some((_, at)) = best else { continue };
        hung.push((at, size, r.within(-7.0, 7.0)));
        let (at, size, turn) = hung[n];
        let (s, c) = (turn * RAD).sin_cos();
        let z = PAPER * (n as f64 + 1.0);
        let on = |x: f64, y: f64, z: f64| -> V3 { [at[0] + x * c - y * s, at[1] + x * s + y * c, z] };
        let flat = |x0: f64, x1: f64, y0: f64, y1: f64, z: f64| [on(x0, y0, z), on(x1, y0, z), on(x1, y1, z), on(x0, y1, z)];
        // the foot of the paper stands off the board a little
        let mut leaf = flat(-size[0], size[0], -size[1], size[1], z);
        (leaf[0][2], leaf[1][2]) = (z + 0.006, z + r.within(0.006, 0.016));
        k.face("paper", sheets[n % sheets.len()], &leaf, None);
        let rows = 3 + (r.next() * 4.0) as usize;
        for i in 0..rows {
            let y = size[1] * (0.62 - 1.2 * i as f64 / rows as f64);
            let end = if i + 1 == rows { r.within(-0.3, 0.4) } else { r.within(0.55, 0.8) };
            let lift = 0.0012 + 0.016 * (0.5 - y / size[1] / 2.0);
            k.face("writing", ink, &flat(-size[0] * 0.75, size[0] * end, y - 0.004, y + 0.004, z + lift), None);
        }
        k.ball("pin", iron, on(0.0, size[1] * 0.86, z + 0.002), [0.007; 3], BallOpt { rows: 3, sides: 6, ..BallOpt::default() });
        if r.next() < 0.35 {
            k.ball("seal", seal, on(size[0] * 0.5, -size[1] * 0.72, z + 0.013), [0.014, 0.014, 0.005], BallOpt { rows: 3, sides: 8, ..BallOpt::default() });
        }
    }
}

/// Adds the notice board.
pub(super) fn register(all: &mut Vec<Kind>) {
    all.push(extra(
        "noticeBoard",
        "Notice board",
        vec![
            range("tall", "Height", 1.75, 1.5, 2.0, 0.05),
            range("wide", "Width", 1.05, 0.8, 1.4, 0.05),
            range("planks", "Planks", 5.0, 3.0, 7.0, 1.0),
            range("papers", "Papers", 7.0, 0.0, 12.0, 1.0),
            range("age", "Age and wear", 40.0, 0.0, 100.0, 5.0),
        ],
        vec![season()],
        board,
    ));
}
