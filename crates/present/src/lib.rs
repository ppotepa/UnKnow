//! Drawing into a `platform::Frame`: a clipping canvas, an 8x8 font and palettes.
#![forbid(unsafe_code)]

pub mod canvas;
pub mod font;
pub mod light;
pub mod lighting;
pub mod palette;
pub mod sprite;
pub mod tiles;
pub mod ui;

pub use canvas::Canvas;

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;

    fn fnv1a(data: &[u8]) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for &b in data {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }

    #[test]
    fn fixed_drawing_hash_is_pinned() {
        let mut f = Frame::new(640, 480);
        let mut c = Canvas::new(&mut f);
        c.clear(palette::GRASS);
        c.fill(10, 10, 100, 40, palette::WATER);
        c.outline(8, 8, 104, 44, palette::INK);
        c.text(16, 20, "Hello, World! 123", palette::PAPER, 1);
        c.text(300, 400, "Scale 3", palette::ACCENT, 3);
        assert_eq!(fnv1a(&f.pixels), PINNED);
    }

    const PINNED: u64 = 12764212811140846659;
}
