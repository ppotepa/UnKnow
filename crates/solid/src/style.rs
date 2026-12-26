//! The numbers of a style: what the painter and the finish read (`WORLD_STYLE` and `WORLD_PLAIN` of `styles.js`, the
//! mock-up's global `TUNE` while a layer is drawn).
//!
//! A renderer (background or live, from above or in a room) has one `Style`. How the four renderers follow each other,
//! the ready looks and the file a game keeps are in `styles.rs` and `looks.rs`.
use crate::json::Val;

/// How a layer is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawing {
    /// Clear points.
    Pixels,
    /// Smooth.
    Smooth,
    /// Made fine, then small.
    Fine,
}
impl Drawing {
    /// Every way with the name the style file uses for it.
    pub const ALL: [(Drawing, &'static str); 3] = [(Drawing::Pixels, "pixels"), (Drawing::Smooth, "smooth"), (Drawing::Fine, "fine")];
    /// The name in the style file.
    pub fn name(self) -> &'static str {
        Drawing::ALL.iter().find(|(d, _)| *d == self).map_or("pixels", |(_, n)| n)
    }
    /// The way of this name.
    pub fn named(name: &str) -> Option<Drawing> {
        Drawing::ALL.iter().find(|(_, n)| *n == name).map(|(d, _)| *d)
    }
}
/// Which edges get a line: `EDGES` of the character mock-up's `config.js`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edges {
    None,
    Outer,
    All,
    Mixed,
    Smart,
}
impl Edges {
    pub const ALL: [(Edges, &'static str); 5] = [(Edges::None, "none"), (Edges::Outer, "outer"), (Edges::All, "all"), (Edges::Mixed, "mixed"), (Edges::Smart, "smart")];
    pub fn name(self) -> &'static str {
        Edges::ALL.iter().find(|(e, _)| *e == self).map_or("smart", |(_, n)| n)
    }
    pub fn named(name: &str) -> Option<Edges> {
        Edges::ALL.iter().find(|(_, n)| *n == name).map(|(e, _)| *e)
    }
}

macro_rules! style {
    ($($field:ident $key:literal $plain:literal $what:literal;)*) => {
        /// One renderer's numbers. The field names are the mock-up's keys in snake case.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Style {
            $(#[doc = $what] pub $field: f64,)*
            pub draw: Drawing,
            pub edges: Edges,
        }
        impl Style {
            /// The keys of the numbers as the mock-up and the style file write them, in the mock-up's order.
            pub const KEYS: &'static [&'static str] = &[$($key),*];
            /// `WORLD_PLAIN`: a renderer that changes nothing.
            pub fn plain() -> Style {
                Style { $($field: $plain,)* draw: Drawing::Pixels, edges: Edges::Smart }
            }
            /// The number under a key of the mock-up.
            pub fn get(&self, key: &str) -> Option<f64> {
                match key { $($key => Some(self.$field),)* _ => None }
            }
            /// Sets the number under a key of the mock-up; false when there is no such key.
            pub fn set(&mut self, key: &str, value: f64) -> bool {
                match key { $($key => self.$field = value,)* _ => return false }
                true
            }
        }
    };
}
style! {
    lines "lines" 0.0 "Lines of the picture; 0: as many as the screen has.";
    samples "samples" 2.0 "Finer points in each point of the picture.";
    fine_edges "fineEdges" 0.0 "A picture made fine paints all finer points only at edges (still layer).";
    facets "facets" 0.0 "Flat facets (live layer).";
    wobble "wobble" 0.0 "Corners jump from point to point (live layer).";
    contrast "contrast" 1.1 "Contrast of the light.";
    cast "cast" 0.8 "How dark a cast shadow is.";
    blur "blur" 0.3 "Soft edges of shadows.";
    fill "fill" 1.0 "Light in the shade.";
    in_tones "inTones" 0.0 "How much the light chooses the tone.";
    corners "corners" 0.9 "Dark in corners.";
    shine "shine" 1.0 "Shine of smooth stuff.";
    rim "rim" 0.0 "Light on the rim.";
    tones "tones" 11.0 "Tones of each colour.";
    soft "soft" 0.0 "Soft steps between tones.";
    skin_soft "skinSoft" 0.0 "Soft steps between tones of skin.";
    saturation "saturation" 1.0 "Saturation.";
    shade "shade" 1.0 "Colour of the shade.";
    paper "paper" 0.0 "Paper.";
    texture "texture" 1.0 "How much of a texture shows.";
    strands "strands" 1.0 "Strands of hair (live layer).";
    folds "folds" 1.0 "Folds of cloth (live layer).";
    dither "dither" 0.0 "Dither between tones.";
    hatch "hatch" 0.0 "Hatching in the shade.";
    hatch_gap "hatchGap" 1.0 "Gap of the hatching.";
    hatch_hue "hatchHue" 0.3 "Hue of the hatching.";
    brush "brush" 0.0 "Strokes of a brush.";
    outline "outline" 1.0 "Width of the outer line.";
    outer_dark "outerDark" 0.86 "How dark the outer line is.";
    inner "inner" 1.0 "Width of inner lines.";
    inner_dark "innerDark" 0.3 "How dark inner lines are.";
    step "step" 0.035 "The step of depth that makes an inner line.";
    ink "ink" 0.0 "Ink.";
    bloom "bloom" 0.0 "Light that spills over (still layer).";
    vignette "vignette" 0.0 "Dark toward the border of the picture.";
    deep "deep" 0.0 "Deep darks: darker below the middle, brighter above it.";
    warmth "warmth" 0.0 "Warm lights, cold darks.";
    noise "noise" 0.0 "Grain of the picture.";
}

impl Style {
    /// A style from a map of the mock-up's keys; what the map does not say stays plain.
    pub fn read(v: &Val) -> Style {
        let mut s = Style::plain();
        for (k, x) in v.entries() {
            match (k.as_str(), x) {
                ("edges", Val::Str(name)) => s.edges = Edges::named(name).unwrap_or(s.edges),
                ("draw", Val::Str(name)) => s.draw = Drawing::named(name).unwrap_or(s.draw),
                (key, Val::Num(n)) => {
                    s.set(key, *n);
                }
                _ => {}
            }
        }
        s
    }
    /// The style as a map with the mock-up's keys, in its order.
    pub fn write(&self) -> Val {
        let mut v = Val::map();
        for key in Style::KEYS {
            v.set(key, self.get(key).unwrap_or(0.0));
        }
        v.set("draw", self.draw.name()).set("edges", self.edges.name());
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_reads_what_it_wrote() {
        let mut s = Style::plain();
        s.hatch_gap = 2.5;
        s.edges = Edges::Outer;
        s.draw = Drawing::Fine;
        assert_eq!(Style::read(&s.write()), s);
        assert_eq!(Style::KEYS.len(), 38);
        assert_eq!(Style::plain().get("outerDark"), Some(0.86));
    }
}
