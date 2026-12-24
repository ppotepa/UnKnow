//! The wares of a market stall, heaped, so that the trade is told from across the street.
mod dry;
mod fresh;

use super::parts::kept;
use solid::math::{round, V3};
use solid::tex::{self, Rough};
use solid::{BallOpt, Draw, Kit, Stuff};

/// The stall the wares lie on: its sizes, its woods and how well it is stocked.
pub(crate) struct Stall {
    /// The top of the counter.
    pub y: f64,
    pub px: f64,
    pub w: usize,
    pub edge: usize,
    pub dk: usize,
    pub hf: f64,
    pub zb: f64,
    pub zf: f64,
    pub span: f64,
    pub stock: f64,
    pub cols: usize,
}
impl Stall {
    /// How many of a ware that a stall of the usual stock holds `m` of.
    pub fn n(&self, m: f64) -> usize {
        round(m * (self.stock / 75.0).min(1.2)).max(1.0) as usize
    }
}

/// Lays out the wares of a trade on the stall.
pub(crate) fn wares(trade: &str, k: &mut Kit, r: &mut Draw, s: &Stall) {
    match trade {
        "bread" => dry::bread(k, r, s),
        "vegetables" => fresh::vegetables(k, r, s),
        "cloth" => dry::cloth(k, r, s),
        "pots" => dry::pots(k, r, s),
        "fish" => fresh::fish_stall(k, r, s),
        _ => {}
    }
}

/// A round ware: `rx` across, `ry` high.
#[allow(clippy::too_many_arguments)]
pub(crate) fn lump(k: &mut Kit, mat: usize, p: V3, rx: f64, ry: f64, rows: usize, sides: usize) {
    k.ball("ware", mat, p, [rx, ry, rx], BallOpt { rows, sides, ..BallOpt::default() });
}
/// The plain rough material of a ware.
pub(crate) fn flat(k: &mut Kit, col: &str, key: &str) -> usize {
    kept(k, col, Stuff::Leather, tex::rough(Rough { size: 0.02, much: 0.3, seed: 0.0 }), key)
}
/// Places of a pile of `n` on a rectangle `w` by `dp`: rows on the board, then rows on the hollows above them.
/// `f` gets the place and the number of the piece.
#[allow(clippy::too_many_arguments)]
pub(crate) fn pile(n: usize, w: f64, dp: f64, step: f64, k: &mut Kit, r: &mut Draw, mut f: impl FnMut(&mut Kit, &mut Draw, V3, usize)) {
    let mut done = 0;
    let mut l = 0;
    while l < 3 && done < n {
        let nx = ((w / step).floor() - f64::from(l)).max(1.0) as usize;
        let nz = ((dp / step).floor() - f64::from(l)).max(1.0) as usize;
        for j in 0..nz {
            let mut i = 0;
            while i < nx && done < n {
                let x = (i as f64 - (nx - 1) as f64 / 2.0) * step + r.within(-0.012, 0.012);
                let y = f64::from(l) * step * 0.55;
                let z = (j as f64 - (nz - 1) as f64 / 2.0) * step + r.within(-0.012, 0.012);
                f(k, r, [x, y, z], done);
                i += 1;
                done += 1;
            }
        }
        l += 1;
    }
}
