//! Writes one BMP of a single person at one size: four facings, the walk to the right, a portrait.
//! Usage: closeup <out.bmp> <size> <seed>. For looking closely while working on the drawing.

use art::people::{self, Facing, Person};
use art::scene::put;
use platform::Frame;
use present::{palette, Canvas};

/// The study is made at this frame size.
const SCREEN_W: usize = 640;
const SCREEN_H: usize = 480;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (size, seed): (i32, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let who = if seed == 0 { art::scene::woodcutter() } else { Person::from_seed(seed) };
    let mut f = Frame::new(SCREEN_W, SCREEN_H);
    palette::apply(&palette::PALETTES[0], &mut f);
    let mut c = Canvas::new(&mut f);
    c.clear(palette::GRASS);
    let (fw, fh) = people::figure_size(size);
    for (i, facing) in [Facing::Down, Facing::Up, Facing::Left, Facing::Right].iter().enumerate() {
        put(&mut c, &people::figure(&who, *facing, 0, 1, size), 4 + i as i32 * (fw + 4), 4);
    }
    for step in 0..4u8 {
        put(&mut c, &people::figure(&who, Facing::Right, step, 1, size), 4 + step as i32 * (fw + 4), 12 + fh);
    }
    put(&mut c, &people::portrait(&who, 1, 2 * size), 4 + 4 * (fw + 4), 4);
    let _ = (SCREEN_W, SCREEN_H);
    let bytes = {
        let mut out = Vec::new();
        let (w, h) = (SCREEN_W as u32, SCREEN_H as u32);
        let off = 14 + 40 + 1024;
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&(off + w * h).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&off.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&w.to_le_bytes());
        out.extend_from_slice(&h.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&8u16.to_le_bytes());
        for _ in 0..6 {
            out.extend_from_slice(&0u32.to_le_bytes());
        }
        out.truncate(14 + 40);
        out[30..34].copy_from_slice(&0u32.to_le_bytes());
        out[46..50].copy_from_slice(&256u32.to_le_bytes());
        for c in f.palette.iter() {
            out.extend_from_slice(&[c.b, c.g, c.r, 0]);
        }
        for row in (0..SCREEN_H).rev() {
            out.extend_from_slice(&f.pixels[row * SCREEN_W..(row + 1) * SCREEN_W]);
        }
        out
    };
    std::fs::write(&a[1], bytes).unwrap();
}
