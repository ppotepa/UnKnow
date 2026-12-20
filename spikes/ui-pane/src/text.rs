use present::font::GLYPHS;
use crate::*;

// ---------------------------------------------------------------- text

/// The project's 8x8 font, spaced by the ink of each glyph instead of a fixed cell.
pub struct Font {
    left: [u8; 95],
    width: [u8; 95],
    /// Pixels between lines at scale 1.
    pub line: i32,
}

fn glyph(ch: char) -> usize {
    let c = ch as u32;
    if (32..=126).contains(&c) {
        (c - 32) as usize
    } else {
        ('?' as u32 - 32) as usize
    }
}

impl Font {
    /// Measures every glyph's leftmost and rightmost set column.
    pub fn proportional() -> Font {
        let mut f = Font { left: [0; 95], width: [8; 95], line: 10 };
        for (i, g) in GLYPHS.iter().enumerate() {
            let bits = g.iter().fold(0u8, |a, b| a | b);
            if bits == 0 {
                f.left[i] = 0;
                f.width[i] = 3;
                continue;
            }
            let l = bits.leading_zeros() as u8;
            let r = 8 - bits.trailing_zeros() as u8;
            f.left[i] = l;
            f.width[i] = r - l;
        }
        f
    }
    /// The font as the game draws it now: every glyph 8 wide.
    pub fn fixed() -> Font {
        Font { left: [0; 95], width: [8; 95], line: 10 }
    }
    pub fn advance(&self, ch: char, scale: i32) -> i32 {
        let i = glyph(ch);
        let gap = if self.width[i] == 8 && self.left[i] == 0 { 0 } else { 1 };
        (self.width[i] as i32 + gap) * scale
    }
    pub fn measure(&self, s: &str, scale: i32) -> i32 {
        s.chars().map(|c| self.advance(c, scale)).sum()
    }
    /// Draws text and returns the x after it. `bold` draws each glyph twice, a pixel apart.
    pub fn draw(&self, p: &mut Painter, x: i32, y: i32, s: &str, c: u8, scale: i32, bold: bool) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            let i = glyph(ch);
            let gx = cx - self.left[i] as i32 * scale;
            p.bits(gx, y, &GLYPHS[i], scale, c);
            if bold {
                p.bits(gx + 1, y, &GLYPHS[i], scale, c);
            }
            cx += self.advance(ch, scale) + bold as i32;
        }
        cx
    }
    /// Breaks text into lines no wider than `width` pixels, at spaces.
    pub fn wrap(&self, text: &str, width: i32, scale: i32) -> Vec<String> {
        let space = self.advance(' ', scale);
        let mut lines = Vec::new();
        let mut line = String::new();
        let mut lw = 0;
        for word in text.split_whitespace() {
            let ww = self.measure(word, scale);
            if lw > 0 && lw + space + ww > width {
                lines.push(std::mem::take(&mut line));
                lw = 0;
            }
            if lw > 0 {
                line.push(' ');
                lw += space;
            }
            line.push_str(word);
            lw += ww;
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
}
