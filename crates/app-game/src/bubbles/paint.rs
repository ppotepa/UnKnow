//! The talk bubbles on the frame: where each is placed and how it fades.

use super::*;

/// A bubble of a talk of townspeople placed on the frame.
pub(super) struct Placed {
    pub(super) band: Band,
    /// What the player makes out of it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) text: String,
    pub(super) pop: Pop,
    /// How much of it still shows, in quarters.
    pub(super) level: u8,
}

/// The talk bubbles to draw, the best heard first, each kept inside the world and none covering another or a box in
/// `taken`. A speaker who is outside the picture is left out.
pub(super) fn talk_rects(c: &Canvas, g: &Game, taken: &[R]) -> Vec<Placed> {
    let v = g.screen.world;
    let mut shown: Vec<(Band, &Talk)> = g.visible_talks().collect();
    shown.sort_by_key(|(b, t)| (std::cmp::Reverse(*b), t.born));
    let mut out: Vec<Placed> = Vec::new();
    let mut speakers = Vec::new();
    for (band, t) in shown {
        if out.len() >= MOST { break; }
        if speakers.contains(&t.speaker) { continue; }
        let Some(speaker) = Speaker::of(g, t.speaker) else { continue };
        let text = g.shown(t, band);
        let pop = place_seen(c, v, &speaker, || outline(g, t.speaker), if band == Band::Far { Vec::new() } else { bubble_lines(&text) }, taken, &[]);
        if out.iter().any(|r| overlap(r.pop.rect, pop.rect)) || taken.iter().any(|&r| near(r, pop.rect)) {
            continue;
        }
        speakers.push(t.speaker);
        out.push(Placed { band, text, pop, level: g.talk_fade(t).unwrap_or(4) });
    }
    out
}

/// Paints a talk bubble at `level` quarters: whole at 4; below that, its pixels are kept by the
/// ordered dither of `DITHER`, so the bubble thins out and goes. `(x, y, w, h)` is its box; `paint`
/// is told by how much to move what it draws, as it draws into a scratch of that size.
pub(super) fn fade_paint(c: &mut Canvas, level: u8, (x, y, w, h): R, paint: impl FnOnce(&mut Canvas, (i32, i32))) {
    if level >= 4 {
        paint(c, (0, 0));
        return;
    }
    let (cw, ch) = c.size();
    // The box, its tail and a margin for the outline.
    let (x0, x1) = ((x - TAIL - 2).max(0), (x + w + TAIL + 2).min(cw));
    let (y0, y1) = ((y - TAIL - 2).max(0), (y + h + TAIL + 2).min(ch));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let mut scratch = platform::Frame::new((x1 - x0) as usize, (y1 - y0) as usize);
    paint(&mut Canvas::new(&mut scratch), (-x0, -y0));
    for py in y0..y1 {
        for px in x0..x1 {
            let p = scratch.pixels[(py - y0) as usize * scratch.w + (px - x0) as usize];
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
