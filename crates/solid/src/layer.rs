//! A layer: the picture of one renderer, with every buffer between the solids and the screen (`Layer` of
//! `spikes/world-2d5/draw.js`).
//!
//! Three sizes: `cols` by `rows` points of the layer (`W`, `H`); `gw` by `gh` points before the picture is made small
//! (`GW`, `GH`, `k` times as many each way); `w` by `h` finer points that a point is worked out from (`q` times as many
//! again). Where the mock-up keeps one array under two names, it is kept once here; the field says which.
use crate::lens::Lens;
use crate::math::V3;
use crate::paint::Tones;
use crate::style::Style;

mod steps;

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

/// What the finish does to one point: the `at` of the mock-up's `finishOf(...)`.
pub trait PointFinish: Send + Sync {
    /// Changes the colour (0 to 255) of the point `x`, `y` of the layer. `col`: the layer's colours before the finish
    /// (`Layer::colours`, the `raw` of `finishOf`), for a finish that looks at the neighbours of a point.
    fn at(&self, col: &[f32], c: &mut V3, x: usize, y: usize);
    /// The light that spills over, three numbers a point, `cols` by `rows`; `None` when nothing does.
    fn glow(&self) -> Option<&[f32]>;
}
/// How a palette finds the colour for one point: the `map` of the mock-up's `makePalette(...)`.
pub trait PointPalette: Send + Sync {
    /// Changes the colour (0 to 255) of the point `x`, `y`; `skin`: the point is skin.
    fn map(&mut self, c: &mut V3, x: usize, y: usize, skin: bool);
    /// The same palette once more: both layers may use one.
    fn copy(&self) -> Box<dyn PointPalette>;
}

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
    /// What the painter keeps between calls. Written by `paint::prepare`.
    pub tones: Tones,
    /// The finish at work (`finish`). Written by `View::colours`.
    pub finish: Option<Box<dyn PointFinish>>,
    /// The palette at work (`palette`). Written by `View::colours`.
    pub palette: Option<Box<dyn PointPalette>>,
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
            tones: Tones::default(),
            finish: None,
            palette: None,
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
    pub fn show(&mut self, c: &mut V3, x: usize, y: usize, skin: bool) {
        if let Some(finish) = &self.finish {
            finish.at(self.colours(), c, x, y);
        }
        if let Some(palette) = &mut self.palette {
            palette.map(c, x, y, skin);
        }
    }
}
/// A number stored into a byte as the mock-up's clamped arrays store it: a half goes to the even one, 0 to 255.
pub fn byte(x: f64) -> u8 {
    x.round_ties_even() as u8
}
