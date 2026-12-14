//! Writes a frame to a file as an 8-bit BMP, for checks that need no window.

use platform::Frame;

pub fn bmp(frame: &Frame) -> Vec<u8> {
    let (w, h) = (frame.w, frame.h);
    // Each row of a BMP is padded to a whole number of four bytes.
    let stride = w.div_ceil(4) * 4;
    let offset = 14 + 40 + 256 * 4;
    let data = stride * h;
    let mut out = Vec::with_capacity(offset + data);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((offset + data) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    // A negative height stores the rows from the top down.
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for c in frame.palette.iter() {
        out.extend_from_slice(&[c.b, c.g, c.r, 0]);
    }
    for row in frame.pixels.chunks(w) {
        out.extend_from_slice(row);
        out.resize(out.len() + stride - w, 0);
    }
    out
}
