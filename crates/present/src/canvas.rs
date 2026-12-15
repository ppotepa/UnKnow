//! A clipping canvas over a frame.

use crate::font::{self, LIFT};
use platform::Frame;

/// Draws palette-indexed shapes and text into a frame, or into a part of one,
/// clipped to it. Coordinates are those of the canvas: (0, 0) is its top left.
pub struct Canvas<'a> {
    frame: &'a mut Frame,
    /// Where the canvas's (0, 0) lies in the frame; never negative.
    ox: i32,
    oy: i32,
    /// The canvas's own width and height.
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    /// Wraps a whole frame for drawing.
    pub fn new(frame: &'a mut Frame) -> Self {
        let (w, h) = (frame.w as i32, frame.h as i32);
        Canvas { frame, ox: 0, oy: 0, w, h }
    }

    /// A canvas over the part of this one of `w` by `h` at (x, y), with its own
    /// (0, 0) at that corner and clipped to that part and to the frame.
    pub fn part(&mut self, x: i32, y: i32, w: i32, h: i32) -> Canvas<'_> {
        let (x, y) = (x.max(0), y.max(0));
        Canvas { frame: &mut *self.frame, ox: self.ox + x, oy: self.oy + y, w: w.max(0), h: h.max(0) }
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
        if self.ox == 0 && self.oy == 0 && (self.w, self.h) == (self.frame.w as i32, self.frame.h as i32) {
            self.frame.pixels.fill(color);
        } else {
            self.fill(0, 0, self.w, self.h, color);
        }
    }

    /// Sets one pixel; pixels outside the canvas are ignored.
    pub fn pixel(&mut self, x: i32, y: i32, color: u8) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let (fx, fy) = ((self.ox + x) as usize, (self.oy + y) as usize);
            if fx < self.frame.w && fy < self.frame.h {
                self.frame.pixels[fy * self.frame.w + fx] = color;
            }
        }
    }

    /// The colour of one pixel, or none outside the canvas.
    pub fn at(&self, x: i32, y: i32) -> Option<u8> {
        if x >= 0 && y >= 0 && x < self.w && y < self.h {
            let (fx, fy) = ((self.ox + x) as usize, (self.oy + y) as usize);
            if fx < self.frame.w && fy < self.frame.h {
                return Some(self.frame.pixels[fy * self.frame.w + fx]);
            }
        }
        None
    }

    /// Fills a rectangle, clipped to the canvas.
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = (x as i64).max(0);
        let y0 = (y as i64).max(0);
        let stride = self.frame.w;
        let x1 = (x as i64 + w as i64).min(self.w as i64).min(stride as i64 - self.ox as i64);
        let y1 = (y as i64 + h as i64).min(self.h as i64).min(self.frame.h as i64 - self.oy as i64);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let (ox, oy) = (self.ox as i64, self.oy as i64);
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
}
