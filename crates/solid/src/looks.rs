//! The ready looks (`looks.js`) and what a styling starts with.
use crate::palette::{PaletteChoice, PaletteUse};
use crate::style::{Drawing, Edges};
use crate::styles::{Renderer, Rendering, Set, Styling};

/// A ready style. Any of them can be used for a background and for what lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Its key in the style file.
    pub key: &'static str,
    /// What a control calls it.
    pub name: &'static str,
    /// What it is like, in one line.
    pub about: &'static str,
    /// What differs from the plain style.
    pub numbers: &'static [(&'static str, Set)],
}
impl Look {
    /// The look of this key.
    pub fn named(key: &str) -> Option<&'static Look> {
        WORLD_LOOKS.iter().find(|l| l.key == key)
    }
}

const fn n(x: f64) -> Set {
    Set::Number(x)
}

/// The ten looks (`WORLD_LOOKS`), in the mock-up's order.
pub static WORLD_LOOKS: [Look; 10] = [
    Look {
        key: "pixels",
        name: "Pixel art",
        about: "clear points, few tones, a dark line round everything",
        numbers: &[("lines", n(360.0)), ("samples", n(3.0)), ("tones", n(7.0)), ("soft", n(0.25)), ("skinSoft", n(0.75)), ("dither", n(0.3)), ("inTones", n(1.0)), ("contrast", n(1.0)), ("texture", n(0.7)), ("innerDark", n(0.3))],
    },
    Look {
        key: "console",
        name: "Old console",
        about: "large points, few tones, chequered shade",
        numbers: &[("lines", n(200.0)), ("samples", n(3.0)), ("tones", n(4.0)), ("soft", n(0.2)), ("dither", n(0.9)), ("inTones", n(1.0)), ("contrast", n(1.0)), ("ink", n(0.6)), ("innerDark", n(0.45)), ("texture", n(0.35)), ("saturation", n(1.3)), ("corners", n(0.4)), ("strands", n(0.7))],
    },
    Look {
        key: "puppet",
        name: "Bright toy",
        about: "large points, cheerful colours",
        numbers: &[("lines", n(220.0)), ("samples", n(3.0)), ("tones", n(4.0)), ("soft", n(0.45)), ("inTones", n(1.0)), ("contrast", n(0.8)), ("fill", n(1.5)), ("cast", n(0.35)), ("saturation", n(1.5)), ("shade", n(1.4)), ("texture", n(0.1)), ("ink", n(0.15)), ("innerDark", n(0.15)), ("folds", n(0.5)), ("corners", n(0.3)), ("shine", n(1.6))],
    },
    Look {
        key: "old",
        name: "Old prerender",
        about: "a room modelled finely, then made small: soft shadows, spilling light, deep but readable corners",
        numbers: &[("draw", Set::Draw(Drawing::Fine)), ("lines", n(240.0)), ("samples", n(3.0)), ("fineEdges", n(1.0)), ("edges", Set::Edges(Edges::None)), ("tones", n(0.0)), ("contrast", n(1.25)), ("texture", n(1.0)), ("cast", n(1.4)), ("blur", n(1.2)), ("corners", n(1.1)), ("shine", n(1.5)), ("fill", n(1.2)), ("saturation", n(0.9)), ("bloom", n(0.8)), ("vignette", n(0.35)), ("deep", n(0.4)), ("warmth", n(0.5)), ("noise", n(0.15))],
    },
    Look {
        key: "facets",
        name: "Few facets",
        about: "a live solid of flat facets in large points",
        numbers: &[("lines", n(300.0)), ("samples", n(2.0)), ("edges", Set::Edges(Edges::None)), ("tones", n(0.0)), ("contrast", n(1.5)), ("inTones", n(0.5)), ("texture", n(0.6)), ("folds", n(1.0)), ("strands", n(0.8)), ("corners", n(0.4)), ("cast", n(1.0)), ("shine", n(1.0)), ("rim", n(0.25)), ("facets", n(1.0)), ("wobble", n(0.25))],
    },
    Look {
        key: "plain",
        name: "As it is",
        about: "the solids and their light, nothing added",
        numbers: &[("draw", Set::Draw(Drawing::Smooth)), ("edges", Set::Edges(Edges::None)), ("tones", n(0.0)), ("texture", n(1.0)), ("contrast", n(1.1)), ("blur", n(0.8))],
    },
    Look {
        key: "cartoon",
        name: "Cartoon",
        about: "flat colours, a thick black line",
        numbers: &[("draw", Set::Draw(Drawing::Smooth)), ("tones", n(3.0)), ("soft", n(0.15)), ("inTones", n(0.7)), ("texture", n(0.1)), ("cast", n(0.6)), ("corners", n(0.2)), ("shine", n(0.4)), ("edges", Set::Edges(Edges::Mixed)), ("outline", n(1.7)), ("outerDark", n(1.0)), ("ink", n(0.85)), ("innerDark", n(0.55)), ("saturation", n(1.35)), ("shade", n(0.8)), ("folds", n(0.7)), ("strands", n(0.7))],
    },
    Look {
        key: "comic",
        name: "Comic",
        about: "a black line round every part, shade drawn with lines",
        numbers: &[("draw", Set::Draw(Drawing::Smooth)), ("tones", n(3.0)), ("inTones", n(0.6)), ("texture", n(0.2)), ("contrast", n(1.2)), ("edges", Set::Edges(Edges::All)), ("hatch", n(0.45)), ("hatchGap", n(1.5)), ("fill", n(1.35)), ("cast", n(0.6)), ("outline", n(1.6)), ("outerDark", n(1.0)), ("ink", n(1.0)), ("saturation", n(1.2)), ("corners", n(0.4))],
    },
    Look {
        key: "ink",
        name: "Coloured ink",
        about: "washes of colour and pen lines",
        numbers: &[("draw", Set::Draw(Drawing::Smooth)), ("tones", n(3.0)), ("soft", n(0.4)), ("inTones", n(0.5)), ("texture", n(0.3)), ("contrast", n(0.45)), ("paper", n(0.6)), ("saturation", n(0.7)), ("hatch", n(0.55)), ("hatchGap", n(1.4)), ("fill", n(1.6)), ("cast", n(0.5)), ("outline", n(1.2)), ("outerDark", n(1.0)), ("ink", n(1.0)), ("innerDark", n(0.6)), ("shade", n(0.3)), ("corners", n(0.4))],
    },
    Look {
        key: "painting",
        name: "Painting",
        about: "no line, broad strokes",
        numbers: &[("draw", Set::Draw(Drawing::Smooth)), ("tones", n(9.0)), ("soft", n(0.9)), ("inTones", n(0.4)), ("texture", n(0.9)), ("contrast", n(1.15)), ("brush", n(1.05)), ("edges", Set::Edges(Edges::None)), ("saturation", n(1.3)), ("shade", n(1.8)), ("blur", n(1.5)), ("fill", n(1.15)), ("corners", n(1.1))],
    },
];
const PIXELS: &Look = &WORLD_LOOKS[0];
const OLD: &Look = &WORLD_LOOKS[3];

/// What everything starts with (`WORLD_START`, `freshStyling`).
pub fn start() -> Styling {
    let still = Rendering::fresh(PIXELS);
    let live = Rendering { from: Some(Renderer::AboveStill), ..Rendering::fresh(PIXELS) };
    let room = Rendering { own: vec![("lines", n(240.0))], ..Rendering::fresh(PIXELS) };
    let palette = PaletteChoice { from: PaletteUse::Scene, count: 256.0, ..PaletteChoice::default() };
    Styling::new([still, live, Rendering::fresh(OLD), room], [0.2, 0.5], palette)
}
