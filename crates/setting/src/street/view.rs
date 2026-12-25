//! The measure of the street's picture. The camera looks from above, 45 degrees down and without perspective, so the
//! whole map is one wide picture: a place of the ground lies on a fixed point of it, and the screen is a window that moves
//! by whole points. The picture is drawn in pieces fixed to the map. The camera looks north or is turned from there
//! (`Measure::turn`): then all of this is so for the map as it lies turned before it.
//!
//! Points of the screen are counted from the north-west corner of the map, which stays where it is at any turn; a point of
//! the picture (`Measure::point` of the screen's, as the style asks) likewise.

use super::reach::Ground;
use solid::math::{app, round, ry, RAD};
use solid::{Camera, Drawing, Lens, Style, Window, M3};
use std::f64::consts::FRAC_1_SQRT_2;

/// Points of the screen to a tile of the map, across.
pub const TILE_POINTS: f64 = 64.0;
/// About so many points of the screen a piece is wide and high.
const PIECE: f64 = 256.0;
/// Corners take their dark from what stands so near, in metres: a window is drawn wider by it.
const CORNER: f64 = 0.16;

/// The place looked at, in whole points of the screen: across, and down the ground.
pub type Centre = [i64; 2];
/// The number of a piece: across and down, counted from the corner of the map.
pub type Id = [i32; 2];
/// Pieces from the first two numbers to the last two, both among them.
pub type Ids = [i32; 4];
/// Points of the picture, the same way.
pub type Points = [i64; 4];

/// The measure of a picture for a size of the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    /// The screen.
    pub w: usize,
    pub h: usize,
    /// Points of the screen to a metre of the ground across, and down it.
    pub across: f64,
    pub down: f64,
    /// Points of the screen to a point of the picture, and finer points in one, each way.
    pub point: i64,
    pub fine: usize,
    /// Points of the picture along each side of a piece: a multiple of four, as the painter's nets repeat.
    pub side: i64,
    /// Points of the picture drawn round a window and cut off.
    pub edge: i64,
    /// Points to a metre of the map of the sun.
    pub sun: f64,
    /// How far the camera is turned from the north, in degrees: at 90 it looks west.
    pub turn: f64,
}
impl Measure {
    /// `style`: that of the still picture, which says how many lines it has.
    pub fn of(tile_m: f64, style: &Style, w: usize, h: usize) -> Measure {
        let across = TILE_POINTS / tile_m;
        let point = if style.lines != 0.0 { round(h as f64 / style.lines).max(1.0) } else { 1.0 };
        let most = if style.draw == Drawing::Fine { 2.6e6 } else { 4.2e6 };
        let points = (w as f64 / point).ceil() * (h as f64 / point).ceil();
        let mut fine = round(style.samples).max(1.0);
        while fine > 1.0 && points * fine * fine > most {
            fine -= 1.0;
        }
        let four = |v: f64| (v / 4.0).ceil().max(1.0) as i64 * 4;
        let side = round(PIECE / point / 4.0).max(1.0) as i64 * 4;
        Measure { w, h, across, down: across * FRAC_1_SQRT_2, point: point as i64, fine: fine as usize, side, edge: four(CORNER * across / point + 2.0), sun: (2.0 * across / point).clamp(36.0, 64.0), turn: 0.0 }
    }
    /// The same, looking another way.
    pub fn turned(self, turn: f64) -> Measure {
        Measure { turn, ..self }
    }
    /// The world as it lies before the camera: across, up, and toward it.
    pub fn way(&self) -> M3 {
        ry(-self.turn * RAD)
    }
    /// The size of the screen in points of the picture.
    pub fn full(&self) -> [usize; 2] {
        [self.w, self.h].map(|v| v.div_ceil(self.point as usize))
    }
    /// Points of the picture to a metre across.
    pub fn metre(&self) -> f64 {
        self.across / self.point as f64
    }
    /// The centre that shows a place of the ground (metres) in the middle.
    pub fn centre(&self, x: f64, z: f64) -> Centre {
        let [x, _, z] = app(&self.way(), [x, 0.0, z]);
        [(x * self.across).round() as i64, (z * self.down).round() as i64]
    }
    /// The first point of the screen when it looks at a centre.
    pub fn corner(&self, c: Centre) -> [i64; 2] {
        [c[0] - self.w as i64 / 2, c[1] - self.h as i64 / 2]
    }
    /// The points of the picture that the screen shows.
    pub fn seen(&self, c: Centre) -> Points {
        let (p, [x, y]) = (self.point, self.corner(c));
        [x.div_euclid(p), y.div_euclid(p), (x + self.w as i64 - 1).div_euclid(p), (y + self.h as i64 - 1).div_euclid(p)]
    }
    /// The pieces that hold these points.
    pub fn pieces(&self, of: Points) -> Ids {
        of.map(|v| v.div_euclid(self.side) as i32)
    }
    /// The points of a piece, or of several.
    pub fn points(&self, [x0, y0, x1, y1]: Ids) -> Points {
        let at = |v: i32| i64::from(v) * self.side;
        [at(x0), at(y0), at(x1 + 1) - 1, at(y1 + 1) - 1]
    }
    /// The ground that points of the picture show.
    pub fn ground(&self, [x0, y0, x1, y1]: Points) -> Ground {
        let p = self.point as f64;
        let rect = [x0 as f64 * p / self.across, y0 as f64 * p / self.down, (x1 + 1) as f64 * p / self.across, (y1 + 1) as f64 * p / self.down];
        Ground { rect, way: self.way() }
    }
    /// How the whole picture is seen, for points of the picture.
    pub fn lens(&self) -> Lens {
        let r = Lens::of(&Camera { yaw: self.turn, pitch: 45.0, span: 1.0, ..Camera::default() }, 1.0, 1.0, 1.0).r;
        Lens::new(r, [0.0; 3], self.metre(), 0.0, 0.0, 400.0, true)
    }
    /// The window that shows these points.
    pub fn window(&self, [x0, y0, x1, y1]: Points) -> Window {
        Window { first: [x0, y0], cols: (x1 + 1 - x0) as usize, rows: (y1 + 1 - y0) as usize, point: self.point as usize, fine: self.fine, lens: self.lens() }
    }
}

/// Points or pieces grown by so many on every side.
pub fn wider<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T>>([x0, y0, x1, y1]: [T; 4], by: T) -> [T; 4] {
    [x0 - by, y0 - by, x1 + by, y1 + by]
}
/// Whether the first holds the second.
pub fn holds<T: PartialOrd>(a: &[T; 4], b: &[T; 4]) -> bool {
    a[0] <= b[0] && a[1] <= b[1] && a[2] >= b[2] && a[3] >= b[3]
}
/// Whether two of them meet.
pub fn meet<T: PartialOrd>(a: &[T; 4], b: &[T; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}
/// The pieces of a span, row by row.
pub fn each([x0, y0, x1, y1]: Ids) -> impl Iterator<Item = Id> {
    (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| [x, y]))
}
