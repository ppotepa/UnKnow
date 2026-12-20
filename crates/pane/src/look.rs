use platform::Rgb;
use present::palette as pal;
use crate::*;

// ---------------------------------------------------------------- look

/// How a window's border is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Border {
    /// One ink line, a light inner line.
    Single,
    /// Two frame lines with paper between.
    Double,
    /// Light top-left, dark bottom-right.
    Bevel,
}

/// The look of the interface: palette roles and shapes, generated from a seed and the
/// palette in use. Holds indexes only, so a palette switch recolours it for free.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub paper: u8,
    pub paper_dark: u8,
    pub ink: u8,
    pub faint: u8,
    pub accent: u8,
    pub on_accent: u8,
    pub frame: u8,
    pub frame_light: u8,
    pub shadow: u8,
    pub border: Border,
    /// Pixels cut off each corner: 0 square, 1 or 2 rounded.
    pub corner: i32,
    /// Shadow offset in pixels; 0 for none.
    pub drop: i32,
    /// Title bar: 0 solid, 1 striped, 2 dithered.
    pub title_fill: u8,
    pub seed: u64,
}

fn luma(c: Rgb) -> i32 {
    (c.r as i32 * 30 + c.g as i32 * 59 + c.b as i32 * 11) / 100
}

/// A counter-based draw, as the kernel does it: a pure function of seed and salt.
pub fn mix(seed: u64, salt: u64) -> u64 {
    let mut z = seed ^ salt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

impl Theme {
    /// Picks the roles by the lightness of the current palette and the shapes by the seed.
    pub fn generate(seed: u64, colors: &[Rgb; 64]) -> Theme {
        let l = |i: u8| luma(colors[i as usize]);
        // Paper: the lighter of the paper-like roles; ink: the darker of the ink-like ones.
        let paper = *[pal::PAPER, pal::PATH, pal::WALL].iter().max_by_key(|&&i| l(i)).unwrap();
        let ink = *[pal::INK, pal::VOID].iter().filter(|&&i| i != 0).min_by_key(|&&i| l(i)).unwrap();
        // A second paper: the nearest role a little darker than paper.
        let paper_dark = *[pal::WALL, pal::WALL_ALT, pal::FIELD, pal::PATH, pal::ROCK_LIGHT]
            .iter()
            .filter(|&&i| l(i) < l(paper) - 8)
            .min_by_key(|&&i| (l(paper) - 24 - l(i)).abs())
            .unwrap_or(&pal::SHADE);
        // The frame: a darker role with enough contrast to paper, chosen by the seed.
        let woods = [pal::TRUNK, pal::DOOR, pal::ROOF_ALT, pal::CLOTH_DARK + 5, pal::CLOTH_DARK + 6, pal::ROCK_DARK, pal::LEAF];
        let fit: Vec<u8> = woods.iter().copied().filter(|&i| l(paper) - l(i) > 90).collect();
        let frame = if fit.is_empty() { ink } else { fit[(mix(seed, 1) % fit.len() as u64) as usize] };
        let lights = [pal::ROOF_LIGHT, pal::FENCE, pal::ROCK_LIGHT, pal::WALL_ALT, pal::CROP];
        let frame_light = *lights.iter().min_by_key(|&&i| (l(i) - (l(frame) + l(paper)) / 2).abs()).unwrap();
        let border = [Border::Single, Border::Double, Border::Bevel][(mix(seed, 2) % 3) as usize];
        Theme {
            paper,
            paper_dark,
            ink,
            faint: pal::SHADE,
            accent: pal::ACCENT,
            on_accent: paper,
            frame,
            frame_light,
            shadow: ink,
            border,
            corner: [2, 3, 3, 4][(mix(seed, 3) % 4) as usize],
            drop: 3 + (mix(seed, 4) % 3) as i32,
            title_fill: (mix(seed, 5) % 3) as u8,
            seed,
        }
    }
}

/// An 8x8 icon made from a seed and a word: mirrored noise in a 6x7 cell, like a maker's mark.
pub fn icon(seed: u64, word: &str) -> [u8; 8] {
    let h = word.bytes().fold(seed, |a, b| mix(a, b as u64));
    let mut rows = [0u8; 8];
    for (y, row) in rows.iter_mut().enumerate().take(7) {
        for x in 0..3 {
            let on = (mix(h, (y * 3 + x) as u64) % 100) < 52 || (x == 2 && y % 3 == 1);
            if on {
                *row |= 0x80 >> (x + 1);
                *row |= 0x80 >> (6 - x);
            }
        }
    }
    rows
}
