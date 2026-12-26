//! A layer: the picture of one renderer, with every buffer between the solids and the screen (`Layer` of
//! `spikes/world-2d5/draw.js`).
//!
//! Three sizes: `cols` by `rows` points of the layer (`W`, `H`); `gw` by `gh` points before the picture is made small
//! (`GW`, `GH`, `k` times as many each way); `w` by `h` finer points that a point is worked out from (`q` times as many
//! again). Where the mock-up keeps one array under two names, it is kept once here; the field says which.
use crate::finish::{self, Finish};
use crate::lens::Lens;
use crate::math::V3;
use crate::paint::{KnownLights, Tones};
use crate::palette::{Palette, Point};
use crate::style::Style;

mod kept;
mod steps;
mod window;

pub(crate) use kept::Under;
pub use window::Window;

/// Ids from here on are triangles of what moves: the triangle's number in the world of movers is `id - P0`.
pub const P0: i32 = 1 << 28;
/// The bit of a mask that says: a body and its edge.
pub const BODY: u8 = 128;
/// The bit of a mask that says: the shade under a foot.
pub const CONTACT: u8 = 64;
/// The opacity of a point of skin, so that a palette can keep its colours for it.
pub const SKIN: f32 = 254.0;
/// Added to the number of a part of what moves where a layer keeps parts.
pub const MOVING_PART: i32 = 70000;

/// A box of points, all four sides inside it: `[x0, y0, x1, y1]`.
pub type Area = [usize; 4];

/// The picture of one renderer.
pub struct Layer {
    /// What lives, drawn over what stands still.
    pub live: bool,
    /// The style at work while this layer is drawn: what the mock-up's painter reads from `TUNE`. Written by `size`.
    pub style: Style,
    /// Points of the picture across (`W`). This and the other sizes are written by `size`.
    pub cols: usize,
    /// Points of the picture down (`H`).
    pub rows: usize,
    /// A point of the layer covers so many points of the screen each way.
    pub point: usize,
    /// Finer points to a point of the picture before it is made small, each way.
    pub q: usize,
    /// The picture is worked out so many times larger and then made small (`K`); 1 but for a finely made background.
    pub k: usize,
    /// `cols * k`.
    pub gw: usize,
    /// `rows * k`.
    pub gh: usize,
    /// `cols * k * q`.
    pub w: usize,
    /// `rows * k * q`.
    pub h: usize,
    /// The lens for the finer points (`T`). Written by `look`.
    pub t: Lens,
    /// f32, `w` by `h`: the key of what is nearest, -1e9 for nothing. Written by the fill. In the still layer this is
    /// also the mock-up's `key0`.
    pub key: Vec<f32>,
    /// i32, `w` by `h`: the id of the nearest triangle, -1 for nothing, from `P0` on one that moves. Written by the
    /// fill. In the still layer this is also the mock-up's `ids0`.
    pub ids: Vec<i32>,
    /// f32, `w` by `h`: `key` without those who move. Written by the fill; empty in the still layer.
    pub key0: Vec<f32>,
    /// i32, `w` by `h`: `ids` without those who move. Written by the fill; empty in the still layer.
    pub ids0: Vec<i32>,
    /// What those who move have covered in `key` and `ids` of a layer without `key0` and `ids0`: a box of finer points and
    /// its rows. Written by `View::draw_live`.
    pub(crate) under: Vec<Under>,
    /// f32, `gw` by `gh`: how far from the eye the middle of a point lies, 1e9 for nothing (`Z`). Written by `outline`.
    pub z: Vec<f32>,
    /// f32, `gw` by `gh`: the same with the things that can be used, whose corners darken the floor (`Zn`). Written by
    /// `outline_used`; empty in the live layer, where the mock-up's `Zn` is `Z`: read it through `corner_z`.
    pub zn: Vec<f32>,
    /// i32, `gw` by `gh`: the part of the middle of a point, from `MOVING_PART` on one that moves, -1 for nothing.
    /// Written by `outline`.
    pub part: Vec<i32>,
    /// f32, `gw` by `gh`, four numbers a point: colour 0 to 255 as the light gives it, and how much the point covers
    /// (0 to 255, `SKIN` for skin). Written by the painter (`paint`).
    pub raw: Vec<f32>,
    /// f32, `cols` by `rows`, four numbers a point: `raw` made small. Written by `shrink`; empty while `k` is 1, where
    /// the mock-up's `col` is `raw`: read it through `colours`.
    pub col: Vec<f32>,
    /// u8, `cols` by `rows`, four numbers a point: the picture without those who move, after the finish and the
    /// palette. Written by `develop`.
    pub base: Vec<u8>,
    /// u8, `cols` by `rows`, four numbers a point: the picture as it is shown. `base`, then written over by the painter
    /// (`sway`, `shade`, `body_paint`).
    pub out: Vec<u8>,
    /// u8, `cols` by `rows`: bits that say what may have changed there: 1 the sun's shadow of a mover, 2, 4, 8 a lamp's
    /// (`LitLamp::bit`), `CONTACT`, `BODY`. Good only inside `touched`. Written by `View::draw_live` and `mark_bodies`.
    pub mask: Vec<u8>,
    /// The boxes of points round things that can be used (live layer). Written by `View::parts`.
    pub boxes: Vec<Area>,
    /// The boxes of points that those who move, or their shadows, have changed. Written by `View::draw_live`.
    pub touched: Vec<Area>,
    /// The boxes of points round those who move (live layer). Written by `View::draw_live`.
    pub bodies: Vec<Area>,
    /// The points that show leaves, as places in the picture; `None` until `sway` has looked for them. Forgotten when
    /// the layer is painted anew.
    pub leaves: Option<Vec<u32>>,
    /// u8, `cols` by `rows`: 1 where a point shows leaves. Written by `sway`.
    pub leafy: Vec<u8>,
    /// What is known of the light of the points that a shadow of those who move has crossed; empty until then. Written
    /// by the painter, forgotten when the layer is painted anew.
    pub known: KnownLights,
    /// What the painter keeps between calls. Written by `paint::prepare`.
    pub tones: Tones,
    /// The place of the first point in the picture this layer is a window of. Written by `window`; else 0, 0.
    pub first: [i64; 2],
    /// The finish at work (`finish`). Written by `View::colours`.
    pub finish: Option<Finish>,
    /// The palette at work (`palette`). Written by `View::colours`.
    pub palette: Option<Palette>,
    /// The most threads that work on this layer at once; the picture is the same with any number. Written by
    /// `View::threads`.
    pub threads: usize,
}

