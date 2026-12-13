//! Panels, speech bubbles, the dialogue box and a small meter.

use crate::canvas::Canvas;
use crate::palette as pal;
use platform::{SCREEN_H, SCREEN_W};

const W: i32 = SCREEN_W as i32;
const H: i32 = SCREEN_H as i32;
/// Widest bubble text, in pixels.
const BUBBLE_TEXT: i32 = 160;
/// Most lines in a bubble.
const BUBBLE_LINES: usize = 3;
/// Height of the tail below or above a bubble.
const TAIL: i32 = 6;

/// A framed panel in paper colour with an ink border.
pub fn panel(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32) {
    if w <= 0 || h <= 0 {
        return;
    }
    c.fill(x, y, w, h, pal::INK);
    c.fill(x.saturating_add(1), y.saturating_add(1), w - 2, h - 2, pal::PAPER);
    if w > 6 && h > 6 {
        c.outline(x.saturating_add(2), y.saturating_add(2), w - 4, h - 4, pal::SHADE);
    }
}

/// Splits text into lines of at most `width` pixels at scale 1, breaking at spaces.
/// A word wider than `width` gets a line of its own. No word is lost.
pub fn wrap(text: &str, width: i32) -> Vec<String> {
    let max = ((width.max(0) / 8) as usize).max(1);
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut len = 0usize;
    for word in text.split_whitespace() {
        let wl = word.chars().count();
        if len == 0 {
            line.push_str(word);
            len = wl;
        } else if len + 1 + wl <= max {
            line.push(' ');
            line.push_str(word);
            len += 1 + wl;
        } else {
            lines.push(std::mem::take(&mut line));
            line.push_str(word);
            len = wl;
        }
    }
    if len > 0 {
        lines.push(line);
    }
    lines
}

/// Keeps at most `n` lines; if text is cut, the last line ends in dots. Lines are cut to `max` characters.
fn clip_lines(mut lines: Vec<String>, n: usize, max: usize) -> Vec<String> {
    let cut = lines.len() > n;
    lines.truncate(n);
    if cut {
        if let Some(last) = lines.last_mut() {
            while last.chars().count() + 3 > max {
                last.pop();
            }
            last.push_str("...");
        }
    }
    for l in &mut lines {
        if l.chars().count() > max {
            *l = l.chars().take(max).collect();
        }
    }
    lines
}

/// The rectangle (x, y, w, h) that `bubble` fills for a tail at (x, y), without the tail.
pub fn bubble_rect(c: &Canvas, x: i32, y: i32, text: &str) -> (i32, i32, i32, i32) {
    let (rect, _, _) = bubble_layout(c, x, y, &bubble_lines(text));
    rect
}

fn bubble_lines(text: &str) -> Vec<String> {
    clip_lines(wrap(text, BUBBLE_TEXT), BUBBLE_LINES, (BUBBLE_TEXT / 8) as usize)
}

/// Returns the box, its tail position on x, and whether the box sits above the point.
fn bubble_layout(c: &Canvas, x: i32, y: i32, lines: &[String]) -> ((i32, i32, i32, i32), i32, bool) {
    let widest = lines.iter().map(|l| c.text_width(l, 1)).max().unwrap_or(0);
    let w = (widest + 12).max(24);
    let h = lines.len().max(1) as i32 * 10 + 8;
    let bx = (x.clamp(-W, 2 * W) - w / 2).clamp(2, W - w - 2);
    let y = y.clamp(-H, 2 * H);
    let above = y - h - TAIL + 1 >= 2;
    let by = if above { y - h - TAIL + 1 } else { y + TAIL }.clamp(2, H - h - 2);
    let tx = x.clamp(-W, 2 * W).clamp(bx + 8, bx + w - 9);
    ((bx, by, w, h), tx, above)
}

/// A speech bubble whose tail points at (x, y), kept on screen. Wraps to at most 3 lines of about 160 pixels.
pub fn bubble(c: &mut Canvas, x: i32, y: i32, text: &str) {
    let lines = bubble_lines(text);
    let ((bx, by, w, h), tx, above) = bubble_layout(c, x, y, &lines);
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, pal::PAPER);
    for i in 0..=TAIL {
        let hw = TAIL - i;
        let (ink_y, paper_y) = if above { (by + h - 1 + i, by + h - 1 + i) } else { (by - i, by - i) };
        c.fill(tx - hw, ink_y, 2 * hw + 1, 1, pal::INK);
        if hw >= 1 {
            c.fill(tx - hw + 1, paper_y, 2 * hw - 1, 1, pal::PAPER);
        }
    }
    for (i, line) in lines.iter().enumerate() {
        c.text(bx + 6, by + 4 + i as i32 * 10, line, pal::INK, 1);
    }
}

