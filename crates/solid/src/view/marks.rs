//! Nobody who matters is lost from sight: where the still picture hides one who is marked, their shape is drawn over it
//! in ink, every second point of it and the whole outline. For the first of them, the watcher, the leaves over the head
//! open in a round window, so that the ground under a tree shows through every second point.
use super::View;
use crate::fill::{Fill, Touched};
use crate::layer::{byte, MOVING_PART, P0};
use crate::lens::Lens;
use crate::math::V3;
use crate::paint::LINE;
use crate::world::World;
use std::sync::Arc;

/// The ink for where the picture is as dark as the ink of the lines.
const PALE: V3 = [150.0, 146.0, 158.0];
/// A picture darker than this, 0 to 255, asks for the pale ink.
const DARK: f64 = 52.0;
/// One is lost from sight when so much of the head and the shoulders is hidden: not by a post they pass, nor by a counter
/// or a tuft of grass before the legs.
const HIDDEN: f64 = 0.5;
/// The head and the shoulders: so much of the height of a shape, from the top.
const TOP: f64 = 0.33;

/// Who shall not be lost from sight.
#[derive(Clone, Debug, Default)]
pub struct Marks {
    /// The numbers of their things among those who move, the first the watcher; and whether they stand where `walls` hide
    /// them, as in another room.
    pub who: Vec<(i32, bool)>,
    /// So far round the watcher the leaves open, in metres.
    pub open: f64,
    /// For each lump of the still world whether it is a wall.
    pub walls: Arc<[bool]>,
}

/// The shape of one who is marked: for the points of a box how near they are, below -1e8 beside them.
struct Shape {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    key: Vec<f32>,
}
impl Shape {
    fn on(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && x < self.w as i64 && y < self.h as i64 && self.key[y as usize * self.w + x as usize] > -1e8
    }
}

