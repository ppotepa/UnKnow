//! Writes the study pictures as BMP files into a folder (the first argument, default `.`):
//! `scene-N.bmp` and `people-N.bmp` for the native tile sizes N = 16, 24, 32 and 48.
//! Each is a whole 640 by 480 frame. The converter that scaled and converted them was removed.

use art::scene;
use platform::Frame;
/// The study is made at this frame size.
const SCREEN_W: usize = 640;
const SCREEN_H: usize = 480;

fn bmp(frame: &Frame) -> Vec<u8> {
    let (w, h) = (SCREEN_W as u32, SCREEN_H as u32);
    let offset = 14 + 40 + 1024;
    let mut out = Vec::new();
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(offset + w * h).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&w.to_le_bytes());
    out.extend_from_slice(&h.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(w * h).to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&2835u32.to_le_bytes());
    out.extend_from_slice(&256u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for c in frame.palette.iter() {
        out.extend_from_slice(&[c.b, c.g, c.r, 0]);
    }
    for row in (0..SCREEN_H).rev() {
        out.extend_from_slice(&frame.pixels[row * SCREEN_W..(row + 1) * SCREEN_W]);
    }
    out
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    for size in [16, 24, 32, 48] {
        let lines = vec![
            format!("Native tile {size} px, frame {SCREEN_W}x{SCREEN_H}, scale 2"),
            format!("Visible: {} x {} tiles", SCREEN_W as i32 / size, (SCREEN_H as i32 - scene::panel_height(size)) / size),
            format!("Portrait {} px, figure {} x {} px", 2 * size, size, size * 3 / 2),
            "The woodcutter: axe, hat, leather jerkin.".to_string(),
        ];
        let mut f = Frame::new(SCREEN_W, SCREEN_H);
        scene::study_scene(&mut f, size, 2024, &lines);
        std::fs::write(format!("{dir}/scene-{size}.bmp"), bmp(&f)).unwrap();
        let mut g = Frame::new(SCREEN_W, SCREEN_H);
        scene::people_sheet(&mut g, size, 777);
        std::fs::write(format!("{dir}/people-{size}.bmp"), bmp(&g)).unwrap();
    }
}
