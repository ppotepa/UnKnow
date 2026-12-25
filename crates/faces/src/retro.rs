//! The retro pass: a painted picture of a person becomes palette indexes.

use present::palette::{self as pal, PALETTES};
use procedural_characters::ColorPalette;
use std::cell::RefCell;

/// The colours a picture of a person may use: ink, paper, skins, hairs, cloths, wood, plaster, straw, slate and trims. The
/// ground, leaf and water greens and blues stay out, so a shaded cheek never turns to grass.
const RANGES: [(u8, u8); 9] = [
    (pal::INK, 2),
    (pal::SKIN, 4),
    (pal::HAIR, 8),
    (pal::CLOTH, 16),
    (pal::WOOD, 16),
    (pal::SKIN2, 4),
    (pal::TRIM, 8),
    (pal::HAIR_AGE, 4),
    (pal::ROCK_DARK, 2),
];

struct Swatches {
    indexes: Vec<u8>,
    colors: Vec<[u8; 3]>,
    palette: ColorPalette,
}

/// True for a colour that stays as bright at night as by day, like the paper of the side. On a face it would shine.
fn glows(index: u8) -> bool {
    let light = |name: &str| {
        let palette = PALETTES.iter().find(|p| p.name == name).expect("a palette of the game");
        let c = palette.colors[index as usize];
        u32::from(c.r) * 2 + u32::from(c.g) * 5 + u32::from(c.b)
    };
    let day = light("daylight");
    day > 8 * 60 && light("night") * 4 > day * 3
}

impl Swatches {
    fn new() -> Self {
        let mut indexes: Vec<u8> = Vec::new();
        let mut colors: Vec<[u8; 3]> = Vec::new();
        for index in RANGES.iter().flat_map(|&(first, n)| first..first + n) {
            let c = PALETTES[0].colors[index as usize];
            let rgb = [c.r, c.g, c.b];
            if !glows(index) && !colors.contains(&rgb) {
                indexes.push(index);
                colors.push(rgb);
            }
        }
        let palette = ColorPalette::new(&colors, true).expect("the ranges hold fewer than 256 colours");
        Swatches { indexes, colors, palette }
    }

    /// The swatch nearest to a colour, without a dither.
    fn plain(&self, rgb: [u8; 3]) -> u8 {
        // Skin, hair and leather are warm and keep to warm swatches; blue and green cloth uses them all.
        let warm = rgb[0] > rgb[2] && rgb[0] >= rgb[1];
        let chosen = self.palette.quantize(rgb, 0.5, 0.0, warm);
        let at = self.colors.iter().position(|c| *c == chosen).expect("the palette answers with a swatch");
        self.indexes[at]
    }
}

thread_local! {
    static SWATCHES: Swatches = Swatches::new();
}

/// Colours are looked up this finely: so many steps to a channel.
const FINE: usize = 32;

thread_local! {
    /// The swatch of every colour asked for so far; `CLEAR` where nobody asked.
    static NEAR: RefCell<Vec<u8>> = RefCell::new(vec![art::CLEAR; FINE * FINE * FINE]);
}

/// Palette indexes of a painted figure (straight RGBA), clear round it. The engine drew its lines already, and a dither
/// would crawl over a body that moves.
pub fn figure(rgba: &[u8]) -> Vec<u8> {
    NEAR.with(|near| {
        let mut near = near.borrow_mut();
        rgba.chunks_exact(4).map(|p| if p[3] < 128 { art::CLEAR } else { looked_up(&mut near, p) }).collect()
    })
}

/// Palette indexes of a whole picture (RGBA with every pixel opaque): the nearest colour for each, without a dither.
pub fn plain(rgba: &[u8]) -> Vec<u8> {
    NEAR.with(|near| {
        let mut near = near.borrow_mut();
        rgba.chunks_exact(4).map(|p| looked_up(&mut near, p)).collect()
    })
}

/// The swatch of a pixel, from the table of colours asked for so far.
fn looked_up(near: &mut [u8], p: &[u8]) -> u8 {
    let step = 256 / FINE;
    let cell = [p[0], p[1], p[2]].map(|c| usize::from(c) / step);
    let at = (cell[0] * FINE + cell[1]) * FINE + cell[2];
    if near[at] == art::CLEAR {
        let rgb = cell.map(|c| (c * step + step / 2) as u8);
        near[at] = SWATCHES.with(|swatches| swatches.plain(rgb));
    }
    near[at]
}
