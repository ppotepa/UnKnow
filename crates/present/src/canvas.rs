//! A clipping canvas over a frame.

use crate::font::{self, LIFT};
use platform::Frame;

/// Draws palette-indexed shapes and text into a frame, or into a part of one,
/// clipped to it. Coordinates are those of the canvas: (0, 0) is its top left.
pub struct Canvas<'a> {
    frame: &'a mut Frame,
    /// Where the canvas's (0, 0) lies in the frame; never negative.
    ox: i64,
    oy: i64,
    /// The canvas's own (logical) width and height, whether or not it reaches past its parent.
    w: i32,
    h: i32,
    /// The frame column and row just past what this canvas may draw on: the
    /// canvas's own edge intersected with every ancestor's and with the frame.
    cx1: i64,
    cy1: i64,
}

impl<'a> Canvas<'a> {
    /// Wraps a whole frame for drawing.
    pub fn new(frame: &'a mut Frame) -> Self {
        let (w, h) = (frame.w as i32, frame.h as i32);
        Canvas { frame, ox: 0, oy: 0, w, h, cx1: w as i64, cy1: h as i64 }
    }

    /// A canvas over the part of this one of `w` by `h` at (x, y), with its own
    /// (0, 0) at that corner and clipped to that part and to the frame.
    pub fn part(&mut self, x: i32, y: i32, w: i32, h: i32) -> Canvas<'_> {
        let (x, y) = (x.max(0) as i64, y.max(0) as i64);
        let (w, h) = (w.max(0), h.max(0));
        let (ox, oy) = (self.ox + x, self.oy + y);
        // The part may not draw outside its parent's clip, whatever its own size says.
        let cx1 = (ox + w as i64).min(self.cx1);
        let cy1 = (oy + h as i64).min(self.cy1);
        Canvas { frame: &mut *self.frame, ox, oy, w, h, cx1, cy1 }
    }

    /// The canvas's width in pixels: the frame's, or the part's.
    pub fn width(&self) -> i32 {
        self.w
    }

    /// The canvas's height in pixels.
    pub fn height(&self) -> i32 {
        self.h
    }

    /// The canvas's width and height in pixels.
    pub fn size(&self) -> (i32, i32) {
        (self.width(), self.height())
    }

    /// Sets every pixel of the canvas to `color`.
    pub fn clear(&mut self, color: u8) {
        if self.ox == 0
            && self.oy == 0
            && (self.w, self.h) == (self.frame.w as i32, self.frame.h as i32)
            && (self.cx1, self.cy1) == (self.frame.w as i64, self.frame.h as i64)
        {
            self.frame.pixels.fill(color);
        } else {
            self.fill(0, 0, self.w, self.h, color);
        }
    }

    /// Sets one pixel; pixels outside the canvas are ignored.
    pub fn pixel(&mut self, x: i32, y: i32, color: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let (fx, fy) = (self.ox + x as i64, self.oy + y as i64);
            if fx < self.cx1 && fy < self.cy1 {
                let (fx, fy) = (fx as usize, fy as usize);
                self.frame.pixels[fy * self.frame.w + fx] = color;
            }
        }
    }

    /// The colour of one pixel, or none outside the canvas.
    pub fn at(&self, x: i32, y: i32) -> Option<u8> {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let (fx, fy) = (self.ox + x as i64, self.oy + y as i64);
            if fx < self.cx1 && fy < self.cy1 {
                let (fx, fy) = (fx as usize, fy as usize);
                return Some(self.frame.pixels[fy * self.frame.w + fx]);
            }
        }
        None
    }

    /// The frame columns of `len` pixels from (x, y) that lie inside the canvas, as (first frame index, first
    /// column of the run taken, length); none when nothing of it does.
    fn span(&self, x: i32, y: i32, len: usize) -> Option<(usize, usize, usize)> {
        if y < 0 || y >= self.h {
            return None;
        }
        let fy = self.oy + y as i64;
        let (x0, x1) = (i64::from(x.max(0)), (i64::from(x) + len as i64).min(i64::from(self.w)));
        let (fx0, fx1) = (self.ox + x0, (self.ox + x1).min(self.cx1));
        if fy >= self.cy1 || fx0 >= fx1 {
            return None;
        }
        Some((fy as usize * self.frame.w + fx0 as usize, (x0 - i64::from(x)) as usize, (fx1 - fx0) as usize))
    }

    /// Copies a row of pixels to (x, y), clipped to the canvas: what `pixel` does for each, at once.
    pub fn put_row(&mut self, x: i32, y: i32, row: &[u8]) {
        if let Some((at, from, n)) = self.span(x, y, row.len()) {
            self.frame.pixels[at..at + n].copy_from_slice(&row[from..from + n]);
        }
    }

    /// Reads `out.len()` pixels from (x, y) into `out`; those outside the canvas become `outside`.
    pub fn read_row(&self, x: i32, y: i32, out: &mut [u8], outside: u8) {
        let Some((at, from, n)) = self.span(x, y, out.len()) else {
            out.fill(outside);
            return;
        };
        out[..from].fill(outside);
        out[from..from + n].copy_from_slice(&self.frame.pixels[at..at + n]);
        out[from + n..].fill(outside);
    }

    /// Draws a picture `w` pixels wide, row by row in `px`, with its top left at (x, y), clipped to the canvas: the
    /// pixels `keep` takes are copied, the others leave what is there.
    pub fn blit(&mut self, x: i32, y: i32, w: usize, px: &[u8], keep: impl Fn(u8) -> bool) {
        if w == 0 {
            return;
        }
        for (j, row) in px.chunks_exact(w).enumerate() {
            let Some((at, from, n)) = self.span(x, y.saturating_add(j as i32), w) else { continue };
            for (d, &s) in self.frame.pixels[at..at + n].iter_mut().zip(&row[from..from + n]) {
                if keep(s) {
                    *d = s;
                }
            }
        }
    }

    /// Fills a rectangle, clipped to the canvas.
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = (x as i64).max(0);
        let y0 = (y as i64).max(0);
        let stride = self.frame.w;
        let x1 = (x as i64 + w as i64).min(self.w as i64).min(self.cx1 - self.ox);
        let y1 = (y as i64 + h as i64).min(self.h as i64).min(self.cy1 - self.oy);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (ox, oy) = (self.ox, self.oy);
        for row in y0..y1 {
            let start = (row + oy) as usize * stride;
            self.frame.pixels[start + (x0 + ox) as usize..start + (x1 + ox) as usize].fill(color);
        }
    }

    /// Draws a one-pixel rectangle border, clipped to the screen.
    pub fn outline(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        self.fill(x, y, w, 1, color);
        self.fill(x, y.saturating_add(h - 1), w, 1, color);
        self.fill(x, y, 1, h, color);
        self.fill(x.saturating_add(w - 1), y, 1, h, color);
    }

    /// Draws set bits of 1-bit rows (most significant bit on the left), each bit as a `scale` square.
    pub fn pattern(&mut self, x: i32, y: i32, rows: &[u8], width: u32, scale: u32, color: u8) {
        let width = width.min(8);
        let s = scale.min(i32::MAX as u32) as i32;
        if s == 0 {
            return;
        }
        for (r, bits) in rows.iter().enumerate() {
            for c in 0..width {
                if (bits >> (7 - c)) & 1 == 1 {
                    let px = (x as i64 + c as i64 * s as i64).clamp(i32::MIN as i64, i32::MAX as i64);
                    let py = (y as i64 + r as i64 * s as i64).clamp(i32::MIN as i64, i32::MAX as i64);
                    self.fill(px as i32, py as i32, s, s, color);
                }
            }
        }
    }

    /// Draws text with the 8x8 font and returns the x after the last glyph.
    pub fn text(&mut self, x: i32, y: i32, s: &str, color: u8, scale: u32) -> i32 {
        let adv = scale.saturating_mul(8).min(i32::MAX as u32) as i32;
        let lift = (LIFT as u32 * scale).min(i32::MAX as u32) as i32;
        let mut cx = x;
        for ch in s.chars() {
            self.pattern(cx, y.saturating_sub(lift), &font::bits(ch), 8, scale, color);
            cx = cx.saturating_add(adv);
        }
        cx
    }

    /// Width in pixels that `text` advances for `s` at `scale`.
    pub fn text_width(&self, s: &str, scale: u32) -> i32 {
        let adv = scale.saturating_mul(8).min(i32::MAX as u32) as i64;
        (s.chars().count() as i64 * adv).min(i32::MAX as i64) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The size of the frames these tests draw on.
    const SCREEN_W: usize = 640;
    const SCREEN_H: usize = 480;

    fn count(f: &Frame, v: u8) -> usize {
        f.pixels.iter().filter(|&&p| p == v).count()
    }

    #[test]
    fn a_row_is_put_and_read_as_pixel_by_pixel() {
        let mut f = Frame::new(8, 4);
        let mut c = Canvas::new(&mut f);
        let mut p = c.part(2, 1, 4, 2);
        p.put_row(-1, 0, &[1, 2, 3, 4, 5, 6]);
        let mut out = [9u8; 6];
        p.read_row(-1, 0, &mut out, 0);
        assert_eq!(out, [0, 2, 3, 4, 5, 0]);
        p.put_row(0, 2, &[7]);
        assert_eq!(f.pixels[1 * 8..2 * 8], [0, 0, 2, 3, 4, 5, 0, 0]);
        assert!(f.pixels[3 * 8..].iter().all(|&v| v == 0));
    }

    #[test]
    fn a_picture_is_blitted_clipped_and_see_through() {
        let mut f = Frame::new(4, 3);
        Canvas::new(&mut f).blit(-1, 1, 3, &[1, 0, 2, 3, 4, 0], |v| v != 0);
        assert_eq!(f.pixels, [0, 0, 0, 0, 0, 2, 0, 0, 4, 0, 0, 0]);
    }

    #[test]
    fn clipping_far_outside_changes_nothing() {
        let mut f = Frame::new(640, 480);
        let mut c = Canvas::new(&mut f);
        c.pixel(-5, -5, 1);
        c.pixel(10_000, 3, 1);
        c.fill(10_000, 0, 50, 50, 1);
        c.fill(-1000, -1000, 10, 10, 1);
        c.fill(i32::MAX, i32::MAX, i32::MAX, i32::MAX, 1);
        c.fill(i32::MIN, i32::MIN, 5, 5, 1);
        c.fill(0, 0, 0, 10, 1);
        c.fill(0, 0, -3, -3, 1);
        c.outline(-1000, -1000, 10, 10, 1);
        c.outline(i32::MAX, i32::MAX, i32::MAX, i32::MAX, 1);
        c.pattern(-100, -100, &[0xFF; 8], 8, 3, 1);
        c.text(-500, 9000, "hello", 1, 2);
        assert_eq!(count(&f, 1), 0);
    }

    #[test]
    fn fill_covers_exact_pixels_and_clips_partially() {
        let mut f = Frame::new(640, 480);
        Canvas::new(&mut f).fill(2, 3, 4, 5, 7);
        assert_eq!(count(&f, 7), 20);
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                let inside = (2..6).contains(&x) && (3..8).contains(&y);
                assert_eq!(f.pixels[y * SCREEN_W + x] == 7, inside);
            }
        }
        let mut g = Frame::new(640, 480);
        Canvas::new(&mut g).fill(-2, -2, 4, 4, 9);
        assert_eq!(count(&g, 9), 4);
        let mut h = Frame::new(640, 480);
        Canvas::new(&mut h).fill(SCREEN_W as i32 - 1, SCREEN_H as i32 - 1, 10, 10, 9);
        assert_eq!(count(&h, 9), 1);
    }

    #[test]
    fn a_canvas_knows_its_frames_size_and_a_part_draws_only_in_itself() {
        let mut f = Frame::new(300, 200);
        let mut c = Canvas::new(&mut f);
        assert_eq!(c.size(), (300, 200));
        c.fill(-10, -10, 1000, 1000, 1);
        assert_eq!(count(&f, 1), 300 * 200);
        let mut c = Canvas::new(&mut f);
        let mut p = c.part(250, 150, 100, 100);
        assert_eq!(p.size(), (100, 100));
        p.clear(2);
        p.pixel(0, 0, 3);
        p.pixel(60, 10, 3);
        assert_eq!(count(&f, 2), 50 * 50 - 1);
        assert_eq!(f.pixels[150 * 300 + 250], 3);
        assert_eq!(count(&f, 3), 1);
    }

    #[test]
    fn outline_draws_border_only() {
        let mut f = Frame::new(640, 480);
        Canvas::new(&mut f).outline(10, 10, 5, 4, 2);
        assert_eq!(count(&f, 2), 5 * 4 - 3 * 2);
    }

    #[test]
    fn pattern_scale_two_doubles_each_bit() {
        let mut f1 = Frame::new(640, 480);
        Canvas::new(&mut f1).pattern(0, 0, &[0b1010_0000, 0b0100_0000], 3, 1, 5);
        assert_eq!(count(&f1, 5), 3);
        let mut f2 = Frame::new(640, 480);
        Canvas::new(&mut f2).pattern(0, 0, &[0b1010_0000, 0b0100_0000], 3, 2, 5);
        assert_eq!(count(&f2, 5), 12);
        for y in 0..4 {
            for x in 0..6 {
                let src = f1.pixels[(y / 2) * SCREEN_W + x / 2];
                assert_eq!(f2.pixels[y * SCREEN_W + x], src);
            }
        }
    }

    #[test]
    fn text_returns_width_past_start() {
        let mut f = Frame::new(640, 480);
        let mut c = Canvas::new(&mut f);
        let w = c.text_width("abc", 2);
        assert_eq!(w, 48);
        assert_eq!(c.text(10, 10, "abc", 1, 2), 10 + w);
        assert_eq!(c.text(0, 0, "", 1, 1), 0);
        assert_eq!(c.text_width("\u{e9}\u{1F600}", 1), 16);
    }

    #[test]
    fn unknown_characters_draw_as_the_box() {
        let mut a = Frame::new(640, 480);
        let mut b = Frame::new(640, 480);
        Canvas::new(&mut a).text(0, 0, "\u{20AC}", 1, 1);
        Canvas::new(&mut b).text(0, 0, "\u{FFFD}", 1, 1);
        assert!(a.pixels == b.pixels);
        assert!(count(&a, 1) > 0);
    }

    #[test]
    fn a_nested_part_never_draws_outside_its_parent() {
        // The parent is 2x2 at (2, 2) in a 10x10 frame; the child asks for 3x3 at (1, 1).
        let mut f = Frame::new(10, 10);
        {
            let mut c = Canvas::new(&mut f);
            let mut p = c.part(2, 2, 2, 2);
            let mut q = p.part(1, 1, 3, 3);
            // The logical size is kept even though the part reaches past its parent.
            assert_eq!(q.size(), (3, 3));
            q.clear(4);
            q.fill(-5, -5, 50, 50, 4);
            // Reading agrees with writing: inside the parent's clip, and nowhere else.
            assert_eq!(q.at(0, 0), Some(4));
            assert_eq!(q.at(1, 0), None);
            assert_eq!(q.at(0, 1), None);
            assert_eq!(q.at(2, 2), None);
        }
        assert_eq!(count(&f, 4), 1);
        assert_eq!(f.pixels[3 * 10 + 3], 4);
    }

    #[test]
    fn a_part_with_no_overlap_with_its_parent_draws_and_reads_nothing() {
        let mut f = Frame::new(10, 10);
        {
            let mut c = Canvas::new(&mut f);
            let mut p = c.part(2, 2, 2, 2);
            let mut q = p.part(5, 5, 3, 3);
            q.clear(6);
            q.pixel(0, 0, 6);
            q.pixel(1, 1, 6);
            assert_eq!(q.at(0, 0), None);
            assert_eq!(q.size(), (3, 3));
        }
        assert_eq!(count(&f, 6), 0);
    }

    #[test]
    fn extreme_and_negative_part_offsets_do_not_overflow_or_escape() {
        let mut f = Frame::new(10, 10);
        {
            let mut c = Canvas::new(&mut f);
            let mut p = c.part(i32::MAX, i32::MAX, i32::MAX, i32::MAX);
            let mut q = p.part(i32::MAX, i32::MAX, i32::MAX, i32::MAX);
            q.clear(8);
            q.pixel(0, 0, 8);
            assert_eq!(q.at(0, 0), None);
            // A negative origin is clamped to the parent's corner, as before.
            let mut r = c.part(-4, -4, 3, 3);
            r.clear(9);
            assert_eq!(r.at(2, 2), Some(9));
        }
        assert_eq!(count(&f, 8), 0);
        assert_eq!(count(&f, 9), 9);
    }
}
