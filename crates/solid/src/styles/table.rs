//! The numbers of a style and their limits (`WORLD_STYLE`, `WORLD_CHOICES`), as the controls of a page or a game show
//! them.
use super::LayerKind;
use crate::style::{Drawing, Edges};

/// One number of a style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knob {
    /// The group it is shown in, one of `GROUPS`.
    pub group: &'static str,
    /// Its key in the style file.
    pub key: &'static str,
    /// What a control calls it.
    pub name: &'static str,
    /// The plain value: nothing added.
    pub plain: f64,
    /// The least it can be.
    pub least: f64,
    /// The most it can be.
    pub most: f64,
    /// The step a control moves it by; a look's number is rounded to it.
    pub step: f64,
    /// The layer it is only for, if it is not for both.
    pub only: Option<LayerKind>,
}
impl Knob {
    /// The number of this key.
    pub fn named(key: &str) -> Option<&'static Knob> {
        NUMBERS.iter().find(|n| n.key == key)
    }
    /// Whether it does anything in a layer (`forLayer`).
    pub fn is_for(&self, layer: LayerKind) -> bool {
        self.only.is_none_or(|l| l == layer)
    }
}

/// The key as the tables hold it, of a number or a choice.
pub(super) fn key(key: &str) -> Option<&'static str> {
    match key {
        "draw" => Some("draw"),
        "edges" => Some("edges"),
        _ => Knob::named(key).map(|n| n.key),
    }
}

/// The groups in their order.
pub const GROUPS: [&str; 6] = ["picture", "light", "colour", "strokes", "edges", "finish"];

/// The ways to draw, with what a control calls them.
pub const DRAWINGS: [(Drawing, &str); 3] = [(Drawing::Pixels, "Points"), (Drawing::Smooth, "Smooth"), (Drawing::Fine, "Made fine, then small")];

/// Which edges get a line, with what each means.
pub const EDGES: [(Edges, &str); 5] = [
    (Edges::None, "no edges at all, only colours and shade"),
    (Edges::Outer, "one line round the whole figure"),
    (Edges::All, "a full dark line round every part, joints too"),
    (Edges::Mixed, "a strong line outside, a thin soft one round every part"),
    (Edges::Smart, "a strong line outside and where one part stands well in front of another, a soft one between parts that touch, none where a limb grows out of the body"),
];

const LIVE: Option<LayerKind> = Some(LayerKind::Live);
const STILL: Option<LayerKind> = Some(LayerKind::Still);

const fn knob(group: &'static str, key: &'static str, name: &'static str, [plain, least, most, step]: [f64; 4], only: Option<LayerKind>) -> Knob {
    Knob { group, key, name, plain, least, most, step, only }
}

/// All numbers, group by group. 0 lines: as many as the screen has.
pub const NUMBERS: [Knob; 38] = [
    knob("picture", "lines", "Lines of the picture", [0.0, 0.0, 1080.0, 20.0], None),
    knob("picture", "samples", "Finer points in each", [2.0, 1.0, 4.0, 1.0], None),
    knob("picture", "fineEdges", "Fine only at edges", [0.0, 0.0, 1.0, 1.0], STILL),
    knob("picture", "facets", "Flat facets", [0.0, 0.0, 1.0, 0.05], LIVE),
    knob("picture", "wobble", "Corners jump from point to point", [0.0, 0.0, 1.0, 0.05], LIVE),
    knob("light", "contrast", "Contrast", [1.1, 0.3, 2.0, 0.05], None),
    knob("light", "cast", "Cast shadows", [0.8, 0.0, 1.5, 0.05], None),
    knob("light", "blur", "Soft edges of shadows", [0.3, 0.0, 3.0, 0.05], None),
    knob("light", "fill", "Light in the shade", [1.0, 0.0, 2.0, 0.05], None),
    knob("light", "inTones", "Light chooses the tone", [0.0, 0.0, 1.0, 0.05], None),
    knob("light", "corners", "Dark corners", [0.9, 0.0, 1.5, 0.05], None),
    knob("light", "shine", "Shine", [1.0, 0.0, 2.0, 0.05], None),
    knob("light", "rim", "Light round the edge", [0.0, 0.0, 1.0, 0.05], None),
    knob("colour", "tones", "Tones of one colour", [11.0, 0.0, 20.0, 1.0], None),
    knob("colour", "soft", "Soft steps between tones", [0.0, 0.0, 1.0, 0.05], None),
    knob("colour", "skinSoft", "Soft steps on skin", [0.0, 0.0, 1.0, 0.05], None),
    knob("colour", "saturation", "Strength of colours", [1.0, 0.0, 2.0, 0.05], None),
    knob("colour", "shade", "Colour in the shadows", [1.0, 0.0, 2.0, 0.05], None),
    knob("colour", "paper", "Bare paper", [0.0, 0.0, 1.0, 0.05], None),
    knob("colour", "texture", "Grain of cloth and skin", [1.0, 0.0, 2.0, 0.05], None),
    knob("colour", "strands", "Locks of hair", [1.0, 0.3, 2.0, 0.05], LIVE),
    knob("colour", "folds", "Folds", [1.0, 0.0, 2.5, 0.05], LIVE),
    knob("strokes", "dither", "Chequered shade", [0.0, 0.0, 1.5, 0.05], None),
    knob("strokes", "hatch", "Drawn lines in the shade", [0.0, 0.0, 1.5, 0.05], None),
    knob("strokes", "hatchGap", "Space between the lines", [1.0, 0.5, 2.5, 0.05], None),
    knob("strokes", "hatchHue", "Colour in the lines", [0.3, 0.0, 1.0, 0.05], None),
    knob("strokes", "brush", "Brush strokes", [0.0, 0.0, 1.5, 0.05], None),
    knob("edges", "outline", "Outer width", [1.0, 0.0, 2.0, 0.05], None),
    knob("edges", "outerDark", "Outer darkness", [0.86, 0.2, 1.0, 0.01], None),
    knob("edges", "inner", "Inner width", [1.0, 0.0, 1.0, 0.05], None),
    knob("edges", "innerDark", "Inner darkness", [0.3, 0.0, 0.6, 0.01], None),
    knob("edges", "step", "Depth for a strong line", [0.035, 0.0, 0.15, 0.005], None),
    knob("edges", "ink", "Black in the line", [0.0, 0.0, 1.0, 0.05], None),
    knob("finish", "bloom", "Light that spills over", [0.0, 0.0, 2.0, 0.05], STILL),
    knob("finish", "vignette", "Dark towards the border", [0.0, 0.0, 1.0, 0.05], None),
    knob("finish", "deep", "Deep darks", [0.0, 0.0, 1.0, 0.05], None),
    knob("finish", "warmth", "Warm lights, cold darks", [0.0, 0.0, 1.0, 0.05], None),
    knob("finish", "noise", "Grain of the picture", [0.0, 0.0, 1.0, 0.05], None),
];
