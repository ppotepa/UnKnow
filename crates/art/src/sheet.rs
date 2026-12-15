//! The reference sheet of the palettes: for each palette, its 64 colours and every tile of the
//! game in colour and in grey (luminance only), so that a palette can be checked by eye.

use crate::png;
use platform::{Frame, Rgb};
use present::palette::{self, Palette, PALETTES};
use present::tiles::{tile, ALL};
use present::Canvas;

/// Width of the sheet in pixels: 64 swatches of 12, or 15 tiles of 48 with a margin.
pub const WIDTH: usize = 768;
/// Height of one palette's block.
const BLOCK: usize = 130;
/// Top margin before the first block.
const TOP: usize = 8;
/// Tile size on the sheet.
const TILE: i32 = 32;

/// The sheet as RGB pixels, `WIDTH` wide, top to bottom: one block per palette.
pub fn rgb() -> (u32, u32, Vec<u8>) {
    let height = TOP + PALETTES.len() * BLOCK;
    let mut out = vec![0u8; WIDTH * height * 3];
    for (n, p) in PALETTES.iter().enumerate() {
        block(p, &mut out, TOP + n * BLOCK);
    }
    (WIDTH as u32, height as u32, out)
}

/// The brightness of a colour as the sheet shows it in grey: the same weights as the palette
/// tests, 30, 59 and 11 in a hundred.
pub fn luma(c: Rgb) -> u8 {
    ((c.r as u32 * 30 + c.g as u32 * 59 + c.b as u32 * 11) / 100) as u8
}

/// Draws one palette's block at row `y0` of `out`: its name, the 64 colours in colour and in
/// grey, then the tiles in colour and in grey, the names of the tiles under the colour row.
fn block(p: &Palette, out: &mut [u8], y0: usize) {
    let mut frame = Frame::new(WIDTH, BLOCK);
    palette::apply(p, &mut frame);
    let mut c = Canvas::new(&mut frame);
    // Swatches: index i is drawn as colour i, in colour (y 12) and in grey (y 26).
    for i in 0..64i32 {
        c.fill(i * 12, 12, 11, 11, i as u8);
        c.fill(i * 12, 26, 11, 11, i as u8);
    }
    // Tiles in colour, at y 44.
    for (i, art) in ALL.iter().enumerate() {
        tile(&mut c, 8 + i as i32 * 48, 44, TILE, *art, i as u32, 0);
    }
    // Tiles in grey, at y 90: the same pixels, drawn again.
    for (i, art) in ALL.iter().enumerate() {
        tile(&mut c, 8 + i as i32 * 48, 90, TILE, *art, i as u32, 0);
    }
    let px = |x: usize, y: usize| -> Rgb {
        let idx = frame.pixels[y * WIDTH + x] as usize;
        p.colors[idx]
    };
    for y in 0..BLOCK {
        for x in 0..WIDTH {
            let grey_row = (26..37).contains(&y) || (90..122).contains(&y);
            let colour = if (12..122).contains(&y) { Some(px(x, y)) } else { None };
            let c = match colour {
                Some(c) if grey_row => {
                    let g = luma(c);
                    Rgb { r: g, g, b: g }
                }
                Some(c) => c,
                None => Rgb::default(),
            };
            let at = ((y0 + y) * WIDTH + x) * 3;
            out[at] = c.r;
            out[at + 1] = c.g;
            out[at + 2] = c.b;
        }
    }
    // Text: the palette's name, and the name of each tile under its colour row.
    text(out, y0, 8, 0, p.name);
    for (i, art) in ALL.iter().enumerate() {
        text(out, y0, 8 + i as i32 * 48, 78, &format!("{:?}", art));
    }
}

/// Writes `s` in white at (x, y) of the block that starts at row `y0`, in the sheet's own pixels.
fn text(out: &mut [u8], y0: usize, x: i32, y: i32, s: &str) {
    let mut scratch = Frame::new(8 * s.chars().count() + 8, 10);
    Canvas::new(&mut scratch).text(0, 0, s, 1, 1);
    let w = scratch.w;
    for (k, &v) in scratch.pixels.iter().enumerate() {
        if v == 0 {
            continue;
        }
        let (sx, sy) = ((k % w) as i32, (k / w) as i32);
        let (px, py) = (x + sx, y0 as i32 + y + sy);
        if px < 0 || py < 0 || px as usize >= WIDTH {
            continue;
        }
        let at = (py as usize * WIDTH + px as usize) * 3;
        if at + 2 < out.len() {
            out[at..at + 3].copy_from_slice(&[255, 255, 255]);
        }
    }
}

/// The sheet as a PNG file.
pub fn png() -> Vec<u8> {
    let (w, h, pixels) = rgb();
    png::encode_rgb(w, h, &pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sheet_has_one_block_per_palette_and_is_a_png() {
        let (w, h, pixels) = rgb();
        assert_eq!(w as usize, WIDTH);
        assert_eq!(h as usize, TOP + PALETTES.len() * BLOCK);
        assert_eq!(pixels.len(), (w * h * 3) as usize);
        let png = png();
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    }

    #[test]
    fn the_grey_row_of_a_swatch_is_grey_and_the_colour_row_is_the_palette() {
        let (w, _, pixels) = rgb();
        // The first swatch of the first palette, in colour (y 12..23) and in grey (y 26..36).
        let at = |y: usize| ((TOP + y) * w as usize + 3) * 3;
        let colour = PALETTES[0].colors[0];
        assert_eq!(&pixels[at(14)..at(14) + 3], &[colour.r, colour.g, colour.b]);
        let grey = &pixels[at(28)..at(28) + 3];
        assert!(grey[0] == grey[1] && grey[1] == grey[2]);
    }
}
