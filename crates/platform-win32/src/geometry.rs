//! How a frame is fitted to a client area: the whole scale, the dark border and the mapping of a point.

use super::*;

/// The height a whole scale is measured against: a screen less tall than this is
/// drawn at scale 1, one at least this tall at scale 2, one twice this at scale 4, and so on.
pub(super) const BASE_H: i32 = 1080;

/// The most colours a frame pixel is shown with each way (`Frame::fine`).
const MOST_FINE: i32 = 2;

/// The colours each way of a frame pixel in a window of `scale`: it divides the scale.
pub(super) fn fine_for(scale: i32) -> usize {
    scale.clamp(1, MOST_FINE) as usize
}

/// The frame for a screen or client area of `cw` by `ch`: the whole scale, 1 below
/// 1080 lines and else `2 * (ch / 1080)`, and the area divided by it. Returns
/// (width, height, scale). What the division leaves over is a dark border.
pub(super) fn frame_for(cw: i32, ch: i32) -> (usize, usize, i32) {
    let scale = if ch < BASE_H { 1 } else { 2 * (ch / BASE_H) };
    ((cw / scale).max(1) as usize, (ch / scale).max(1) as usize, scale)
}

/// Where a frame of `fw` by `fh` sits in a client area of `cw` by `ch`: the left
/// and top offsets of the border, and the largest whole scale that fits (at least 1).
pub(super) fn layout(cw: i32, ch: i32, fw: usize, fh: usize) -> (i32, i32, i32) {
    let (fw, fh) = (fw.max(1) as i32, fh.max(1) as i32);
    let factor = (cw / fw).min(ch / fh).max(1);
    let (iw, ih) = (fw * factor, fh * factor);
    (((cw - iw) / 2).max(0), ((ch - ih) / 2).max(0), factor)
}

/// Turns a client-area point into coordinates of a frame of `fw` by `fh`, taking
/// out the border and the scale, and says whether the point is over the frame itself.
pub(super) fn client_to_frame(cx: i32, cy: i32, cw: i32, ch: i32, fw: usize, fh: usize) -> (i32, i32, bool) {
    let (x0, y0, factor) = layout(cw, ch, fw, fh);
    let (x, y) = ((cx - x0).div_euclid(factor), (cy - y0).div_euclid(factor));
    (x, y, (0..fw as i32).contains(&x) && (0..fh as i32).contains(&y))
}

/// The two signed 16-bit halves of a mouse message's `lParam`.
pub(super) fn lparam_point(l: LPARAM) -> (i32, i32) {
    ((l & 0xFFFF) as u16 as i16 as i32, ((l >> 16) & 0xFFFF) as u16 as i16 as i32)
}
