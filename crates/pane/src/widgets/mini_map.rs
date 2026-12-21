//! The minimap: the town drawn small in one rectangle, as the map page draws it (streets, the learned places in the
//! colours of their kinds, the way to the followed place, its ring, the player's dot) but with no list and no labels.

use super::*;
use super::book_view::map_colour;

/// Draws `m` inside `r` (a frame of one pixel is drawn outside it). The town's bounds fill the largest square that fits.
pub fn mini_map(p: &mut crate::Painter, t: &Theme, r: Rect, m: &Map) {
    let (tw, th) = (m.size.0.max(1), m.size.1.max(1));
    let b = r.w.min(r.h).max(8);
    let (mw, mh) = (b, (b * th / tw).max(1));
    let mr = Rect::new(r.x + (r.w - mw) / 2, r.y, mw, mh);
    let ex = |x: i32| mr.x + x * mw / tw;
    let ey = |y: i32| mr.y + y * mh / th;
    p.fill(mr.inset(-1), t.frame);
    p.fill(mr, t.paper_dark);
    for (i, &road) in m.streets.iter().enumerate() {
        if road {
            let (x, y) = (i as i32 % tw, i as i32 / tw);
            p.fill(Rect::new(ex(x), ey(y), (ex(x + 1) - ex(x)).max(1), (ey(y + 1) - ey(y)).max(1)).intersect(mr), t.paper);
        }
    }
    for pl in &m.places {
        let pr = Rect::new(ex(pl.x), ey(pl.y), (ex(pl.x + pl.w) - ex(pl.x)).max(2), (ey(pl.y + pl.h) - ey(pl.y)).max(2)).intersect(mr);
        p.fill(pr, map_colour(&pl.kind));
    }
    for &(x, y) in &m.route {
        let (cx, cy) = ((ex(x) + ex(x + 1)) / 2, (ey(y) + ey(y + 1)) / 2);
        p.fill(Rect::new(cx - 1, cy - 1, 2, 2).intersect(mr), t.accent);
    }
    for k in &m.marks {
        let q = Rect::new(ex(k.x) - 2, ey(k.y) - 2, (ex(k.x + k.w) - ex(k.x)).max(2) + 4, (ey(k.y + k.h) - ey(k.y)).max(2) + 4);
        p.outline(q.intersect(mr), t.accent);
    }
    let (x, y) = (m.you.0.clamp(0, tw - 1), m.you.1.clamp(0, th - 1));
    let (px, py) = ((ex(x) + ex(x + 1)) / 2, (ey(y) + ey(y + 1)) / 2);
    p.fill(Rect::new(px - 2, py - 2, 5, 5).intersect(mr), t.ink);
    p.fill(Rect::new(px - 1, py - 1, 3, 3).intersect(mr), t.accent);
}

/// The side in pixels of a minimap in a world rectangle: 72 at most, a third of the smaller side at least 24.
pub fn mini_map_side(world: Rect) -> i32 {
    72.min(world.w.min(world.h) / 3).max(24)
}
