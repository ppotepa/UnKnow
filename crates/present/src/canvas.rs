//! A clipping canvas over a frame.

use crate::font::GLYPHS;
use platform::{Frame, SCREEN_H, SCREEN_W};

/// Draws palette-indexed shapes and text into a frame, clipped to the screen.
pub struct Canvas<'a> {
    frame: &'a mut Frame,
}

impl<'a> Canvas<'a> {
    /// Wraps a frame for drawing.
    pub fn new(frame: &'a mut Frame) -> Self {
        Canvas { frame }
    }

    /// Sets every pixel to `color`.
    pub fn clear(&mut self, color: u8) {
        self.frame.pixels.fill(color);
    }

    /// Sets one pixel; off-screen pixels are ignored.
    pub fn pixel(&mut self, x: i32, y: i32, color: u8) {
        if x >= 0 && y >= 0 && (x as usize) < SCREEN_W && (y as usize) < SCREEN_H {
            self.frame.pixels[y as usize * SCREEN_W + x as usize] = color;
        }
    }

    /// Fills a rectangle, clipped to the screen.
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, color: u8) {
        if w <= 0 || h <= 0 {
            return;
        }
        let x0 = (x as i64).max(0);
        let y0 = (y as i64).max(0);
        let x1 = (x as i64 + w as i64).min(SCREEN_W as i64);
        let y1 = (y as i64 + h as i64).min(SCREEN_H as i64);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for row in y0..y1 {
            let start = row as usize * SCREEN_W;
            self.frame.pixels[start + x0 as usize..start + x1 as usize].fill(color);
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
        let mut cx = x;
        for ch in s.chars() {
            self.pattern(cx, y, &GLYPHS[glyph_index(ch)], 8, scale, color);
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

fn glyph_index(ch: char) -> usize {
    let c = ch as u32;
    if (32..=126).contains(&c) {
        (c - 32) as usize
    } else {
        ('?' as u32 - 32) as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count(f: &Frame, v: u8) -> usize {
        f.pixels.iter().filter(|&&p| p == v).count()
    }

    #[test]
    fn clipping_far_outside_changes_nothing() {
        let mut f = Frame::new();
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
        let mut f = Frame::new();
        Canvas::new(&mut f).fill(2, 3, 4, 5, 7);
        assert_eq!(count(&f, 7), 20);
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                let inside = (2..6).contains(&x) && (3..8).contains(&y);
                assert_eq!(f.pixels[y * SCREEN_W + x] == 7, inside);
            }
        }
        let mut g = Frame::new();
        Canvas::new(&mut g).fill(-2, -2, 4, 4, 9);
        assert_eq!(count(&g, 9), 4);
        let mut h = Frame::new();
        Canvas::new(&mut h).fill(SCREEN_W as i32 - 1, SCREEN_H as i32 - 1, 10, 10, 9);
        assert_eq!(count(&h, 9), 1);
    }

    #[test]
    fn outline_draws_border_only() {
        let mut f = Frame::new();
        Canvas::new(&mut f).outline(10, 10, 5, 4, 2);
        assert_eq!(count(&f, 2), 5 * 4 - 3 * 2);
    }

    #[test]
    fn pattern_scale_two_doubles_each_bit() {
        let mut f1 = Frame::new();
        Canvas::new(&mut f1).pattern(0, 0, &[0b1010_0000, 0b0100_0000], 3, 1, 5);
        assert_eq!(count(&f1, 5), 3);
        let mut f2 = Frame::new();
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
        let mut f = Frame::new();
        let mut c = Canvas::new(&mut f);
        let w = c.text_width("abc", 2);
        assert_eq!(w, 48);
        assert_eq!(c.text(10, 10, "abc", 1, 2), 10 + w);
        assert_eq!(c.text(0, 0, "", 1, 1), 0);
        assert_eq!(c.text_width("\u{e9}\u{1F600}", 1), 16);
    }

    #[test]
    fn unknown_characters_draw_as_question_mark() {
        let mut a = Frame::new();
        let mut b = Frame::new();
        Canvas::new(&mut a).text(0, 0, "\u{e9}", 1, 1);
        Canvas::new(&mut b).text(0, 0, "?", 1, 1);
        assert!(a.pixels == b.pixels);
        assert!(count(&a, 1) > 0);
    }
}
