//! Writes a sheet of 32 people as a PNG: each person's figure (native size 48) beside its portrait
//! (96 pixels square), people made from seeds 1 to 32, scaled twice. Prints how many figures and
//! how many portraits differ. Usage: people_sheet <out.png>.

use art::people::{self, Facing, Person};
use art::scene::put;
use platform::Frame;
use present::{palette, Canvas};
use std::collections::HashSet;

const SIZE: i32 = 48;
const COLS: i32 = 8;
const PEOPLE: i32 = 32;
const SCALE: usize = 2;

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "people-sheet.png".to_string());
    let (fw, fh) = people::figure_size(SIZE);
    let (pw, ph) = (2 * SIZE, 2 * SIZE);
    let cell_w = fw + pw + 12;
    let cell_h = ph.max(fh) + 16;
    let (w, h) = (COLS * cell_w + 8, (PEOPLE / COLS) * cell_h + 8);
    let mut frame = Frame::new(w as usize, h as usize);
    palette::apply(&palette::PALETTES[0], &mut frame);
    let mut figures = HashSet::new();
    let mut portraits = HashSet::new();
    {
        let mut c = Canvas::new(&mut frame);
        c.clear(palette::GRASS);
        for i in 0..PEOPLE {
            let seed = i as u64 + 1;
            let who = Person::from_seed(seed);
            let fig = people::figure(&who, Facing::Down, 0, seed, SIZE);
            let por = people::portrait(&who, seed, 2 * SIZE);
            figures.insert(fig.px.clone());
            portraits.insert(por.px.clone());
            let (x, y) = (4 + (i % COLS) * cell_w, 4 + (i / COLS) * cell_h);
            put(&mut c, &fig, x, y + ph.max(fh) - fh);
            put(&mut c, &por, x + fw + 4, y);
            c.text(x, y + ph.max(fh) + 4, &format!("seed {seed}"), palette::INK, 1);
        }
    }
    println!("32 people: {} different figures, {} different portraits", figures.len(), portraits.len());
    let rgb = rgb_scaled(&frame);
    let png = art::png::encode_rgb((w as usize * SCALE) as u32, (h as usize * SCALE) as u32, &rgb);
    std::fs::write(&path, png).expect("write the sheet");
    println!("wrote {path}");
}

/// The frame as RGB bytes, each pixel repeated `SCALE` times in both directions.
fn rgb_scaled(frame: &Frame) -> Vec<u8> {
    let (w, h) = (frame.w * SCALE, frame.h * SCALE);
    let mut out = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let c = frame.palette[frame.pixels[(y / SCALE) * frame.w + x / SCALE] as usize];
            out.extend_from_slice(&[c.r, c.g, c.b]);
        }
    }
    out
}