impl View {
    /// Draws those who are marked where they are hidden. `boxes`: what each lump of the movers covers at the most.
    pub(super) fn show_marked(&mut self, movers: &World, boxes: &[(usize, Touched)]) {
        for (n, who) in std::mem::take(&mut self.marks.who).into_iter().enumerate() {
            if let Some(shape) = self.shape_of(movers, boxes, who.0) {
                if n == 0 && self.marks.open > 0.0 {
                    self.open_leaves(&shape);
                }
                self.show_hidden(movers, &shape, who.1);
            }
            self.marks.who.push(who);
        }
    }
    /// Whoever has this number, drawn alone, a point of the layer for each middle.
    fn shape_of(&mut self, movers: &World, boxes: &[(usize, Touched)], who: i32) -> Option<Shape> {
        let own = boxes.iter().filter(|(l, t)| t.any() && movers.lumps[*l].thing == who);
        let all = own.map(|(_, t)| *t).reduce(|a, b| Touched { x0: a.x0.min(b.x0), x1: a.x1.max(b.x1), y0: a.y0.min(b.y0), y1: a.y1.max(b.y1) })?;
        let l = &self.live;
        let ([x, y, x1, y1], q) = (l.area([all.x0, all.y0, all.x1, all.y1], 0), l.q as f64);
        let (w, h) = (x1 + 1 - x, y1 + 1 - y);
        let lens = Lens { s: l.t.s / q, cx: l.t.cx / q - x as f64, cy: l.t.cy / q - y as f64, ..l.t.clone() };
        let mut key = vec![-1e9; w * h];
        let only = |l: &crate::Lump| l.thing == who;
        Fill { world: movers, lumps: &movers.lumps, lens: &lens, w, h, mark: P0, skip: None, near: None, only: Some(&only) }.run(&mut self.scratch, &mut key, None);
        Some(Shape { x, y, w, h, key })
    }
    /// The lump of the still world at a finer point of the live layer is a wall.
    fn walled(&self, id: i32) -> bool {
        let Ok(t) = usize::try_from(id) else { return false };
        self.marks.walls.get(self.sight.world.lumps.partition_point(|l| l.t1 <= t)).copied().unwrap_or(false)
    }
    /// The middle of a point among the finer points.
    fn middle(&self, x: usize, y: usize) -> usize {
        let (l, m) = (&self.live, self.live.q >> 1);
        (y * l.q + m) * l.w + x * l.q + m
    }
    /// What the picture shows at a point.
    fn shown(&self, i: usize) -> [u8; 4] {
        let own = self.live.out.as_chunks::<4>().0[i];
        if own[3] > 0 {
            own
        } else {
            self.still.out.as_chunks::<4>().0.get(i).copied().unwrap_or_default()
        }
    }
    fn show_hidden(&mut self, movers: &World, s: &Shape, apart: bool) {
        let cols = self.live.cols;
        let (mut all, mut lost, mut hidden, mut light) = (0, 0, Vec::new(), 0.0);
        let top = (s.h as f64 * TOP).ceil() as usize;
        // people hide each other for a moment only, and nothing is seen through them; the leaf of a door is a thing
        let thing = |id: i32| usize::try_from(id - P0).is_ok_and(|t| movers.lumps.get(movers.lumps.partition_point(|l| l.t1 <= t)).is_some_and(|l| l.useful && !l.quiet));
        for y in 0..s.h {
            for x in (0..s.w).filter(|&x| s.on(x as i64, y as i64)) {
                all += u32::from(y < top);
                let id = self.live.ids[self.middle(s.x + x, s.y + y)];
                if thing(id) || (0..P0).contains(&id) && !(apart && self.walled(id)) {
                    let [r, g, b, _] = self.shown((s.y + y) * cols + s.x + x);
                    light += f64::from(r) * 0.35 + f64::from(g) * 0.45 + f64::from(b) * 0.2;
                    lost += u32::from(y < top);
                    hidden.push((x, y));
                }
            }
        }
        if hidden.len() < 3 || f64::from(lost) < f64::from(all) * HIDDEN {
            return;
        }
        let ink = if light / (hidden.len() as f64) < DARK { PALE } else { LINE };
        let edge = |x: usize, y: usize| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(a, b)| !s.on(x as i64 + a, y as i64 + b));
        for (x, y) in hidden {
            let (at, to) = ([s.x + x, s.y + y], (s.y + y) * cols + s.x + x);
            if edge(x, y) || self.second(at) {
                let mut c = ink;
                self.live.show(&mut c, at[0], at[1], false);
                let [r, g, b] = c.map(byte);
                self.live.out.as_chunks_mut::<4>().0[to] = [r, g, b, 255];
            }
        }
        self.live.touched.push([s.x, s.y, s.x + s.w - 1, s.y + s.h - 1]);
    }
    /// Every second point, fixed to the whole picture so that it does not crawl.
    fn second(&self, [x, y]: [usize; 2]) -> bool {
        (x as i64 + y as i64 + self.live.first[0] + self.live.first[1]).rem_euclid(2) == 0
    }
    /// Opens the leaves that hang before the watcher.
    fn open_leaves(&mut self, s: &Shape) {
        let (Some(pane), l) = (&self.pane, &self.live) else { return };
        let r = self.marks.open * l.t.s / l.q as f64;
        let (mx, my) = (s.x as f64 + s.w as f64 / 2.0, s.y as f64 + s.h as f64 / 2.0);
        let near = s.key.iter().copied().filter(|k| *k > -1e8).fold(1e9_f32, f32::min);
        let on = |v: f64, most: usize| v.clamp(0.0, most as f64 - 1.0) as usize;
        let [x0, y0, x1, y1] = [on(mx - r, l.cols), on(my - r, l.rows), on(mx + r, l.cols), on(my + r, l.rows)];
        let mut open = Vec::new();
        for part in &pane.laid {
            let Some(bare) = &part.bare else { continue };
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let [u, v] = [x as i64 + l.first[0] - part.at[0], y as i64 + l.first[1] - part.at[1]];
                    let inside = u >= 0 && v >= 0 && u < part.cut.cols as i64 && v < part.cut.rows as i64;
                    if !inside || (x as f64 + 0.5 - mx).hypot(y as f64 + 0.5 - my) > r || !self.second([x, y]) {
                        continue;
                    }
                    let (at, i) = (v as usize * part.cut.cols + u as usize, y * l.cols + x);
                    let row = y as f64 * l.q as f64 + (l.q >> 1) as f64 + 0.5;
                    if bare[at][3] > 0 && l.part[i] < MOVING_PART && part.cut.middle(&l.t, row, u as usize, v as usize) > near {
                        open.push((i, bare[at]));
                    }
                }
            }
        }
        if !open.is_empty() {
            let out = self.live.out.as_chunks_mut::<4>().0;
            for (i, c) in open {
                out[i] = c;
            }
            self.live.touched.push([x0, y0, x1, y1]);
        }
    }
}
