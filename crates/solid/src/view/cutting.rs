//! A finished part of a still picture, cut out of a view that draws windows of a wide picture (`draw_window`). It keeps
//! what is needed to show it and to draw over it: how high what its finer points show stands over the ground, the slope of
//! each point for the shadows that fall on it, and its colours.
use super::View;
use crate::layer::Area;
use crate::lens::Lens;
use crate::paint::plain;

/// The number of a slope where a point shows nothing.
pub const NOTHING: u16 = plain::NOTHING;
/// Heights are kept in so many steps to a metre, from so many metres below the ground on; 0 stands for nothing.
const STEPS: f64 = 2048.0;
const BELOW: f64 = 4.0;
/// Colours before the finish are kept in so many steps to one.
const SHADES: f32 = 128.0;

/// A finished part of a still picture.
#[derive(Clone, Debug, Default)]
pub struct Cutting {
    /// Points across and down, and finer points in one of them each way.
    pub cols: usize,
    pub rows: usize,
    pub fine: usize,
    /// How high what the finer points show stands.
    up: Vec<u16>,
    /// The slope of each point, as a number.
    pub(super) slope: Vec<u16>,
    /// The colours before the finish, and the picture.
    pub(super) col: Vec<[u16; 3]>,
    base: Vec<[u8; 3]>,
}

/// The height on a row of finer points where the key is 0, and how much a key raises it: for a flat lens without roll.
fn row_of(t: &Lens, y: f64) -> [f64; 2] {
    [t.r[1][1] * (t.cy - y) / t.s + t.at[1], t.r[1][2]]
}

impl Cutting {
    /// About how many bytes it takes.
    pub fn bytes(&self) -> usize {
        (self.up.len() + self.slope.len()) * 2 + self.col.len() * 6 + self.base.len() * 3
    }
    /// The picture: red, green and blue of each point.
    pub fn picture(&self) -> &[[u8; 3]] {
        &self.base
    }
    /// Whether a point shows leaves.
    pub fn leaf(&self, i: usize) -> bool {
        plain::is_leaf(self.slope[i])
    }
    /// The colour of a point before the finish.
    pub(super) fn raw(&self, i: usize) -> [f32; 4] {
        let [r, g, b] = self.col[i].map(|v| f32::from(v) / SHADES);
        [r, g, b, 255.0]
    }
    /// The keys of a run of finer points on the row `y` of the cutting, seen through `t` on its row `at`.
    pub(super) fn keys(&self, t: &Lens, at: f64, y: usize, xs: std::ops::Range<usize>) -> impl Iterator<Item = f32> + '_ {
        let [low, by] = row_of(t, at);
        let row = y * self.cols * self.fine;
        let per = 1.0 / by;
        self.up[row + xs.start..row + xs.end].iter().map(move |&up| if up == 0 { -1e9 } else { ((f64::from(up) * (1.0 / STEPS) - BELOW - low) * per) as f32 })
    }
    /// The key of the middle of a point, as `keys` gives it.
    pub(super) fn middle(&self, t: &Lens, at: f64, x: usize, y: usize) -> f32 {
        let m = self.fine >> 1;
        let x = x * self.fine + m;
        self.keys(t, at, y * self.fine + m, x..x + 1).next().unwrap_or(-1e9)
    }
}

impl View {
    /// The same area out of the picture without leaves (`bare`), opaque where `whole` shows leaves.
    pub fn cut_bare(&self, [x0, y0, x1, y1]: Area, whole: &Cutting) -> Vec<[u8; 4]> {
        let l = &self.still;
        let points = (y0..=y1).flat_map(|y| &l.base.as_chunks::<4>().0[y * l.cols + x0..y * l.cols + x1 + 1]);
        points.enumerate().map(|(i, c)| if whole.leaf(i) { [c[0], c[1], c[2], 255] } else { [0; 4] }).collect()
    }
    /// Cuts an area out of the still picture that `draw_window` drew. With it the number of the lump each point shows in
    /// the world of this view, -1 for none.
    pub fn cut_out(&self, area: Area) -> (Cutting, Vec<i32>) {
        let ([x0, y0, x1, y1], l) = (area, &self.still);
        let (cols, rows, fine) = (x1 + 1 - x0, y1 + 1 - y0, l.k * l.q);
        let mut out = Cutting { cols, rows, fine, slope: plain::slopes(l, &self.sight, area), ..Cutting::default() };
        out.up.reserve_exact(cols * rows * fine * fine);
        for y in y0 * fine..(y1 + 1) * fine {
            let [low, by] = row_of(&l.t, y as f64 + 0.5);
            let up = |key: f32| if key < -1e8 { 0 } else { ((low + f64::from(key) * by + BELOW) * STEPS + 0.5).clamp(1.0, 65535.0) as u16 };
            out.up.extend(l.key[y * l.w + x0 * fine..][..cols * fine].iter().map(|k| up(*k)));
        }
        let world = &self.sight.world.lumps;
        let (mut lumps, mut last) = (Vec::with_capacity(cols * rows), 0);
        for y in y0..=y1 {
            let row = y * l.cols + x0..y * l.cols + x1 + 1;
            out.col.extend(l.colours().as_chunks::<4>().0[row.clone()].iter().map(|c| [c[0], c[1], c[2]].map(|v| (v * SHADES + 0.5) as u16)));
            out.base.extend(l.base.as_chunks::<4>().0[row].iter().map(|c| [c[0], c[1], c[2]]));
            for x in x0..=x1 {
                let id = l.ids[(y * fine + (fine >> 1)) * l.w + x * fine + (fine >> 1)];
                lumps.push(usize::try_from(id).map_or(-1, |t| {
                    if !world.get(last).is_some_and(|l| t >= l.t0 && t < l.t1) {
                        last = world.partition_point(|l| l.t1 <= t);
                    }
                    last as i32
                }));
            }
        }
        (out, lumps)
    }
}
