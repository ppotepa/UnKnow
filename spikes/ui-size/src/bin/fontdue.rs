//! A font rasteriser only: lays out and rasterises a line from a TTF file given as the
//! second argument. The font file is not in the binary; its size is reported apart.
#[path = "../out.rs"]
mod out;
fn main() {
    let path = std::env::args().nth(2).unwrap_or_default();
    let data = std::fs::read(path).unwrap_or_default();
    let mut px = vec![0u8; 640 * 480];
    if let Ok(font) = fontdue::Font::from_bytes(data, fontdue::FontSettings::default()) {
        let mut x = 10usize;
        for ch in "Good day.".chars() {
            let (m, bm) = font.rasterize(ch, 13.0);
            for (i, v) in bm.iter().enumerate() {
                let (cx, cy) = (x + i % m.width.max(1), 20 + i / m.width.max(1));
                px[cy * 640 + cx] = *v;
            }
            x += m.advance_width as usize;
        }
    }
    out::save(&px);
}
