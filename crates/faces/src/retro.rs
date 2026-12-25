//! The retro pass: a painted portrait becomes palette indexes.

use present::palette::{self as pal, PALETTES};
use procedural_characters::ColorPalette;
use std::cell::RefCell;

/// The colours a portrait may use: ink, paper, skins, hairs, cloths, wood, plaster, straw, slate and trims. The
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

const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];

/// How far the dither may push a colour toward its neighbour in the palette, 0 to 1.
const DITHER: f64 = 0.6;

/// How much of the difference from its surroundings is added to a pixel, so that eyes and lips survive the size.
const SHARPEN: f32 = 0.7;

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

    fn nearest(&self, rgb: [u8; 3], x: usize, y: usize) -> u8 {
        self.swatch(rgb, (f64::from(BAYER[y % 4][x % 4]) + 0.5) / 16.0, DITHER)
    }

    /// Without a dither.
    fn plain(&self, rgb: [u8; 3]) -> u8 {
        self.swatch(rgb, 0.5, 0.0)
    }

    fn swatch(&self, rgb: [u8; 3], threshold: f64, dither: f64) -> u8 {
        // Skin, hair and leather are warm and keep to warm swatches; blue and green cloth uses them all.
        let warm = rgb[0] > rgb[2] && rgb[0] >= rgb[1];
        let chosen = self.palette.quantize(rgb, threshold, dither, warm);
        let at = self.colors.iter().position(|c| *c == chosen).expect("the palette answers with a swatch");
        self.indexes[at]
    }
}

thread_local! {
    static SWATCHES: Swatches = Swatches::new();
}

/// The colour itself, or the nearest one that grows dark at night if it does not.
pub fn dimming(index: u8) -> u8 {
    if !glows(index) {
        return index;
    }
    let c = PALETTES[0].colors[index as usize];
    SWATCHES.with(|swatches| swatches.nearest([c.r, c.g, c.b], 0, 0))
}

/// A pixel with its difference from the eight around it made larger. Pixels off the person do not count.
fn sharpened(rgba: &[u8], [w, h]: [usize; 2], x: usize, y: usize) -> [u8; 3] {
    let at = |x: usize, y: usize| &rgba[(y * w + x) * 4..][..4];
    let (mut sum, mut n) = ([0.0_f32; 3], 0.0);
    for j in y.saturating_sub(1)..(y + 2).min(h) {
        for i in x.saturating_sub(1)..(x + 2).min(w) {
            let p = at(i, j);
            if p[3] >= 128 {
                (0..3).for_each(|k| sum[k] += f32::from(p[k]));
                n += 1.0;
            }
        }
    }
    let p = at(x, y);
    std::array::from_fn(|k| {
        let own = f32::from(p[k]);
        (own + (own - sum[k] / n) * SHARPEN).round().clamp(0.0, 255.0) as u8
    })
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

/// Palette indexes of a painted portrait (straight RGBA): hard edges, an ink outline, a dithered backdrop.
pub fn press(rgba: &[u8], [w, h]: [usize; 2], seed: u64) -> Vec<u8> {
    let solid = |x: i32, y: i32| {
        // the picture's edge is not the person's: below and beside it the body goes on
        let (x, y) = (x.clamp(0, w as i32 - 1) as usize, y.clamp(0, h as i32 - 1) as usize);
        rgba[(y * w + x) * 4 + 3] >= 128
    };
    let tint = pal::SLATE + (seed % 2) as u8;
    SWATCHES.with(|swatches| {
        let mut out = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (i, j) = (x as i32, y as i32);
                out.push(if solid(i, j) {
                    // The half-clear rim was painted on nothing: its colour is already the person's own.
                    swatches.nearest(sharpened(rgba, [w, h], x, y), x, y)
                } else if w >= 24 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| solid(i + a, j + b)) {
                    pal::INK
                } else {
                    // Darker toward the bottom, in dithered steps.
                    let level = y * 16 / h;
                    let step = u8::from(level < usize::from(BAYER[y % 4][x % 4]));
                    tint + step
                });
            }
        }
        out
    })
}