/// A dialogue box across the bottom of the screen with a name and wrapped text.
pub fn dialogue(c: &mut Canvas, name: &str, text: &str) {
    let (x, h) = (8, 84);
    let y = H - h - 8;
    let w = W - 16;
    let max = ((w - 32) / 16) as usize;
    let lines = clip_lines(wrap(text, (w - 32) / 2), 3, max);
    let name: String = name.chars().take(24).collect();
    let nw = c.text_width(&name, 1) + 16;
    panel(c, x + 8, y - 16, nw, 20);
    c.text(x + 16, y - 10, &name, pal::INK, 1);
    panel(c, x, y, w, h);
    for (i, line) in lines.iter().enumerate() {
        c.text(x + 16, y + 14 + i as i32 * 20, line, pal::INK, 2);
    }
    // A small marker for "more".
    for i in 0..5 {
        c.fill(x + w - 24 + i, y + h - 16 + i, 9 - 2 * i, 1, pal::ACCENT);
    }
}

/// A small labelled bar from 0 to 65535, for the developer overlay.
pub fn meter(c: &mut Canvas, x: i32, y: i32, label: &str, value: u16) {
    const BAR: i32 = 64;
    let lw = c.text_width(label, 1);
    c.fill(x, y, lw + BAR + 10, 10, pal::PAPER);
    c.text(x + 1, y + 1, label, pal::INK, 1);
    let bx = x + lw + 4;
    c.outline(bx, y + 1, BAR + 2, 8, pal::INK);
    let fill = (value as i32 * BAR) / 65535;
    c.fill(bx + 1, y + 2, fill, 6, pal::ACCENT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::Frame;

    #[test]
    fn wrap_respects_width_and_keeps_every_word() {
        let text = "the quick brown fox jumps over the lazy dog and keeps running far away from here";
        for width in [8, 40, 80, 160, 300] {
            let lines = wrap(text, width);
            for l in &lines {
                let single = !l.contains(' ');
                assert!(l.chars().count() as i32 * 8 <= width || single, "{l:?} at {width}");
            }
            let joined: Vec<&str> = lines.iter().flat_map(|l| l.split(' ')).collect();
            let original: Vec<&str> = text.split_whitespace().collect();
            assert_eq!(joined, original);
        }
        assert!(wrap("", 100).is_empty());
        assert!(wrap("   ", 100).is_empty());
        assert_eq!(wrap("extraordinarily big", 16), vec!["extraordinarily", "big"]);
    }

    #[test]
    fn bubbles_near_every_corner_stay_on_screen() {
        let text = "I do not trust the miller any more, and neither should you, friend, said the baker loudly";
        for (x, y) in [(0, 0), (639, 0), (0, 479), (639, 479), (-300, -300), (900, 900), (320, 240)] {
            let mut f = Frame::new();
            let mut c = Canvas::new(&mut f);
            let (bx, by, w, h) = bubble_rect(&c, x, y, text);
            assert!(bx >= 0 && by >= 0 && bx + w <= W && by + h <= H, "{x},{y}: {bx} {by} {w} {h}");
            bubble(&mut c, x, y, text);
            assert_eq!(f.pixels[(by as usize) * SCREEN_W + bx as usize], pal::INK);
            let last = ((by + h - 1) as usize) * SCREEN_W + (bx + w - 1) as usize;
            assert_eq!(f.pixels[last], pal::INK);
            assert!(wrap(text, BUBBLE_TEXT).len() > BUBBLE_LINES);
        }
    }

    #[test]
    fn panel_dialogue_and_meter_draw() {
        let mut p = Frame::new();
        panel(&mut Canvas::new(&mut p), 10, 10, 50, 30);
        assert_eq!(p.pixels[10 * SCREEN_W + 20], pal::INK);
        assert_eq!(p.pixels[15 * SCREEN_W + 30], pal::PAPER);
        let mut f = Frame::new();
        let mut c = Canvas::new(&mut f);
        panel(&mut c, 10, 10, 0, -4);
        dialogue(&mut c, "Mara", "Come in out of the rain. The kettle is on.");
        dialogue(&mut c, "", "");
        meter(&mut c, 5, 5, "fear", 0);
        meter(&mut c, 5, 25, "fear", u16::MAX);
        meter(&mut c, -50, 470, "x", 30_000);
        assert_eq!(f.pixels[SCREEN_W + 1], 0);
    }
}