impl Layer {
    /// A layer without a size.
    pub fn new(live: bool) -> Layer {
        Layer {
            live,
            style: Style::plain(),
            cols: 0,
            rows: 0,
            point: 1,
            q: 1,
            k: 1,
            gw: 0,
            gh: 0,
            w: 0,
            h: 0,
            t: Lens::new([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3], 1.0, 0.0, 0.0, 400.0, true),
            key: Vec::new(),
            ids: Vec::new(),
            key0: Vec::new(),
            ids0: Vec::new(),
            under: Vec::new(),
            z: Vec::new(),
            zn: Vec::new(),
            part: Vec::new(),
            raw: Vec::new(),
            col: Vec::new(),
            base: Vec::new(),
            out: Vec::new(),
            mask: Vec::new(),
            boxes: Vec::new(),
            touched: Vec::new(),
            bodies: Vec::new(),
            leaves: None,
            leafy: Vec::new(),
            known: KnownLights::default(),
            tones: Tones::default(),
            first: [0; 2],
            finish: None,
            palette: None,
            threads: 1,
        }
    }
    /// The distances that corners are darkened by (`Zn`).
    pub fn corner_z(&self) -> &[f32] {
        if self.live {
            &self.z
        } else {
            &self.zn
        }
    }
    /// The colours before the finish, `cols` by `rows`, four numbers a point (`col`).
    pub fn colours(&self) -> &[f32] {
        if self.k > 1 {
            &self.col
        } else {
            &self.raw
        }
    }
    /// Colours as the light gives them -> as the finish and the palette show them. `skin`: this point is skin.
    pub fn show(&self, c: &mut V3, x: usize, y: usize, skin: bool) {
        finish::show(self.finish.as_ref(), self.palette.as_ref(), self.colours(), c, x, y, skin);
    }
    /// The same for a point of one who moves: what is no skin of them may have the colours kept for skin as well
    /// (`Point::Body`).
    pub fn show_body(&self, c: &mut V3, x: usize, y: usize, skin: bool) {
        let point = if skin { Point::Skin } else { Point::Body };
        finish::show_of(self.finish.as_ref(), self.palette.as_ref(), self.colours(), c, x, y, point);
    }
}
/// A number stored into a byte as the mock-up's clamped arrays store it: a half goes to the even one, 0 to 255.
#[inline]
pub fn byte(x: f64) -> u8 {
    // numbers from 2^52 on have no part after the point: the sum itself rounds a half to the even one
    const WHOLE: f64 = 4_503_599_627_370_496.0;
    (x.clamp(0.0, 255.0) + WHOLE - WHOLE) as u8
}

#[cfg(test)]
mod tests {
    use super::byte;

    #[test]
    fn a_byte_is_the_nearest_whole_number() {
        for x in (-40..5000).map(|i| f64::from(i) / 16.0).chain([0.499_999_999_999_999_94, 254.5, 255.4, 1e30, -1e30, -0.0, f64::NAN, f64::INFINITY]) {
            assert_eq!(byte(x), x.round_ties_even() as u8, "{x}");
        }
    }
}
