//! Writes a frame to a file as an 8-bit BMP, for checks that need no window.

use platform::{Frame, SCREEN_H, SCREEN_W};

pub fn bmp(frame: &Frame) -> Vec<u8> {
    let offset = 14 + 40 + 256 * 4;
    let mut out = Vec::with_capacity(offset + frame.pixels.len());
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((offset + frame.pixels.len()) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(SCREEN_W as i32).to_le_bytes());
    // A negative height stores the rows from the top down.
    out.extend_from_slice(&(-(SCREEN_H as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for c in frame.palette.iter() {
        out.extend_from_slice(&[c.b, c.g, c.r, 0]);
    }
    out.extend_from_slice(&frame.pixels);
    out
}
