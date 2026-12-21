//! The talk bubbles on the frame: where each is placed, how it fades, and the grey bubble of a talk heard from afar.

use super::*;

/// A talk bubble placed on the frame: band, tail point, text, box (x, y, w, h) and fade level.
pub(crate) type Placed = (Band, i32, i32, String, (i32, i32, i32, i32), u8);

/// The talk bubbles to draw: band, tail point on the frame, text, box (x, y, w, h) and fade level,
/// the best heard first, each kept inside the world and none covering another or a box in
/// `taken`. A speaker whose feet are outside the world is left out.
pub(super) fn talk_rects(c: &Canvas, g: &Game, cam: (i32, i32), taken: &[R]) -> Vec<Placed> {
    let v = g.screen.world;
    let mut shown: Vec<(Band, &Talk)> = g.visible_talks().collect();
    shown.sort_by_key(|(b, t)| (std::cmp::Reverse(*b), t.born));
    let mut out: Vec<Placed> = Vec::new();
    let mut speakers = Vec::new();
    for (band, t) in shown {
        if out.len() >= MOST { break; }
        if speakers.contains(&t.speaker) { continue; }
        let (x, y) = g.feet(t.speaker);
        let view = g.view();
        if !view.contains(x - cam.0, (y - cam.1).min(view.y + view.h - 1)) { continue; }
        let (sx, sy) = on_frame(g, x - cam.0, y - cam.1 - g.tile * 23 / 16);
        let text = g.shown(t, band);
        let rect = if band == Band::Far { grey_rect(v, sx, sy) } else { place(c, v, sx, sy, bubble_lines(&text), taken).rect };
        if out.iter().any(|r| overlap(r.4, rect)) || taken.iter().any(|&r| near(r, rect)) {
            continue;
        }
        speakers.push(t.speaker);
        let level = g.talk_fade(t).unwrap_or(4);
        out.push((band, sx, sy, text, rect, level));
    }
    out
}

/// Paints a talk bubble at `level` quarters: whole at 4; below that, its pixels are kept by the
/// ordered dither of `DITHER`, so the bubble thins out and goes. `(x, y, w, h)` is its box.
pub(super) fn fade_paint(c: &mut Canvas, level: u8, (x, y, w, h): R, paint: impl FnOnce(&mut Canvas)) {
    if level >= 4 {
        paint(c);
        return;
    }
    let (cw, ch) = c.size();
    let mut scratch = platform::Frame::new(cw.max(1) as usize, ch.max(1) as usize);
    paint(&mut Canvas::new(&mut scratch));
    // The box, its tail and a margin for the outline.
    for py in (y - TAIL - 2).max(0)..(y + h + TAIL + 2).min(ch) {
        for px in (x - 2).max(0)..(x + w + 2).min(cw) {
            let p = scratch.pixels[py as usize * scratch.w + px as usize];
            if p != 0 && DITHER[((py & 1) * 2 + (px & 1)) as usize] < level {
                c.pixel(px, py, p);
            }
        }
    }
}

/// True when two rectangles (x, y, w, h) come within a few pixels of one another.
pub(super) fn overlap(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool {
    a.0 < b.0 + b.2 + 6 && b.0 < a.0 + a.2 + 6 && a.1 < b.1 + b.3 + 14 && b.1 < a.1 + a.3 + 14
}

/// The three dots of a reply that is due, in a small bubble over the villager (box `r`, the
/// tail at x `x`): one dot lifts in turn, so that the dots are seen to move.
pub(super) fn pending_dots(c: &mut Canvas, r: R, x: i32, age: u64) {
    let (bx, by, w, h) = r;
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, pal::PAPER);
    let tx = x.clamp(bx + 6, bx + w - 7);
    for i in 0..4 {
        c.fill(tx - (4 - i), by + h + i, 2 * (4 - i) + 1, 1, pal::INK);
        if 3 - i > 0 {
            c.fill(tx - (3 - i), by + h - 1 + i, 2 * (3 - i) + 1, 1, pal::PAPER);
        }
    }
    let lift = (age / 12 % 3) as i32;
    for k in 0..3 {
        let up = if k == lift { 3 } else { 0 };
        c.fill(bx + 7 + k * 9, by + 9 - up, 4, 4, pal::INK);
    }
}

/// Where the grey bubble over a point stands: (x, y, w, h), kept inside the world `v`.
pub(super) fn grey_rect(v: pane::Rect, x: i32, y: i32) -> (i32, i32, i32, i32) {
    let (w, h) = (34, 18);
    let bx = (x - w / 2).clamp(v.x + 2, (v.x + v.w - w - 2).max(v.x + 2));
    let by = (y - h - 5).clamp(v.y + 2, (v.y + v.h - h - 2).max(v.y + 2));
    (bx, by, w, h)
}

/// A grey bubble with three dots, one of them lifting in turn, over the point (x, y).
pub(super) fn grey_bubble(c: &mut Canvas, v: pane::Rect, x: i32, y: i32, age: u64) {
    draw_grey(c, grey_rect(v, x, y), x, age);
}

/// The grey bubble in box `r`, its tail at x `x`: dimmed, its dots moving every ten frames.
pub(super) fn draw_grey(c: &mut Canvas, r: R, x: i32, age: u64) {
    let (bx, by, w, h) = r;
    c.fill(bx, by, w, h, pal::INK);
    c.fill(bx + 1, by + 1, w - 2, h - 2, pal::SHADE);
    let tx = x.clamp(bx + 6, bx + w - 7);
    for i in 0..4 {
        c.fill(tx - (4 - i), by + h + i, 2 * (4 - i) + 1, 1, pal::INK);
        if 3 - i > 0 {
            c.fill(tx - (3 - i), by + h - 1 + i, 2 * (3 - i) + 1, 1, pal::SHADE);
        }
    }
    let lift = (age / 10 % 3) as i32;
    for k in 0..3 {
        let up = if k == lift { 3 } else { 0 };
        c.fill(bx + 7 + k * 9, by + 9 - up, 4, 4, pal::PAPER);
    }
}
