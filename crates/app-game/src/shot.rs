//! Writes a frame to a file as a BMP, for checks that need no window: 24-bit from its colours when it has
//! them, `fine` of them each way to a pixel of the frame, else 8-bit from its palette.

use platform::Frame;

pub fn bmp(frame: &Frame) -> Vec<u8> {
    if frame.rgb.len() == frame.w * frame.fine * frame.h * frame.fine {
        return bmp24(frame);
    }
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

/// A 24-bit BMP of the frame's colours (`rgb`, 0x00RRGGBB), `fine` times the frame's size each way, rows from
/// the top, each padded to four bytes.
fn bmp24(frame: &Frame) -> Vec<u8> {
    let (w, h) = (frame.w * frame.fine, frame.h * frame.fine);
    let stride = (w * 3).div_ceil(4) * 4;
    let offset = 14 + 40;
    let data = stride * h;
    let mut out = Vec::with_capacity(offset + data);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((offset + data) as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(offset as u32).to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&(-(h as i32)).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for row in frame.rgb.chunks(w) {
        for &p in row {
            out.extend_from_slice(&[p as u8, (p >> 8) as u8, (p >> 16) as u8]);
        }
        out.resize(out.len() + stride - w * 3, 0);
    }
    out
}
